//! Count split vectors from the fibers of two generator partitions.
//! Field encoding and traversal follow direct_split.rs.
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

fn support(v: Vector) -> usize {
    v.iter()
        .enumerate()
        .fold(0, |s, (e, &x)| s | (usize::from(x != 0) << e))
}

fn check(q: usize) {
    let (even, even_reps) = direct(q, &GENERATORS.map(permute));
    let adjacent = [0, 1, 2].map(|i| {
        let mut s = [0, 1, 2, 3];
        s.swap(i, i + 1);
        permute(s)
    });
    let (joint, joint_reps) = direct(q, &adjacent);
    let mut joint_of = vec![usize::MAX; even_reps.len()];
    let mut fibers = vec![0; joint_reps.len()];
    for (id, &v) in even_reps.iter().enumerate() {
        let orbit = joint[encode(v, q)];
        joint_of[id] = orbit;
        fibers[orbit] += 1;
    }
    let mut masks = [[0usize; 2]; 64];
    for (code, &orbit) in joint.iter().enumerate() {
        assert_eq!(joint_of[even[code]], orbit);
        let side = match fibers[orbit] {
            1 => 0,
            2 => 1,
            _ => unreachable!(),
        };
        masks[support(digits(code, q))][side] += 1;
    }
    let t = q - 1;
    let h = match t % 2 {
        0 => 2,
        _ => 1,
    };
    let mut split = [0; 7];
    let mut single = [0; 7];
    for (mask, [a, b]) in masks.into_iter().enumerate() {
        let m = mask.count_ones() as usize;
        let has = |i: usize| mask & (1 << i) != 0;
        let k = (0..3).filter(|&i| has(i) && has(5 - i)).count();
        let expected = match (k, m) {
            (1, 3) => t.pow(3),
            (2, 4 | 5) => t.pow((m - 1) as u32) * (t - h),
            (3, 6) => t.pow(4) * (t - 1) * t.saturating_sub(2),
            _ => 0,
        };
        assert_eq!(b, expected, "q={q}, mask={mask:06b}");
        assert_eq!(a + b, t.pow(m as u32));
        split[m] += b;
        single[m] += a;
    }
    assert_eq!(
        split,
        [
            0,
            0,
            0,
            12 * t.pow(3),
            3 * t.pow(3) * (t - h),
            6 * t.pow(4) * (t - h),
            t.pow(4) * (t - 1) * t.saturating_sub(2)
        ]
    );
    for (m, binom) in [1, 6, 15, 20, 15, 6, 1].into_iter().enumerate() {
        assert_eq!(single[m] + split[m], binom * t.pow(m as u32));
    }
    println!("{q} {} {split:?} {single:?}", joint.len());
}

fn main() {
    println!("Q vectors split_by_support unsplit_by_support");
    for q in [2, 3, 4, 5, 7, 9] {
        check(q);
    }
}
