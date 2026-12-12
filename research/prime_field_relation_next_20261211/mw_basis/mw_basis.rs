//! LANE9B-MW-BASIS-20261211: exact deterministic toy function-field arithmetic.
//! No target scalar is read or embedded. All output is producer-side unverified.

use std::collections::BTreeSet;
use std::env;
use std::fmt::Write as _;
use std::fs;

const P: i64 = 43;
const R: i64 = 31;

fn modp(x: i64) -> i64 {
    x.rem_euclid(P)
}

fn gcd_i64(mut a: i64, mut b: i64) -> i64 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    if a == 0 { 1 } else { a }
}

fn inv_mod(a: i64, modulus: i64) -> Option<i64> {
    let a = a.rem_euclid(modulus);
    if a == 0 {
        return None;
    }
    let (mut t, mut new_t) = (0i64, 1i64);
    let (mut r, mut new_r) = (modulus, a);
    while new_r != 0 {
        let q = r / new_r;
        (t, new_t) = (new_t, t - q * new_t);
        (r, new_r) = (new_r, r - q * new_r);
    }
    if r != 1 {
        None
    } else {
        Some(t.rem_euclid(modulus))
    }
}

fn sqrt_fp(a: i64) -> Option<i64> {
    let a = modp(a);
    (0..P).find(|&x| modp(x * x) == a)
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Poly(Vec<i64>);

impl Poly {
    fn new(mut c: Vec<i64>) -> Self {
        for x in &mut c {
            *x = modp(*x);
        }
        while c.last() == Some(&0) {
            c.pop();
        }
        Self(c)
    }

    fn zero() -> Self {
        Self(vec![])
    }

    fn one() -> Self {
        Self::constant(1)
    }

    fn constant(c: i64) -> Self {
        Self::new(vec![c])
    }

    fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    fn degree(&self) -> Option<usize> {
        self.0.len().checked_sub(1)
    }

    fn coeff(&self, i: usize) -> i64 {
        self.0.get(i).copied().unwrap_or(0)
    }

    fn leading(&self) -> i64 {
        self.0.last().copied().unwrap_or(0)
    }

    fn trailing_order(&self) -> Option<usize> {
        if self.is_zero() {
            None
        } else {
            Some(self.0.iter().take_while(|&&c| c == 0).count())
        }
    }

    fn add(&self, other: &Self) -> Self {
        let n = self.0.len().max(other.0.len());
        Self::new((0..n).map(|i| self.coeff(i) + other.coeff(i)).collect())
    }

    fn neg(&self) -> Self {
        Self::new(self.0.iter().map(|&c| -c).collect())
    }

    fn sub(&self, other: &Self) -> Self {
        self.add(&other.neg())
    }

    fn scale(&self, c: i64) -> Self {
        Self::new(self.0.iter().map(|&a| a * c).collect())
    }

    fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        let mut out = vec![0i64; self.0.len() + other.0.len() - 1];
        for (i, &a) in self.0.iter().enumerate() {
            for (j, &b) in other.0.iter().enumerate() {
                out[i + j] = modp(out[i + j] + a * b);
            }
        }
        Self::new(out)
    }

    fn pow(&self, mut e: u32) -> Self {
        let mut base = self.clone();
        let mut out = Self::one();
        while e != 0 {
            if e & 1 == 1 {
                out = out.mul(&base);
            }
            e >>= 1;
            if e != 0 {
                base = base.mul(&base);
            }
        }
        out
    }

    fn div_rem(&self, denominator: &Self) -> Result<(Self, Self), String> {
        if denominator.is_zero() {
            return Err("polynomial division by zero".into());
        }
        let mut q = vec![0i64; self.0.len()];
        let mut rem = self.clone();
        let ddeg = denominator.degree().unwrap();
        let dinv = inv_mod(denominator.leading(), P).unwrap();
        while !rem.is_zero() && rem.degree().unwrap() >= ddeg {
            let shift = rem.degree().unwrap() - ddeg;
            let c = modp(rem.leading() * dinv);
            q[shift] = c;
            let mut sub = vec![0i64; shift];
            sub.extend(denominator.0.iter().map(|&x| modp(x * c)));
            rem = rem.sub(&Self::new(sub));
        }
        Ok((Self::new(q), rem))
    }

    fn div_exact(&self, denominator: &Self) -> Result<Self, String> {
        let (q, r) = self.div_rem(denominator)?;
        if r.is_zero() {
            Ok(q)
        } else {
            Err(format!("inexact polynomial division: {:?}", r.0))
        }
    }

    fn gcd(&self, other: &Self) -> Self {
        let mut a = self.clone();
        let mut b = other.clone();
        while !b.is_zero() {
            let r = a.div_rem(&b).unwrap().1;
            a = b;
            b = r;
        }
        if a.is_zero() {
            a
        } else {
            a.scale(inv_mod(a.leading(), P).unwrap())
        }
    }

    fn derivative(&self) -> Self {
        Self::new(
            (1..self.0.len())
                .map(|i| (i as i64) * self.0[i])
                .collect(),
        )
    }

    fn eval(&self, x: i64) -> i64 {
        self.0
            .iter()
            .rev()
            .fold(0, |acc, &c| modp(acc * x + c))
    }

    fn monic(&self) -> Result<(i64, Self), String> {
        if self.is_zero() {
            return Err("zero polynomial has no monic normalization".into());
        }
        let lead = self.leading();
        Ok((lead, self.scale(inv_mod(lead, P).unwrap())))
    }

    /// Return the leading scalar and monic squarefree factors with multiplicities.
    fn squarefree_factors(&self) -> Result<(i64, Vec<(Self, u32)>), String> {
        if self.is_zero() {
            return Err("squarefree factorization of zero".into());
        }
        let (scale, f) = self.monic()?;
        if f.degree() == Some(0) {
            return Ok((scale, vec![]));
        }
        let df = f.derivative();
        if df.is_zero() {
            return Err("unexpected p-th-power polynomial in degree <= 6".into());
        }
        let mut c = f.gcd(&df);
        let mut w = f.div_exact(&c)?;
        let mut i = 1u32;
        let mut factors = Vec::new();
        while w.degree() != Some(0) {
            let y = w.gcd(&c);
            let fac = w.div_exact(&y)?;
            if fac.degree() != Some(0) {
                factors.push((fac, i));
            }
            c = c.div_exact(&y)?;
            w = y;
            i += 1;
            if i > 20 {
                return Err("squarefree loop did not terminate".into());
            }
        }
        if c.degree() != Some(0) {
            return Err("unhandled p-th-power residue".into());
        }
        let mut reconstruction = Self::constant(scale);
        for (fac, multiplicity) in &factors {
            reconstruction = reconstruction.mul(&fac.pow(*multiplicity));
        }
        if reconstruction != *self {
            return Err("squarefree reconstruction mismatch".into());
        }
        Ok((scale, factors))
    }

    fn square_root(&self) -> Result<Option<Self>, String> {
        if self.is_zero() {
            return Ok(Some(Self::zero()));
        }
        if self.degree() == Some(0) {
            return Ok(sqrt_fp(self.leading()).map(Self::constant));
        }
        let (scale, factors) = self.squarefree_factors()?;
        let Some(scale_root) = sqrt_fp(scale) else {
            return Ok(None);
        };
        if factors.iter().any(|(_, m)| m % 2 != 0) {
            return Ok(None);
        }
        let mut root = Self::constant(scale_root);
        for (fac, multiplicity) in factors {
            root = root.mul(&fac.pow(multiplicity / 2));
        }
        if root.mul(&root) == *self {
            Ok(Some(root))
        } else {
            Err("square-root reconstruction mismatch".into())
        }
    }

    fn json(&self) -> String {
        format!(
            "[{}]",
            self.0.iter().map(i64::to_string).collect::<Vec<_>>().join(",")
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Rat {
    n: Poly,
    d: Poly,
}

impl Rat {
    fn new(n: Poly, d: Poly) -> Result<Self, String> {
        if d.is_zero() {
            return Err("zero rational-function denominator".into());
        }
        if n.is_zero() {
            return Ok(Self { n: Poly::zero(), d: Poly::one() });
        }
        let g = n.gcd(&d);
        let mut n = n.div_exact(&g)?;
        let mut d = d.div_exact(&g)?;
        let lead = d.leading();
        let inv = inv_mod(lead, P).unwrap();
        n = n.scale(inv);
        d = d.scale(inv);
        Ok(Self { n, d })
    }

    fn poly(p: Poly) -> Self {
        Self { n: p, d: Poly::one() }
    }

    fn constant(c: i64) -> Self {
        Self::poly(Poly::constant(c))
    }

    fn is_zero(&self) -> bool {
        self.n.is_zero()
    }

    fn add(&self, other: &Self) -> Result<Self, String> {
        Self::new(
            self.n.mul(&other.d).add(&other.n.mul(&self.d)),
            self.d.mul(&other.d),
        )
    }

    fn neg(&self) -> Self {
        Self { n: self.n.neg(), d: self.d.clone() }
    }

    fn sub(&self, other: &Self) -> Result<Self, String> {
        self.add(&other.neg())
    }

    fn mul(&self, other: &Self) -> Result<Self, String> {
        Self::new(self.n.mul(&other.n), self.d.mul(&other.d))
    }

    fn div(&self, other: &Self) -> Result<Self, String> {
        if other.is_zero() {
            return Err("rational-function division by zero".into());
        }
        Self::new(self.n.mul(&other.d), self.d.mul(&other.n))
    }

    fn eval_zero(&self) -> Result<i64, String> {
        let d = self.d.eval(0);
        if d == 0 {
            Err("section has a pole at u=0".into())
        } else {
            Ok(modp(self.n.eval(0) * inv_mod(d, P).unwrap()))
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Point {
    Infinity,
    Affine(Rat, Rat),
}

impl Point {
    fn from_poly(x: Poly, y: Poly) -> Self {
        Self::Affine(Rat::poly(x), Rat::poly(y))
    }

    fn neg(&self) -> Self {
        match self {
            Self::Infinity => Self::Infinity,
            Self::Affine(x, y) => Self::Affine(x.clone(), y.neg()),
        }
    }
}

fn curve_a() -> Poly {
    Poly::new(vec![0, 10, 4])
}

fn curve_b() -> Poly {
    Poly::new(vec![7, 4, 36])
}

fn on_curve(point: &Point) -> Result<bool, String> {
    match point {
        Point::Infinity => Ok(true),
        Point::Affine(x, y) => {
            let rhs = x
                .mul(x)?
                .mul(x)?
                .add(&Rat::poly(curve_a()).mul(x)?)?
                .add(&Rat::poly(curve_b()))?;
            Ok(y.mul(y)? == rhs)
        }
    }
}

fn add_points(p: &Point, q: &Point) -> Result<Point, String> {
    match (p, q) {
        (Point::Infinity, _) => Ok(q.clone()),
        (_, Point::Infinity) => Ok(p.clone()),
        (Point::Affine(x1, y1), Point::Affine(x2, y2)) => {
            let lambda = if x1 == x2 {
                if y1.add(y2)?.is_zero() {
                    return Ok(Point::Infinity);
                }
                if y1 != y2 {
                    return Err("equal x coordinates without equal/opposite y".into());
                }
                let numerator = Rat::constant(3).mul(x1)?.mul(x1)?.add(&Rat::poly(curve_a()))?;
                let denominator = Rat::constant(2).mul(y1)?;
                numerator.div(&denominator)?
            } else {
                y2.sub(y1)?.div(&x2.sub(x1)?)?
            };
            let x3 = lambda.mul(&lambda)?.sub(x1)?.sub(x2)?;
            let y3 = lambda.mul(&x1.sub(&x3)?)?.sub(y1)?;
            Ok(Point::Affine(x3, y3))
        }
    }
}

fn mul_point(p: &Point, scalar: i64) -> Result<Point, String> {
    if scalar == 0 {
        return Ok(Point::Infinity);
    }
    let (mut n, base) = if scalar < 0 {
        (scalar.unsigned_abs(), p.neg())
    } else {
        (scalar as u64, p.clone())
    };
    let mut out = Point::Infinity;
    let mut addend = base;
    while n != 0 {
        if n & 1 == 1 {
            out = add_points(&out, &addend)?;
        }
        n >>= 1;
        if n != 0 {
            addend = add_points(&addend, &addend)?;
        }
    }
    Ok(out)
}

fn linear_combination(sections: &[Point], coefficients: &[i64]) -> Result<Point, String> {
    let mut out = Point::Infinity;
    for (p, &c) in sections.iter().zip(coefficients) {
        out = add_points(&out, &mul_point(p, c)?)?;
    }
    Ok(out)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Frac {
    n: i64,
    d: i64,
}

impl Frac {
    fn new(n: i64, d: i64) -> Self {
        assert!(d != 0);
        if n == 0 {
            return Self { n: 0, d: 1 };
        }
        let sign = if d < 0 { -1 } else { 1 };
        let g = gcd_i64(n, d);
        Self { n: sign * n / g, d: sign * d / g }
    }

    fn int(n: i64) -> Self {
        Self::new(n, 1)
    }

    fn add(self, other: Self) -> Self {
        Self::new(self.n * other.d + other.n * self.d, self.d * other.d)
    }

    fn sub(self, other: Self) -> Self {
        self.add(Self::new(-other.n, other.d))
    }

    fn mul(self, other: Self) -> Self {
        Self::new(self.n * other.n, self.d * other.d)
    }

    fn div(self, other: Self) -> Option<Self> {
        if other.n == 0 {
            None
        } else {
            Some(Self::new(self.n * other.d, self.d * other.n))
        }
    }

    fn is_zero(self) -> bool {
        self.n == 0
    }

    fn json(self) -> String {
        if self.d == 1 {
            format!("{}", self.n)
        } else {
            format!("\"{}/{}\"", self.n, self.d)
        }
    }
}

#[derive(Clone, Debug)]
struct HeightData {
    height: Frac,
    po_finite: i64,
    po_infinity: i64,
    infinity_identity: bool,
}

fn height_data(point: &Point) -> Result<HeightData, String> {
    let Point::Affine(x, y) = point else {
        return Err("zero section has no height-data request".into());
    };
    let mut po_finite = 0i64;
    if x.d.degree() != Some(0) {
        let (_, factors) = x.d.squarefree_factors()?;
        for (factor, multiplicity) in factors {
            if factor.degree() == Some(0) {
                continue;
            }
            if multiplicity % 2 != 0 {
                return Err("odd pole order for x at a finite place".into());
            }
            po_finite += (factor.degree().unwrap() as i64) * i64::from(multiplicity / 2);
        }
    }
    let ord_x = if x.is_zero() {
        None
    } else {
        Some(2 + x.d.degree().unwrap() as i64 - x.n.degree().unwrap() as i64)
    };
    let ord_y = if y.is_zero() {
        None
    } else {
        Some(3 + y.d.degree().unwrap() as i64 - y.n.degree().unwrap() as i64)
    };
    let (po_infinity, infinity_identity) = if let Some(ox) = ord_x.filter(|&ox| ox < 0) {
        if (-ox) % 2 != 0 {
            return Err("odd infinity pole order for x".into());
        }
        ((-ox) / 2, true)
    } else {
        if ord_y.is_some_and(|oy| oy < 0) {
            return Err("mismatched infinity poles".into());
        }
        let x0 = match ord_x {
            None => 0,
            Some(ox) if ox > 0 => 0,
            Some(_) => modp(x.n.leading() * inv_mod(x.d.leading(), P).unwrap()),
        };
        let y0 = match ord_y {
            None => 0,
            Some(oy) if oy > 0 => 0,
            Some(_) => modp(y.n.leading() * inv_mod(y.d.leading(), P).unwrap()),
        };
        if ord_x.is_none() && ord_y.is_none() {
            return Err("zero x and y cannot lie on this curve".into());
        }
        (0, x0 != 0 || y0 != 0)
    };
    let correction = if infinity_identity { 0 } else { 1 };
    Ok(HeightData {
        height: Frac::int(2 + 2 * (po_finite + po_infinity) - correction),
        po_finite,
        po_infinity,
        infinity_identity,
    })
}

fn pair_height(p: &Point, q: &Point) -> Result<Frac, String> {
    let hp = height_data(p)?.height;
    let hq = height_data(q)?.height;
    let sum = add_points(p, q)?;
    if sum == Point::Infinity {
        return hp.add(hq).div(Frac::int(2)).map(|x| x.sub(hp).sub(hq)).ok_or_else(|| "polarization division".into());
    }
    let hs = height_data(&sum)?.height;
    hs.sub(hp).sub(hq).div(Frac::int(2)).ok_or_else(|| "polarization division".into())
}

fn matrix_rank(mut a: Vec<Vec<Frac>>) -> usize {
    if a.is_empty() {
        return 0;
    }
    let cols = a[0].len();
    let mut row = 0;
    for col in 0..cols {
        let Some(pivot) = (row..a.len()).find(|&r| !a[r][col].is_zero()) else {
            continue;
        };
        a.swap(row, pivot);
        let inv = Frac::int(1).div(a[row][col]).unwrap();
        for c in col..cols {
            a[row][c] = a[row][c].mul(inv);
        }
        for r in 0..a.len() {
            if r == row || a[r][col].is_zero() {
                continue;
            }
            let factor = a[r][col];
            for c in col..cols {
                a[r][c] = a[r][c].sub(factor.mul(a[row][c]));
            }
        }
        row += 1;
        if row == a.len() {
            break;
        }
    }
    row
}

fn matrix_det(mut a: Vec<Vec<Frac>>) -> Frac {
    let n = a.len();
    if n == 0 {
        return Frac::int(1);
    }
    let mut det = Frac::int(1);
    for col in 0..n {
        let Some(pivot) = (col..n).find(|&r| !a[r][col].is_zero()) else {
            return Frac::int(0);
        };
        if pivot != col {
            a.swap(col, pivot);
            det = det.mul(Frac::int(-1));
        }
        let pivot_value = a[col][col];
        det = det.mul(pivot_value);
        for r in col + 1..n {
            let factor = a[r][col].div(pivot_value).unwrap();
            for c in col + 1..n {
                a[r][c] = a[r][c].sub(factor.mul(a[col][c]));
            }
        }
    }
    det
}

fn matrix_solve(a: &[Vec<Frac>], b: &[Frac]) -> Option<Vec<Frac>> {
    let n = a.len();
    let mut m: Vec<Vec<Frac>> = a
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let mut r = row.clone();
            r.push(b[i]);
            r
        })
        .collect();
    for col in 0..n {
        let pivot = (col..n).find(|&r| !m[r][col].is_zero())?;
        m.swap(col, pivot);
        let inv = Frac::int(1).div(m[col][col])?;
        for c in col..=n {
            m[col][c] = m[col][c].mul(inv);
        }
        for r in 0..n {
            if r == col {
                continue;
            }
            let factor = m[r][col];
            for c in col..=n {
                m[r][c] = m[r][c].sub(factor.mul(m[col][c]));
            }
        }
    }
    Some(m.into_iter().map(|row| row[n]).collect())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FPoint {
    x: i64,
    y: i64,
}

fn specialize(point: &Point) -> Result<Option<FPoint>, String> {
    match point {
        Point::Infinity => Ok(None),
        Point::Affine(x, y) => Ok(Some(FPoint { x: x.eval_zero()?, y: y.eval_zero()? })),
    }
}

fn f_add(p: Option<FPoint>, q: Option<FPoint>) -> Option<FPoint> {
    match (p, q) {
        (None, _) => q,
        (_, None) => p,
        (Some(a), Some(b)) => {
            if a.x == b.x {
                if modp(a.y + b.y) == 0 {
                    return None;
                }
                let lambda = modp(3 * a.x * a.x * inv_mod(2 * a.y, P).unwrap());
                let x = modp(lambda * lambda - 2 * a.x);
                let y = modp(lambda * (a.x - x) - a.y);
                Some(FPoint { x, y })
            } else {
                let lambda = modp((b.y - a.y) * inv_mod(b.x - a.x, P).unwrap());
                let x = modp(lambda * lambda - a.x - b.x);
                let y = modp(lambda * (a.x - x) - a.y);
                Some(FPoint { x, y })
            }
        }
    }
}

fn f_mul(p: Option<FPoint>, scalar: i64) -> Option<FPoint> {
    if scalar == 0 {
        return None;
    }
    let p = if scalar < 0 {
        p.map(|q| FPoint { x: q.x, y: -q.y })
    } else {
        p
    };
    let mut n = scalar.unsigned_abs();
    let mut out = None;
    let mut addend = p;
    while n != 0 {
        if n & 1 == 1 {
            out = f_add(out, addend);
        }
        n >>= 1;
        if n != 0 {
            addend = f_add(addend, addend);
        }
    }
    out
}

fn modular_rank(mut a: Vec<Vec<i64>>) -> usize {
    if a.is_empty() {
        return 0;
    }
    let cols = a[0].len();
    let mut row = 0;
    for col in 0..cols {
        let Some(pivot) = (row..a.len()).find(|&r| a[r][col].rem_euclid(R) != 0) else {
            continue;
        };
        a.swap(row, pivot);
        let inv = inv_mod(a[row][col], R).unwrap();
        for c in col..cols {
            a[row][c] = (a[row][c] * inv).rem_euclid(R);
        }
        for r in 0..a.len() {
            if r == row {
                continue;
            }
            let factor = a[r][col].rem_euclid(R);
            for c in col..cols {
                a[r][c] = (a[r][c] - factor * a[row][c]).rem_euclid(R);
            }
        }
        row += 1;
        if row == a.len() {
            break;
        }
    }
    row
}

fn recover_scalar(rows: &[Vec<i64>], aux_count: usize, s_index: usize, t_index: usize) -> Option<i64> {
    let mut m: Vec<Vec<i64>> = rows
        .iter()
        .map(|coefficients| {
            let mut row = Vec::new();
            for (i, &c) in coefficients.iter().enumerate() {
                if i != s_index && i != t_index {
                    row.push(c.rem_euclid(R));
                }
            }
            row.push(coefficients[t_index].rem_euclid(R));
            row.push((-coefficients[s_index]).rem_euclid(R));
            row
        })
        .collect();
    let mut pivot_row = 0;
    for col in 0..aux_count {
        let Some(pivot) = (pivot_row..m.len()).find(|&r| m[r][col] != 0) else {
            continue;
        };
        m.swap(pivot_row, pivot);
        let inv = inv_mod(m[pivot_row][col], R).unwrap();
        for c in col..aux_count + 2 {
            m[pivot_row][c] = (m[pivot_row][c] * inv).rem_euclid(R);
        }
        for r in 0..m.len() {
            if r == pivot_row {
                continue;
            }
            let factor = m[r][col];
            for c in col..aux_count + 2 {
                m[r][c] = (m[r][c] - factor * m[pivot_row][c]).rem_euclid(R);
            }
        }
        pivot_row += 1;
    }
    for row in &m {
        if row[..aux_count].iter().all(|&x| x == 0) && row[aux_count] != 0 {
            return Some((row[aux_count + 1] * inv_mod(row[aux_count], R).unwrap()).rem_euclid(R));
        }
    }
    None
}

fn canonical_relation(coefficients: &[i64]) -> Vec<i64> {
    let sign = coefficients.iter().find(|&&c| c != 0).copied().unwrap_or(1).signum();
    coefficients.iter().map(|&c| c * sign).collect()
}

fn main() -> Result<(), String> {
    let output = env::args().nth(1).unwrap_or_else(|| "results.json".into());
    let a = curve_a();
    let b = curve_b();
    let discriminant = a
        .pow(3)
        .scale(4)
        .add(&b.pow(2).scale(27))
        .scale(-16);
    let (disc_scale, disc_factors) = discriminant.squarefree_factors()?;
    let disc_squarefree = disc_factors.iter().all(|(_, m)| *m == 1);
    let disc_degree = discriminant.degree().unwrap();

    let a_inf = Poly::new(vec![0, 0, 4, 10]);
    let b_inf = Poly::new(vec![0, 0, 0, 0, 36, 4, 7]);
    let c4_inf = a_inf.scale(-48);
    let c6_inf = b_inf.scale(-864);
    let disc_inf = a_inf.pow(3).scale(4).add(&b_inf.pow(2).scale(27)).scale(-16);
    let infinity_orders = (
        c4_inf.trailing_order().unwrap(),
        c6_inf.trailing_order().unwrap(),
        disc_inf.trailing_order().unwrap(),
    );
    let infinity_i0star = infinity_orders == (2, 4, 6);
    let fibre_certificate = disc_degree == 6 && disc_squarefree && infinity_i0star;

    let mut sections = Vec::new();
    let mut square_x_count = 0usize;
    let mut zero_f_count = 0usize;
    for a0 in 0..P {
        for a1 in 0..P {
            for a2 in 0..P {
                let x = Poly::new(vec![a0, a1, a2]);
                let f = x.pow(3).add(&a.mul(&x)).add(&b);
                if f.is_zero() {
                    zero_f_count += 1;
                }
                if let Some(y) = f.square_root()? {
                    square_x_count += 1;
                    let point = Point::from_poly(x.clone(), y.clone());
                    if !on_curve(&point)? {
                        return Err("enumerated section is not on curve".into());
                    }
                    sections.push(point.clone());
                    if !y.is_zero() {
                        sections.push(point.neg());
                    }
                }
            }
        }
    }
    let s = Point::from_poly(Poly::new(vec![2]), Poly::new(vec![12, 1]));
    let t = Point::from_poly(Poly::new(vec![34]), Poly::new(vec![40]));
    let s_index = sections.iter().position(|p| *p == s).ok_or("S missing")?;
    let t_index = sections.iter().position(|p| *p == t).ok_or("T missing")?;

    let heights: Vec<Frac> = sections.iter().map(|p| height_data(p).unwrap().height).collect();
    let height_one = heights.iter().filter(|&&h| h == Frac::int(1)).count();
    let height_two = heights.iter().filter(|&&h| h == Frac::int(2)).count();
    let other_heights = heights.len() - height_one - height_two;

    let n = sections.len();
    let mut gram = vec![vec![Frac::int(0); n]; n];
    for i in 0..n {
        gram[i][i] = heights[i];
        for j in i + 1..n {
            let value = pair_height(&sections[i], &sections[j])?;
            gram[i][j] = value;
            gram[j][i] = value;
        }
    }

    let mut order = vec![s_index, t_index];
    let mut rest: Vec<usize> = (0..n).filter(|&i| i != s_index && i != t_index).collect();
    rest.sort_by_key(|&i| (heights[i].n * 2 / heights[i].d, i));
    order.extend(rest);
    let mut basis = Vec::new();
    for i in order {
        let trial: Vec<usize> = basis.iter().copied().chain([i]).collect();
        let g: Vec<Vec<Frac>> = trial.iter().map(|&r| trial.iter().map(|&c| gram[r][c]).collect()).collect();
        if matrix_rank(g) == trial.len() {
            basis.push(i);
        }
    }
    let basis_gram: Vec<Vec<Frac>> = basis.iter().map(|&r| basis.iter().map(|&c| gram[r][c]).collect()).collect();
    let basis_rank = matrix_rank(basis_gram.clone());
    let basis_det = matrix_det(basis_gram.clone());

    let mut basis_coordinates = Vec::new();
    let mut all_integral = true;
    let mut all_coordinate_replays = true;
    let mut max_coefficient = 0i64;
    let mut max_l2_squared = 0i64;
    for i in 0..n {
        let rhs: Vec<Frac> = basis.iter().map(|&j| gram[j][i]).collect();
        let coords = matrix_solve(&basis_gram, &rhs).ok_or("singular basis Gram")?;
        let integral = coords.iter().all(|c| c.d == 1);
        all_integral &= integral;
        if integral {
            let integer_coords: Vec<i64> = coords.iter().map(|c| c.n).collect();
            max_coefficient = max_coefficient.max(integer_coords.iter().map(|c| c.abs()).max().unwrap_or(0));
            max_l2_squared = max_l2_squared.max(integer_coords.iter().map(|c| c * c).sum());
            let mut relation = vec![0i64; n];
            for (&b, &c) in basis.iter().zip(&integer_coords) {
                relation[b] = -c;
            }
            relation[i] += 1;
            if linear_combination(&sections, &relation)? != Point::Infinity {
                all_coordinate_replays = false;
            }
        }
        basis_coordinates.push(coords);
    }

    let mut height_scaling_controls = true;
    for &i in basis.iter().chain([s_index, t_index].iter()) {
        let h = heights[i];
        for k in 1..=6i64 {
            let multiple = mul_point(&sections[i], k)?;
            if multiple == Point::Infinity || height_data(&multiple)?.height != h.mul(Frac::int(k * k)) {
                height_scaling_controls = false;
            }
        }
    }

    let basis_certified = fibre_certificate
        && basis_rank == 4
        && basis_det == Frac::new(1, 4)
        && all_integral
        && all_coordinate_replays
        && height_scaling_controls
        && other_heights == 0;

    let mut relations: Vec<Vec<i64>> = Vec::new();
    let mut relation_keys = BTreeSet::new();
    if all_integral && all_coordinate_replays {
        for i in 0..n {
            if basis.contains(&i) {
                continue;
            }
            let mut relation = vec![0i64; n];
            for (&b, c) in basis.iter().zip(&basis_coordinates[i]) {
                relation[b] = -c.n;
            }
            relation[i] = 1;
            let key = canonical_relation(&relation);
            if relation_keys.insert(key) {
                relations.push(relation);
            }
        }
    }
    let basis_relation_count = relations.len();

    // Independent support-<=3, coefficient-+-1 controls, up to overall sign.
    for i in 0..n {
        for j in i + 1..n {
            for sign_j in [-1i64, 1i64] {
                let mut relation = vec![0i64; n];
                relation[i] = 1;
                relation[j] = sign_j;
                if linear_combination(&sections, &relation)? == Point::Infinity {
                    let key = canonical_relation(&relation);
                    if relation_keys.insert(key) {
                        relations.push(relation);
                    }
                }
            }
        }
    }
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                for sign_j in [-1i64, 1i64] {
                    for sign_k in [-1i64, 1i64] {
                        let mut relation = vec![0i64; n];
                        relation[i] = 1;
                        relation[j] = sign_j;
                        relation[k] = sign_k;
                        if linear_combination(&sections, &relation)? == Point::Infinity {
                            let key = canonical_relation(&relation);
                            if relation_keys.insert(key) {
                                relations.push(relation);
                            }
                        }
                    }
                }
            }
        }
    }

    let specialized: Vec<Option<FPoint>> = sections.iter().map(specialize).collect::<Result<_, _>>()?;
    let mut global_relation_replays = true;
    let mut specialized_relation_replays = true;
    for relation in &relations {
        if linear_combination(&sections, relation)? != Point::Infinity {
            global_relation_replays = false;
        }
        let mut sum = None;
        for (p, &c) in specialized.iter().zip(relation) {
            sum = f_add(sum, f_mul(*p, c));
        }
        if sum.is_some() {
            specialized_relation_replays = false;
        }
    }

    let aux_columns: Vec<usize> = (0..n).filter(|&i| i != s_index && i != t_index).collect();
    let aux_matrix: Vec<Vec<i64>> = relations
        .iter()
        .map(|row| aux_columns.iter().map(|&i| row[i].rem_euclid(R)).collect())
        .collect();
    let augmented: Vec<Vec<i64>> = relations
        .iter()
        .map(|row| {
            let mut r: Vec<i64> = aux_columns.iter().map(|&i| row[i].rem_euclid(R)).collect();
            r.push(row[t_index].rem_euclid(R));
            r
        })
        .collect();
    let aux_rank = modular_rank(aux_matrix.clone());
    let augmented_rank = modular_rank(augmented);
    let independent_target = augmented_rank > aux_rank;
    let target_bearing_rows = relations.iter().filter(|row| row[t_index].rem_euclid(R) != 0).count();
    let target_free_rows = relations.len() - target_bearing_rows;
    let target_free_aux: Vec<Vec<i64>> = relations.iter().filter(|row| row[t_index].rem_euclid(R) == 0).map(|row| aux_columns.iter().map(|&i| row[i].rem_euclid(R)).collect()).collect();
    let target_free_aug: Vec<Vec<i64>> = target_free_aux.iter().map(|row| { let mut r = row.clone(); r.push(0); r }).collect();
    let negative_control_ok = modular_rank(target_free_aux) == modular_rank(target_free_aug);

    let mut positive_control = aux_matrix.clone();
    positive_control.push(vec![0; aux_columns.len()]);
    let positive_rank = modular_rank(positive_control);
    let mut positive_aug = aux_matrix.clone();
    for row in &mut positive_aug {
        row.push(0);
    }
    positive_aug.push({
        let mut row = vec![0; aux_columns.len()];
        row.push(1);
        row
    });
    let positive_augmented_rank = modular_rank(positive_aug);
    let positive_control_ok = positive_augmented_rank == positive_rank + 1;

    let recovered = if independent_target {
        recover_scalar(&relations, aux_columns.len(), s_index, t_index)
    } else {
        None
    };
    let g = Some(FPoint { x: 2, y: 12 });
    let q = Some(FPoint { x: 34, y: 40 });
    let recovery_verified = recovered.map(|d| f_mul(g, d) == q).unwrap_or(false);
    let mutated_s = Point::from_poly(Poly::new(vec![2]), Poly::new(vec![13, 1]));
    let interpolation_control = on_curve(&s)?
        && on_curve(&t)?
        && !on_curve(&mutated_s)?
        && specialize(&s)? == g
        && specialize(&t)? == q;
    let subgroup_control = f_mul(g, R).is_none()
        && f_mul(q, R).is_none()
        && (1..R).all(|k| f_mul(g, k).is_some());

    let mutation_control = if let Some(relation) = relations.iter().find(|row| row.iter().any(|&c| c != 0)) {
        let mut mutated = relation.clone();
        let i = mutated.iter().position(|&c| c != 0).unwrap();
        mutated[i] += 1;
        let global_bad = linear_combination(&sections, &mutated)? != Point::Infinity;
        let mut sum = None;
        for (p, &c) in specialized.iter().zip(&mutated) {
            sum = f_add(sum, f_mul(*p, c));
        }
        global_bad || sum.is_some()
    } else {
        false
    };

    let disc_factor_json = disc_factors.iter().map(|(f, m)| format!("{{\"coefficients\":{},\"multiplicity\":{}}}", f.json(), m)).collect::<Vec<_>>().join(",");
    let gram_json = basis_gram.iter().map(|row| format!("[{}]", row.iter().map(|c| c.json()).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(",");
    let recovery_json = recovered.map(|d| d.to_string()).unwrap_or_else(|| "null".into());
    let mut out = String::new();
    writeln!(out, "{{").unwrap();
    writeln!(out, "  \"schema\": \"lane9b-mw-basis-results/v1\",").unwrap();
    writeln!(out, "  \"study_id\": \"LANE9B-MW-BASIS-20261211\",").unwrap();
    writeln!(out, "  \"standing\": \"pcc:unverified\",").unwrap();
    writeln!(out, "  \"public_input\": {{\"p\":43,\"r\":31,\"G\":[2,12],\"Q\":[34,40],\"target_scalar_supplied\":false}},").unwrap();
    writeln!(out, "  \"discriminant\": {{\"coefficients\":{},\"degree\":{},\"leading_scale\":{},\"squarefree\":{},\"factors\":[{}]}},", discriminant.json(), disc_degree, disc_scale, disc_squarefree, disc_factor_json).unwrap();
    writeln!(out, "  \"infinity\": {{\"A_inf\":{},\"B_inf\":{},\"ord_c4\":{},\"ord_c6\":{},\"ord_discriminant\":{},\"type\":\"{}\",\"fibre_certificate\":{}}},", a_inf.json(), b_inf.json(), infinity_orders.0, infinity_orders.1, infinity_orders.2, if infinity_i0star { "I0*" } else { "unclassified" }, fibre_certificate).unwrap();
    writeln!(out, "  \"enumeration\": {{\"x_candidates\":79507,\"square_or_zero_x\":{},\"zero_f\":{},\"sections\":{},\"height_1\":{},\"height_2\":{},\"other_heights\":{},\"S_index\":{},\"T_index\":{}}},", square_x_count, zero_f_count, n, height_one, height_two, other_heights, s_index, t_index).unwrap();
    writeln!(out, "  \"input_section_heights\": {{\"S\":{},\"T\":{},\"pair\":{}}},", heights[s_index].json(), heights[t_index].json(), gram[s_index][t_index].json()).unwrap();
    writeln!(out, "  \"basis\": {{\"indices\":{:?},\"rank\":{},\"determinant\":{},\"gram\":[{}],\"all_coordinates_integral\":{},\"all_coordinate_group_replays\":{},\"height_scaling_controls\":{},\"certified\":{}}},", basis, basis_rank, basis_det.json(), gram_json, all_integral, all_coordinate_replays, height_scaling_controls, basis_certified).unwrap();
    writeln!(out, "  \"coefficient_bounds\": {{\"max_abs\":{},\"max_l2_squared\":{},\"section_height_bound\":2}},", max_coefficient, max_l2_squared).unwrap();
    writeln!(out, "  \"relations\": {{\"total\":{},\"basis_relations\":{},\"support_controls\":{},\"target_bearing\":{},\"target_free\":{},\"global_replays\":{},\"specialized_replays\":{},\"mutation_control\":{}}},", relations.len(), basis_relation_count, relations.len() - basis_relation_count, target_bearing_rows, target_free_rows, global_relation_replays, specialized_relation_replays, mutation_control).unwrap();
    writeln!(out, "  \"selector\": {{\"aux_rank\":{},\"augmented_rank\":{},\"independent_target\":{},\"negative_control\":{},\"positive_control\":{}}},", aux_rank, augmented_rank, independent_target, negative_control_ok, positive_control_ok).unwrap();
    writeln!(out, "  \"recovery\": {{\"candidate\":{},\"coordinate_check\":{},\"arbitrary_public_promotion\":false}},", recovery_json, recovery_verified).unwrap();
    writeln!(out, "  \"public_controls\": {{\"interpolation_and_mutation\":{},\"generator_order_31_and_target_subgroup\":{}}},", interpolation_control, subgroup_control).unwrap();
    writeln!(out, "  \"sections\": [").unwrap();
    for (i, point) in sections.iter().enumerate() {
        let Point::Affine(x, y) = point else { continue };
        let hd = height_data(point)?;
        write!(out, "    {{\"index\":{},\"x\":{},\"y\":{},\"height\":{},\"po_finite\":{},\"po_infinity\":{},\"infinity_identity\":{},\"basis_coordinates\":[{}]}}", i, x.n.json(), y.n.json(), hd.height.json(), hd.po_finite, hd.po_infinity, hd.infinity_identity, basis_coordinates[i].iter().map(|c| c.json()).collect::<Vec<_>>().join(",")).unwrap();
        if i + 1 == n { writeln!(out).unwrap(); } else { writeln!(out, ",").unwrap(); }
    }
    writeln!(out, "  ]").unwrap();
    writeln!(out, "}}").unwrap();
    fs::write(&output, out).map_err(|e| format!("write {output}: {e}"))?;
    println!("sections={n} basis_rank={basis_rank} det={}/{} certified={basis_certified} relations={} aux_rank={aux_rank} augmented_rank={augmented_rank} independent={independent_target} recovery_verified={recovery_verified}", basis_det.n, basis_det.d, relations.len());
    Ok(())
}
