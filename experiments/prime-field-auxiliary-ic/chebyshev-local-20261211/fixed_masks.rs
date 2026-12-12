//! Check every mask against a partition obtained solely from the five scales.
//! Field encoding, edge order and flood fill follow permutation_burnside.rs.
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

// Flood-fill via one nonzero scale at a time, keeping the vertices labelled.
fn direct(q: usize) -> (Vec<usize>, Vec<Vector>) {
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
        .fold(0, |m, (i, &x)| m | (usize::from(x != 0) << i))
}

// Return the predicted count and a branch index for coverage checks.
fn prediction(t: usize, p: Vector, mask: usize) -> (usize, usize) {
    let has = |i: usize| mask & (1 << i) != 0;
    if (0..6).any(|i| has(i) != has(p[i])) {
        return (0, 0);
    }
    let live = |i: usize| has(i) && has(5 - i);
    let pairs = [0, 1, 2].map(|i| p[i].min(5 - p[i]));
    let k = (0..3).filter(|&i| live(i)).count();
    let fixed = (0..3).filter(|&i| live(i) && pairs[i] == i).count();
    let h = match t % 2 {
        0 => 2,
        _ => 1,
    };
    let d = match t % 3 {
        0 => 3,
        _ => 1,
    };
    match (k, fixed) {
        (0, 0) => (1, 1),
        (1, 1) => (1, 2),
        (2, 2) => (t, 3),
        (2, 0) => (h, 4),
        (3, 3) => (t * t, 5),
        (3, 1) => (t, 6),
        (3, 0) => (d, 7),
        _ => unreachable!("a stable mask must permute its complete pairs"),
    }
}

fn check(q: usize) {
    let (owner, reps) = direct(q);
    let mut cases = [0; 8];
    let mut aggregate = [0; 7];
    let mut permutations = 0;
    for code in 0..256 {
        let s = digits::<4>(code, 4);
        let mut sorted = s;
        sorted.sort_unstable();
        if sorted != [0, 1, 2, 3] {
            continue;
        }
        permutations += 1;
        let p = permute(s);
        let mut counts = [0; 64];
        let mut hist = [0; 7];
        let images: Vec<_> = reps
            .iter()
            .map(|v| owner[encode(p.map(|i| v[i]), q)])
            .collect();
        // Check that the class image is independent of the representative.
        for (code, &id) in owner.iter().enumerate() {
            let v: Vector = digits(code, q);
            assert_eq!(images[id], owner[encode(p.map(|i| v[i]), q)]);
        }
        for (id, &v) in reps.iter().enumerate() {
            if images[id] == id {
                counts[support(v)] += 1;
                hist[v.iter().filter(|&&x| x != 0).count()] += 1;
            }
        }
        let mut poly = [0; 7];
        for (mask, observed) in counts.into_iter().enumerate() {
            let (expected, case) = prediction(q - 1, p, mask);
            assert_eq!(observed, expected, "q={q} s={s:?} mask={mask:06b}");
            cases[case] += 1;
            poly[mask.count_ones() as usize] += expected;
        }
        assert_eq!(hist, poly);
        for i in 0..7 {
            aggregate[i] += poly[i];
        }
    }
    assert_eq!(permutations, 24);
    assert!(cases.iter().all(|&n| n > 0));
    assert_eq!(cases.iter().sum::<usize>(), 24 * 64);
    println!("{q} {} {} {cases:?} {aggregate:?}", owner.len(), reps.len());
}

fn main() {
    println!("Q vectors classes case_coverage summed_coefficients");
    for q in [2, 3, 4, 5, 7, 9] {
        check(q);
    }
}
