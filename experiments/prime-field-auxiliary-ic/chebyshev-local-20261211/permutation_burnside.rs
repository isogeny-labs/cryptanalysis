//! Check one permutation at a time against diagonal classes and cycle products.
//! Edge order and field arithmetic follow extrema.rs.
use std::collections::BTreeMap;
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

// Sorted cycle lengths distinguish the five vertex conjugacy classes.
fn cycle_type(s: [usize; 4]) -> Vec<usize> {
    let mut seen = [false; 4];
    let mut lengths = Vec::new();
    for i in 0..4 {
        if seen[i] {
            continue;
        }
        let mut j = i;
        let mut len = 0;
        while !seen[j] {
            seen[j] = true;
            j = s[j];
            len += 1;
        }
        lengths.push(len);
    }
    lengths.sort_unstable();
    lengths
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

// Produce a unit-seed solution for each good cycle by walking backwards.
fn cycle_basis(q: usize, p: Vector, w: Vector) -> Vec<(Vector, usize)> {
    let mut back = [0; 6];
    for (i, &j) in p.iter().enumerate() {
        back[j] = i;
    }
    let mut seen = [false; 6];
    let mut basis = Vec::new();
    for start in 0..6 {
        if seen[start] {
            continue;
        }
        let mut e = [0; 6];
        e[start] = 1;
        let mut i = start;
        let mut len = 0;
        loop {
            seen[i] = true;
            len += 1;
            let j = back[i];
            let x = mul(q, w[j], e[i]);
            if j == start {
                if x == 1 {
                    basis.push((e, len));
                }
                break;
            }
            e[j] = x;
            i = j;
        }
    }
    basis
}

fn check(q: usize) {
    let (owner, reps) = direct(q);
    let t = q - 1;
    let scales = t.pow(5);
    let mut total = [0; 7];
    let mut least: Vec<_> = (0..reps.len()).collect();
    let mut by_type = BTreeMap::new();
    let mut visited = 0;
    for code in 0..256 {
        let s = digits::<4>(code, 4);
        let mut sorted = s;
        sorted.sort_unstable();
        if sorted != [0, 1, 2, 3] {
            continue;
        }
        let p = permute(s);
        let mut mass = vec![0; reps.len()];
        let mut expected = vec![0; reps.len()];
        let mut sum = [0; 7];
        let mut hist = [0; 7];
        for (id, &r) in reps.iter().enumerate() {
            let image = owner[encode(p.map(|i| r[i]), q)];
            least[id] = least[id].min(image);
            if image == id {
                expected[id] = scales;
                hist[r.iter().filter(|&&x| x != 0).count()] += 1;
            }
        }
        if s == [0, 1, 2, 3] {
            assert_eq!(hist, [1, 6, 15, 20, 12 + 3 * t, 6 * t, t * t]);
        }
        assert_eq!(*by_type.entry(cycle_type(s)).or_insert(hist), hist);
        for index in 0..scales {
            let [u, a, b, c, d] = digits(index, t).map(|x| x + 1);
            let v = [a, b, c, d];
            let w = EDGES.map(|(i, j)| mul(q, u, mul(q, v[i], v[j])));
            visited += 1;
            let basis = cycle_basis(q, p, w);
            let mut poly = [1usize, 0, 0, 0, 0, 0, 0];
            for &(_, len) in &basis {
                for n in (len..=6).rev() {
                    poly[n] += t * poly[n - len];
                }
            }
            let mut actual = [0; 7];
            for mut k in 0..q.pow(basis.len() as u32) {
                let mut r = [0; 6];
                for &(e, _) in &basis {
                    let seed = k % q;
                    k /= q;
                    for (j, x) in e.into_iter().enumerate() {
                        if x != 0 {
                            r[j] = mul(q, seed, x);
                        }
                    }
                }
                assert!((0..6).all(|i| r[i] == mul(q, w[i], r[p[i]])));
                actual[r.iter().filter(|&&x| x != 0).count()] += 1;
                mass[owner[encode(r, q)]] += 1;
            }
            assert_eq!(poly, actual);
            for n in 0..=6 {
                sum[n] += poly[n];
            }
        }
        assert_eq!(sum, hist.map(|x| x * scales), "q={q} s={s:?}");
        assert_eq!(mass, expected, "q={q} s={s:?}");
        for n in 0..=6 {
            total[n] += hist[n];
        }
    }
    assert_eq!(visited, 24 * scales);
    assert_eq!(by_type.len(), 5);
    // All 24 images have been seen. Count each joint orbit by its least label.
    let mut joint = [0; 7];
    for (id, r) in reps.iter().enumerate() {
        if least[id] == id {
            joint[r.iter().filter(|&&x| x != 0).count()] += 1;
        }
    }
    assert_eq!(total, joint.map(|x| 24 * x));
    println!("{q} {} {visited} {total:?}", reps.len());
    for (kind, counts) in by_type {
        println!("  {kind:?} {counts:?}");
    }
}

fn main() {
    println!("Q diagonal_classes tuples sum_by_weight");
    for q in [2, 3, 4, 5, 7, 9] {
        check(q);
    }
}
