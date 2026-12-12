//! Compare the three-product test with generator orbits on all six-vectors.
//! Field encodings and generator moves follow orbit_splitting.rs.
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

// Three products in the order (01,23), (02,13), (03,12).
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

// Independent path check by vertex degrees.
fn path(v: Vector) -> bool {
    let mut degrees = [0; 4];
    for (x, (i, j)) in v.into_iter().zip(EDGES) {
        if x != 0 {
            degrees[i] += 1;
            degrees[j] += 1;
        }
    }
    degrees.sort_unstable();
    degrees == [1, 1, 2, 2]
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
    let mut count = vec![0; joint_reps.len()];
    for (id, &v) in even_reps.iter().enumerate() {
        let orbit = joint[encode(v, q)];
        joint_of[id] = orbit;
        count[orbit] += 1;
    }
    assert!(count.iter().all(|&n| n == 1 || n == 2));
    let mut cases = [0; 4];
    let mut hits = [0; 4];
    for (code, &orbit) in joint.iter().enumerate() {
        assert_eq!(joint_of[even[code]], orbit);
        let v = digits(code, q);
        let (k, predicted) = split(q, v);
        assert_eq!(predicted, count[orbit] == 2, "q={q} v={v:?}");
        assert_eq!(k <= 1 && predicted, path(v));
        cases[k] += 1;
        hits[k] += usize::from(predicted);
    }
    assert!(cases.iter().all(|&n| n > 0));
    let split_count = count.iter().filter(|&&n| n == 2).count();
    println!("{q} {} {split_count} {cases:?} {hits:?}", joint_reps.len());
}

fn main() {
    println!("Q joint_orbits split_orbits vectors_by_k split_vectors_by_k");
    for q in [2, 3, 4, 5, 7, 9] {
        check(q);
    }
}
