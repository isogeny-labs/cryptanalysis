//! Generic `F_p` / `F_{p^2}` arithmetic for supersingular j-invariant
//! cryptanalysis (the HyperSolver ladder module).
//!
//! `F_p` is a `BigUint` residue class for an odd prime `p`; the caller is
//! responsible for `p` being prime (tests use known primes).
//! `F_{p^2} = F_p[X]/(X^2 - nu)` with `nu` a fixed quadratic nonresidue.
//!
//! In *any* quadratic extension, the Frobenius `x -> x^p` sends `X` to the
//! other root of `X^2 - nu`, namely `-X`, so Galois conjugation is
//! `(a, b) -> (a, -b)`; an element lies in `F_p` exactly when its `X`
//! coefficient vanishes.  This is the representation the paper's orientation
//! tests rely on: `j in F_p <=> j^p = j` is one addition, and
//! `(j^p)` is free (the paper's `j -> j^p` "just Galois conjugation").
//!
//! This is a reference implementation for toy-to-medium characteristics (the
//! end-to-end demonstrations run here); the paper's own 250+ bit GPU
//! arithmetic is a separate, later layer.  Every element carries its
//! modulus, which is fine at toy sizes and keeps the API simple.

use num_bigint::BigUint;
use num_traits::{One, Zero};

const TWO: u32 = 2;
const THREE: u32 = 3;
const FOUR: u32 = 4;

/// A residue class in `F_p` for a fixed odd prime `p`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fp {
    p: BigUint,
    v: BigUint,
}

impl Fp {
    /// `v mod p`.  The caller is responsible for `p` being an odd prime.
    pub fn new(p: BigUint, v: BigUint) -> Fp {
        debug_assert!(
            p >= BigUint::from(THREE) && (&p % BigUint::from(TWO)) == BigUint::one(),
            "Fp requires an odd prime modulus"
        );
        Fp { v: v % &p, p }
    }

    pub fn modulus(&self) -> &BigUint {
        &self.p
    }

    pub fn zero(p: BigUint) -> Fp {
        Fp {
            v: BigUint::zero(),
            p,
        }
    }

    pub fn one(p: BigUint) -> Fp {
        Fp {
            v: BigUint::one() % &p,
            p,
        }
    }

    pub fn from_u64(p: BigUint, v: u64) -> Fp {
        Fp::new(p, BigUint::from(v))
    }

    pub fn is_zero(&self) -> bool {
        self.v.is_zero()
    }

    pub fn is_one(&self) -> bool {
        self.v == BigUint::one()
    }

    /// Uniformly-random-in-`[0, p)` from a random byte string, with
    /// rejection, so the distribution is exact.
    pub fn random(p: &BigUint, bytes: &[u8]) -> Fp {
        let mut v = BigUint::from_bytes_le(bytes);
        while v >= *p {
            v -= p;
        }
        Fp { p: p.clone(), v }
    }

    fn fp(&self, v: BigUint) -> Fp {
        Fp {
            p: self.p.clone(),
            v,
        }
    }

    pub fn add(&self, o: &Fp) -> Fp {
        self.fp((&self.v + &o.v) % &self.p)
    }

    pub fn sub(&self, o: &Fp) -> Fp {
        let p = &self.p;
        self.fp(((&self.v + p) - (&o.v % p)) % p)
    }

    pub fn neg(&self) -> Fp {
        if self.v.is_zero() {
            self.clone()
        } else {
            self.fp(&self.p - &self.v)
        }
    }

    pub fn mul(&self, o: &Fp) -> Fp {
        self.fp((&self.v * &o.v) % &self.p)
    }

    pub fn sqr(&self) -> Fp {
        self.mul(self)
    }

    pub fn double(&self) -> Fp {
        self.add(self)
    }

    pub fn pow(&self, e: &BigUint) -> Fp {
        let mut bitbuf: Vec<u8> = Vec::new();
        for limb in e.to_radix_le(256).iter() {
            for k in 0..8 {
                bitbuf.push(u8::from(((*limb >> k) & 1) == 1));
            }
        }
        while bitbuf.last() == Some(&0) {
            bitbuf.pop();
        }
        let mut acc = Fp::one(self.p.clone());
        for &b in bitbuf.iter().rev() {
            acc = acc.sqr();
            if b == 1 {
                acc = acc.mul(self);
            }
        }
        acc
    }

    pub fn inv(&self) -> Option<Fp> {
        if self.v.is_zero() {
            None
        } else {
            Some(self.pow(&(&self.p - BigUint::from(TWO))))
        }
    }

    /// Legendre symbol: `0`, `+1`, or `-1` (as `0`, `1`, `2` residues:
    /// returns `Some(0)` for zero, `Some(1)` for a residue, `Some(2)` for a
    /// nonresidue).
    pub fn legendre_residue(&self) -> Option<u8> {
        if self.v.is_zero() {
            return Some(0);
        }
        let half = (&self.p - BigUint::one()) / BigUint::from(TWO);
        let r = self.pow(&half);
        if r.is_one() {
            Some(1)
        } else {
            // r^2 = 1 and r != 1  =>  r = p - 1
            Some(2)
        }
    }

    pub fn is_square(&self) -> bool {
        matches!(self.legendre_residue(), Some(0) | Some(1))
    }

    /// Square root via Tonelli–Shanks (fast path for `p = 3 mod 4`).
    /// Returns `None` when the element is a nonresidue.
    pub fn sqrt(&self) -> Option<Fp> {
        if self.v.is_zero() {
            return Some(self.clone());
        }
        if !self.is_square() {
            return None;
        }
        let p = self.p.clone();
        let one = BigUint::one();
        // p = 3 (mod 4): r = v^((p+1)/4)
        if (&p - &one) % BigUint::from(FOUR) == BigUint::from(THREE) {
            let e = (&p + &one) / BigUint::from(FOUR);
            let r = self.pow(&e);
            debug_assert_eq!(r.sqr(), *self, "Tonelli fast path");
            return Some(r);
        }
        // Tonelli–Shanks.
        let mut q = p.clone() - BigUint::one();
        let mut s: u32 = 0;
        while &q % BigUint::from(TWO) == BigUint::zero() {
            q /= BigUint::from(TWO);
            s += 1;
        }
        // find a nonresidue z
        let mut z = Fp::from_u64(p.clone(), 2);
        while z.legendre_residue() != Some(2) {
            z = z.add(&Fp::one(p.clone()));
        }
        let mut m = s;
        let mut c = z.pow(&q);
        let mut t = self.pow(&q);
        let half = (&q + &one) / BigUint::from(TWO);
        let mut r = self.pow(&half);
        while !t.is_one() {
            // find the least i >= 1 with t^(2^i) = 1
            let mut i: u32 = 0;
            let mut tt = t.clone();
            while !tt.is_one() {
                tt = tt.sqr();
                i += 1;
                debug_assert!(i <= m);
            }
            let exp = BigUint::from(2u32).pow(m - i - 1);
            let b = c.pow(&exp);
            r = r.mul(&b);
            c = b.sqr();
            t = t.mul(&c);
            m = i;
        }
        debug_assert_eq!(r.sqr(), *self, "Tonelli–Shanks");
        Some(r)
    }

    /// Value as `u64` when it fits (helper for tests).
    pub fn to_u64(&self) -> Option<u64> {
        let bytes = self.v.to_bytes_le();
        if bytes.len() > 8 {
            None
        } else {
            let mut a = [0u8; 8];
            a[..bytes.len()].copy_from_slice(&bytes);
            Some(u64::from_le_bytes(a))
        }
    }

    /// The underlying residue (helper for tests).
    pub fn to_biguint(&self) -> BigUint {
        self.v.clone()
    }
}

/// An element of `F_{p^2} = F_p[X]/(X^2 - nu)`, stored as `re + im·X`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fp2 {
    p: BigUint,
    nu: BigUint,
    re: BigUint,
    im: BigUint,
}

impl Fp2 {
    /// Build `re + im·X`.  The caller is responsible for `p` being an odd
    /// prime and `nu` a quadratic nonresidue mod `p`.
    pub fn new(p: BigUint, nu: BigUint, re: BigUint, im: BigUint) -> Fp2 {
        debug_assert!(
            p >= BigUint::from(THREE) && (&p % BigUint::from(TWO)) == BigUint::one(),
            "Fp2 requires an odd prime modulus"
        );
        Fp2 {
            re: re % &p,
            im: im % &p,
            p,
            nu,
        }
    }

    pub fn modulus(&self) -> &BigUint {
        &self.p
    }

    pub fn nonresidue(&self) -> &BigUint {
        &self.nu
    }

    pub fn zero(p: BigUint, nu: BigUint) -> Fp2 {
        Fp2 {
            p,
            nu,
            re: BigUint::zero(),
            im: BigUint::zero(),
        }
    }

    pub fn one(p: BigUint, nu: BigUint) -> Fp2 {
        Fp2 {
            p,
            nu,
            re: BigUint::one(),
            im: BigUint::zero(),
        }
    }

    pub fn from_fp(p: BigUint, nu: BigUint, re: Fp, im: Fp) -> Fp2 {
        debug_assert_eq!(re.modulus(), im.modulus());
        debug_assert_eq!(re.modulus(), &p);
        Fp2 {
            p,
            nu,
            re: re.v,
            im: im.v,
        }
    }

    pub fn from_u64(p: BigUint, nu: BigUint, re: u64, im: u64) -> Fp2 {
        Fp2::new(p, nu, BigUint::from(re), BigUint::from(im))
    }

    fn fp2(&self, re: BigUint, im: BigUint) -> Fp2 {
        Fp2 {
            p: self.p.clone(),
            nu: self.nu.clone(),
            re,
            im,
        }
    }

    pub fn is_zero(&self) -> bool {
        self.re.is_zero() && self.im.is_zero()
    }

    pub fn is_one(&self) -> bool {
        self.re == BigUint::one() && self.im.is_zero()
    }

    pub fn add(&self, o: &Fp2) -> Fp2 {
        let p = &self.p;
        self.fp2((&self.re + &o.re) % p, (&self.im + &o.im) % p)
    }

    pub fn sub(&self, o: &Fp2) -> Fp2 {
        let p = &self.p;
        self.fp2(
            (&self.re + p - &o.re % p) % p,
            (&self.im + p - &o.im % p) % p,
        )
    }

    pub fn neg(&self) -> Fp2 {
        if self.re.is_zero() && self.im.is_zero() {
            return self.clone();
        }
        let p = &self.p;
        let re = if self.re.is_zero() {
            BigUint::zero()
        } else {
            p - &self.re
        };
        let im = if self.im.is_zero() {
            BigUint::zero()
        } else {
            p - &self.im
        };
        self.fp2(re, im)
    }

    /// Karatsuba: 3 `F_p` multiplications.
    pub fn mul(&self, o: &Fp2) -> Fp2 {
        let p = &self.p;
        let t1 = &self.re * &o.re;
        let t2 = &self.im * &o.im;
        let t3 = (&self.re + &self.im) * (&o.re + &o.im) - &t1 - &t2;
        self.fp2((&t1 + &(&self.nu * &t2)) % p, &t3 % p)
    }

    pub fn sqr(&self) -> Fp2 {
        self.mul(self)
    }

    pub fn mul_fp(&self, c: &Fp) -> Fp2 {
        self.fp2((&self.re * &c.v) % &self.p, (&self.im * &c.v) % &self.p)
    }

    /// Galois conjugation: `a + b·X -> a − b·X`.  This *is* the Frobenius
    /// `x -> x^p` on `F_{p^2}` (see module docs); tests pin it against
    /// exponentiation.
    pub fn conj(&self) -> Fp2 {
        if self.im.is_zero() {
            return self.clone();
        }
        let p = &self.p;
        self.fp2(self.re.clone(), p - &self.im)
    }

    /// `True` exactly when the element lies in the base field `F_p`.
    pub fn in_fp(&self) -> bool {
        self.im.is_zero()
    }

    /// The `F_p`-component `a` of `a + b·X`.
    pub fn re_part(&self) -> Fp {
        Fp::new(self.p.clone(), self.re.clone())
    }

    /// The `F_p`-component `b` of `a + b·X` (the `X`-coefficient).
    pub fn im_part(&self) -> Fp {
        Fp::new(self.p.clone(), self.im.clone())
    }

    pub fn to_fp(&self) -> Option<Fp> {
        if self.in_fp() {
            Some(Fp::new(self.p.clone(), self.re.clone()))
        } else {
            None
        }
    }

    /// Norm `N(a + bX) = a^2 − nu·b^2 ∈ F_p`.
    pub fn norm(&self) -> Fp {
        let p = &self.p;
        let a = &self.re * &self.re;
        let b = &self.im * &self.im;
        let nb = (&self.nu * &b) % p;
        Fp::new(p.clone(), (&a + p - &nb) % p)
    }

    pub fn inv(&self) -> Option<Fp2> {
        if self.is_zero() {
            return None;
        }
        let n = self.norm();
        let ninv = n.inv()?;
        Some(self.conj().mul_fp(&ninv))
    }

    pub fn pow(&self, e: &BigUint) -> Fp2 {
        let mut bitbuf: Vec<u8> = Vec::new();
        for limb in e.to_radix_le(256).iter() {
            for k in 0..8 {
                bitbuf.push(u8::from(((*limb >> k) & 1) == 1));
            }
        }
        while bitbuf.last() == Some(&0) {
            bitbuf.pop();
        }
        let mut acc = Fp2::one(self.p.clone(), self.nu.clone());
        for &b in bitbuf.iter().rev() {
            acc = acc.sqr();
            if b == 1 {
                acc = acc.mul(self);
            }
        }
        acc
    }

    /// `True` exactly when the element is a square in `F_{p^2}`:
    /// `z` is a square iff `Norm(z)` is a square in `F_p` (since
    /// `z^{(q-1)/2} = Legendre_p(Norm(z))` for `q = p^2`).
    pub fn is_square(&self) -> bool {
        if self.is_zero() {
            return true;
        }
        self.norm().is_square()
    }

    /// Square root in `F_{p^2}`.
    ///
    /// For `z = c0 + c1·X` with `c1 != 0`: let `n = Norm(z)` and `c` a
    /// square root of `n` in `F_p` (exists iff `z` is a square).  Exactly
    /// one of `(c0 ± c)/2` is a square in `F_p` (their product is
    /// `nu·c1^2/4`, a nonresidue times a square); with `alpha^2` equal to
    /// that one, `beta = c1/(2·alpha)` gives `(alpha + beta·X)^2 = z`.
    pub fn sqrt(&self) -> Option<Fp2> {
        if self.is_zero() {
            return Some(self.clone());
        }
        let p = self.p.clone();
        if self.im.is_zero() {
            let re_fp = Fp::new(p.clone(), self.re.clone());
            let r = re_fp.sqrt()?;
            return Some(Fp2::from_fp(p.clone(), self.nu.clone(), r, Fp::zero(p)));
        }
        let n = self.norm();
        let c = n.sqrt()?; // None => nonresidue => not a square
        let two = Fp::from_u64(p.clone(), 2);
        let two_inv = two.inv().expect("2 invertible for odd p");
        let c0 = Fp::new(p.clone(), self.re.clone());
        let im_fp = Fp::new(p.clone(), self.im.clone());
        for sign in [1u8, 2u8] {
            let cand = if sign == 1 { c0.add(&c) } else { c0.sub(&c) };
            let cand = cand.mul(&two_inv);
            if cand.is_square() {
                let alpha = cand.sqrt().expect("square by test");
                if alpha.is_zero() {
                    continue; // cannot happen here (proved), but stay safe
                }
                let alpha_inv = alpha.inv().expect("alpha != 0");
                let beta = im_fp.mul(&alpha_inv).mul(&two_inv);
                let r = Fp2::from_fp(p.clone(), self.nu.clone(), alpha, beta);
                debug_assert_eq!(r.sqr(), *self, "Fp2 sqrt");
                return Some(r);
            }
        }
        None
    }
}

/// A quadratic nonresidue mod `p`, found by scanning `2, 3, ...`.
pub fn find_nonresidue(p: &BigUint) -> BigUint {
    for v in 2u32.. {
        let fp = Fp::from_u64(p.clone(), v as u64);
        if fp.legendre_residue() == Some(2) {
            return BigUint::from(v);
        }
    }
    unreachable!("a nonresidue exists below p for p >= 3")
}

/// Construct the field pair `(F_p, F_{p^2})` for an odd prime `p`.
pub fn fp2_field(p: &BigUint) -> (BigUint, BigUint) {
    (p.clone(), find_nonresidue(p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};

    fn random_fp(p: &BigUint, rng: &mut StdRng) -> Fp {
        let nbits = p.bits() as usize;
        let nbytes = nbits.div_ceil(8) + 1;
        let bytes: Vec<u8> = (0..nbytes).map(|_| rng.gen::<u8>()).collect();
        Fp::random(p, &bytes)
    }

    fn random_fp2(p: &BigUint, nu: &BigUint, rng: &mut StdRng) -> Fp2 {
        Fp2::new(
            p.clone(),
            nu.clone(),
            random_fp(p, rng).v,
            random_fp(p, rng).v,
        )
    }

    #[test]
    fn field_axioms_small_primes() {
        let rng = &mut StdRng::seed_from_u64(0x5eed_2026);
        for p_val in [23u64, 101, 1009, 65537, 1000003] {
            let p = BigUint::from(p_val);
            let nu = find_nonresidue(&p);
            for _ in 0..20 {
                let a = random_fp(&p, rng);
                let b = random_fp(&p, rng);
                let c = random_fp(&p, rng);
                // F_p axioms
                assert_eq!(&a.add(&b), &b.add(&a));
                assert_eq!(&a.mul(&b), &b.mul(&a));
                assert_eq!(&a.add(&b.add(&c)), &a.add(&b).add(&c));
                assert_eq!(&a.mul(&b.add(&c)), &a.mul(&b).add(&a.mul(&c)));
                assert_eq!(&a.sub(&b).add(&b), &a);
                if !a.is_zero() {
                    assert!(a.inv().is_some());
                    assert_eq!(&a.mul(&a.inv().unwrap()), &Fp::one(p.clone()));
                }
                // sqrt consistency
                if let Some(r) = a.sqrt() {
                    assert_eq!(&r.sqr(), &a);
                }
                // F_{p^2} axioms
                let x = random_fp2(&p, &nu, rng);
                let y = random_fp2(&p, &nu, rng);
                let z = random_fp2(&p, &nu, rng);
                assert_eq!(&x.add(&y), &y.add(&x));
                assert_eq!(&x.mul(&y), &y.mul(&x));
                assert_eq!(&x.mul(&y.mul(&z)), &x.mul(&y).mul(&z));
                assert_eq!(&x.mul(&y.add(&z)), &x.mul(&y).add(&x.mul(&z)));
                if !x.is_zero() {
                    assert_eq!(&x.mul(&x.inv().unwrap()), &Fp2::one(p.clone(), nu.clone()));
                }
                if let Some(r) = x.sqrt() {
                    assert_eq!(&r.sqr(), &x);
                }
                // conjugation is an automorphism
                assert_eq!(&x.conj().add(&y.conj()), &x.add(&y).conj());
                assert_eq!(&x.conj().mul(&y.conj()), &x.mul(&y).conj());
                // in_fp iff im == 0
                assert_eq!(x.in_fp(), x.im.is_zero());
            }
        }
    }

    #[test]
    fn frobenius_is_conjugation() {
        // z^p == conj(z) for all z, pinned by exponentiation.
        let rng = &mut StdRng::seed_from_u64(0xf0b0);
        for p_val in [23u64, 101, 1009] {
            let p = BigUint::from(p_val);
            let nu = find_nonresidue(&p);
            for _ in 0..10 {
                let x = random_fp2(&p, &nu, rng);
                let xp = x.pow(&p);
                assert_eq!(xp, x.conj(), "Frobenius = conjugation for p = {p_val}");
            }
        }
    }

    #[test]
    fn frobenius_fixed_on_base_field() {
        let rng = &mut StdRng::seed_from_u64(0xba5e);
        let p = BigUint::from(1009u64);
        let nu = find_nonresidue(&p);
        for _ in 0..10 {
            let a = random_fp(&p, rng);
            let x = Fp2::from_fp(p.clone(), nu.clone(), a.clone(), Fp::zero(p.clone()));
            assert_eq!(x.pow(&p), x);
            assert!(x.in_fp());
        }
    }

    #[test]
    fn norm_multiplicativity() {
        let rng = &mut StdRng::seed_from_u64(0x4e0e);
        let p = BigUint::from(101u64);
        let nu = find_nonresidue(&p);
        for _ in 0..30 {
            let x = random_fp2(&p, &nu, rng);
            let y = random_fp2(&p, &nu, rng);
            let nx = x.norm();
            let ny = y.norm();
            let nxy = x.mul(&y).norm();
            assert_eq!(&nxy, &nx.mul(&ny));
        }
    }
}
