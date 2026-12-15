//! Exact toy-field controls for the auxiliary-torus product-dimension audit.
//!
//! This example is intentionally standalone and uses only `std`, so the
//! evidence can be replayed with `rustc --test` as well as through Cargo.
//! It is not an attack on a standard curve.

use std::fmt;

#[inline]
fn addm(a: u64, b: u64, p: u64) -> u64 {
    let (s, carry) = a.overflowing_add(b);
    if carry || s >= p {
        s.wrapping_sub(p)
    } else {
        s
    }
}

#[inline]
fn subm(a: u64, b: u64, p: u64) -> u64 {
    if a >= b {
        a - b
    } else {
        a.wrapping_sub(b).wrapping_add(p)
    }
}

#[inline]
fn mulm(a: u64, b: u64, p: u64) -> u64 {
    ((a as u128 * b as u128) % p as u128) as u64
}

fn powm(mut a: u64, mut e: u128, p: u64) -> u64 {
    let mut r = 1 % p;
    a %= p;
    while e > 0 {
        if e & 1 == 1 {
            r = mulm(r, a, p);
        }
        a = mulm(a, a, p);
        e >>= 1;
    }
    r
}

fn invm(a: u64, p: u64) -> u64 {
    assert!(!a.is_multiple_of(p), "zero has no inverse");
    powm(a, (p - 2) as u128, p)
}

/// Dense polynomial over F_p, coefficients in ascending degree order.
type Poly = Vec<u64>;

fn trim(mut a: Poly) -> Poly {
    while a.last() == Some(&0) {
        a.pop();
    }
    a
}

fn psub(a: &[u64], b: &[u64], p: u64) -> Poly {
    let mut out = vec![0; a.len().max(b.len())];
    for (i, c) in out.iter_mut().enumerate() {
        *c = subm(
            a.get(i).copied().unwrap_or(0),
            b.get(i).copied().unwrap_or(0),
            p,
        );
    }
    trim(out)
}

fn pscale(c: u64, a: &[u64], p: u64) -> Poly {
    trim(a.iter().map(|&x| mulm(c, x, p)).collect())
}

fn pmul(a: &[u64], b: &[u64], p: u64) -> Poly {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            out[i + j] = addm(out[i + j], mulm(x, y, p), p);
        }
    }
    trim(out)
}

fn pdivrem(a: &[u64], b: &[u64], p: u64) -> (Poly, Poly) {
    assert!(!b.is_empty(), "division by zero polynomial");
    if a.len() < b.len() {
        return (Vec::new(), a.to_vec());
    }
    let db = b.len() - 1;
    let inv_lc = invm(*b.last().unwrap(), p);
    let mut r = a.to_vec();
    let mut q = vec![0; a.len() - db];
    for i in (0..q.len()).rev() {
        let c = mulm(r[i + db], inv_lc, p);
        q[i] = c;
        for (j, &bj) in b.iter().enumerate() {
            r[i + j] = subm(r[i + j], mulm(c, bj, p), p);
        }
    }
    r.truncate(db);
    (trim(q), trim(r))
}

fn prem(a: &[u64], b: &[u64], p: u64) -> Poly {
    pdivrem(a, b, p).1
}

fn pmonic(a: &[u64], p: u64) -> Poly {
    match a.last() {
        None => Vec::new(),
        Some(&lc) => pscale(invm(lc, p), a, p),
    }
}

fn pgcd(a: &[u64], b: &[u64], p: u64) -> Poly {
    let (mut u, mut v) = (trim(a.to_vec()), trim(b.to_vec()));
    while !v.is_empty() {
        let r = prem(&u, &v, p);
        u = v;
        v = r;
    }
    pmonic(&u, p)
}

fn peval(a: &[u64], x: u64, p: u64) -> u64 {
    a.iter()
        .rev()
        .fold(0, |acc, &c| addm(mulm(acc, x, p), c, p))
}

fn chebyshev_scalar(n: u64, u: u64, p: u64) -> u64 {
    if n == 0 {
        return 1;
    }
    let (mut a, mut b) = (1, u % p);
    for _ in 1..n {
        let next = subm(mulm(2, mulm(u, b, p), p), a, p);
        a = b;
        b = next;
    }
    b
}

fn torus_coordinates(p: u64, n: u64) -> Vec<u64> {
    let out: Vec<u64> = (0..p).filter(|&u| chebyshev_scalar(n, u, p) == 1).collect();
    assert_eq!(
        out.len() as u64,
        n / 2 + 1,
        "unexpected torus coordinate count"
    );
    out
}

/// S3(x1,x2,w) as [constant, linear, quadratic] coefficients in w.
fn s3_in_w(x1: u64, x2: u64, a: u64, b: u64, p: u64) -> [u64; 3] {
    let x1x2 = mulm(x1, x2, p);
    let sum = addm(x1, x2, p);
    let diff = subm(x1, x2, p);
    let a2 = mulm(diff, diff, p);
    let inner = addm(mulm(sum, addm(x1x2, a, p), p), mulm(2, b, p), p);
    let a1 = subm(0, mulm(2, inner, p), p);
    let part = subm(x1x2, a, p);
    let a0 = subm(mulm(part, part, p), mulm(4, mulm(b, sum, p), p), p);
    [a0, a1, a2]
}

#[cfg(test)]
fn s3_eval(x1: u64, x2: u64, x3: u64, a: u64, b: u64, p: u64) -> u64 {
    peval(&s3_in_w(x1, x2, a, b, p), x3, p)
}

/// S4(x1,x2,x3,t), ascending in t, from the quadratic-resultant formula.
fn s4_in_t(x1: u64, x2: u64, x3: u64, a: u64, b: u64, p: u64) -> Poly {
    let [a0, a1, a2] = s3_in_w(x1, x2, a, b, p);
    let b2 = vec![mulm(x3, x3, p), subm(0, mulm(2, x3, p), p), 1];
    let b1 = vec![
        subm(0, mulm(2, addm(mulm(a, x3, p), mulm(2, b, p), p), p), p),
        subm(0, mulm(2, addm(mulm(x3, x3, p), a, p), p), p),
        subm(0, mulm(2, x3, p), p),
    ];
    let b0 = vec![
        subm(mulm(a, a, p), mulm(4, mulm(b, x3, p), p), p),
        subm(0, addm(mulm(2, mulm(a, x3, p), p), mulm(4, b, p), p), p),
        mulm(x3, x3, p),
    ];
    let scale = |c: u64, f: &[u64]| pscale(c, f, p);
    let ap = psub(&scale(a2, &b0), &scale(a0, &b2), p);
    let bp = psub(&scale(a2, &b1), &scale(a1, &b2), p);
    let cp = psub(&scale(a1, &b0), &scale(a0, &b1), p);
    psub(&pmul(&ap, &ap, p), &pmul(&bp, &cp, p), p)
}

fn chebyshev_tower_mod(n: u64, f: &[u64], p: u64) -> Poly {
    assert!(n > 0 && n.is_power_of_two());
    let mut r = prem(&[0, 1], f, p);
    for _ in 0..n.trailing_zeros() {
        r = prem(&pmul(&r, &r, p), f, p);
        r = pscale(2, &r, p);
        if r.is_empty() {
            r.push(0);
        }
        r[0] = subm(r[0], 1, p);
        r = prem(&r, f, p);
    }
    r
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Point {
    x: u64,
    y: u64,
}

fn point_add(p1: Option<Point>, p2: Option<Point>, a: u64, p: u64) -> Option<Point> {
    let (p1, p2) = match (p1, p2) {
        (None, q) => return q,
        (q, None) => return q,
        (Some(u), Some(v)) => (u, v),
    };
    if p1.x == p2.x && addm(p1.y, p2.y, p) == 0 {
        return None;
    }
    let slope = if p1 == p2 {
        mulm(
            addm(mulm(3, mulm(p1.x, p1.x, p), p), a, p),
            invm(mulm(2, p1.y, p), p),
            p,
        )
    } else {
        mulm(subm(p2.y, p1.y, p), invm(subm(p2.x, p1.x, p), p), p)
    };
    let x3 = subm(subm(mulm(slope, slope, p), p1.x, p), p2.x, p);
    let y3 = subm(mulm(slope, subm(p1.x, x3, p), p), p1.y, p);
    Some(Point { x: x3, y: y3 })
}

fn toy_factor_base(p: u64, a: u64, b: u64, grid: &[u64]) -> Vec<Point> {
    let mut out = Vec::new();
    for &x in grid {
        let rhs = addm(addm(mulm(mulm(x, x, p), x, p), mulm(a, x, p), p), b, p);
        if let Some(y) = (0..p).find(|&y| mulm(y, y, p) == rhs) {
            out.push(Point { x, y });
        }
    }
    out
}

fn inverse_table(limit: usize, p: u64) -> Vec<u64> {
    let mut inv = vec![0, 1];
    for i in 2..=limit {
        let v = (p - (p / i as u64) * inv[p as usize % i] % p) % p;
        inv.push(v);
    }
    inv
}

/// Interpolate at x=0,...,D and return ascending power coefficients.
fn interpolate_consecutive(values: &[u64], p: u64) -> Poly {
    let d = values.len() - 1;
    assert!(d < p as usize);
    let mut c = values.to_vec();
    let inv = inverse_table(d, p);
    for (order, &inverse) in inv.iter().enumerate().take(d + 1).skip(1) {
        for i in (order..=d).rev() {
            c[i] = mulm(subm(c[i], c[i - 1], p), inverse, p);
        }
    }
    let mut result = vec![c[d]];
    for j in (0..d).rev() {
        let mut new = vec![0; result.len() + 1];
        for (k, &value) in result.iter().enumerate() {
            new[k] = subm(new[k], mulm(j as u64, value, p), p);
            new[k + 1] = addm(new[k + 1], value, p);
        }
        new[0] = addm(new[0], c[j], p);
        result = new;
    }
    trim(result)
}

#[derive(Clone, Debug)]
struct RootEnumReport {
    target: u64,
    leaves: usize,
    squarings: u32,
    all_match: bool,
    relations: usize,
    constructed_found: Option<bool>,
}

#[allow(clippy::too_many_arguments)]
fn validate_root_enum(
    p: u64,
    n: u64,
    a: u64,
    b: u64,
    target: u64,
    grid: &[u64],
    base: &[Point],
    expected: Option<[u64; 3]>,
) -> RootEnumReport {
    let valid_x: Vec<u64> = base.iter().map(|point| point.x).collect();
    let mut relations = Vec::new();
    let mut leaves = 0;
    for &u1 in &valid_x {
        for &u2 in &valid_x {
            leaves += 1;
            // S4 is symmetric, so S4(u1,u2,target,u3) is obtained by
            // evaluating the X4-polynomial at X3=target.
            let f = trim(s4_in_t(u1, u2, target, a, b, p));
            let fast_roots = if f.is_empty() {
                grid.to_vec()
            } else {
                let mut reduced = chebyshev_tower_mod(n, &f, p);
                if reduced.is_empty() {
                    reduced.push(0);
                }
                reduced[0] = subm(reduced[0], 1, p);
                let gcd = pgcd(&f, &reduced, p);
                grid.iter()
                    .copied()
                    .filter(|&u| peval(&gcd, u, p) == 0)
                    .collect::<Vec<_>>()
            };
            let direct_roots: Vec<u64> = grid
                .iter()
                .copied()
                .filter(|&u| peval(&f, u, p) == 0)
                .collect();
            assert_eq!(
                fast_roots, direct_roots,
                "root mismatch at ({u1},{u2},{target})"
            );
            for u3 in fast_roots {
                if valid_x.contains(&u3) {
                    relations.push([u1, u2, u3]);
                }
            }
        }
    }
    let constructed_found = expected.map(|triple| relations.contains(&triple));
    if let Some(triple) = expected {
        assert!(relations.contains(&triple));
    }
    RootEnumReport {
        target,
        leaves,
        squarings: n.trailing_zeros(),
        all_match: true,
        relations: relations.len(),
        constructed_found,
    }
}

#[derive(Clone, Debug)]
struct CaseReport {
    p: u64,
    n: u64,
    h: usize,
    factor_base: usize,
    degree_bound: usize,
    measured_degree: usize,
    nonzero: usize,
    validations: usize,
    control_target: Option<u64>,
    root_enum: RootEnumReport,
}

impl fmt::Display for CaseReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "p={} N={} h={} B={} degree={}/{} nonzero={}/{} density={:.4}% fresh={} enum_target={} leaves={} squarings={} roots_match={} relations={} control={:?} relation_found={:?}",
            self.p,
            self.n,
            self.h,
            self.factor_base,
            self.measured_degree,
            self.degree_bound,
            self.nonzero,
            self.measured_degree + 1,
            100.0 * self.nonzero as f64 / (self.measured_degree + 1) as f64,
            self.validations,
            self.root_enum.target,
            self.root_enum.leaves,
            self.root_enum.squarings,
            self.root_enum.all_match,
            self.root_enum.relations,
            self.control_target,
            self.root_enum.constructed_found,
        )
    }
}

fn direct_norm(polynomials: &[Poly], x: u64, p: u64) -> u64 {
    polynomials
        .iter()
        .fold(1, |acc, f| mulm(acc, peval(f, x, p), p))
}

fn run_case(p: u64, n: u64, a: u64, b: u64) -> CaseReport {
    let grid = torus_coordinates(p, n);
    let h = grid.len();
    let degree_bound = 4 * h * h * h;
    assert!(degree_bound < p as usize);
    let mut polynomials = Vec::with_capacity(h * h * h);
    for &u1 in &grid {
        for &u2 in &grid {
            for &u3 in &grid {
                polynomials.push(s4_in_t(u1, u2, u3, a, b, p));
            }
        }
    }
    let values: Vec<u64> = (0..=degree_bound)
        .map(|t| direct_norm(&polynomials, t as u64, p))
        .collect();
    let norm = interpolate_consecutive(&values, p);
    assert_eq!(norm.len() - 1, degree_bound);

    // Deterministic fresh targets, outside the interpolation set.  These are
    // fixed lists rather than runtime-random samples.
    let fresh: Vec<u64> = ((degree_bound as u64 + 1)..p).take(5).collect();
    for &target in &fresh {
        assert_eq!(
            peval(&norm, target, p),
            direct_norm(&polynomials, target, p)
        );
    }

    let base = toy_factor_base(p, a, b, &grid);
    let mut expected = None;
    let mut control_target = None;
    let mut enum_target = 0;
    if base.len() >= 3 {
        let r = point_add(
            point_add(Some(base[0]), Some(base[1]), a, p),
            Some(base[2]),
            a,
            p,
        );
        if let Some(r) = r {
            let target = r.x;
            enum_target = target;
            control_target = Some(target);
            let triple = [base[0].x, base[1].x, base[2].x];
            expected = Some(triple);
            let s4 = s4_in_t(triple[0], triple[1], triple[2], a, b, p);
            assert_eq!(peval(&s4, target, p), 0);
            assert_eq!(direct_norm(&polynomials, target, p), 0);
            assert_eq!(peval(&norm, target, p), 0);
        }
    }
    let root_enum = validate_root_enum(p, n, a, b, enum_target, &grid, &base, expected);
    let nonzero = norm.iter().filter(|&&c| c != 0).count();
    CaseReport {
        p,
        n,
        h,
        factor_base: base.len(),
        degree_bound,
        measured_degree: norm.len() - 1,
        nonzero,
        validations: fresh.len(),
        control_target,
        root_enum,
    }
}

/// Minimal little-endian big integer supporting the public prime formulas.
#[derive(Clone, Debug)]
struct BigBits {
    limbs: Vec<u64>,
}

impl BigBits {
    fn pow2(bit: usize) -> Self {
        let mut limbs = vec![0; bit / 64 + 1];
        limbs[bit / 64] = 1u64 << (bit % 64);
        Self { limbs }
    }
    fn normalize(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
    }
    fn add_pow2(&mut self, bit: usize) {
        let mut i = bit / 64;
        if self.limbs.len() <= i {
            self.limbs.resize(i + 1, 0);
        }
        let mut carry = 1u64 << (bit % 64);
        while carry != 0 {
            let (v, c) = self.limbs[i].overflowing_add(carry);
            self.limbs[i] = v;
            carry = if c { 1 } else { 0 };
            i += 1;
            if i == self.limbs.len() && carry != 0 {
                self.limbs.push(0);
            }
        }
    }
    fn sub_pow2(&mut self, bit: usize) {
        let mut i = bit / 64;
        let mut borrow = 1u64 << (bit % 64);
        loop {
            let (v, b) = self.limbs[i].overflowing_sub(borrow);
            self.limbs[i] = v;
            if !b {
                break;
            }
            borrow = 1;
            i += 1;
        }
        self.normalize();
    }
    fn sub_small(&mut self, value: u64) {
        let mut borrow = value;
        let mut i = 0;
        loop {
            let (v, b) = self.limbs[i].overflowing_sub(borrow);
            self.limbs[i] = v;
            if !b {
                break;
            }
            borrow = 1;
            i += 1;
        }
        self.normalize();
    }
    fn add_small(&mut self, value: u64) {
        if self.limbs.is_empty() {
            self.limbs.push(0);
        }
        let (v, mut carry) = self.limbs[0].overflowing_add(value);
        self.limbs[0] = v;
        let mut i = 1;
        while carry {
            if i == self.limbs.len() {
                self.limbs.push(0);
            }
            let (v, c) = self.limbs[i].overflowing_add(1);
            self.limbs[i] = v;
            carry = c;
            i += 1;
        }
    }
    fn trailing_zeros(&self) -> u32 {
        for (i, &limb) in self.limbs.iter().enumerate() {
            if limb != 0 {
                return (64 * i) as u32 + limb.trailing_zeros();
            }
        }
        0
    }
}

fn standard_prime(name: &str) -> BigBits {
    let mut p = match name {
        "P-224" => {
            let mut x = BigBits::pow2(224);
            x.sub_pow2(96);
            x.add_small(1);
            x
        }
        "P-256" => {
            let mut x = BigBits::pow2(256);
            x.sub_pow2(224);
            x.add_pow2(192);
            x.add_pow2(96);
            x.sub_small(1);
            x
        }
        "P-384" => {
            let mut x = BigBits::pow2(384);
            x.sub_pow2(128);
            x.sub_pow2(96);
            x.add_pow2(32);
            x.sub_small(1);
            x
        }
        "P-521" => {
            let mut x = BigBits::pow2(521);
            x.sub_small(1);
            x
        }
        "secp256k1" => {
            let mut x = BigBits::pow2(256);
            x.sub_pow2(32);
            x.sub_small(977);
            x
        }
        "Curve25519" => {
            let mut x = BigBits::pow2(255);
            x.sub_small(19);
            x
        }
        _ => panic!("unknown curve"),
    };
    p.add_small(1);
    p
}

fn v2_p_plus_1(name: &str) -> u32 {
    standard_prime(name).trailing_zeros()
}

fn reports() -> Vec<CaseReport> {
    vec![
        run_case(139, 4, 1, 1),
        run_case(503, 8, 1, 1),
        run_case(2927, 16, 1, 1),
    ]
}

#[cfg(not(test))]
fn main() {
    for report in reports() {
        println!("{report}");
    }
    for name in [
        "P-224",
        "P-256",
        "P-384",
        "P-521",
        "secp256k1",
        "Curve25519",
    ] {
        println!("{name}: v2(p+1)={}", v2_p_plus_1(name));
    }
    println!(
        "P-256 Pollard log2 group operations: {:.6}",
        128.0 + 0.5 * (std::f64::consts::PI / 2.0).log2()
    );
    println!(
        "P-256 ideal-negation log2 group operations: {:.6}",
        128.0 + 0.5 * (std::f64::consts::PI / 4.0).log2()
    );
    println!("m=5,B=n^(1/6): log2(B)={:.3}, log2(N)={:.3}, log2(attempts)={:.3}, log2(leaves/attempt)={:.3}, total leaf log2=256.000", 256.0 / 6.0, 2.0 + 256.0 / 6.0, 256.0 - 4.0 * 256.0 / 6.0, 4.0 * 256.0 / 6.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolation_matches_a_known_polynomial() {
        let p = 101;
        let f = vec![5, 4, 3]; // 5 + 4x + 3x^2
        let values: Vec<u64> = (0..5).map(|x| peval(&f, x, p)).collect();
        assert_eq!(interpolate_consecutive(&values, p), f);
    }

    #[test]
    fn leading_coefficient_identity_for_s4() {
        let p = 503;
        for &(x1, x2, x3) in &[(1, 2, 3), (7, 11, 13), (100, 150, 200)] {
            let s4 = s4_in_t(x1, x2, x3, 1, 1, p);
            let expected = mulm(
                s3_eval(x1, x2, x3, 1, 1, p),
                s3_eval(x1, x2, x3, 1, 1, p),
                p,
            );
            assert_eq!(s4[4], expected);
        }
    }

    #[test]
    fn frozen_norm_measurements_match() {
        let got = reports();
        let expected = [
            (139, 4, 3, 1, 108, 93, 1),
            (503, 8, 5, 3, 500, 472, 9),
            (2927, 16, 9, 5, 2916, 2865, 25),
        ];
        assert_eq!(got.len(), expected.len());
        for (case, &(p, n, h, base, degree, nonzero, leaves)) in got.iter().zip(expected.iter()) {
            assert_eq!((case.p, case.n, case.h, case.factor_base), (p, n, h, base));
            assert_eq!(case.degree_bound, degree);
            assert_eq!(case.measured_degree, degree);
            assert_eq!(case.nonzero, nonzero);
            assert_eq!(case.root_enum.leaves, leaves);
            assert!(case.root_enum.all_match);
        }
        assert_eq!(got[0].control_target, None);
        assert_eq!(got[1].control_target, Some(400));
        assert_eq!(got[2].control_target, Some(2849));
        assert_eq!(got[1].root_enum.constructed_found, Some(true));
        assert_eq!(got[2].root_enum.constructed_found, Some(true));
        assert_eq!(got[0].root_enum.relations, 1);
        assert_eq!(got[1].root_enum.relations, 6);
        assert_eq!(got[2].root_enum.relations, 6);
    }

    #[test]
    fn deterministic_rerun_is_identical() {
        let first = reports();
        let second = reports();
        for (a, b) in first.iter().zip(second.iter()) {
            assert_eq!(a.to_string(), b.to_string());
        }
    }

    #[test]
    fn standard_curve_two_adic_table_matches_public_prime_formulas() {
        let expected = [
            ("P-224", 1),
            ("P-256", 96),
            ("P-384", 32),
            ("P-521", 521),
            ("secp256k1", 4),
            ("Curve25519", 1),
        ];
        for &(name, v2) in &expected {
            assert_eq!(v2_p_plus_1(name), v2, "{name}");
        }
    }

    #[test]
    fn p256_extrapolation_arithmetic_matches_the_note() {
        let log2_n: f64 = 256.0;
        let log2_b = log2_n / 6.0;
        assert!((log2_b - 42.666_666_666_7).abs() < 1e-9);
        assert!(2.0 + log2_b < 96.0);
        assert!((log2_n - 4.0 * log2_b + 4.0 * log2_b - 256.0).abs() < 1e-12);
        let log2_pollard = 128.0 + 0.5 * (std::f64::consts::PI / 2.0).log2();
        assert!((log2_pollard - 128.325_748_064_568_2).abs() < 1e-9);
        let bytes_tib = 2f64.powf(log2_b + 5.0 - 40.0);
        assert!((bytes_tib - 203.187_334_651_929_2).abs() < 1e-9);
    }
}
