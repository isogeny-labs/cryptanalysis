//! Construct three partitions independently and test odd permutations on every vector.
//! The field encoding and generator traversal follow even_orbits.rs.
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

// Classify all permutations by inversion parity independently of the generators.
fn odd_actions() -> Vec<Vector> {
    let mut odd = Vec::new();
    for code in 0..256 {
        let s = digits::<4>(code, 4);
        let mut sorted = s;
        sorted.sort_unstable();
        if sorted != [0, 1, 2, 3] {
            continue;
        }
        let inversions: usize = (0..4)
            .map(|i| ((i + 1)..4).filter(|&j| s[i] > s[j]).count())
            .sum();
        if inversions & 1 == 1 {
            odd.push(permute(s));
        }
    }

    assert_eq!(odd.len(), 12);
    odd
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

fn weight(v: &Vector) -> usize {
    v.iter().filter(|&&x| x != 0).count()
}

fn check(q: usize, odd: &[Vector]) {
    let (diagonal, labels) = direct(q, &[]);
    let (even, even_reps) = direct(q, &GENERATORS.map(permute));
    let adjacent = [0, 1, 2].map(|i| {
        let mut s = [0, 1, 2, 3];
        s.swap(i, i + 1);
        permute(s)
    });
    let (joint, joint_reps) = direct(q, &adjacent);
    let mut fibers = vec![Vec::new(); joint_reps.len()];
    let mut hist = [0; 7];
    let mut even_hist = [0; 7];
    let mut joint_hist = [0; 7];
    for (id, v) in even_reps.iter().enumerate() {
        fibers[joint[encode(*v, q)]].push(id);
        even_hist[weight(v)] += 1;
    }
    for (v, fiber) in joint_reps.iter().zip(&fibers) {
        assert!(matches!(fiber.len(), 1 | 2));
        joint_hist[weight(v)] += 1;
        if fiber.len() == 2 {
            hist[weight(v)] += 1;
        }
    }
    for (code, &a) in even.iter().enumerate() {
        let v: Vector = digits(code, q);
        let fiber = &fibers[joint[code]];
        assert!(fiber.contains(&a));
        let other = if fiber[0] == a {
            fiber[fiber.len() - 1]
        } else {
            fiber[0]
        };
        let mut has_odd_stabilizer = false;
        for p in odd {
            let image = encode(p.map(|i| v[i]), q);
            assert_eq!(even[image], other);
            // Same diagonal label iff some rescaling takes the image back.
            has_odd_stabilizer |= diagonal[image] == diagonal[code];
        }
        assert_eq!(has_odd_stabilizer, fiber.len() == 1);
    }
    let t = q - 1;
    let h = match t % 2 {
        0 => 2,
        _ => 1,
    };
    let d = match t % 3 {
        0 => 3,
        _ => 1,
    };
    let a = t - h;
    let b = t * t + 2 * d - 3 * t;
    assert_eq!((a % 2, b % 6), (0, 0));
    assert_eq!(hist, [0, 0, 0, 1, a / 2, a / 2, b / 6]);
    for j in 0..7 {
        assert_eq!(even_hist[j], joint_hist[j] + hist[j]);
    }
    println!(
        "{q} {} {} {} {} {hist:?}",
        diagonal.len(),
        labels.len(),
        even_reps.len(),
        joint_reps.len()
    );
}

fn main() {
    let odd = odd_actions();
    println!("Q vectors diagonal even joint split_histogram");
    for q in [2, 3, 4, 5, 7, 9] {
        check(q, &odd);
    }
}
