//! Verify the fixed sets and joint multiplicities. Traversal and field
//! arithmetic follow klein_refinement.rs. Tuple weights follow klein_orbits.rs.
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

fn weight(v: Vector) -> usize {
    v.into_iter().filter(|&x| x != 0).count()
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

fn record(map: &mut [usize], from: usize, to: usize) {
    if map[from] == usize::MAX {
        map[from] = to;
    }
    assert_eq!(map[from], to);
}

fn check(q: usize) {
    let t = q - 1;
    let adjacent = [0, 1, 2].map(|i| {
        let mut p = [0, 1, 2, 3];
        p.swap(i, i + 1);
        permute(p)
    });
    let (joint, jreps) = direct(q, &adjacent);

    let generators = [[1, 0, 3, 2], [2, 3, 0, 1]].map(permute);
    let (klein, kreps) = direct(q, &generators);
    let mut fibers = vec![BTreeSet::new(); jreps.len()];
    let mut rotation = vec![usize::MAX; kreps.len()];
    let mut reflection = rotation.clone();
    let r = permute([0, 2, 3, 1]);
    let s = adjacent[0];
    for code in 0..klein.len() {
        let (j, k) = (joint[code], klein[code]);
        assert_eq!(joint[encode(kreps[k], q)], j);
        fibers[j].insert(k);
        let v: Vector = digits(code, q);
        assert_eq!(weight(v), weight(jreps[j]));
        record(&mut rotation, k, klein[encode(r.map(|i| v[i]), q)]);
        record(&mut reflection, k, klein[encode(s.map(|i| v[i]), q)]);
    }
    let scales = weights(q);
    let group = [[0, 1, 2, 3], [1, 0, 3, 2], [2, 3, 0, 1], [3, 2, 1, 0]].map(permute);
    let mut classes = [[0; 7]; 7];
    let mut fixed = [[0; 7]; 3];
    for (j, parts) in fibers.iter().enumerate() {
        let n = weight(jreps[j]);
        let m = parts.len();
        let expected = match m {
            1 => [1, 1, 1],
            2 => [2, 0, 0],
            3 => [0, 1, 0],
            6 => [0, 0, 0],
            _ => panic!("unexpected fiber size"),
        };
        classes[m][n] += 1;
        let mut local = [0; 3];
        for &k in parts {
            assert!(parts.contains(&rotation[k]) && parts.contains(&reflection[k]));
            let a = rotation[k] == k;
            let b = reflection[k] == k;
            // Enumerate every image by all four permutations and all five scales.
            // Compare membership of each transformed representative, not only totals.
            let v = kreps[k];
            let rv = r.map(|i| v[i]);
            let sv = s.map(|i| v[i]);
            let (mut hit_r, mut hit_s) = (false, false);
            for p in group {
                let w = p.map(|i| v[i]);
                for scale in &scales {
                    let image: Vector = std::array::from_fn(|i| mul(q, scale[i], w[i]));
                    hit_r |= image == rv;
                    hit_s |= image == sv;
                }
            }
            assert_eq!((hit_r, hit_s), (a, b));
            for (i, flag) in [a, b, a && b].into_iter().enumerate() {
                local[i] += usize::from(flag);
                fixed[i][n] += usize::from(flag);
            }
        }
        assert_eq!(local, expected);
    }
    let h = (1..q).filter(|&x| mul(q, x, x) == 1).count();
    let g = (1..q).filter(|&x| mul(q, mul(q, x, x), x) == 1).count();
    assert_eq!(classes[1], [1, 0, 0, 2, 0, 0, 1]);
    assert_eq!(classes[2], [0, 0, 0, 0, 0, 0, (g - 1) / 2]);
    assert_eq!(classes[3], [0, 1, 2, 0, 1 + h, h, t - 1]);
    assert_eq!(
        classes[6],
        [
            0,
            0,
            0,
            1,
            (t - h) / 2,
            (t - h) / 2,
            (t * t + 3 - (3 * t + g)) / 6
        ]
    );
    assert_eq!(fixed[0], [1, 0, 0, 2, 0, 0, g]);
    assert_eq!(fixed[1], [1, 1, 2, 2, 1 + h, h, t]);
    assert_eq!(fixed[2], [1, 0, 0, 2, 0, 0, 1]);
    let totals = [1, 2, 3, 6].map(|i: usize| classes[i].iter().sum::<usize>());
    let marks = fixed.map(|a| a.iter().sum::<usize>());
    println!(
        "{q} {} {} {} {totals:?} {marks:?} {}",
        joint.len(),
        jreps.len(),
        kreps.len(),
        kreps.len() * 4 * scales.len()
    );
}

fn main() {
    println!("Q vectors joint klein joint_by_size_1_2_3_6 fixed_R_S_both tuple_images");
    for q in [2, 3, 4, 5, 7, 9] {
        check(q);
    }
}
