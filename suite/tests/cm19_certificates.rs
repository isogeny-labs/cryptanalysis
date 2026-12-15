//! Independent replay from the saved input list. Only the final comparison
//! reads the observed witnesses. Reuse the suite's small field primitives.
#[path = "../src/cryptanalysis/cm19/field49_a.rs"]
mod field49_a;
#[path = "../src/cryptanalysis/cm19/field_d.rs"]
mod raw_field;

// Keep the accounting local to this test. Expand the two compound
// operations in the pinned field_d.rs, without counting them twice.
mod field_d {
    use super::raw_field;
    use std::cell::Cell;
    thread_local! {
        static COUNTS: Cell<[u64;3]> = const { Cell::new([0;3]) };
    }
    pub fn counts() -> [u64; 3] {
        COUNTS.get()
    }
    pub fn reset() {
        COUNTS.set([0; 3]);
    }
    fn charge(a: u64, m: u64, i: u64) {
        let [x, y, z] = counts();
        COUNTS.set([x + a, y + m, z + i]);
    }
    pub fn add(a: u8, b: u8) -> u8 {
        charge(1, 0, 0);
        raw_field::add(a, b)
    }
    pub fn mul(a: u8, b: u8) -> u8 {
        charge(0, 1, 0);
        raw_field::mul(a, b)
    }
    pub fn sub(a: u8, b: u8) -> u8 {
        charge(1, 1, 0);
        raw_field::sub(a, b)
    }
    pub fn inv(a: u8) -> u8 {
        charge(0, 5, 1);
        raw_field::inv(a)
    }
}
use field49_a::{BASE as F, K};
use field_d::{inv, mul, sub};
use serde_json::Value;

type Point = Option<(K, K)>; // (x,y/z)
type Cubic = [K; 4];
type Row = [u8; 9];
const ZERO: K = K([0, 0]);
const Z2: K = K([2, 1]);

fn phi(a: K) -> K {
    F.mul(F.pow(Z2, 3), F.conjugate(a))
}

fn product(a: Cubic, b: Cubic) -> [K; 7] {
    let mut c = [ZERO; 7];
    for (j, x) in a.into_iter().enumerate() {
        for (k, y) in b.into_iter().enumerate() {
            c[j + k] = F.add(c[j + k], F.mul(x, y));
        }
    }
    c
}

// Descending monic division, returning the three low coefficients.
fn rem(mut a: [K; 7], u: Cubic) -> [K; 3] {
    for j in (3..7).rev() {
        for k in 0..3 {
            a[j - 3 + k] = F.sub(a[j - 3 + k], F.mul(a[j], u[k]));
        }
    }
    [a[0], a[1], a[2]]
}

struct Fibre {
    u: Cubic,
    rows: [Row; 6],
}
fn fibre(point: Point, n: [u8; 4], d: [u8; 4], r: [u8; 4]) -> Fibre {
    let den = d.map(|x| F.base(x));
    let raw = point.map_or(den, |(x, _)| {
        std::array::from_fn(|j| F.sub(F.base(n[j]), F.scale(x, d[j])))
    });
    let scale = F.inv(raw[3]);
    let u = raw.map(|x| F.mul(x, scale));
    let mut rows = [[0; 9]; 6];
    for col in 0..=8 {
        let a = if col == 8 {
            let y = point.map_or(ZERO, |(_, y)| y);
            product(den, den).map(|x| F.mul(y, x))
        } else {
            let mut v = [ZERO; 4];
            v[col / 2].0[col % 2] = 1;
            product(v, r.map(|x| F.base(x)))
        };
        for (j, k) in rem(a, u).into_iter().enumerate() {
            rows[2 * j][col] = k.0[0];
            rows[2 * j + 1][col] = k.0[1];
        }
    }
    Fibre { u, rows }
}

fn solve(a: &Fibre, b: &Fibre) -> Option<Cubic> {
    assert_ne!(a.u, b.u);
    let mut m = [[0; 9]; 12];
    m[..6].copy_from_slice(&a.rows);
    m[6..].copy_from_slice(&b.rows);
    for j in 0..8 {
        let p = (j..12).find(|&i| m[i][j] != 0).expect("rank eight");
        m.swap(j, p);
        let scale = inv(m[j][j]);
        m[j] = m[j].map(|v| mul(v, scale));
        let pivot = m[j];
        for row in &mut m[j + 1..] {
            let factor = row[j];
            for (x, y) in row.iter_mut().zip(pivot) {
                *x = sub(*x, mul(factor, y));
            }
        }
    }
    if m[8..].iter().any(|row| row[8] != 0) {
        return None;
    }
    let mut x = [0; 8];
    for i in (0..8).rev() {
        x[i] = (i + 1..8).fold(m[i][8], |s, j| sub(s, mul(m[i][j], x[j])));
    }
    Some(std::array::from_fn(|i| K([x[2 * i], x[2 * i + 1]])))
}

fn norm(a: &Fibre, b: &Fibre, v: Cubic, factor: K) -> bool {
    let h = [1, 0, 0, 0, 2, 0, 6];
    let lhs = product(v, v).map(|x| F.mul(x, factor));
    let rhs = product(a.u, b.u);
    let scale = F.sub(lhs[6], F.base(6));
    scale != ZERO && (0..7).all(|j| F.sub(lhs[j], F.base(h[j])) == F.mul(scale, rhs[j]))
}

#[test]
fn cm19_certificates_from_frobenius_orbits() {
    F.validate();
    let data: Value = serde_json::from_str(include_str!(
        "../../research/cm19_complement_20261215/qualification/cli.stdout"
    ))
    .unwrap();
    let points = parse_points(&data);
    let next = permutation(&points);
    let mut records = [None; 81];
    let mut orbits = 0;
    let mut nonzero = 0;
    for index in 0..81 {
        if records[index].is_some() {
            continue;
        }
        orbits += 1;
        let (mut i, mut j) = (index % 9, index / 9);
        let a = fibre(points[i], [3, 1, 5, 1], [1, 4, 1, 6], [2, 1, 0, 2]);
        let b = fibre(points[j], [5, 0, 0, 6], [1, 3, 1, 1], [1, 6, 1, 2]);
        let mut v = solve(&a, &b).filter(|&x| norm(&a, &b, x, Z2));
        if let Some(w) = v.filter(|_| index != 0) {
            nonzero += 1;
            assert!(!norm(&a, &b, w, F.base(1)));
            assert_ne!(w.map(phi), w.map(|x| F.conjugate(x)));
            let mut changed = w;
            changed[0] = F.add(changed[0], F.base(1));
            assert!(!norm(&a, &b, changed, Z2));
        }
        let initial = v;
        for _ in 0..if index == 0 { 1 } else { 4 } {
            assert!(records[9 * j + i].replace(v).is_none());
            (i, j) = (next[i], next[j]);
            v = v.map(|w| w.map(phi));
        }
        assert_eq!((9 * j + i, v), (index, initial));
    }
    assert_eq!((orbits, nonzero), (21, 2));
    check_records(&data, records);
    println!("21 systems, 2 nonzero witness orbits, 81 records matched");
}

fn parse_points(data: &Value) -> Vec<Point> {
    let points: Vec<Point> = data["kernel"]["points"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            let raw: Option<[[u8; 4]; 2]> = serde_json::from_value(p.clone()).unwrap();
            raw.map(|[[a, b, c, d], [e, f, g, h]]| {
                assert_eq!([c, d, e, f], [0; 4]);
                let x = K([a, b]);
                let y = K([g, h]);
                assert_eq!(
                    F.mul(Z2, F.mul(y, y)),
                    F.add(F.pow(x, 3), F.add(F.scale(x, 2), F.base(6)))
                );
                assert_eq!(phi(phi(y)), F.neg(y));
                (x, y)
            })
        })
        .collect();
    assert_eq!(points.len(), 9);
    assert_eq!(points[0], None);
    points
}
fn permutation(points: &[Point]) -> Vec<usize> {
    let next: Vec<_> = points
        .iter()
        .map(|p| {
            let image = p.map(|(x, y)| (F.conjugate(x), phi(y)));
            points.iter().position(|&q| q == image).unwrap()
        })
        .collect();
    next
}

type Table = [Option<Option<Cubic>>; 81];
fn check_records(data: &Value, records: Table) {
    let pairs = data["kernel"]["pairs"].as_array().unwrap();
    assert_eq!(pairs.len(), 81);
    for (index, record) in records.into_iter().enumerate() {
        let digits = record.unwrap().map(|w| w.map(|K([x, y])| [0, 0, x, y]));
        assert_eq!(
            pairs[index],
            serde_json::json!([index % 9, index / 9, digits])
        );
    }
}
fn table(data: &Value, orbit: bool) -> (Table, [u64; 3], [u64; 3], usize) {
    field_d::reset();
    let points = parse_points(data);
    let left: Vec<_> = points
        .iter()
        .map(|&p| fibre(p, [3, 1, 5, 1], [1, 4, 1, 6], [2, 1, 0, 2]))
        .collect();
    let right: Vec<_> = points
        .iter()
        .map(|&q| fibre(q, [5, 0, 0, 6], [1, 3, 1, 1], [1, 6, 1, 2]))
        .collect();
    let setup = field_d::counts();
    let next = orbit.then(|| permutation(&points));
    let mut records = [None; 81];
    let mut systems = 0;
    for index in 0..81 {
        if records[index].is_some() {
            continue;
        }
        systems += 1;
        let (mut i, mut j) = (index % 9, index / 9);
        let (a, b) = (&left[i], &right[j]);
        let mut v = solve(a, b).filter(|&x| norm(a, b, x, Z2));
        if let Some(step) = &next {
            let initial = v;
            for _ in 0..if index == 0 { 1 } else { 4 } {
                assert!(records[9 * j + i].replace(v).is_none());
                (i, j) = (step[i], step[j]);
                v = v.map(|w| w.map(phi));
            }
            assert_eq!((9 * j + i, v), (index, initial));
        } else {
            records[index] = Some(v);
        }
    }
    let total = field_d::counts();
    check_records(data, records);
    (records, setup, total, systems)
}

#[test]
fn cm19_paired_counts() {
    field_d::reset();
    assert_eq!(field_d::add(6, 2), 1);
    assert_eq!(sub(2, 4), 5);
    assert_eq!(mul(5, 6), 2);
    assert_eq!(inv(2), 4);
    assert_eq!(field_d::counts(), [2, 7, 1]);
    let data: Value = serde_json::from_str(include_str!(
        "../../research/cm19_complement_20261215/qualification/cli.stdout"
    ))
    .unwrap();
    let reference = table(&data, false);
    let reduced = table(&data, true);
    let repeat = table(&data, false);
    assert_eq!(reference, repeat);
    assert_eq!(reference.0, reduced.0);
    assert_eq!(reference.1, reduced.1);
    assert_eq!((reference.3, reduced.3), (81, 21));
    for (arm, (_, setup, total, systems)) in ["exhaustive", "orbit", "repeat"]
        .into_iter()
        .zip([reference, reduced, repeat])
    {
        println!(
            "{}",
            serde_json::json!({"arm":arm,"systems":systems,"units":["add","mul","inv_included"],"setup":setup,"total":total})
        );
    }
}

#[path = "../src/cryptanalysis/cm19/poly_d.rs"]
mod poly_d;
#[path = "cm19/symbolic.rs"]
mod symbolic;

#[path = "../src/cryptanalysis/cm19/divisor_a.rs"]
mod divisor_a;
#[path = "../src/cryptanalysis/cm19/elliptic_a.rs"]
mod elliptic_a;
#[path = "cm19/mixed.rs"]
mod mixed;

#[path = "cm19/lines.rs"]
mod lines;

#[path = "cm19/trace.rs"]
mod trace;

#[path = "cm19/eleven.rs"]
mod eleven;
