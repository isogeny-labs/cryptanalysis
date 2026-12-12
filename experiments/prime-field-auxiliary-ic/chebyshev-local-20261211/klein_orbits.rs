//! Check Klein and alternating orbits by both generator traversal and
//! direct tuple action. Arithmetic and traversal follow even_sizes.rs.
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

// Reconstruct the partition by applying every tuple once per representative.
// Compare both containment and coverage with generator traversal.
fn verify(
    q: usize,
    owner: &[usize],
    reps: &[Vector],
    perms: &[Vector],
    scales: &[Vector],
) -> usize {
    let mut covered = vec![false; owner.len()];
    for (id, v) in reps.iter().enumerate() {
        for p in perms {
            let a = p.map(|i| v[i]);
            for w in scales {
                let b = std::array::from_fn(|i| mul(q, w[i], a[i]));
                let code = encode(b, q);
                assert_eq!(owner[code], id);
                covered[code] = true;
            }
        }
    }
    assert!(covered.into_iter().all(|ok| ok));
    reps.len() * perms.len() * scales.len()
}

fn weight(v: Vector) -> usize {
    v.into_iter().filter(|&x| x != 0).count()
}

fn check(q: usize) {
    let all = permutations();
    let even_perms: Vec<_> = all
        .iter()
        .filter_map(|&(p, h)| (h == 0).then_some(p))
        .collect();
    // Opposite edges have indices i and 5-i.
    let klein_perms: Vec<_> = all
        .iter()
        .filter_map(|&(p, _)| (0..6).all(|i| p[i] == i || p[i] == 5 - i).then_some(p))
        .collect();
    assert_eq!(klein_perms.len(), 4);
    assert!(klein_perms.iter().all(|p| even_perms.contains(p)));
    let (even, ereps) = direct(q, &GENERATORS.map(permute));
    let (klein, kreps) = direct(q, &[[1, 0, 3, 2], [2, 3, 0, 1]].map(permute));
    let scales = weights(q);
    let pairs = verify(q, &even, &ereps, &even_perms, &scales)
        + verify(q, &klein, &kreps, &klein_perms, &scales);

    let turn = permute([0, 2, 3, 1]);
    let mut rotation = vec![usize::MAX; kreps.len()];
    let mut fibers = vec![BTreeSet::new(); ereps.len()];
    for code in 0..klein.len() {
        let (a, b) = (even[code], klein[code]);
        let v: Vector = digits(code, q);
        let next = encode(turn.map(|i| v[i]), q);
        assert_eq!(even[next], a);
        assert_eq!(even[encode(kreps[b], q)], a);
        assert_eq!(weight(v), weight(ereps[a]));
        assert_eq!(weight(v), weight(kreps[b]));
        if rotation[b] == usize::MAX {
            rotation[b] = klein[next];
        }
        assert_eq!(rotation[b], klein[next]);
        fibers[a].insert(b);
    }
    let mut hist = [0; 7];
    let mut singles = [0; 7];
    let mut triples = [0; 7];
    for &v in &kreps {
        hist[weight(v)] += 1;
    }
    for (id, classes) in fibers.iter().enumerate() {
        for &b in classes {
            let c = rotation[b];
            let d = rotation[c];
            assert_eq!(rotation[d], b);
            assert_eq!(*classes, BTreeSet::from([b, c, d]));
        }
        let n = weight(ereps[id]);
        match classes.len() {
            1 => singles[n] += 1,
            3 => triples[n] += 1,
            _ => panic!("unexpected fiber"),
        }
    }

    let t = q - 1;
    // Count cube roots of unity directly in the field.
    let g = (1..q).filter(|&x| mul(q, x, mul(q, x, x)) == 1).count();
    let (mut a, mut b) = (t, 3);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    assert_eq!(g, a);
    assert_eq!(hist, [1, 3, 6, 8, 3 + 3 * t, 3 * t, t * t]);
    assert_eq!(singles, [1, 0, 0, 2, 0, 0, g]);
    assert_eq!(triples, [0, 1, 2, 2, 1 + t, t, (t * t - g) / 3]);
    for i in 0..7 {
        assert_eq!(hist[i], singles[i] + 3 * triples[i]);
    }
    println!(
        "{q} {} {} {} {} {} {pairs}",
        klein.len(),
        kreps.len(),
        ereps.len(),
        singles.iter().sum::<usize>(),
        triples.iter().sum::<usize>()
    );
}

fn main() {
    println!("Q vectors klein even singles triples rep_tuple_pairs");
    for q in [2, 3, 4, 5, 7, 9] {
        check(q);
    }
}
