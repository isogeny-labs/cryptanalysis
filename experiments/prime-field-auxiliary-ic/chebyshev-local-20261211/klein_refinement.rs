//! Verify the full refinement by three independent generator partitions.
//! Arithmetic and predicates follow klein_criterion.rs and direct_split.rs.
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

fn split(q: usize, v: Vector) -> (usize, bool) {
    let [a, b, c] = products(q, v);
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
    let (even, ereps) = direct(q, &GENERATORS.map(permute));
    let (klein, kreps) = direct(q, &[[1, 0, 3, 2], [2, 3, 0, 1]].map(permute));
    let mut je = vec![BTreeSet::new(); jreps.len()];
    let mut jk = vec![BTreeSet::new(); jreps.len()];
    let mut ek = vec![BTreeSet::new(); ereps.len()];
    let mut rotation = vec![usize::MAX; kreps.len()];
    let mut reflection = rotation.clone();
    let mut flip = vec![usize::MAX; ereps.len()];
    let cycle = permute([0, 2, 3, 1]);
    for code in 0..klein.len() {
        let (j, e, k) = (joint[code], even[code], klein[code]);
        assert_eq!(joint[encode(ereps[e], q)], j);
        assert_eq!(even[encode(kreps[k], q)], e);
        je[j].insert(e);
        jk[j].insert(k);
        ek[e].insert(k);
        let v: Vector = digits(code, q);
        let r = encode(cycle.map(|i| v[i]), q);
        let s = encode(adjacent[0].map(|i| v[i]), q);
        assert_eq!(even[r], e);
        assert_eq!(joint[s], j);
        record(&mut rotation, k, klein[r]);
        record(&mut reflection, k, klein[s]);
        record(&mut flip, e, even[s]);
    }
    for k in 0..kreps.len() {
        let r = &rotation;
        let s = &reflection;
        assert_eq!(r[r[r[k]]], k);
        assert_eq!(s[s[k]], k);
        assert_eq!(s[r[s[k]]], r[r[k]]);
        let j = joint[encode(kreps[k], q)];
        let a = s[k];
        assert_eq!(jk[j], BTreeSet::from([k, r[k], r[r[k]], a, r[a], r[r[a]]]));
    }
    for (e, parts) in ek.iter().enumerate() {
        assert_eq!(flip[flip[e]], e);
        assert_eq!(
            parts
                .iter()
                .map(|&k| reflection[k])
                .collect::<BTreeSet<_>>(),
            ek[flip[e]]
        );
    }
    let roots: Vec<_> = (1..q).filter(|&x| mul(q, mul(q, x, x), x) == 1).collect();
    let g = roots.len();
    let h = (1..q).filter(|&x| mul(q, x, x) == 1).count();
    let mut counts = [[0usize; 7]; 7];
    for code in 0..klein.len() {
        let (j, e) = (joint[code], even[code]);
        let v: Vector = digits(code, q);
        let n = weight(v);
        let m = jk[j].len();
        assert_eq!(je[j].len(), 1 + usize::from(split(q, v).1));
        assert_eq!(ek[e].len(), direct_size(q, v));
        assert_eq!(m, je[j].len() * ek[e].len());
        assert!(matches!(m, 1 | 2 | 3 | 6));
        let [a, b, c] = products(q, v);
        assert_eq!(
            m == 2,
            n == 6
                && roots
                    .iter()
                    .any(|&z| z != 1 && mul(q, z, a) == b && mul(q, z, b) == c)
        );
        counts[m][n] += 1;
    }
    let u = t.pow(3);
    let w = t.pow(4);
    assert_eq!(counts[1], [1, 0, 0, 8 * u, 0, 0, w]);
    assert_eq!(counts[2], [0, 0, 0, 0, 0, 0, (g - 1) * w]);
    assert_eq!(
        counts[3],
        [
            0,
            6 * t,
            15 * t * t,
            0,
            3 * u * (4 * t + h),
            6 * h * w,
            3 * (t - 1) * w
        ]
    );
    assert_eq!(
        counts[6],
        [
            0,
            0,
            0,
            12 * u,
            3 * u * (t - h),
            6 * w * (t - h),
            w * ((t - 1) * t.saturating_sub(2) - (g - 1))
        ]
    );
    println!(
        "{q} {} {} {} {} {:?}",
        joint.len(),
        jreps.len(),
        ereps.len(),
        kreps.len(),
        [1, 2, 3, 6].map(|m: usize| counts[m].iter().sum::<usize>())
    );
}
fn main() {
    println!("Q vectors joint even klein vectors_by_multiplicity_1_2_3_6");
    for q in [2, 3, 4, 5, 7, 9] {
        check(q);
    }
}
