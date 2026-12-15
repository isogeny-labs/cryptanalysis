//! Split rational quartic points into the + and - eigenspaces of pi².
//! The minus component is written (x,y/z) with z²=2+i.
use super::{elliptic_a, phi, Point, F, K, Z2, ZERO};
use serde_json::json;

fn valid(p: Point, t: K) -> bool {
    p.is_none_or(|(x, y)| {
        F.mul(t, F.pow(y, 2)) == F.add(F.add(F.pow(x, 3), F.scale(x, 2)), F.base(6))
    })
}
fn sum(p: Point, q: Point, t: K) -> Point {
    if t == F.base(1) {
        return elliptic_a::add(F, p, q);
    }
    let (Some((x, y)), Some((u, v))) = (p, q) else {
        return p.or(q);
    };
    if x == u && F.add(y, v) == ZERO {
        return None;
    }
    let slope = if x == u {
        assert_eq!(y, v);
        F.mul(
            F.add(F.scale(F.pow(x, 2), 3), F.base(2)),
            F.inv(F.scale(F.mul(t, y), 2)),
        )
    } else {
        F.mul(F.sub(y, v), F.inv(F.sub(x, u)))
    };
    let r = F.sub(F.sub(F.mul(t, F.pow(slope, 2)), x), u);
    let out = Some((r, F.sub(F.mul(slope, F.sub(x, r)), y)));
    assert!(valid(out, t));
    out
}

struct Group {
    points: Vec<Point>,
    add: Vec<Vec<usize>>,
    pi: Vec<usize>,
}
impl Group {
    fn new(t: K) -> Self {
        let field: Vec<_> = (0..49).map(|i| K([i % 7, i / 7])).collect();
        let mut points = vec![None];
        for &x in &field {
            for &y in &field {
                if valid(Some((x, y)), t) {
                    points.push(Some((x, y)));
                }
            }
        }
        let id = |p| points.iter().position(|&v| v == p).unwrap();
        let pi = points
            .iter()
            .map(|p| {
                id(p.map(|(x, y)| {
                    (
                        F.conjugate(x),
                        if t == Z2 { phi(y) } else { F.conjugate(y) },
                    )
                }))
            })
            .collect();
        let add = points
            .iter()
            .map(|&p| points.iter().map(|&q| id(sum(p, q, t))).collect())
            .collect();
        Self { points, add, pi }
    }
    fn mul(&self, n: usize, p: usize) -> usize {
        (0..n).fold(0, |a, _| self.add[a][p])
    }
    fn tr(&self, p: usize) -> usize {
        let mut x = p;
        let mut r = 0;
        for _ in 0..4 {
            r = self.add[r][x];
            x = self.pi[x];
        }
        assert_eq!(x, p);
        r
    }
    fn check(&self, minus: bool) {
        for p in 0..self.points.len() {
            let sq = self.pi[self.pi[p]];
            if minus {
                assert_eq!(self.add[p][sq], 0);
            } else {
                assert_eq!(sq, p);
            }
            assert_eq!(self.tr(p), self.mul(15, p));
            for q in 0..self.points.len() {
                assert_eq!(self.pi[self.add[p][q]], self.add[self.pi[p]][self.pi[q]]);
                for r in 0..self.points.len() {
                    assert_eq!(self.add[self.add[p][q]][r], self.add[p][self.add[q][r]]);
                }
            }
        }
    }
}
#[test]
fn cm19_quartic_trace() {
    let a = Group::new(F.base(1));
    let b = Group::new(Z2);
    assert_eq!((a.points.len(), b.points.len()), (55, 45));
    a.check(false);
    b.check(true);
    let rational = elliptic_a::points();
    let mut fibres = vec![0; rational.len()];
    let mut kernel = 0;
    let mut recovered = 0;
    for p in 0..a.points.len() {
        let x = a.mul(3, a.tr(p));
        assert_eq!(x, a.mul(45, p));
        assert_eq!(a.pi[x], x);
        assert_eq!(a.mul(45, x), x);
        if a.pi[p] == p {
            assert_eq!(p, x);
            assert_eq!(a.tr(p) == p, p == 0);
        }
        let i = rational
            .iter()
            .position(|&r| elliptic_a::lift(F, r) == a.points[x])
            .unwrap();
        for q in 0..b.points.len() {
            assert_eq!(b.mul(45, q), 0);
            let c = a.add[p][a.mul(10, x)];
            assert_eq!(a.add[x][c], p);
            assert_eq!(a.mul(15, c), 0);
            assert_eq!(b.mul(15, q), 0);
            assert_eq!(x == 0, a.mul(15, p) == 0 && b.mul(15, q) == 0);
            kernel += usize::from(x == 0);
            fibres[i] += 1;
            recovered += 1;
        }
    }
    assert_eq!(fibres, [225; 11]);
    assert_eq!((kernel, recovered), (225, 2475));
    let data = serde_json::from_str(include_str!(
        "../../../research/cm19_complement_20261215/qualification/cli.stdout"
    ))
    .unwrap();
    let archive = super::parse_points(&data);
    let torsion: Vec<_> = (0..b.points.len()).filter(|&p| b.mul(3, p) == 0).collect();
    assert_eq!(torsion.len(), 9);
    assert!(torsion.iter().all(|&p| archive.contains(&b.points[p])));
    let mut losses = [0; 10];
    for &q in &torsion {
        for (i, loss) in losses.iter_mut().enumerate() {
            let (x, y) = if i == 9 {
                (q, 0)
            } else {
                (b.add[b.mul(i % 3, q)][b.mul(i / 3, b.pi[q])], q)
            };
            let w = b.add[b.pi[y]][b.mul(2, y)];
            if q != 0 && x == w && b.mul(3, y) == 0 {
                *loss += 1;
            }
        }
    }
    assert_eq!(losses, [0, 0, 0, 0, 0, 8, 0, 0, 0, 0]);
    println!(
        "{}",
        json!({"plus":a.points.len(),"minus":b.points.len(),"recovered":recovered,"kernel":kernel,"fibres":fibres,"losses":losses})
    );
}

impl Group {
    fn w(&self, p: usize) -> usize {
        self.add[self.pi[p]][self.mul(2, p)]
    }
    fn minus(&self, p: usize, q: usize) -> usize {
        let neg = self.points[q].map(|(x, y)| (x, F.neg(y)));
        self.add[p][self.points.iter().position(|&r| r == neg).unwrap()]
    }
    fn dual(&self, p: usize) -> usize {
        self.minus(p, self.w(p))
    }
    fn run(&self, word: &str, mut p: usize, mut q: usize) -> (usize, usize) {
        for bit in word.bytes() {
            (p, q) = match bit {
                b'0' => (self.minus(p, self.w(q)), self.mul(3, q)),
                b'1' => (self.mul(3, p), self.add[self.dual(p)][q]),
                _ => unreachable!(),
            };
        }
        (p, q)
    }
    fn coords(&self, i: usize) -> Option<[[u8; 2]; 2]> {
        self.points[i].map(|(x, y)| [x.0, y.0])
    }
    fn agreement(&self, plus: bool) -> usize {
        let mut count = 0;
        let mut shown = false;
        for i in 0..self.points.len() {
            for j in 0..self.points.len() {
                let a = self.run("01010", i, j);
                let b = self.run("10101", i, j);
                let x = self.add[self.mul(2, i)][self.w(j)];
                let y = self.minus(self.dual(i), self.mul(2, j));
                assert_eq!(self.minus(a.0, b.0), self.mul(11, x));
                assert_eq!(self.minus(a.1, b.1), self.mul(11, y));
                assert_eq!(self.add[self.mul(2, x)][self.w(y)], self.mul(9, i));
                assert_eq!(self.minus(self.dual(x), self.mul(2, y)), self.mul(9, j));
                if a == b {
                    count += 1;
                } else if plus && !shown {
                    assert!(self.pi[i] != i || self.pi[j] != j);
                    let pair = |(p, q)| [self.coords(p), self.coords(q)];
                    println!(
                        "{}",
                        json!({"input":pair((i,j)),"01010":pair(a),"10101":pair(b)})
                    );
                    shown = true;
                }
            }
        }
        if plus {
            assert!(shown);
        }
        count
    }
}

#[test]
fn cm19_agreement_locus() {
    let plus = Group::new(F.base(1)).agreement(true);
    let minus = Group::new(Z2).agreement(false);
    assert_eq!((plus, plus * minus), (121, 1089));
    // On E[11], use the companion of the characteristic polynomial.
    // The distinct eigenvalues give a cyclic basis here too.
    let mut fixed = [0u32; 60];
    let mut images = std::collections::BTreeSet::new();
    for x in 0..11i32 {
        for y in 0..11i32 {
            let (mut a, mut b) = (x, y);
            for count in &mut fixed {
                (a, b) = ((-7 * b).rem_euclid(11), (a - 3 * b).rem_euclid(11));
                *count += u32::from((a, b) == (x, y));
            }
            for u in 0..11i32 {
                for v in 0..11i32 {
                    let image = [
                        2 * x + 2 * u - 7 * v,
                        2 * y + u - v,
                        7 * y - x - 2 * u,
                        2 * y - x - 2 * v,
                    ]
                    .map(|k| k.rem_euclid(11));
                    assert!(images.insert(image));
                }
            }
        }
    }
    for (e, &n) in fixed.iter().enumerate() {
        assert_eq!(n, if (e + 1) % 10 == 0 { 121 } else { 11 });
    }
    assert_eq!(images.len(), 14641);
    println!(
        "{}",
        json!({"fixed_11":fixed.as_slice(),"plus":plus,"minus":minus,"quartic":plus*minus,"image_11":images.len()})
    );
}

// Compare independently propagated basis inputs to exact integer products.
fn apply_word(word: &str, mut z: i64, mut q: i64, modulus: i64) -> [i64; 2] {
    for step in word.bytes() {
        (z, q) = match step {
            b'0' => ((z - q).rem_euclid(modulus), 3 * q % modulus),
            b'1' => (3 * z % modulus, (5 * z + q) % modulus),
            _ => unreachable!(),
        }
    }
    [z, q]
}

#[test]
fn cm19_precision_boundary() {
    use std::collections::BTreeSet;
    let g = Group::new(Z2);
    let data = serde_json::from_str(include_str!(
        "../../../research/cm19_complement_20261215/qualification/cli.stdout"
    ))
    .unwrap();
    let torsion: Vec<_> = super::parse_points(&data)
        .iter()
        .map(|p| g.points.iter().position(|x| x == p).unwrap())
        .collect();
    for &p in &torsion {
        for &q in &torsion {
            assert_eq!(g.run("00", p, q), g.run("10", p, q));
        }
    }
    for m in 1..=9usize {
        let modulus = 3i64.pow(m as u32);
        let boundary = if m == 1 { 2 } else { 2 * m - 1 };
        let mut front = vec![([1i64, 0, 0, 1], String::new())];
        let mut counts = vec![];
        for n in 1..=boundary {
            let mut seen = BTreeSet::new();
            let mut next = Vec::with_capacity(2 * front.len());
            for ([a, b, c, d], path) in front {
                for (bit, product) in [
                    [a - c, b - d, 3 * c, 3 * d],
                    [3 * a, 3 * b, 5 * a + c, 5 * b + d],
                ]
                .into_iter()
                .enumerate()
                {
                    let word = format!("{path}{bit}");
                    let [x, z] = apply_word(&word, 1, 0, modulus);
                    let [y, t] = apply_word(&word, 0, 1, modulus);
                    let residue = product.map(|v| v.rem_euclid(modulus));
                    assert_eq!(residue, [x, y, z, t]);
                    seen.insert(residue);
                    next.push((product, word));
                }
            }
            assert_eq!(seen.len() == next.len(), n < boundary);
            counts.push(seen.len());
            front = next;
        }
        let prefix = "1".repeat(m.saturating_sub(2));
        let suffix = "0".repeat(m);
        let words = [format!("{prefix}0{suffix}"), format!("{prefix}1{suffix}")];
        let diff = if m == 1 {
            [1, -1, -5, 2]
        } else {
            [2, -1, -5, 2]
        };
        let find = |word: &str| front.iter().find(|(_, w)| w == word).unwrap().0;
        let a = find(&words[0]);
        let b = find(&words[1]);
        for i in 0..4 {
            assert_eq!(a[i] - b[i], modulus * diff[i]);
        }
        assert_ne!(
            a.map(|x| x.rem_euclid(3 * modulus)),
            b.map(|x| x.rem_euclid(3 * modulus))
        );
        println!(
            "{}",
            json!({"precision":m,"boundary":boundary,"words":words,"distinct":counts})
        );
    }
}

#[test]
fn cm19_boundary_pairs() {
    use std::collections::{BTreeMap, BTreeSet};
    for m in 1..=10u32 {
        let modulus = 3i64.pow(m);
        let length = if m == 1 { 2 } else { 2 * m - 1 };
        let action = |word: u32, precision: i64| {
            let mut mat = [1i64, 0, 0, 1];
            for j in (0..length).rev() {
                let [a, b, c, d] = mat;
                mat = if word & (1 << j) == 0 {
                    [a - c, b - d, 3 * c, 3 * d]
                } else {
                    [3 * a, 3 * b, 5 * a + c, 5 * b + d]
                }
                .map(|v| v.rem_euclid(precision));
            }
            mat
        };
        let mut groups = BTreeMap::new();
        for word in 0..1u32 << length {
            groups
                .entry(action(word, modulus))
                .or_insert_with(Vec::new)
                .push(word);
        }
        let mut observed = BTreeSet::new();
        for words in groups.values() {
            match words.as_slice() {
                [_] => {}
                [left, right] => {
                    observed.insert((*left, *right));
                }
                _ => panic!("unexpected multiplicity {words:?}"),
            }
        }
        let mut expected = BTreeSet::new();
        if m == 1 {
            expected.extend([(0, 2), (1, 3)]);
        } else {
            let k = m - 2;
            for p in 0..1u32 << k {
                let dual = (0..k).fold(0, |a, i| 2 * a + 1 - ((p >> i) & 1));
                for h in 0..4 {
                    let x = (p << (m + 1)) | (dual << 2) | h;
                    let y = x | (1 << m);
                    expected.insert((x, y));
                }
            }
        }
        assert_eq!(observed, expected);
        assert_eq!(observed.len(), 1 << m);
        let mut mutations = 0;
        for &(left, right) in &observed {
            assert_ne!(action(left, 3 * modulus), action(right, 3 * modulus));
            for i in 2..m {
                assert_ne!(
                    action(left ^ (1 << i), modulus),
                    action(right ^ (1 << i), modulus)
                );
                mutations += 1;
            }
        }
        println!(
            "{}",
            json!({"precision":m,"length":length,"pairs":observed.len(),"actions":groups.len(),"mutations":mutations})
        );
    }
}

#[test]
fn cm19_joint_boundary() {
    use std::collections::{BTreeMap, BTreeSet};
    // Multiply on the right, starting with the last letter.
    let matrix = |word: &str, modulus: i64| {
        word.bytes()
            .rev()
            .fold([1i64, 0, 0, 1], |[a, b, c, d], bit| {
                match bit {
                    b'0' => [a, 3 * b - a, c, 3 * d - c],
                    b'1' => [3 * a + 5 * b, b, 3 * c + 5 * d, d],
                    _ => unreachable!(),
                }
                .map(|x| x.rem_euclid(modulus))
            })
    };
    for m in 1..=8u32 {
        let power = 3i64.pow(m);
        let modulus = 11 * power;
        let k = m.saturating_sub(2);
        let n = (k + 5 + m) as usize;
        let mut seen = BTreeMap::new();
        let mut pairs = BTreeSet::new();
        let mut split = 0;
        for i in 0..1u32 << n {
            let word = format!("{i:0n$b}");
            let mat = matrix(&word, modulus);
            for r in [power, 11] {
                let [a, c] = apply_word(&word, 1, 0, r);
                let [b, d] = apply_word(&word, 0, 1, r);
                assert_eq!(mat.map(|x| x % r), [a, b, c, d]);
            }
            if let Some(j) = seen.insert(mat, i) {
                let other = format!("{j:0n$b}");
                assert_eq!(i % 2, j % 2);
                assert_ne!(
                    matrix(&word[..n - 1], modulus),
                    matrix(&other[..n - 1], modulus)
                );
                assert_ne!(matrix(&word, 3 * modulus), matrix(&other, 3 * modulus));
                let separates = matrix(&word, 121) != matrix(&other, 121);
                split += usize::from(separates);
                pairs.insert((j, i, separates));
            }
        }
        let mut expected = BTreeSet::new();
        for p in 0..1u32 << k {
            let dual = (0..k).fold(0, |a, i| 2 * a + 1 - ((p >> i) & 1));
            for h in 0..1u32 << m.min(2) {
                let insert = |block: u32| (((p << 5) | block) << m) | (dual << 2) | h;
                expected.insert((insert(0), insert(31), false));
                expected.insert((insert(10), insert(21), true));
            }
        }
        assert_eq!(pairs, expected);
        assert_eq!(split, 1 << m);
        println!(
            "{}",
            json!({"m":m,"length":n,"actions":seen.len(),"pairs":pairs.len(),"split_at_121":split})
        );
    }
}

#[test]
fn cm19_joint_kernel() {
    let plus = Group::new(F.base(1));
    let minus = Group::new(Z2);
    plus.check(false);
    minus.check(true);
    for m in 2..=4usize {
        let k = m - 2;
        let mut pairs = 0;
        for prefix in 0..1usize << k {
            let p = if k == 0 {
                String::new()
            } else {
                format!("{prefix:0k$b}")
            };
            let rev: String = p
                .bytes()
                .rev()
                .map(|e| if e == b'0' { '1' } else { '0' })
                .collect();
            for (left, right, c) in [("00000", "11111", 121i64), ("01010", "10101", -11)] {
                for (h, [a, b, d, e]) in [
                    ("00", [2, -1, -1, 2]),
                    ("01", [1, -1, 0, -1]),
                    ("10", [1, 0, -1, -1]),
                    ("11", [-2, -1, -1, -2]),
                ] {
                    assert_eq!(a * e - 5 * b * d, -1);
                    let x = format!("{p}{left}{rev}{h}");
                    let y = format!("{p}{right}{rev}{h}");
                    let scalar = c * 3i64.pow(m as u32);
                    for (g, count) in [(&plus, 121), (&minus, 81)] {
                        let n = g.points.len();
                        let mul = |v: i64, t| g.mul(v.rem_euclid(n as i64) as usize, t);
                        let mut hits = 0;
                        for i in 0..n {
                            for j in 0..n {
                                let u = g.run(&x, i, j);
                                let v = g.run(&y, i, j);
                                let r = g.add[mul(a, i)][mul(b, g.w(j))];
                                let s = g.add[mul(d, g.dual(i))][mul(e, j)];
                                assert_eq!(
                                    (g.minus(u.0, v.0), g.minus(u.1, v.1)),
                                    (mul(scalar, r), mul(scalar, s))
                                );
                                assert_eq!(u == v, mul(scalar, i) == 0 && mul(scalar, j) == 0);
                                hits += usize::from(u == v);
                            }
                        }
                        assert_eq!(hits, count);
                    }
                    pairs += 1;
                }
            }
        }
        assert_eq!(pairs, 1 << (m + 1));
        println!(
            "{}",
            json!({"precision":m,"pairs":pairs,"inputs_per_pair":[plus.points.len().pow(2),minus.points.len().pow(2)],"agreements_per_pair":[121,81]})
        );
    }
}

#[test]
fn cm19_one_letter() {
    let groups = [Group::new(F.base(1)), Group::new(Z2)];
    for (l, r, c) in [("00000", "11111", 121i64), ("01010", "10101", -11)] {
        for (h, a, e) in [("0", 1, 2), ("1", -2, -1)] {
            let left = format!("{l}{h}");
            let right = format!("{r}{h}");
            assert_eq!(a * e - 5, -3);
            for g in &groups {
                let n = g.points.len();
                let mul = |x: i64, i| g.mul(x.rem_euclid(n as i64) as usize, i);
                for i in 0..n {
                    for j in 0..n {
                        let u = g.run(&left, i, j);
                        let v = g.run(&right, i, j);
                        let x = g.minus(mul(a, i), g.w(j));
                        let y = g.minus(mul(e, j), g.dual(i));
                        assert_eq!(
                            (g.minus(u.0, v.0), g.minus(u.1, v.1)),
                            (mul(3 * c, x), mul(3 * c, y))
                        );
                        assert_eq!((x, y) == (0, 0), i == g.w(j) && mul(3, j) == 0);
                    }
                }
            }
            let mut hits = 0;
            for i in 0..9 {
                for j in 0..9 {
                    let equal = apply_word(&left, i, j, 9) == apply_word(&right, i, j, 9);
                    assert_eq!(equal, i % 3 == j % 3);
                    hits += usize::from(equal);
                }
            }
            assert_eq!(hits, 27);
            println!(
                "{}",
                json!({"left":left,"right":right,"scalar_pairs":hits,"geometric_pairs":hits*hits})
            );
        }
    }
}
