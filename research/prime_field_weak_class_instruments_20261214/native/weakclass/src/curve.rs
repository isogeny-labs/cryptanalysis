//! Affine short-Weierstrass curves `y^2 = x^3 + a x + b` over `F_p`, `p < 2^20`,
//! with baby-step/giant-step group-order determination over the Hasse interval.

use crate::field::{factor, lcm, Fp};
use crate::rng::SplitMix64;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pt {
    Inf,
    Aff(u64, u64),
}

pub struct Curve<'a> {
    pub f: &'a Fp,
    pub a: u64,
    pub b: u64,
}

impl<'a> Curve<'a> {
    pub fn new(f: &'a Fp, a: u64, b: u64) -> Self {
        Self { f, a, b }
    }

    /// `4a^3 + 27b^2 mod p`; zero means the model is singular.
    pub fn discriminant_factor(&self) -> u64 {
        let f = self.f;
        let a3 = f.mul(f.mul(self.a, self.a), self.a);
        let b2 = f.mul(self.b, self.b);
        f.add(f.mul(4, a3), f.mul(27, b2))
    }

    pub fn is_smooth(&self) -> bool {
        self.discriminant_factor() != 0
    }

    /// `j = 1728 * 4a^3 / (4a^3 + 27b^2)`.
    pub fn j_invariant(&self) -> u64 {
        let f = self.f;
        let a3 = f.mul(f.mul(self.a, self.a), self.a);
        let num = f.mul(f.mul(1728 % f.p, 4), a3);
        f.mul(num, f.inv(self.discriminant_factor()))
    }

    pub fn rhs(&self, x: u64) -> u64 {
        let f = self.f;
        let x2 = f.mul(x, x);
        let x3 = f.mul(x2, x);
        f.add(f.add(x3, f.mul(self.a, x)), self.b)
    }

    pub fn contains(&self, p: &Pt) -> bool {
        match p {
            Pt::Inf => true,
            Pt::Aff(x, y) => self.f.mul(*y, *y) == self.rhs(*x),
        }
    }

    pub fn neg(&self, p: &Pt) -> Pt {
        match p {
            Pt::Inf => Pt::Inf,
            Pt::Aff(x, y) => Pt::Aff(*x, self.f.neg(*y)),
        }
    }

    pub fn add(&self, p: &Pt, q: &Pt) -> Pt {
        let f = self.f;
        f.note_group_op();
        match (p, q) {
            (Pt::Inf, _) => *q,
            (_, Pt::Inf) => *p,
            (Pt::Aff(x1, y1), Pt::Aff(x2, y2)) => {
                if x1 == x2 {
                    if f.add(*y1, *y2) == 0 {
                        return Pt::Inf;
                    }
                    // doubling
                    let num = f.add(f.mul(3, f.mul(*x1, *x1)), self.a);
                    let den = f.mul(2, *y1);
                    let l = f.mul(num, f.inv(den));
                    let x3 = f.sub(f.mul(l, l), f.mul(2, *x1));
                    let y3 = f.sub(f.mul(l, f.sub(*x1, x3)), *y1);
                    Pt::Aff(x3, y3)
                } else {
                    let l = f.mul(f.sub(*y2, *y1), f.inv(f.sub(*x2, *x1)));
                    let x3 = f.sub(f.sub(f.mul(l, l), *x1), *x2);
                    let y3 = f.sub(f.mul(l, f.sub(*x1, x3)), *y1);
                    Pt::Aff(x3, y3)
                }
            }
        }
    }

    pub fn mul(&self, k: u64, p: &Pt) -> Pt {
        let mut r = Pt::Inf;
        let mut acc = *p;
        let mut e = k;
        while e > 0 {
            if e & 1 == 1 {
                r = self.add(&r, &acc);
            }
            acc = self.add(&acc, &acc);
            e >>= 1;
        }
        r
    }

    /// `[2^j] P` for `j = 0..bits-1`, so a later scalar multiplication costs at most
    /// `bits` additions instead of `2 * bits`.
    pub fn doubling_table(&self, p: &Pt, bits: u32) -> Vec<Pt> {
        let mut t = Vec::with_capacity(bits as usize);
        let mut cur = *p;
        for _ in 0..bits {
            t.push(cur);
            cur = self.add(&cur, &cur);
        }
        t
    }

    pub fn mul_with_table(&self, k: u64, table: &[Pt]) -> Pt {
        let mut r = Pt::Inf;
        let mut e = k;
        let mut i = 0usize;
        while e > 0 {
            if e & 1 == 1 {
                debug_assert!(i < table.len(), "doubling table too short for scalar");
                r = self.add(&r, &table[i]);
            }
            e >>= 1;
            i += 1;
        }
        r
    }

    /// A pseudorandom affine point drawn from `g`, or `None` after `tries` failures.
    pub fn random_point(&self, g: &mut SplitMix64, tries: u32) -> Option<Pt> {
        let f = self.f;
        for _ in 0..tries {
            let x = g.below(f.p);
            let r = self.rhs(x);
            if r == 0 {
                continue;
            }
            if let Some(y) = f.sqrt(r) {
                let pt = Pt::Aff(x, y);
                debug_assert!(self.contains(&pt));
                return Some(pt);
            }
        }
        None
    }

    /// Hasse interval `[p + 1 - 2 sqrt p, p + 1 + 2 sqrt p]`.
    pub fn hasse(&self) -> (u64, u64) {
        let p = self.f.p;
        let mut s = (p as f64).sqrt() as u64;
        while (s + 1) * (s + 1) <= p {
            s += 1;
        }
        while s * s > p {
            s -= 1;
        }
        let w = 2 * s + 2; // generous: 2*floor(sqrt p) rounded up
        (p + 1 - w, p + 1 + w)
    }

    /// Some `n` in the Hasse interval with `[n] P = O`, by baby-step/giant-step.
    pub fn bsgs_annihilator(&self, pt: &Pt) -> Option<u64> {
        let (lo, hi) = self.hasse();
        let span = hi - lo + 1;
        let mut s = (span as f64).sqrt() as u64 + 1;
        if s == 0 {
            s = 1;
        }
        // baby steps: table of [i] P, i = 0..s
        let mut table: HashMap<Pt, u64> = HashMap::with_capacity(s as usize + 1);
        let mut cur = Pt::Inf;
        for i in 0..=s {
            table.entry(cur).or_insert(i);
            cur = self.add(&cur, pt);
        }
        // giant steps: Q_k = [lo + k*s] P; want Q_k = [-i] P so n = lo + k*s + i
        let step = self.mul(s, pt);
        let mut q = self.mul(lo, pt);
        let kmax = span / s + 2;
        for k in 0..=kmax {
            let neg_q = self.neg(&q);
            if let Some(&i) = table.get(&neg_q) {
                let n = lo + k * s + i;
                if n >= lo && n <= hi {
                    return Some(n);
                }
            }
            q = self.add(&q, &step);
        }
        None
    }

    /// Exact order of `pt`.
    pub fn point_order(&self, pt: &Pt) -> Option<u64> {
        let n = self.bsgs_annihilator(pt)?;
        let mut ord = n;
        for (q, _) in factor(n) {
            while ord % q == 0 && self.mul(ord / q, pt) == Pt::Inf {
                ord /= q;
            }
        }
        if self.mul(ord, pt) == Pt::Inf {
            Some(ord)
        } else {
            None
        }
    }

    /// `#E(F_p)`, found by intersecting the Hasse interval with the multiples of the
    /// lcm of several point orders, then confirmed by `[N] P = O` on fresh points.
    pub fn order(&self, g: &mut SplitMix64) -> Option<u64> {
        let (lo, hi) = self.hasse();
        let mut l = 1u64;
        let mut pts: Vec<Pt> = Vec::new();
        for _ in 0..24 {
            let pt = self.random_point(g, 64)?;
            let ord = self.point_order(&pt)?;
            pts.push(pt);
            l = lcm(l, ord);
            if l == 0 {
                return None;
            }
            // multiples of l in [lo, hi]
            let first = lo.div_ceil(l) * l;
            let mut cands = Vec::new();
            let mut m = first;
            while m <= hi {
                cands.push(m);
                m += l;
                if cands.len() > 4 {
                    break;
                }
            }
            if cands.len() == 1 {
                let n = cands[0];
                // confirm on three fresh points
                let mut ok = true;
                for _ in 0..3 {
                    match self.random_point(g, 64) {
                        Some(fresh) => {
                            if self.mul(n, &fresh) != Pt::Inf {
                                ok = false;
                                break;
                            }
                        }
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    return Some(n);
                }
                return None;
            }
        }
        None
    }

    /// A point of exact order `r` (`r | n`), or `None` after `tries` draws.
    pub fn point_of_order(&self, n: u64, r: u64, g: &mut SplitMix64, tries: u32) -> Option<Pt> {
        assert!(n.is_multiple_of(r));
        let cof = n / r;
        for _ in 0..tries {
            let pt = self.random_point(g, 64)?;
            let h = self.mul(cof, &pt);
            if h != Pt::Inf && self.mul(r, &h) == Pt::Inf {
                return Some(h);
            }
        }
        None
    }
}

/// Canonical model of the `j`-invariant `j` (requires `j != 0, 1728`):
/// `a = 3 j (1728 - j)`, `b = 2 j (1728 - j)^2`.
pub fn canonical_model(f: &Fp, j: u64) -> Option<(u64, u64)> {
    let j = j % f.p;
    let t = f.sub(1728 % f.p, j);
    if j == 0 || t == 0 {
        return None;
    }
    let a = f.mul(f.mul(3, j), t);
    let b = f.mul(f.mul(2, j), f.mul(t, t));
    if a == 0 || b == 0 {
        return None;
    }
    Some((a, b))
}

/// Quadratic twist by `d`: `(a d^2, b d^3)`. Its trace is the negative of the original's.
pub fn twist(f: &Fp, a: u64, b: u64, d: u64) -> (u64, u64) {
    let d2 = f.mul(d, d);
    let d3 = f.mul(d2, d);
    (f.mul(a, d2), f.mul(b, d3))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::is_prime;
    use crate::rng::{root, Stream};

    fn gen(label: &str) -> SplitMix64 {
        Stream::new("curve", root()).at(label)
    }

    #[test]
    fn group_law_is_consistent_and_order_matches_legendre_count() {
        for p in [1009u64, 2003, 4001] {
            assert!(is_prime(p));
            let f = Fp::new(p);
            let c = Curve::new(&f, 3, 7);
            assert!(c.is_smooth());
            // #E = p + 1 + sum_x chi(x^3 + a x + b)
            let mut s: i64 = 0;
            for x in 0..p {
                s += f.chi_uncounted(c.rhs(x));
            }
            let expect = (p as i64 + 1 + s) as u64;
            let got = c.order(&mut gen(&format!("ordertest|{}", p))).expect("order");
            assert_eq!(got, expect, "BSGS order must match the character sum at p={}", p);
        }
    }

    #[test]
    fn scalar_multiplication_table_matches_the_plain_ladder() {
        let f = Fp::new(1009);
        let c = Curve::new(&f, 3, 7);
        let pt = c.random_point(&mut gen("pt"), 64).expect("point");
        let tbl = c.doubling_table(&pt, 20);
        for k in [1u64, 2, 3, 17, 255, 1000, 1048575] {
            assert_eq!(c.mul(k, &pt), c.mul_with_table(k, &tbl), "k={}", k);
        }
    }

    #[test]
    fn canonical_model_realizes_its_j_invariant_and_twist_flips_the_trace() {
        let p = 4001u64;
        let f = Fp::new(p);
        let d = f.least_non_residue();
        for j in [2u64, 5, 97, 1729, 3999] {
            if let Some((a, b)) = canonical_model(&f, j) {
                let c = Curve::new(&f, a, b);
                assert!(c.is_smooth());
                assert_eq!(c.j_invariant(), j % p, "canonical model must have j-invariant j");
                let (at, bt) = twist(&f, a, b, d);
                let ct = Curve::new(&f, at, bt);
                assert_eq!(ct.j_invariant(), j % p, "a twist keeps j");
                let n1 = c.order(&mut gen(&format!("j{}a", j))).unwrap();
                let n2 = ct.order(&mut gen(&format!("j{}b", j))).unwrap();
                assert_eq!(n1 + n2, 2 * p + 2, "twist traces must be negatives");
            }
        }
    }

    #[test]
    fn point_of_order_returns_exactly_that_order() {
        let f = Fp::new(2003);
        let c = Curve::new(&f, 1, 1);
        let n = c.order(&mut gen("poo")).unwrap();
        let r = crate::field::largest_prime_factor(n);
        let g = c.point_of_order(n, r, &mut gen("poo2"), 64).expect("generator");
        assert_eq!(c.point_order(&g), Some(r));
    }
}
