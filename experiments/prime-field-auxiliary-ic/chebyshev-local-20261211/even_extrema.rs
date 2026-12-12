//! Check the sharp even bounds and the exact kernel on small fields.
//! Arithmetic, generator traversal and tuple enumeration follow even_sizes.rs.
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

fn weights(q: usize) -> Vec<Vector> {
    let t = q - 1;
    (0..t.pow(5))
        .map(|code| {
            let [u, a, b, c, d] = digits(code, t).map(|v| v + 1);
            let v = [a, b, c, d];
            EDGES.map(|(i, j)| mul(q, u, mul(q, v[i], v[j])))
        })
        .collect()
}

fn permutations() -> Vec<(Vector, usize)> {
    let mut pairs = Vec::new();
    for code in 0..256 {
        let s: Perm = digits(code, 4);
        if (0..4).any(|i| s[..i].contains(&s[i])) {
            continue;
        }
        let inversions: usize = (0..4)
            .map(|i| s[..i].iter().filter(|&&a| a > s[i]).count())
            .sum();
        pairs.push((permute(s), inversions % 2));
    }
    assert_eq!(pairs.len(), 24);
    assert_eq!(pairs.iter().filter(|p| p.1 == 0).count(), 12);
    pairs
}

// Recognize supports by the sorted ordinary degrees, independently of graphBits.
fn candidate(q: usize, v: Vector) -> bool {
    let mut degrees = [0; 4];
    for (x, (i, j)) in v.into_iter().zip(EDGES) {
        if x != 0 {
            degrees[i] += 1;
            degrees[j] += 1;
        }
    }
    degrees.sort_unstable();
    degrees == [1, 2, 2, 3] || (q == 2 && degrees == [0, 1, 1, 2])
}

fn check(q: usize) {
    let t = q - 1;
    let (owner, reps) = direct(q, &GENERATORS.map(permute));
    let mut sizes = vec![0; reps.len()];
    for &id in &owner {
        sizes[id] += 1;
    }
    let max = *sizes.iter().max().unwrap();
    assert_eq!(max, 12 * t.pow(4));
    let mut vectors = 0;
    for (code, &id) in owner.iter().enumerate() {
        assert_eq!(sizes[id] == max, candidate(q, digits(code, q)));
        vectors += usize::from(sizes[id] == max);
    }

    let perms: Vec<_> = permutations()
        .into_iter()
        .filter_map(|(p, parity)| (parity == 0).then_some(p))
        .collect();
    let scales = weights(q);
    // Tuple IDs distinguish scale choices even when their weight vectors agree.
    let mut kernel = BTreeSet::new();
    let mut predicted = BTreeSet::new();
    let mut fixed = vec![BTreeSet::new(); reps.len()];
    for (i, p) in perms.iter().enumerate() {
        for (j, w) in scales.iter().enumerate() {
            let tuple = (i, j);
            let fixes = |v: Vector| (0..6).all(|k| mul(q, w[k], v[p[k]]) == v[k]);
            // A linear transformation fixes every vector iff it fixes a basis.
            if (0..6).all(|k| {
                let mut v = [0; 6];
                v[k] = 1;
                fixes(v)
            }) {
                kernel.insert(tuple);
            }
            let [u, a, b, c, d] = digits(j, t).map(|x| x + 1);
            if *p == [0, 1, 2, 3, 4, 5]
                && a == b
                && a == c
                && a == d
                && mul(q, u, mul(q, a, a)) == 1
            {
                predicted.insert(tuple);
            }
            for (e, &v) in reps.iter().enumerate() {
                if fixes(v) {
                    fixed[e].insert(tuple);
                }
            }
        }
    }
    assert_eq!(kernel, predicted);
    assert_eq!(kernel.len(), t);
    let min = fixed.iter().map(BTreeSet::len).min().unwrap();
    assert_eq!(min, t);
    let mut largest = 0;
    for (s, set) in sizes.iter().zip(fixed) {
        assert!(kernel.is_subset(&set));
        assert_eq!(*s * set.len(), perms.len() * scales.len());
        assert_eq!(*s == max, set.len() == min);
        assert_eq!(*s == max, set == kernel);
        largest += usize::from(*s == max);
    }
    assert_eq!(largest, if q == 2 { 2 } else { 1 });
    assert_eq!(vectors, largest * max);
    println!(
        "{q} {} {} {max} {min} {largest} {vectors} {}",
        owner.len(),
        reps.len(),
        reps.len() * perms.len() * scales.len()
    );
}

fn main() {
    println!("Q vectors orbits max_size min_fix largest vectors_at_max rep_tuple_pairs");
    for q in [2, 3, 4, 5, 7, 9] {
        check(q);
    }
}
