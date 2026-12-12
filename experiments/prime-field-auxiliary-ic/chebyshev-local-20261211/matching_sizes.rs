//! Independent size and fixer checks. Arithmetic and traversal follow matching_orbits.rs.
//! The product test follows matching_criterion.rs.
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

fn counts(owners: &[usize], n: usize) -> Vec<usize> {
    let mut counts = vec![0; n];
    for &i in owners {
        counts[i] += 1;
    }
    counts
}

fn check(q: usize) {
    let t = q - 1;
    let (diag, dreps) = direct(q, &[]);
    let (klein, kreps) = direct(q, &[[1, 0, 3, 2], [2, 3, 0, 1]].map(permute));
    let (matching, mreps) = direct(q, &[[1, 0, 2, 3], [0, 1, 3, 2], [2, 3, 0, 1]].map(permute));
    let ds = counts(&diag, dreps.len());
    let ks = counts(&klein, kreps.len());
    let ms = counts(&matching, mreps.len());
    let mut parts = vec![BTreeSet::new(); kreps.len()];
    for (&k, &d) in klein.iter().zip(&diag) {
        assert_eq!(klein[encode(dreps[d], q)], k);
        parts[k].insert(d);
    }
    let swap = permute([1, 0, 2, 3]);
    let reflected: Vec<_> = kreps
        .iter()
        .map(|v| klein[encode(swap.map(|i| v[i]), q)])
        .collect();
    for (id, &k) in klein.iter().enumerate() {
        let v: Vector = digits(id, q);
        let m = matching[id];
        let partial = (0..3).filter(|&i| (v[i] == 0) != (v[5 - i] == 0)).count();
        let complete = (0..3).filter(|&i| v[i] != 0 && v[5 - i] != 0).count();
        let width = 1 << partial.min(2);
        let exponent = weight(v) - complete.saturating_sub(1);
        assert_eq!(parts[k].len(), width);
        assert_eq!(ds[diag[id]], t.pow(exponent as u32));
        assert_eq!(ks[k], width * ds[diag[id]]);
        let r = reflected[k];
        assert_eq!(r, klein[encode(swap.map(|i| v[i]), q)]);
        assert_eq!(reflected[r], k);
        assert_eq!(ks[k], ks[r]);
        assert_eq!(matching[encode(kreps[r], q)], m);
        let intact = test(q, v) == (true, true);
        assert_eq!(intact, r == k);
        assert_eq!(ms[m], ks[k] * if intact { 1 } else { 2 });
    }

    // Keep duplicates in the weights. Distinct tuples can induce the same map.
    let scales = weights(q);
    let perms: Vec<_> = permutations()
        .into_iter()
        .filter(|(p, _)| matches!((p[0], p[5]), (0, 5) | (5, 0)))
        .collect();
    assert_eq!(perms.len(), 8);
    assert_eq!(perms.iter().filter(|p| p.1 == 0).count(), 4);
    let mut totals = [0usize; 2];
    for (k, &v) in kreps.iter().enumerate() {
        let m = matching[encode(v, q)];
        let mut fixes = [0usize; 2];
        for &(p, parity) in &perms {
            let w = p.map(|i| v[i]);
            for g in &scales {
                if (0..6).all(|i| mul(q, g[i], w[i]) == v[i]) {
                    fixes[parity] += 1;
                }
            }
        }
        let a = fixes[0];
        let b = a + fixes[1];
        assert_eq!(a * ks[k], 4 * t.pow(5));
        assert_eq!(b * ms[m], 8 * t.pow(5));
        totals[0] += a;
        totals[1] += b;
    }
    let tuples = kreps.len() * 8 * scales.len();
    println!(
        "Q={q} vectors={} orbits={}/{}/{} tuples={tuples} fixes={}/{}",
        diag.len(),
        dreps.len(),
        kreps.len(),
        mreps.len(),
        totals[0],
        totals[1]
    );
}

fn main() {
    for q in [2, 3, 4, 5, 7, 9] {
        check(q);
    }
}
