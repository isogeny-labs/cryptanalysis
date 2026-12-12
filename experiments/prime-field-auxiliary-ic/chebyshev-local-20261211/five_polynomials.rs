//! Direct diagonal classes and weighted edge cycles versus five closed rows.
//! Field encodings and edge order follow permutation_burnside.rs.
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

type Row = [usize; 7];

fn rows(t: usize) -> [Row; 5] {
    let h = match t % 2 {
        0 => 2,
        _ => 1,
    };
    let d = match t % 3 {
        0 => 3,
        _ => 1,
    };
    [
        [1, 6, 15, 20, 12 + 3 * t, 6 * t, t * t],
        [1, 2, 3, 4, 2 + h, 2 * h, t],
        [1, 2, 3, 4, 3 * t, 2 * t, t * t],
        [1, 0, 0, 2, 0, 0, d],
        [1, 0, 1, 0, h, 0, t],
    ]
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

// For the least unlabelled vector apply all five scales at once. The
// resulting class partition uses no mask counts or opposite products.
fn partition(q: usize, scales: &[Vector]) -> (Vec<Vector>, Vec<usize>) {
    let mut reps = Vec::new();
    let mut owner = vec![usize::MAX; q.pow(6)];
    for code in 0..owner.len() {
        if owner[code] != usize::MAX {
            continue;
        }
        let v: Vector = digits(code, q);
        let id = reps.len();
        reps.push(v);
        for w in scales {
            let image = std::array::from_fn(|i| mul(q, w[i], v[i]));
            let z = &mut owner[encode(image, q)];
            assert!(*z == usize::MAX || *z == id);
            *z = id;
        }
        assert_eq!(owner[code], id);
    }
    (reps, owner)
}

// Compute the fixed-vector polynomial directly from weighted edge cycles.
fn scale_sum(q: usize, scales: &[Vector], p: Vector) -> Row {
    let mut total = [0; 7];
    for w in scales {
        let mut seen = [false; 6];
        let mut poly = [1, 0, 0, 0, 0, 0, 0];
        for i in 0..6 {
            if seen[i] {
                continue;
            }
            let (mut j, mut len, mut product) = (i, 0, 1);
            while !seen[j] {
                seen[j] = true;
                product = mul(q, product, w[j]);
                j = p[j];
                len += 1;
            }
            assert_eq!(j, i);
            if product == 1 {
                for n in (len..=6).rev() {
                    poly[n] += (q - 1) * poly[n - len];
                }
            }
        }
        for n in 0..7 {
            total[n] += poly[n];
        }
    }
    total
}

fn check(q: usize) {
    let scales = weights(q);
    let (reps, owner) = partition(q, &scales);
    let mut least: Vec<_> = (0..reps.len()).collect();
    let table = rows(q - 1);
    let mut multiplicity = [0; 5];
    let weight = |v: &Vector| v.iter().filter(|&&x| x != 0).count();
    for code in 0..256 {
        let s = digits::<4>(code, 4);
        let mut sorted = s;
        sorted.sort_unstable();
        if sorted != [0, 1, 2, 3] {
            continue;
        }
        let r = match cycle_type(s).as_slice() {
            [1, 1, 1, 1] => 0,
            [1, 1, 2] => 1,
            [2, 2] => 2,
            [1, 3] => 3,
            [4] => 4,
            _ => unreachable!(),
        };
        multiplicity[r] += 1;
        let p = permute(s);
        let mut direct = [0; 7];
        for (id, v) in reps.iter().enumerate() {
            let image = owner[encode(p.map(|i| v[i]), q)];
            least[id] = least[id].min(image);
            if image == id {
                direct[weight(v)] += 1;
            }
        }
        assert_eq!(direct, table[r], "classes q={q} s={s:?}");
        assert_eq!(
            scale_sum(q, &scales, p),
            table[r].map(|n| n * scales.len()),
            "scales q={q} s={s:?}"
        );
    }
    assert_eq!(multiplicity, [1, 6, 3, 8, 6]);
    // The least label among all 24 images represents a joint orbit.
    let mut joint = [0; 7];
    for (id, v) in reps.iter().enumerate() {
        if least[id] == id {
            joint[weight(v)] += 1;
        }
    }
    let weighted: Row =
        std::array::from_fn(|j| (0..5).map(|i| multiplicity[i] * table[i][j]).sum());
    assert_eq!(weighted, joint.map(|n| 24 * n));
    println!(
        "{q} {} {} {} {joint:?}",
        owner.len(),
        reps.len(),
        24 * scales.len()
    );
    for (r, row) in table.iter().enumerate() {
        println!("  {r} {row:?}");
    }
}

fn main() {
    println!("Q vectors classes tuples joint_coefficients");
    for q in [2, 3, 4, 5, 7, 9] {
        check(q);
    }
}
