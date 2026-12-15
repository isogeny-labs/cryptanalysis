//! Sparse multivariate polynomials over F_p and univariate-in-x polynomials with such coefficients.
use crate::arith::mulmod;
use std::collections::BTreeMap;
use std::ops::{Add, Mul, Neg, Sub};

/// Monomial: sorted list of (variable index, exponent>0).
pub type Mono = Vec<(u32, u16)>;

#[derive(Clone, Debug, PartialEq)]
pub struct Poly {
    pub p: u64,
    pub t: BTreeMap<Mono, u64>,
}

fn merge(a: &Mono, b: &Mono) -> Mono {
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::with_capacity(a.len() + b.len());
    while i < a.len() && j < b.len() {
        if a[i].0 < b[j].0 {
            out.push(a[i]);
            i += 1;
        } else if a[i].0 > b[j].0 {
            out.push(b[j]);
            j += 1;
        } else {
            out.push((a[i].0, a[i].1 + b[j].1));
            i += 1;
            j += 1;
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out
}

impl Poly {
    pub fn zero(p: u64) -> Poly {
        Poly { p, t: BTreeMap::new() }
    }
    pub fn constant(c: u64, p: u64) -> Poly {
        let mut z = Poly::zero(p);
        if c % p != 0 {
            z.t.insert(vec![], c % p);
        }
        z
    }
    pub fn var(i: u32, p: u64) -> Poly {
        let mut z = Poly::zero(p);
        z.t.insert(vec![(i, 1)], 1);
        z
    }
    pub fn is_zero(&self) -> bool {
        self.t.is_empty()
    }
    pub fn degree(&self) -> i32 {
        self.t.keys().map(|m| m.iter().map(|x| x.1 as i32).sum::<i32>()).max().unwrap_or(-1)
    }
    pub fn is_const(&self, c: u64) -> bool {
        if c % self.p == 0 {
            self.t.is_empty()
        } else {
            self.t.len() == 1 && self.t.get(&vec![]) == Some(&(c % self.p))
        }
    }
    pub fn scale(&self, k: u64) -> Poly {
        let k = k % self.p;
        let mut r = Poly::zero(self.p);
        if k == 0 {
            return r;
        }
        for (m, c) in &self.t {
            r.t.insert(m.clone(), mulmod(*c, k, self.p));
        }
        r
    }
    fn addto(&mut self, m: &Mono, c: u64) {
        let p = self.p;
        let e = self.t.entry(m.clone()).or_insert(0);
        *e = (*e + c) % p;
        if *e == 0 {
            self.t.remove(m);
        }
    }
    pub fn to_msolve(&self, names: &[String]) -> String {
        if self.t.is_empty() {
            return "0".into();
        }
        let mut parts = vec![];
        for (m, c) in &self.t {
            if m.is_empty() {
                parts.push(c.to_string());
            } else {
                let mon: Vec<String> = m.iter().map(|(v, e)| if *e > 1 { format!("{}^{}", names[*v as usize], e) } else { names[*v as usize].clone() }).collect();
                let mon = mon.join("*");
                parts.push(if *c == 1 { mon } else { format!("{c}*{mon}") });
            }
        }
        parts.join(" + ")
    }
    /// Evaluate at a full assignment (used by the tests).
    pub fn eval(&self, vals: &[u64]) -> u64 {
        let mut acc = 0;
        for (m, c) in &self.t {
            let mut v = *c;
            for (i, e) in m {
                for _ in 0..*e {
                    v = mulmod(v, vals[*i as usize], self.p);
                }
            }
            acc = (acc + v) % self.p;
        }
        acc
    }
}

impl<'a> Add<&'a Poly> for &'a Poly {
    type Output = Poly;
    fn add(self, o: &Poly) -> Poly {
        let mut r = self.clone();
        for (m, c) in &o.t {
            r.addto(m, *c);
        }
        r
    }
}
impl<'a> Sub<&'a Poly> for &'a Poly {
    type Output = Poly;
    fn sub(self, o: &Poly) -> Poly {
        let mut r = self.clone();
        for (m, c) in &o.t {
            r.addto(m, self.p - *c);
        }
        r
    }
}
impl<'a> Neg for &'a Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly::zero(self.p).sub_owned(self)
    }
}
impl Poly {
    fn sub_owned(self, o: &Poly) -> Poly {
        &self - o
    }
}
impl<'a> Mul<&'a Poly> for &'a Poly {
    type Output = Poly;
    fn mul(self, o: &Poly) -> Poly {
        let mut r = Poly::zero(self.p);
        for (m1, c1) in &self.t {
            for (m2, c2) in &o.t {
                r.addto(&merge(m1, m2), mulmod(*c1, *c2, self.p));
            }
        }
        r
    }
}

/// Univariate polynomial in x with `Poly` coefficients, low degree first, no trailing zeros except via `trim`.
pub type Up = Vec<Poly>;

pub fn trim(mut a: Up) -> Up {
    while a.last().map_or(false, |c| c.is_zero()) {
        a.pop();
    }
    a
}
pub fn up_const(c: u64, p: u64) -> Up {
    trim(vec![Poly::constant(c, p)])
}
fn get(a: &Up, i: usize, p: u64) -> Poly {
    a.get(i).cloned().unwrap_or_else(|| Poly::zero(p))
}
pub fn up_add(a: &Up, b: &Up, p: u64) -> Up {
    trim((0..a.len().max(b.len())).map(|i| &get(a, i, p) + &get(b, i, p)).collect())
}
pub fn up_sub(a: &Up, b: &Up, p: u64) -> Up {
    trim((0..a.len().max(b.len())).map(|i| &get(a, i, p) - &get(b, i, p)).collect())
}
pub fn up_mul(a: &Up, b: &Up, p: u64) -> Up {
    if a.is_empty() || b.is_empty() {
        return vec![];
    }
    let mut r: Up = (0..a.len() + b.len() - 1).map(|_| Poly::zero(p)).collect();
    for (i, x) in a.iter().enumerate() {
        if x.is_zero() {
            continue;
        }
        for (j, y) in b.iter().enumerate() {
            if y.is_zero() {
                continue;
            }
            r[i + j] = &r[i + j] + &(x * y);
        }
    }
    trim(r)
}
pub fn up_scale_poly(a: &Up, c: &Poly) -> Up {
    trim(a.iter().map(|x| x * c).collect())
}
/// Remainder of `a` modulo the monic `m` (coefficients low-first, leading 1), padded to length deg m.
pub fn up_mod_monic(a: &Up, m: &Up, p: u64) -> Up {
    let d = m.len() - 1;
    let mut rem = a.clone();
    while rem.len() > d {
        let lc = rem.pop().unwrap();
        if lc.is_zero() {
            continue;
        }
        let shift = rem.len() - d;
        for j in 0..d {
            rem[shift + j] = &rem[shift + j] - &(&lc * &m[j]);
        }
    }
    while rem.len() < d {
        rem.push(Poly::zero(p));
    }
    rem
}
/// Exact division of `a` by (x - xr); panics if the remainder is nonzero.
pub fn up_div_linear(a: &Up, xr: u64, p: u64) -> Up {
    let d = a.len() - 1;
    let mut q: Up = (0..d).map(|_| Poly::zero(p)).collect();
    let mut carry = a[d].clone();
    q[d - 1] = carry.clone();
    for i in (0..d - 1).rev() {
        carry = &a[i + 1] + &carry.scale(xr);
        q[i] = carry.clone();
    }
    let rem = &a[0] + &carry.scale(xr);
    assert!(rem.is_zero(), "non-zero remainder in exact division by (x - xR)");
    q
}
