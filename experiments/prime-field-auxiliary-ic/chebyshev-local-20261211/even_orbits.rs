//! Compare generator orbits with a separate action on diagonal classes.
//! Field encodings and edge order follow permutation_burnside.rs.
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

// Compare the generated subgroup with inversion parity on all permutations.
fn even_permutations() -> BTreeSet<Perm> {
    let mut even = BTreeSet::new();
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
        if inversions & 1 == 0 {
            even.insert(s);
        }
    }
    let mut generated = BTreeSet::new();
    let mut stack = vec![[0, 1, 2, 3]];
    while let Some(s) = stack.pop() {
        if generated.insert(s) {
            for g in GENERATORS {
                stack.push(g.map(|i| s[i]));
            }
        }
    }
    assert_eq!(even.len(), 12);
    assert_eq!(even, generated);
    even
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

fn check(q: usize, even: &BTreeSet<Perm>) {
    let (owner, reps) = direct(q, &GENERATORS.map(permute));
    let mut hist = [0; 7];
    let weight = |v: &Vector| v.iter().filter(|&&x| x != 0).count();
    for v in &reps {
        hist[weight(v)] += 1;
    }
    let t = q - 1;
    let d = match t % 3 {
        0 => 3,
        _ => 1,
    };
    let numerator = t * t + 2 * d;
    assert_eq!(numerator % 3, 0);
    assert_eq!(hist, [1, 1, 2, 4, 1 + t, t, numerator / 3]);

    let (diag, labels) = direct(q, &[]);
    let mut mass = vec![0usize; reps.len()];
    let mut fixed = [0; 7];
    let mut least: Vec<_> = (0..labels.len()).collect();
    for &s in even {
        let p = permute(s);
        for (i, v) in labels.iter().enumerate() {
            let image = encode(p.map(|j| v[j]), q);
            least[i] = least[i].min(diag[image]);
            if diag[image] == i {
                mass[owner[image]] += 1;
                fixed[weight(v)] += 1;
            }
        }
    }
    // Orbit IDs use the least vector code. Compare the partitions pointwise.
    for (code, &id) in owner.iter().enumerate() {
        assert_eq!(reps[id], labels[least[diag[code]]]);
    }
    assert!(mass.iter().all(|&n| n == 12));
    assert_eq!(fixed, hist.map(|v| 12 * v));
    println!(
        "{q} {} {} {} {hist:?} {fixed:?}",
        owner.len(),
        labels.len(),
        reps.len()
    );
}

fn main() {
    let even = even_permutations();
    println!("Q vectors diagonal_classes even_orbits histogram summed_fixed_classes");
    for q in [2, 3, 4, 5, 7, 9] {
        check(q, &even);
    }
}
