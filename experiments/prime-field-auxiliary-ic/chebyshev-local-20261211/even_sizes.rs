//! Independent checks of even orbit sizes and stabilizer parity.
//! Arithmetic and generator traversal follow split_vectors.rs.
//! The predicate and scale enumeration follow direct_split.rs and five_polynomials.rs.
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

fn split(q: usize, v: Vector) -> (usize, bool) {
    let [a, b, c] = [0, 1, 2].map(|i| mul(q, v[i], v[5 - i]));
    let k = [a, b, c].into_iter().filter(|&x| x != 0).count();
    let answer = match k {
        0 => false,
        1 => v.iter().filter(|&&x| x != 0).count() == 3,
        2 => {
            let (x, y) = if a == 0 {
                (b, c)
            } else if b == 0 {
                (a, c)
            } else {
                (a, b)
            };
            mul(q, x, x) != mul(q, y, y)
        }
        3 => a != b && a != c && b != c,
        _ => unreachable!(),
    };
    (k, answer)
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

// Count distinct relabelled diagonal classes via support and projective
// opposite products. This is independent of both generator flood-fills.
fn joint_size(q: usize, v: Vector, perms: &[(Vector, usize)]) -> usize {
    let mut labels = BTreeSet::new();
    let n = v.iter().filter(|&&x| x != 0).count();
    let k = (0..3).filter(|&i| v[i] != 0 && v[5 - i] != 0).count();
    for &(p, _) in perms {
        let a = p.map(|i| v[i]);
        let products = [0, 1, 2].map(|i| mul(q, a[i], a[5 - i]));
        let pivot = products.into_iter().find(|&x| x != 0).unwrap_or(1);
        let inv = (1..q).find(|&x| mul(q, x, pivot) == 1).unwrap();
        labels.insert((a.map(|x| x != 0), products.map(|x| mul(q, x, inv))));
    }
    labels.len() * (q - 1).pow((n - k.saturating_sub(1)) as u32)
}

fn check(q: usize) {
    let adjacent = [0, 1, 2].map(|i| {
        let mut s = [0, 1, 2, 3];
        s.swap(i, i + 1);
        permute(s)
    });
    let (joint, jreps) = direct(q, &adjacent);
    let (even, reps) = direct(q, &GENERATORS.map(permute));
    let mut sizes = vec![0; reps.len()];
    let mut totals = vec![0; jreps.len()];
    let mut parts = vec![BTreeSet::new(); jreps.len()];
    let mut mates = vec![usize::MAX; reps.len()];
    for code in 0..even.len() {
        let (j, e) = (joint[code], even[code]);
        totals[j] += 1;
        sizes[e] += 1;
        parts[j].insert(e);
        let v: Vector = digits(code, q);
        let flipped = encode(adjacent[0].map(|i| v[i]), q);
        assert_eq!(joint[flipped], j);
        if mates[e] == usize::MAX {
            mates[e] = even[flipped];
        }
        assert_eq!(mates[e], even[flipped]);
    }

    let perms = permutations();
    let scales = weights(q);
    let mut counts = [0; 2];
    for (e, &v) in reps.iter().enumerate() {
        let j = joint[encode(v, q)];
        let mate = mates[e];
        assert_eq!(mates[mate], e);
        assert_eq!(sizes[e], sizes[mate]);
        assert_eq!(parts[j], BTreeSet::from([e, mate]));
        let is_split = split(q, v).1;
        assert_eq!(is_split, e != mate);
        let size = joint_size(q, v, &perms);
        assert_eq!(totals[j], size);
        assert_eq!(sizes[e] * (1 + usize::from(is_split)), size);
        let mut fixed = [0; 2];
        for &(p, parity) in &perms {
            let a = p.map(|i| v[i]);
            for w in &scales {
                if (0..6).all(|i| mul(q, w[i], a[i]) == v[i]) {
                    fixed[parity] += 1;
                }
            }
        }
        let f = 24 * scales.len() / size;
        assert_eq!(fixed, if is_split { [f, 0] } else { [f / 2, f / 2] });
        assert_eq!(size * (fixed[0] + fixed[1]), 24 * scales.len());
        assert_eq!(sizes[e] * fixed[0], 12 * scales.len());
        counts[0] += fixed[0];
        counts[1] += fixed[1];
    }
    println!(
        "{q} {} {} {} {} {} {} {}",
        even.len(),
        jreps.len(),
        reps.len(),
        parts.iter().filter(|p| p.len() == 2).count(),
        reps.len() * 24 * scales.len(),
        counts[0],
        counts[1]
    );
}

fn main() {
    println!("Q vectors joint even split_joint tuples_tested even_fixed odd_fixed");
    for q in [2, 3, 4, 5, 7, 9] {
        check(q);
    }
}
