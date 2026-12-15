// Exhaustive arithmetic in F_7. A polynomial is stored constant term first.
const P: i32 = 7;
type Poly = Vec<i32>;
fn trim(mut a: Poly) -> Poly {
    while a.last() == Some(&0) {
        a.pop();
    }
    a
}
fn eval(a: &[i32], x: i32) -> i32 {
    a.iter().rev().fold(0, |v, c| (v * x + c).rem_euclid(P))
}
fn mul(a: &[i32], b: &[i32]) -> Poly {
    let mut r = vec![0; a.len() + b.len()];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            r[i + j] = (r[i + j] + x * y).rem_euclid(P);
        }
    }
    trim(r)
}
fn div(mut a: Poly, b: &[i32]) -> (Poly, Poly) {
    let inv = (1..P).find(|i| i * b.last().unwrap() % P == 1).unwrap();
    let mut q = vec![0; a.len()];
    while a.len() >= b.len() {
        let k = a.len() - b.len();
        q[k] = inv * a.last().unwrap() % P;
        for (j, y) in b.iter().enumerate() {
            a[k + j] = (a[k + j] - q[k] * y).rem_euclid(P);
        }
        a = trim(a);
    }
    (trim(q), a)
}
fn lagrange(nodes: &[i32], i: i32) -> Poly {
    let raw = nodes
        .iter()
        .filter(|&&j| i != j)
        .fold(vec![1], |g, &j| mul(&g, &[-j, 1]));
    let inv = (1..P).find(|x| x * eval(&raw, i) % P == 1).unwrap();
    mul(&raw, &[inv])
}
fn interp(nodes: &[i32], value: impl Fn(i32) -> i32) -> Poly {
    let mut r = vec![0; nodes.len()];
    for &i in nodes {
        for (x, y) in r.iter_mut().zip(lagrange(nodes, i)) {
            *x = (*x + y * value(i)).rem_euclid(P);
        }
    }
    trim(r)
}
fn coeff(a: i32, b: i32, x: i32, y: i32) -> [i32; 3] {
    [
        (x - y).pow(2),
        -2 * ((x + y) * (x * y + a) + 2 * b),
        (x * y - a).pow(2) - 4 * b * (x + y),
    ]
    .map(|v| v.rem_euclid(P))
}
fn resultant(first: [i32; 3], second: [i32; 3]) -> i32 {
    let [a, b, c] = first;
    let [d, e, l] = second;
    ((a * l - d * c).pow(2) - (a * e - d * b) * (b * l - e * c)).rem_euclid(P)
}

#[test]
fn fibers() {
    let mut counts = [0; 5];
    for a in 0..P {
        for b in 0..P {
            if (4 * a.pow(3) + 27 * b * b) % P == 0 {
                continue;
            }
            for t in 0..P {
                for x in 0..P {
                    for y in 0..P {
                        let f = |z| resultant(coeff(a, b, x, y), coeff(a, b, z, t));
                        let poly = interp(&[0, 1, 2, 3, 4], f);
                        assert!(!poly.is_empty());
                        counts[poly.len() - 1] += 1;
                        for z in 0..P {
                            assert_eq!(eval(&poly, z), f(z));
                        }
                    }
                }
            }
        }
    }
    println!("Fiber counts by degree {counts:?}");
}

fn target(x: i32, y: i32, z: i32) -> i32 {
    let u = (x + y + z) % P;
    let v = (x * y + x * z + y * z) % P;
    let r = x * y * z % P;
    (u.pow(5) * v.pow(2) + r.pow(6) + v).rem_euclid(P)
}

struct Local {
    nodes: Vec<i32>,
    g: Poly,
    basis: Vec<Poly>,
    correction: Vec<(usize, usize, Poly)>,
}
impl Local {
    fn build(nodes: Vec<i32>, t: i32) -> Self {
        let g = nodes.iter().fold(vec![1], |g, &x| mul(&g, &[-x, 1]));
        let basis = nodes.iter().map(|&x| lagrange(&nodes, x)).collect();
        let mut correction = Vec::new();
        for (i, &x) in nodes.iter().enumerate() {
            for (j, &y) in nodes.iter().enumerate() {
                // Form the target polynomial before specializing its third argument.
                let u = [(x + y) % P, 1];
                let v = [x * y % P, (x + y) % P];
                let r = [0, x * y % P];
                let mut poly = mul(&v, &v);
                for _ in 0..5 {
                    poly = mul(&poly, &u);
                }
                poly.resize(8, 0);
                poly[6] = (poly[6] + r[1].pow(6)) % P;
                for k in 0..2 {
                    poly[k] = (poly[k] + v[k]) % P;
                }
                let (q, _) = div(trim(poly), &g);
                let f = interp(&[0, 1, 2, 3, 4], |z| {
                    resultant(coeff(1, 1, x, y), coeff(1, 1, z, t))
                });
                let (_, rem) = div(q, &f);
                assert!(rem.len() <= 4);
                correction.push((i, j, rem));
            }
        }
        Self {
            nodes,
            g,
            basis,
            correction,
        }
    }
    fn apply(&self, x: i32, y: i32, z: i32) -> i32 {
        let l = |i: usize, x| eval(&self.basis[i], x);
        let mut value = 0;
        for &(i, j, ref rem) in &self.correction {
            for (k, &c) in self.nodes.iter().enumerate() {
                value += l(i, x) * l(j, y) * l(k, z) * target(self.nodes[i], self.nodes[j], c);
            }
            for (a, b, c) in [(x, y, z), (y, z, x), (z, x, y)] {
                value += eval(&self.g, c) * l(i, a) * l(j, b) * eval(rem, c);
            }
        }
        value % P
    }
}

#[test]
fn bucket_interpolation() {
    // Two buckets of sizes four and three. Codes for the two smallest entries.
    let mut hits = [0; 3];
    for t in 0..P {
        let local = [
            Local::build((0..4).collect(), t),
            Local::build((0..7).collect(), t),
            Local::build((4..7).collect(), t),
        ];
        for x in 0..P {
            for y in 0..P {
                for z in 0..P {
                    let mut sorted = [x, y, z];
                    sorted.sort();
                    let code = i32::from(sorted[0] >= 4) + i32::from(sorted[1] >= 4);
                    let values = local.each_ref().map(|g| g.apply(x, y, z));
                    let lifted = interp(
                        &[0, 1, 2, 3],
                        |i| if i == 3 { 0 } else { values[i as usize] },
                    );
                    assert_eq!(eval(&lifted, 3), 0);
                    if resultant(coeff(1, 1, x, y), coeff(1, 1, z, t)) == 0 {
                        let outside = eval(&local[code as usize].g, sorted[2]) != 0;
                        let repeated = sorted[0] == sorted[1] || sorted[1] == sorted[2];
                        hits[0] += 1;
                        hits[1] += usize::from(outside);
                        hits[2] += usize::from(repeated);
                        assert_eq!(eval(&lifted, code), target(x, y, z));
                    }
                }
            }
        }
    }
    assert!(hits.iter().all(|&x| x > 0));
    println!("Total, outside, repeated {hits:?}");
}
