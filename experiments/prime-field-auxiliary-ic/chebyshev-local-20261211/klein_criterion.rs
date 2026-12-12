//! Compare the direct Klein criterion with two generator partitions.
//! Field arithmetic and traversal follow klein_orbits.rs.
use std::collections::BTreeSet;

const EDGES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
type Vector = [usize; 6];

fn mul(q: usize, x: usize, y: usize) -> usize {
    match q {
        4 | 9 => {
            let p = if q == 4 { 2 } else { 3 };
            let (a, b, c, d) = (x % p, x / p, y % p, y / p);
            // i² = i + 1 in F4 and i² = -1 in F9.
            let constant = (a * c + (p - 1) * b * d) % p;
            let linear = (a * d + b * c + if p == 2 { b * d } else { 0 }) % p;
            constant + p * linear
        }
        2 | 3 | 5 | 7 => x * y % q,
        _ => unreachable!(),
    }
}

fn digits<const N: usize>(mut code: usize, q: usize) -> [usize; N] {
    std::array::from_fn(|_| {
        let a = code % q;
        code /= q;
        a
    })
}

fn encode(v: Vector, q: usize) -> usize {
    v.into_iter().rev().fold(0, |n, x| n * q + x)
}

fn permute(s: [usize; 4]) -> Vector {
    EDGES.map(|(i, j)| {
        let (a, b) = (s[i], s[j]);
        EDGES
            .iter()
            .position(|&e| e == (a.min(b), a.max(b)))
            .unwrap()
    })
}

type Perm = [usize; 4];
const GENERATORS: [Perm; 2] = [[1, 2, 0, 3], [1, 3, 2, 0]]; // (012), (013)

// Flood-fill using the given relabellings and one scale at a time.
fn direct(q: usize, generators: &[Vector]) -> (Vec<usize>, Vec<Vector>) {
    let mut owner = vec![usize::MAX; q.pow(6)];
    let mut reps = Vec::new();
    for id in 0..owner.len() {
        if owner[id] != usize::MAX {
            continue;
        }
        let label = reps.len();
        owner[id] = label;
        let v = digits(id, q);
        reps.push(v);
        let mut stack = vec![v];
        while let Some(a) = stack.pop() {
            let mut visit = |b: Vector| {
                let h = &mut owner[encode(b, q)];
                if *h == usize::MAX {
                    *h = label;
                    stack.push(b);
                }
                assert_eq!(*h, label);
            };
            for p in generators {
                visit(p.map(|i| a[i]));
            }
            for i in 0..5 {
                for scale in 2..q {
                    let mut b = a;
                    for (j, (u, v)) in EDGES.iter().copied().enumerate() {
                        if i == 4 || u == i || v == i {
                            b[j] = mul(q, scale, b[j]);
                        }
                    }
                    visit(b);
                }
            }
        }
    }
    (owner, reps)
}

fn products(q: usize, v: Vector) -> [usize; 3] {
    [0, 1, 2].map(|i| mul(q, v[i], v[5 - i]))
}

fn weight(v: Vector) -> usize {
    v.into_iter().filter(|&x| x != 0).count()
}

fn direct_size(q: usize, v: Vector) -> usize {
    let [a, b, c] = products(q, v);
    let single = match weight(v) {
        0 => true,
        3 => [a, b, c] == [0; 3],
        6 => mul(q, b, b) == mul(q, a, c) && mul(q, a, a) == mul(q, b, c),
        _ => false,
    };
    if single {
        1
    } else {
        3
    }
}

// Separate graph test, then test projective invariance by trying every cube root.
fn graph_root(q: usize, v: Vector, roots: &[usize]) -> bool {
    let mut degrees = [0; 4];
    for (x, (i, j)) in v.into_iter().zip(EDGES) {
        if x != 0 {
            degrees[i] += 1;
            degrees[j] += 1;
        }
    }
    degrees.sort_unstable();
    match degrees {
        [0, 0, 0, 0] | [1, 1, 1, 3] | [0, 2, 2, 2] => true,
        [3, 3, 3, 3] => {
            let [a, b, c] = products(q, v);
            roots
                .iter()
                .any(|&z| mul(q, z, a) == b && mul(q, z, b) == c && mul(q, z, c) == a)
        }
        _ => false,
    }
}

fn check(q: usize) {
    let t = q - 1;
    let (even, reps) = direct(q, &GENERATORS.map(permute));
    let (klein, kreps) = direct(q, &[[1, 0, 3, 2], [2, 3, 0, 1]].map(permute));
    let mut fibers = vec![BTreeSet::new(); reps.len()];
    for (&e, &k) in even.iter().zip(&klein) {
        assert_eq!(even[encode(kreps[k], q)], e);
        fibers[e].insert(k);
    }
    let roots: Vec<_> = (1..q).filter(|&x| mul(q, x, mul(q, x, x)) == 1).collect();
    let (mut g, mut r) = (t, 3);
    while r != 0 {
        (g, r) = (r, g % r);
    }
    assert_eq!(roots.len(), g);
    let mut single = [0; 7];
    let mut triple = [0; 7];
    for (code, &e) in even.iter().enumerate() {
        let v: Vector = digits(code, q);
        let size = fibers[e].len();
        assert_eq!(size, direct_size(q, v), "field {q}, vector {v:?}");
        assert_eq!(size == 1, graph_root(q, v, &roots));
        match size {
            1 => single[weight(v)] += 1,
            3 => triple[weight(v)] += 1,
            _ => panic!("unexpected multiplicity"),
        }
    }
    assert_eq!(single, [1, 0, 0, 8 * t.pow(3), 0, 0, g * t.pow(4)]);
    assert_eq!(
        triple,
        [
            0,
            6 * t,
            15 * t.pow(2),
            12 * t.pow(3),
            15 * t.pow(4),
            6 * t.pow(5),
            t.pow(6) - g * t.pow(4)
        ]
    );
    println!("{q} {g} {} {single:?} {triple:?}", even.len());
}
fn main() {
    println!("Q roots vectors single_by_weight triple_by_weight");
    for q in [2, 3, 4, 5, 7, 9] {
        check(q);
    }
}
