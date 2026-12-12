//! Check the matching criterion against generator partitions and explicit
//! odd lifts. Field encoding and traversal follow matching_orbits.rs.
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

fn weight(v: Vector) -> usize {
    v.into_iter().filter(|&x| x != 0).count()
}

fn products(q: usize, v: Vector) -> [usize; 3] {
    [0, 1, 2].map(|i| mul(q, v[i], v[5 - i]))
}

fn test(q: usize, v: Vector) -> (bool, bool) {
    let count = |i: usize| usize::from(v[i] != 0) + usize::from(v[5 - i] != 0);
    let [a, b, c] = products(q, v);
    // The extension encodings have -1 equal to 1 in F4 and 2 in F9.
    let minus_one = match q {
        4 => 1,
        9 => 2,
        _ => q - 1,
    };
    (
        count(1) == count(2),
        b == c || (a == 0 && b == mul(q, minus_one, c)),
    )
}

fn check(q: usize) {
    let t = q - 1;
    let (klein, kreps) = direct(q, &[[1, 0, 3, 2], [2, 3, 0, 1]].map(permute));
    let (matching, mreps) = direct(q, &[[1, 0, 2, 3], [0, 1, 3, 2], [2, 3, 0, 1]].map(permute));
    let mut parts = vec![BTreeSet::new(); mreps.len()];
    for (&m, &k) in matching.iter().zip(&klein) {
        assert_eq!(matching[encode(kreps[k], q)], m);
        parts[m].insert(k);
    }
    let odd: Vec<_> = permutations()
        .into_iter()
        .filter_map(|(p, h)| (h == 1 && matches!((p[0], p[5]), (0, 5) | (5, 0))).then_some(p))
        .collect();
    assert_eq!(odd.len(), 4);
    let mut single = [0; 7];
    let mut pair = [0; 7];
    for (code, &m) in matching.iter().enumerate() {
        let v: Vector = digits(code, q);
        let (balanced, equal) = test(q, v);
        let stable = odd
            .iter()
            .any(|p| (0..6).all(|i| (v[i] == 0) == (v[p[i]] == 0)));
        let [a, b, c] = products(q, v);
        let proportional =
            (1..q).any(|u| mul(q, u, a) == a && mul(q, u, b) == c && mul(q, u, c) == b);
        assert_eq!((balanced, equal), (stable, proportional));
        assert_eq!(
            parts[m].len(),
            if balanced && equal { 1 } else { 2 },
            "field {q}, vector {v:?}"
        );
        if parts[m].len() == 1 {
            single[weight(v)] += 1;
        } else {
            pair[weight(v)] += 1;
        }
    }
    let h = (1..q).filter(|&u| mul(q, u, u) == 1).count();
    let (t2, t3, t4, t5) = (t.pow(2), t.pow(3), t.pow(4), t.pow(5));
    assert_eq!(
        single,
        [1, 2 * t, 5 * t2, 8 * t3, 4 * t4 + h * t3, 2 * h * t4, t5]
    );
    assert_eq!(
        pair,
        [
            0,
            4 * t,
            10 * t2,
            12 * t3,
            11 * t4 - h * t3,
            6 * t5 - 2 * h * t4,
            (t - 1) * t5
        ]
    );
    println!("{q} {} {single:?} {pair:?}", matching.len());
}
fn main() {
    println!("Q vectors singleton_by_weight paired_by_weight");
    for q in [2, 3, 4, 5, 7, 9] {
        check(q);
    }
}
