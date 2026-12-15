//! Recover using only the two output coordinates, the depth, and the line.
use super::elliptic_a::{add_base, mul_base, points, EP};
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn bezout(a: i64, b: i64) -> (i64, i64, i64) {
    if b == 0 {
        return (a.abs(), a.signum(), 0);
    }
    let (g, x, y) = bezout(b, a % b);
    (g, y, x - (a / b) * y)
}

trait Module: Copy {
    fn add(self, r: Self) -> Self;
    fn scale(self, n: i64) -> Self;
    fn w(self) -> Self;
}
impl Module for EP {
    fn add(self, r: Self) -> Self {
        add_base(self, r)
    }
    fn scale(self, n: i64) -> Self {
        mul_base(self, n.rem_euclid(11) as usize)
    }
    fn w(self) -> Self {
        self.scale(3)
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Vector(i64, i64);
impl Module for Vector {
    fn add(self, r: Self) -> Self {
        Vector((self.0 + r.0).rem_euclid(81), (self.1 + r.1).rem_euclid(81))
    }
    fn scale(self, n: i64) -> Self {
        Vector((self.0 * n).rem_euclid(81), (self.1 * n).rem_euclid(81))
    }
    fn w(self) -> Self {
        let pi = Vector(-7 * self.1, self.0 - 3 * self.1);
        self.scale(2).add(pi)
    }
}

struct Inverse {
    a: i64,
    c: i64,
    t: i64,
    u: i64,
    v: i64,
    r: i64,
    s: i64,
}
impl Inverse {
    fn new(a: i64, c: i64, n: u32) -> Self {
        let t = 3i64.pow(n);
        let norm = 4 * a * a + 2 * a * c + 5 * c * c;
        let (g, u, v) = bezout(a, c);
        let (h, r, s) = bezout(norm, t);
        assert_eq!((g, h, u * a + v * c, r * norm + s * t), (1, 1, 1, 1));
        Self {
            a,
            c,
            t,
            u,
            v,
            r,
            s,
        }
    }
    fn recover<A: Module>(&self, x: A, y: A) -> A {
        let z = x.scale(2).add(y.w());
        let b_z = z.add(z.w().scale(-1));
        let norm = z.scale(2 * self.a).add(b_z.scale(self.c));
        let ta = x.scale(self.t).add(y.w().scale((self.t - 1) / 2));
        let tq = ta.scale(self.u).add(y.scale(self.v));
        norm.scale(self.r).add(tq.scale(self.s))
    }
}
#[test]
fn cm19_primitive_lines() {
    let data: Value = serde_json::from_str(include_str!(
        "../../../research/cm19_complement_20261215/qualification/cli.stdout"
    ))
    .unwrap();
    let mut table = BTreeMap::new();
    for row in data["classes"].as_array().unwrap() {
        let get = |i: usize| -> EP { serde_json::from_value(row[i].clone()).unwrap() };
        assert!(table.insert((get(0), get(1)), (get(4), get(7))).is_none());
    }
    let mut lines = 0;
    let mut rational = 0;
    let mut vectors = 0;
    for a in -3..=3 {
        for c in -3..=3 {
            if bezout(a, c).0 != 1 {
                continue;
            }
            lines += 1;
            let inv: Vec<_> = (1..=5).map(|n| Inverse::new(a, c, n)).collect();
            for q in points() {
                let mut state = (q.scale(a), q.scale(c));
                for decoder in &inv {
                    state = table[&state];
                    assert_eq!(decoder.recover(state.0, state.1), q);
                    rational += 1;
                }
            }
            for i in 0..81 {
                for j in 0..81 {
                    let q = Vector(i, j);
                    let (mut x, mut y) = (q.scale(a), q.scale(c));
                    for decoder in &inv[..4] {
                        (x, y) = (x.add(y.w().scale(-1)), y.scale(3));
                        assert_eq!(decoder.recover(x, y), q);
                        vectors += 1;
                    }
                }
            }
        }
    }
    // The geometric slope is the graph itself. Check all its inputs
    // against the blind principal-divisor results and the Frobenius orbit.
    let torsion = super::parse_points(&data);
    let pi = super::permutation(&torsion);
    let pairs = data["kernel"]["pairs"].as_array().unwrap();
    let mut killed = 0;
    for (j, &q) in torsion.iter().enumerate() {
        let hits: Vec<_> = pairs
            .iter()
            .filter(|r| r[1] == j && !r[2].is_null())
            .collect();
        assert_eq!(hits.len(), 1);
        let graph = q.map(|(x, y)| {
            use super::F;
            let l = F.add(F.base(3), F.add(x, F.scale(F.pow(x, 2), 5)));
            let m = F.add(F.add(l, F.base(3)), F.pow(x, 3));
            (l, F.mul(y, m))
        });
        assert_eq!(torsion[hits[0][0].as_u64().unwrap() as usize], graph);
        if q.is_some() {
            assert_ne!(pi[j], j);
            assert_ne!(hits[0][0], 0);
            killed += 1;
        }
    }
    assert_eq!((lines, killed), (32, 8));
    println!(
        "{}",
        json!({"lines":lines,"rational":rational,"vectors":vectors,"nonzero_graph_kernel":killed})
    );
}

// Coordinates of a+b*pi in the cyclic basis chosen in the field test.
// For vector q evaluate a q + b pi(q) independently of the line norm.
fn apply(coef: Vector, q: Vector) -> Vector {
    let pi = Vector(-7 * q.1, q.0 - 3 * q.1);
    q.scale(coef.0).add(pi.scale(coef.1))
}

#[test]
fn cm19_projective_lines() {
    let zero = Vector(0, 0);
    let one = Vector(1, 0);
    let w = one.w();
    let mut hist = [[0u32; 5]; 4];
    let mut residues = [0u32; 10];
    let mut lost = [0u32; 10];
    let mut lines = 0;
    for (alpha, gamma) in (0..81).flat_map(|x| {
        (0..81).flat_map(move |y| {
            let a = Vector(x, y);
            std::iter::once((a, one)).chain((x % 3 == 0 && y % 3 == 0).then_some((one, a)))
        })
    }) {
        lines += 1;
        let slot = if gamma == one {
            (alpha.0 % 3 + 3 * (alpha.1 % 3)) as usize
        } else {
            9
        };
        residues[slot] += 1;
        let mut counts = [0u32; 4];
        // Derive the predicted order directly from the two polynomial
        // coefficients, without using the companion action in this step.
        let z0 = 2 * alpha.0 + 2 * gamma.0 - 7 * gamma.1;
        let z1 = 2 * alpha.1 + gamma.0 - gamma.1;
        let height = (1..=4u32)
            .take_while(|&h| z0 % 3i64.pow(h) == 0 && z1 % 3i64.pow(h) == 0)
            .count();
        for i in 0..81 {
            for j in 0..81 {
                let q = Vector(i, j);
                let (mut x, mut y) = (apply(alpha, q), apply(gamma, q));
                for (n, count) in counts.iter_mut().enumerate() {
                    (x, y) = (x.add(y.w().scale(-1)), y.scale(3));
                    if (x, y) == (zero, zero) {
                        *count += 1;
                        assert_eq!(q.scale(3i64.pow(height.min(n + 1) as u32)), zero);
                    }
                }
            }
        }
        for (depth, count) in counts.into_iter().enumerate() {
            let h = height.min(depth + 1);
            assert_eq!(count, 9u32.pow(h as u32), "{alpha:?} {gamma:?} {depth}");
            hist[depth][h] += 1;
        }
        if counts[0] > 1 {
            lost[slot] += 1;
        }
        if alpha == w && gamma == one {
            assert_eq!(counts, [9; 4]);
        }
        // 40 = -1/2 modulo 81 represents the lift (-w:2).
        if alpha == w.scale(40) && gamma == one {
            assert_eq!(counts, [9, 81, 729, 6561]);
        }
    }
    assert_eq!(lines, 7290);
    assert_eq!(residues, [729; 10]);
    assert_eq!(lost, [0, 0, 0, 0, 0, 729, 0, 0, 0, 0]);
    println!(
        "{}",
        json!({"lines":lines,"residues":residues,"noninjective":lost,
        "sizes":[1,9,81,729,6561],"depths":hist})
    );
}

#[test]
fn cm19_alternating_chain() {
    let data: Value = serde_json::from_str(include_str!(
        "../../../research/cm19_complement_20261215/qualification/cli.stdout"
    ))
    .unwrap();
    let mut first = BTreeMap::new();
    let mut second = BTreeMap::new();
    for row in data["classes"].as_array().unwrap() {
        let get = |i: usize| -> EP { serde_json::from_value(row[i].clone()).unwrap() };
        first.insert((get(0), get(1)), (get(4), get(7)));
        second.insert((get(0), get(1)), (get(6), get(5)));
    }
    let next = |z| second[&first[&z]];
    let scale = |(x, y): (EP, EP), n| (x.scale(n), y.scale(n));
    let mut periods = [0; 10];
    let mut differ = 0;
    let mut erased = 0;
    for &z in first.keys() {
        let image = next(z);
        let square = next(image);
        differ += usize::from(image != first[&second[&z]]);
        assert_eq!(
            square,
            (image.0.add(z.0.scale(-9)), image.1.add(z.1.scale(-9)))
        );
        if z.0.is_none() && z.1.is_some() {
            assert!(square.1.is_none() && square.0.is_some());
            erased += 1;
        }
        for n in 0..11 {
            assert_eq!(next(scale(z, n)), scale(image, n));
        }
        let mut state = z;
        let mut period = None;
        for j in 0..10 {
            state = next(state);
            if state == z && period.is_none() {
                period = Some(j);
            }
        }
        assert_eq!(state, z);
        periods[period.unwrap()] += 1;
    }
    assert_eq!(periods, [1, 10, 0, 0, 0, 0, 0, 0, 0, 110]);
    assert!(differ > 0);
    assert_eq!(erased, 10);

    // Exhaust the torsion pair space without supplying the predicted
    // second row to either step. Reuse scalar tables for the comparison.
    let zero = Vector(0, 0);
    let pts: Vec<_> = (0..81)
        .flat_map(|i| (0..81).map(move |j| Vector(i, j)))
        .collect();
    let mut kernels = [0u32; 2];
    let mut beyond = [0u32; 2];
    for &p in &pts {
        let bp = p.add(p.w().scale(-1));
        let killed = [p.scale(9) == zero, p.scale(81) == zero];
        for &q in &pts {
            let (mut x, mut y) = (p, q);
            for (n, d) in [-2, -11].into_iter().enumerate() {
                let a = x.add(y.w().scale(-1));
                let c = y.scale(3);
                (x, y) = (a.scale(3), a.add(a.w().scale(-1)).add(c));
                let in_kernel = (x, y) == (zero, zero);
                let row = bp.add(q.scale(d));
                assert_eq!(y, row);
                assert_eq!(in_kernel, killed[n] && row == zero);
                if in_kernel {
                    kernels[n] += 1;
                    let m = [3, 9][n];
                    beyond[n] += u32::from(p.scale(m) != zero || q.scale(m) != zero);
                }
            }
        }
    }
    assert_eq!(kernels, [81, 6561]);
    assert_eq!(beyond, [72, 6480]);
    println!(
        "{}",
        json!({"periods":periods,"different_orders":differ,"vertical_erased":erased,
        "kernel_sizes":kernels,"outside_adjoint":beyond})
    );
}

// Binary word order is chronological from most to least significant bit.
#[test]
fn cm19_kernel_history() {
    use std::collections::BTreeSet;
    let data: Value = serde_json::from_str(include_str!(
        "../../../research/cm19_complement_20261215/qualification/cli.stdout"
    ))
    .unwrap();
    let rows = data["classes"].as_array().unwrap();
    let mut transition = [[0usize; 121]; 2];
    for (id, row) in rows.iter().enumerate() {
        for (index, (i, j)) in [(4, 7), (6, 5)].into_iter().enumerate() {
            transition[index][id] = rows
                .iter()
                .position(|v| v[0] == row[i] && v[1] == row[j])
                .unwrap();
        }
    }
    for depth in 1..=12u32 {
        let modulus = 3i64.pow(depth);
        let mut slopes = Vec::new();
        let mut images = BTreeSet::new();
        let mut comparisons = 0u64;
        let mut scalar_cells = 0;
        for word in 0..1usize << depth {
            let mut action: [usize; 121] = std::array::from_fn(|i| i);
            let (mut a, mut b, mut c, mut d) = (1i64, 0, 0, 1);
            for j in (0..depth).rev() {
                let bit = (word >> j) & 1;
                (a, b, c, d) = if bit == 0 {
                    (a - c, b - d, 3 * c, 3 * d)
                } else {
                    (3 * a, 3 * b, 5 * a + c, 5 * b + d)
                };
                action = action.map(|id| transition[bit][id]);
            }
            assert_eq!(a * d - b * c, modulus);
            assert_eq!(action.iter().filter(|&&i| i == 0).count(), 1);
            assert_eq!(action[0], 0);
            images.insert(action);
            let (left, right) = if a % 3 != 0 { (a, b) } else { (c, d) };
            let (g, inv, _) = bezout(left, modulus);
            assert_eq!(g, 1);
            let s = (-right * inv).rem_euclid(modulus);
            assert_eq!(((a * s + b) % modulus, (c * s + d) % modulus), (0, 0));
            let mut slope = 1i64;
            let mut precision = 3;
            for j in 1..depth {
                precision *= 3;
                slope = if (word >> j) & 1 == 0 {
                    1 + 3 * slope
                } else {
                    let (g, inv, _) = bezout(3 - 5 * slope, precision);
                    assert_eq!(g, 1);
                    (slope * inv).rem_euclid(precision)
                };
            }
            assert_eq!(s, slope, "depth {depth} word {word}");
            if depth <= 5 {
                for z in 0..modulus {
                    for q in 0..modulus {
                        let killed =
                            (a * z + b * q) % modulus == 0 && (c * z + d * q) % modulus == 0;
                        assert_eq!(killed, (z - s * q) % modulus == 0);
                        scalar_cells += 1;
                    }
                }
            }
            for (other, &prev) in slopes.iter().enumerate() {
                let shared = depth - 1 - (word ^ other).ilog2();
                let (common, _, _) = bezout(s - prev, modulus);
                assert_eq!(common, 3i64.pow(depth.min(shared + 2)));
                comparisons += 1;
            }
            slopes.push(s);
        }
        let kernels = slopes.into_iter().collect::<BTreeSet<_>>().len();
        assert_eq!(kernels, 1usize << depth.saturating_sub(2));
        println!(
            "{}",
            json!({"depth":depth,"words":1usize<<depth,"kernels":kernels,
          "map_count":images.len(),"pair_checks":comparisons,"scalar_cells":scalar_cells})
        );
    }
}

fn history_lift(word: &str) -> ([i64; 4], i64) {
    let (mut a, mut b, mut c, mut d) = (1, 0, 0, 1);
    let mut modulus = 1;
    for bit in word.bytes() {
        (a, b, c, d) = match bit {
            b'0' => (a - c, b - d, 3 * c, 3 * d),
            b'1' => (3 * a, 3 * b, 5 * a + c, d + 5 * b),
            _ => unreachable!(),
        };
        modulus *= 3;
    }
    let (x, y) = if a % 3 != 0 { (a, b) } else { (c, d) };
    let (g, inv, _) = bezout(x, modulus);
    assert_eq!(g, 1);
    ([a, b, c, d], (-y * inv).rem_euclid(modulus))
}

#[test]
fn cm19_rational_closure() {
    use std::collections::{btree_map::Entry, BTreeSet};
    let data: Value = serde_json::from_str(include_str!(
        "../../../research/cm19_complement_20261215/qualification/cli.stdout"
    ))
    .unwrap();
    let rows = data["classes"].as_array().unwrap();
    let mut step = [[0usize; 121]; 2];
    let g = Some((1, 3));
    let mut coords = [[0i64; 2]; 121];
    // Only a finite group-law control over the public eleven-element fixture.
    // This table does not enter the point evaluator.
    let labels: BTreeMap<EP, i64> = (0..11).map(|i| (g.scale(i), i)).collect();
    assert_eq!(labels.len(), 11);
    for (id, row) in rows.iter().enumerate() {
        for (index, (i, j)) in [(4, 7), (6, 5)].into_iter().enumerate() {
            step[index][id] = rows
                .iter()
                .position(|v| v[0] == row[i] && v[1] == row[j])
                .unwrap();
        }
        let entry = |i: usize| -> EP { serde_json::from_value(row[i].clone()).unwrap() };
        coords[id] = [labels[&entry(0)], labels[&entry(1)]];
    }
    assert_eq!(coords.iter().collect::<BTreeSet<_>>().len(), 121);
    let identity: [usize; 121] = std::array::from_fn(|i| i);
    let mut front = BTreeMap::from([(identity, ([1i64, 0, 0, 1], String::new()))]);
    let mut union = BTreeSet::from([identity]);
    let mut counts = Vec::new();
    let mut det = 1;
    let mut full = None;
    let mut seen = BTreeSet::new();
    let mut example = None;
    for n in 1..=100 {
        det = det * 3 % 11;
        let mut new = BTreeMap::new();
        for (action, ([a, b, c, d], word)) in &front {
            for (bit, perm) in step.iter().enumerate() {
                let image = action.map(|i| perm[i]);
                let m = if bit == 0 {
                    [*a - 3 * c, *b - 3 * d, 3 * c, 3 * d]
                } else {
                    [3 * a, 3 * b, c - 2 * a, d - 2 * b]
                }
                .map(|x| x.rem_euclid(11));
                let [i, j, k, l] = m;
                assert_eq!((i * l - j * k).rem_euclid(11), det);
                for (&point, &[x, y]) in image.iter().zip(coords.iter()) {
                    assert_eq!(coords[point], [(i * x + j * y) % 11, (k * x + l * y) % 11]);
                }
                let path = format!("{word}{bit}");
                match new.entry(image) {
                    Entry::Vacant(slot) => {
                        slot.insert((m, path));
                    }
                    Entry::Occupied(slot) => {
                        let (prior, old): &([i64; 4], String) = slot.get();
                        assert_eq!(m, *prior);
                        if example.is_none() {
                            assert_ne!(old, &path);
                            let (left, s) = history_lift(old);
                            let (right, t) = history_lift(&path);
                            assert_ne!(left, right);
                            example = Some(
                                json!({"depth":n,"words":[old,path],"matrices":[left,right],"slopes":[s,t],"rational":m}),
                            );
                        }
                    }
                }
            }
        }
        union.extend(new.keys().copied());
        counts.push([n, det as usize, new.len(), union.len()]);
        if new.len() == 1320 {
            full.get_or_insert(n);
        }
        if full.is_some_and(|level| n >= level + 4) {
            break;
        }
        if !seen.insert(new.values().map(|(m, _)| *m).collect::<BTreeSet<_>>()) {
            break;
        }
        front = new;
    }
    println!(
        "{}",
        json!({"depth_det_frontier_union":counts,"first_full":full,"collision":example})
    );
    assert_eq!(union.len(), 6600);
    assert!(full.is_some());
}
