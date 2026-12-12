//! Generator checks for the group preserving {01,23} and its two neighbors.
//! Field arithmetic, traversal and tuple checks follow klein_orbits.rs.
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
    let t = q - 1;
    let adjacent = [0, 1, 2].map(|i| {
        let mut p = [0, 1, 2, 3];
        p.swap(i, i + 1);
        permute(p)
    });
    let (joint, jreps) = direct(q, &adjacent);
    let (klein, kreps) = direct(q, &[[1, 0, 3, 2], [2, 3, 0, 1]].map(permute));
    // Independent generators: swap within either pair, or exchange the pairs.
    let (matching, mreps) = direct(q, &[adjacent[0], adjacent[2], permute([2, 3, 0, 1])]);
    let group: Vec<_> = permutations()
        .into_iter()
        .map(|(p, _)| p)
        .filter(|p| matches!((p[0], p[5]), (0, 5) | (5, 0)))
        .collect();
    assert_eq!(group.len(), 8);
    let images = verify(q, &matching, &mreps, &group, &weights(q));

    let mut jk = vec![BTreeSet::new(); jreps.len()];
    let mut jm = vec![BTreeSet::new(); jreps.len()];
    let mut mk = vec![BTreeSet::new(); mreps.len()];
    let mut reflection = vec![usize::MAX; kreps.len()];
    for code in 0..joint.len() {
        let (j, m, k) = (joint[code], matching[code], klein[code]);
        assert_eq!(joint[encode(mreps[m], q)], j);
        assert_eq!(matching[encode(kreps[k], q)], m);
        jk[j].insert(k);
        jm[j].insert(m);
        mk[m].insert(k);
        let v: Vector = digits(code, q);
        assert_eq!(weight(v), weight(mreps[m]));
        let s = encode(adjacent[0].map(|i| v[i]), q);
        if reflection[k] == usize::MAX {
            reflection[k] = klein[s];
        }
        assert_eq!(reflection[k], klein[s]);
    }
    let mut hist = [0; 7];
    let mut singles = [0; 7];
    let mut pairs = [0; 7];
    for (m, fiber) in mk.iter().enumerate() {
        for &k in fiber {
            assert_eq!(reflection[reflection[k]], k);
            assert_eq!(*fiber, BTreeSet::from([k, reflection[k]]));
        }
        let n = weight(mreps[m]);
        hist[n] += 1;
        match fiber.len() {
            1 => singles[n] += 1,
            2 => pairs[n] += 1,
            _ => panic!("unexpected Klein fiber"),
        }
    }
    for (j, classes) in jm.iter().enumerate() {
        let predicted = match jk[j].len() {
            1 => (1, 1, 0),
            2 => (1, 0, 1),
            3 => (2, 1, 1),
            6 => (3, 0, 3),
            _ => panic!("unexpected joint fiber"),
        };
        let single = classes.iter().filter(|&&i| mk[i].len() == 1).count();
        let pair = classes.iter().filter(|&&i| mk[i].len() == 2).count();
        assert_eq!((classes.len(), single, pair), predicted);
    }
    let h = (1..q).filter(|&x| mul(q, x, x) == 1).count();
    let g = (1..q).filter(|&x| mul(q, mul(q, x, x), x) == 1).count();
    assert_eq!(
        hist,
        [
            1,
            2,
            4,
            5,
            (4 + 3 * t + h) / 2,
            (3 * t + h) / 2,
            (t * t + t) / 2
        ]
    );
    assert_eq!(singles, [1, 1, 2, 2, 1 + h, h, t]);
    assert_eq!(
        pairs,
        [
            0,
            1,
            2,
            3,
            (2 + 3 * t - h) / 2,
            (3 * t - h) / 2,
            (t * t - t) / 2
        ]
    );
    println!(
        "{q} {g} {} {} {} {} {} {} {images}",
        joint.len(),
        jreps.len(),
        mreps.len(),
        kreps.len(),
        singles.iter().sum::<usize>(),
        pairs.iter().sum::<usize>()
    );
}
fn main() {
    println!("Q cube_roots vectors joint matching klein singles pairs tuple_images");
    for q in [2, 3, 4, 5, 7, 9] {
        check(q);
    }
}
