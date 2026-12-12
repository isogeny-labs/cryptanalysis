//! Directly test the kernel on the six basis vectors. Classify extrema
//! only after counting every image of each orbit representative.
//! Field arithmetic and index conventions come from joint_sizes.rs.
const EDGES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
type Vector = [usize; 6];
type Shape = [usize; 4];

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
        2 | 3 | 5 | 7 | 11 => x * y % q,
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

fn edge_perms() -> Vec<([usize; 4], Vector)> {
    let mut perms = Vec::new();
    for code in 0..256 {
        let s = digits::<4>(code, 4);
        let mut sorted = s;
        sorted.sort_unstable();
        if sorted != [0, 1, 2, 3] {
            continue;
        }
        perms.push((
            s,
            EDGES.map(|(i, j)| {
                let (a, b) = (s[i], s[j]);
                EDGES
                    .iter()
                    .position(|&e| e == (a.min(b), a.max(b)))
                    .unwrap()
            }),
        ));
    }
    assert_eq!(perms.len(), 24);
    perms
}

// Intentionally keep one entry per tuple, even for identical actions.
fn multipliers(q: usize) -> Vec<Vector> {
    let t = q - 1;
    (0..t.pow(5))
        .map(|code| {
            let [u, a, b, c, d] = digits(code, t).map(|x| x + 1);
            let v = [a, b, c, d];
            EDGES.map(|(i, j)| mul(q, u, mul(q, v[i], v[j])))
        })
        .collect()
}

fn degrees(v: Vector) -> Shape {
    let mut deg = [0; 4];
    for ((i, j), x) in EDGES.into_iter().zip(v) {
        if x != 0 {
            deg[i] += 1;
            deg[j] += 1;
        }
    }
    deg.sort_unstable();
    deg
}

fn act(q: usize, p: Vector, w: Vector, v: Vector) -> Vector {
    std::array::from_fn(|i| mul(q, w[i], v[p[i]]))
}

fn kernel(q: usize, perms: &[([usize; 4], Vector)], weights: &[Vector]) -> usize {
    let mut count = 0;
    for &(s, p) in perms {
        for (code, &w) in weights.iter().enumerate() {
            let fixes_basis = (0..6).all(|j| {
                let mut v = [0; 6];
                v[j] = 1;
                act(q, p, w, v) == v
            });
            let [u, a, b, c, d] = digits(code, q - 1).map(|x| x + 1);
            let predicted =
                s == [0, 1, 2, 3] && a == b && b == c && c == d && mul(q, u, mul(q, a, a)) == 1;
            assert_eq!(fixes_basis, predicted);
            count += usize::from(fixes_basis);
        }
    }
    count
}

fn expected(q: usize, v: Vector) -> bool {
    match degrees(v) {
        [1, 2, 2, 3] => true,
        [0, 1, 1, 2] | [1, 1, 2, 2] => q == 2,
        [2, 2, 3, 3] => {
            let mut products = [0, 1, 2].map(|i| mul(q, v[i], v[5 - i]));
            products.sort_unstable();
            let [_, x, y] = products;
            mul(q, x, x) != mul(q, y, y)
        }
        _ => false,
    }
}

fn check(q: usize) {
    let t = q - 1;
    let perms = edge_perms();
    let weights = multipliers(q);
    let k = kernel(q, &perms, &weights);
    assert_eq!(k, t);
    let mut owner = vec![usize::MAX; q.pow(6)];
    let mut stats = Vec::new();
    for id in 0..owner.len() {
        if owner[id] != usize::MAX {
            continue;
        }
        let v = digits(id, q);
        let mut size = 0;
        let mut fixed = 0;
        for &(_, p) in &perms {
            for &w in &weights {
                let image = encode(act(q, p, w, v), q);
                if image == id {
                    fixed += 1;
                }
                if owner[image] == usize::MAX {
                    owner[image] = stats.len();
                    size += 1;
                }
                assert_eq!(owner[image], stats.len());
            }
        }
        assert_eq!(size * fixed, 24 * t.pow(5));
        stats.push((size, fixed));
    }
    let largest = stats.iter().map(|x| x.0).max().unwrap();
    let least = stats.iter().map(|x| x.1).min().unwrap();
    assert_eq!(largest, 12 * t.pow(4));
    assert_eq!(least, 2 * t);
    let mut vectors = 0;
    for (code, &id) in owner.iter().enumerate() {
        let (size, fixed) = stats[id];
        let qualifies = expected(q, digits(code, q));
        assert_eq!(size == largest, qualifies);
        assert_eq!(fixed == least, qualifies);
        vectors += usize::from(qualifies);
    }
    let orbits = stats.iter().filter(|x| x.0 == largest).count();
    let h = match t % 2 {
        0 => 2,
        _ => 1,
    };
    assert_eq!(orbits, 1 + (t - h) / 2 + 2 * usize::from(t == 1));
    assert_eq!(vectors, orbits * largest);
    println!("{q} {k} {largest} {least} {orbits} {vectors}");
}
fn main() {
    println!("Q kernel max_orbit min_fixed max_orbits max_vectors");
    for q in [2, 3, 4, 5, 7, 9, 11] {
        check(q);
    }
}
