//! Affine short-Weierstrass arithmetic `y^2 = x^3 + a x + b` over `F_p`,
//! `p` an odd prime below 2^32.
//!
//! Affine coordinates are used deliberately: one inversion per group
//! operation makes the inversion column large and visible, and every arm of
//! the experiment (including the Pollard rho reference) pays the identical
//! representation cost in the identical binary, which is what the pairing
//! rule requires. A projective pipeline would move work from `finv` to
//! `fmul`; it would not change any arm-to-arm ratio reported here.

use crate::field::{
    addmod, charge_group_op, invmod, mulmod, negmod, pow_uncharged, powmod, submod,
};

/// A point: `None` is the point at infinity.
pub type Point = Option<(u64, u64)>;

/// A curve with its frozen identity data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Curve {
    /// Field characteristic.
    pub p: u64,
    /// Coefficient `a`.
    pub a: u64,
    /// Coefficient `b`.
    pub b: u64,
    /// Subgroup order; for every instance here `r = #E(F_p)` and is prime.
    pub r: u64,
    /// Generator.
    pub g: (u64, u64),
}

impl Curve {
    /// Is `(x, y)` on the curve?
    pub fn on_curve(&self, pt: Point) -> bool {
        match pt {
            None => true,
            Some((x, y)) => {
                let lhs = mulmod(y, y, self.p);
                let x2 = mulmod(x, x, self.p);
                let x3 = mulmod(x2, x, self.p);
                let ax = mulmod(self.a, x, self.p);
                let rhs = addmod(addmod(x3, ax, self.p), self.b, self.p);
                lhs == rhs
            }
        }
    }

    /// `x^3 + a x + b`, uncharged (fixture construction and table scans).
    pub fn rhs_uncharged(&self, x: u64) -> u64 {
        let p = self.p as u128;
        let x1 = x as u128;
        let v = (x1 * x1 % p * x1 % p + self.a as u128 * x1 % p + self.b as u128) % p;
        v as u64
    }

    /// `-P`.
    pub fn neg(&self, pt: Point) -> Point {
        pt.map(|(x, y)| (x, negmod(y, self.p)))
    }

    /// `P + Q`, charged as one group operation.
    pub fn add(&self, pp: Point, qq: Point) -> Point {
        charge_group_op();
        let p = self.p;
        match (pp, qq) {
            (None, q) => q,
            (q, None) => q,
            (Some((x1, y1)), Some((x2, y2))) => {
                if x1 == x2 {
                    if y1 != y2 || y1 == 0 {
                        return None;
                    }
                    // Doubling.
                    let x1sq = mulmod(x1, x1, p);
                    let num = addmod(addmod(x1sq, addmod(x1sq, x1sq, p), p), self.a, p);
                    let den = addmod(y1, y1, p);
                    let lam = mulmod(num, invmod(den, p), p);
                    let x3 = submod(mulmod(lam, lam, p), addmod(x1, x1, p), p);
                    let y3 = submod(mulmod(lam, submod(x1, x3, p), p), y1, p);
                    Some((x3, y3))
                } else {
                    let lam = mulmod(submod(y2, y1, p), invmod(submod(x2, x1, p), p), p);
                    let x3 = submod(submod(mulmod(lam, lam, p), x1, p), x2, p);
                    let y3 = submod(mulmod(lam, submod(x1, x3, p), p), y1, p);
                    Some((x3, y3))
                }
            }
        }
    }

    /// `P - Q`, charged as one group operation (the negation is free).
    pub fn sub(&self, pp: Point, qq: Point) -> Point {
        self.add(pp, self.neg(qq))
    }

    /// `[k] P` by left-to-right double-and-add; every doubling and addition is
    /// charged.
    pub fn mul(&self, k: u64, pt: Point) -> Point {
        let mut acc: Point = None;
        if k == 0 || pt.is_none() {
            return None;
        }
        let bits = 64 - k.leading_zeros();
        for i in (0..bits).rev() {
            acc = self.add(acc, acc);
            if (k >> i) & 1 == 1 {
                acc = self.add(acc, pt);
            }
        }
        acc
    }

    /// The generator as a `Point`.
    pub fn gen(&self) -> Point {
        Some(self.g)
    }

    /// The two points with abscissa `x`, if any, uncharged. Returns the
    /// representative with the smaller ordinate first.
    pub fn lift_x_uncharged(&self, x: u64) -> Option<(u64, u64)> {
        let v = self.rhs_uncharged(x);
        if v == 0 {
            return Some((0, 0));
        }
        // p = 3 mod 4 gives a closed-form root; otherwise Tonelli-Shanks.
        let y = if self.p % 4 == 3 {
            let y = pow_uncharged(v, (self.p + 1) / 4, self.p);
            if (y as u128 * y as u128 % self.p as u128) as u64 == v {
                y
            } else {
                return None;
            }
        } else {
            tonelli_shanks(v, self.p)?
        };
        let y2 = self.p - y;
        Some(if y <= y2 { (y, y2) } else { (y2, y) })
    }

    /// `x^3 + a x + b`, charged. Used by factor-base construction, whose cost
    /// the lead's protocol charges like any other.
    pub fn rhs_charged(&self, x: u64) -> u64 {
        let p = self.p;
        let x2 = mulmod(x, x, p);
        let x3 = mulmod(x2, x, p);
        let ax = mulmod(self.a, x, p);
        addmod(addmod(x3, ax, p), self.b, p)
    }

    /// The point with abscissa `x` and the smaller ordinate, if any, with every
    /// multiplication charged. This is the charged twin of
    /// `lift_x_uncharged`; fixture construction keeps the uncharged one because
    /// it sits outside every measured interval.
    pub fn lift_x_charged(&self, x: u64) -> Option<(u64, u64)> {
        let v = self.rhs_charged(x);
        if v == 0 {
            return Some((0, 0));
        }
        let y = if self.p % 4 == 3 {
            let y = powmod(v, (self.p + 1) / 4, self.p);
            if mulmod(y, y, self.p) == v {
                y
            } else {
                return None;
            }
        } else {
            sqrt_charged(v, self.p)?
        };
        let y2 = self.p - y;
        Some(if y <= y2 { (y, y2) } else { (y2, y) })
    }
}

/// Tonelli-Shanks square root mod an odd prime, every multiplication charged.
pub fn sqrt_charged(n: u64, p: u64) -> Option<u64> {
    if n == 0 {
        return Some(0);
    }
    if powmod(n, (p - 1) / 2, p) != 1 {
        return None;
    }
    if p % 4 == 3 {
        return Some(powmod(n, (p + 1) / 4, p));
    }
    let mut q = p - 1;
    let mut s = 0u32;
    while q.is_multiple_of(2) {
        q /= 2;
        s += 1;
    }
    let mut z = 2u64;
    while powmod(z, (p - 1) / 2, p) != p - 1 {
        z += 1;
    }
    let mut m = s;
    let mut c = powmod(z, q, p);
    let mut t = powmod(n, q, p);
    let mut rr = powmod(n, q.div_ceil(2), p);
    while t != 1 {
        let mut i = 0u32;
        let mut t2 = t;
        while t2 != 1 {
            t2 = mulmod(t2, t2, p);
            i += 1;
            if i == m {
                return None;
            }
        }
        let bb = powmod(c, 1u64 << (m - i - 1), p);
        m = i;
        c = mulmod(bb, bb, p);
        t = mulmod(t, c, p);
        rr = mulmod(rr, bb, p);
    }
    Some(rr)
}

/// Tonelli-Shanks square root mod an odd prime, uncharged.
pub fn tonelli_shanks(n: u64, p: u64) -> Option<u64> {
    if n == 0 {
        return Some(0);
    }
    if pow_uncharged(n, (p - 1) / 2, p) != 1 {
        return None;
    }
    if p % 4 == 3 {
        return Some(pow_uncharged(n, (p + 1) / 4, p));
    }
    let mut q = p - 1;
    let mut s = 0u32;
    while q.is_multiple_of(2) {
        q /= 2;
        s += 1;
    }
    let mut z = 2u64;
    while pow_uncharged(z, (p - 1) / 2, p) != p - 1 {
        z += 1;
    }
    let mut m = s;
    let mut c = pow_uncharged(z, q, p);
    let mut t = pow_uncharged(n, q, p);
    let mut rr = pow_uncharged(n, q.div_ceil(2), p);
    while t != 1 {
        let mut i = 0u32;
        let mut t2 = t;
        while t2 != 1 {
            t2 = (t2 as u128 * t2 as u128 % p as u128) as u64;
            i += 1;
            if i == m {
                return None;
            }
        }
        let bexp = 1u64 << (m - i - 1);
        let bb = pow_uncharged(c, bexp, p);
        m = i;
        c = (bb as u128 * bb as u128 % p as u128) as u64;
        t = (t as u128 * c as u128 % p as u128) as u64;
        rr = (rr as u128 * bb as u128 % p as u128) as u64;
    }
    Some(rr)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// y^2 = x^3 + 2x + 3 over F_97 has 100 points (classic textbook curve).
    fn toy() -> Curve {
        Curve {
            p: 97,
            a: 2,
            b: 3,
            r: 5,
            g: (3, 6),
        }
    }

    #[test]
    fn group_law_holds_on_a_toy_curve() {
        let c = toy();
        let g = c.gen();
        assert!(c.on_curve(g));
        // Associativity and the inverse law on a sample of multiples.
        let mut pts = vec![g];
        let mut acc = g;
        for _ in 0..12 {
            acc = c.add(acc, g);
            pts.push(acc);
        }
        for (i, &pi) in pts.iter().enumerate() {
            assert!(c.on_curve(pi));
            assert_eq!(c.add(pi, c.neg(pi)), None, "inverse law at {i}");
            for &pj in pts.iter() {
                for &pk in pts.iter() {
                    assert_eq!(
                        c.add(c.add(pi, pj), pk),
                        c.add(pi, c.add(pj, pk)),
                        "associativity"
                    );
                }
            }
        }
    }

    #[test]
    fn scalar_multiplication_agrees_with_repeated_addition() {
        let c = toy();
        let g = c.gen();
        let mut acc: Point = None;
        for k in 0..40u64 {
            assert_eq!(c.mul(k, g), acc, "mismatch at k = {k}");
            acc = c.add(acc, g);
        }
    }

    #[test]
    fn lift_x_inverts_the_curve_equation() {
        for p in [97u64, 101, 1_000_003, 65_537 * 2 + 1] {
            if !crate::field::is_prime(p) {
                continue;
            }
            let c = Curve {
                p,
                a: 2,
                b: 3,
                r: 1,
                g: (0, 0),
            };
            let mut found = 0;
            for x in 0..200.min(p) {
                if let Some((y1, y2)) = c.lift_x_uncharged(x) {
                    found += 1;
                    assert!(c.on_curve(Some((x, y1))), "p={p} x={x}");
                    assert!(c.on_curve(Some((x, y2))), "p={p} x={x}");
                    assert!(y1 <= y2);
                }
            }
            assert!(found > 10, "too few lifts at p = {p}");
        }
    }

    #[test]
    fn tonelli_shanks_matches_squares_for_p_1_mod_4() {
        let p = 65_537u64; // 1 mod 4, exercises the non-closed-form branch.
        assert!(crate::field::is_prime(p));
        for x in 1..500u64 {
            let sq = x * x % p;
            let root = tonelli_shanks(sq, p).expect("square has a root");
            assert_eq!(root * root % p, sq);
        }
    }
}
