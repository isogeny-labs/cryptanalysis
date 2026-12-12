//! Independent verification primitives for the ladder module: Vélu
//! isogenies, curve-from-j, point counting, and the supersingularity test.
//!
//! Nothing here is on the attack path — the ladder itself only uses
//! j-invariants and modular polynomials.  These routines exist so that
//! every ladder output can be checked against genuinely computed
//! isogeny data (homomorphism property, point counts), not just against
//! itself.
//!
//! # The 2-isogeny formula used here
//!
//! For `E : y^2 = x^3 + ax + b` with kernel `{O, (e,0)}`, `e^3 + ae + b = 0`
//! (derived from the pole-structure ansatz `x' = x + c1/(x-e)` and the
//! invariant-differential relation `y'∘φ = y·dx'/dx`, and pinned by the
//! homomorphism test below):
//!
//! ```text
//! c1 = 3e^2 + a
//! phi(x,y) = ( x + c1/(x-e),  y*(1 - c1/(x-e)^2) )
//! E' : y^2 = x^3 + (-4a - 15e^2) x + (-8ae - 22e^3)
//! ```
//!
//! Sanity anchor (hand-checked): for `E : y^2 = x^3 + 1` (j = 0) with
//! kernel `(-1,0)` over Q this gives `E' : y^2 = x^3 - 15x + 22` with
//! `j(E') = 54000`, and indeed `Phi_2(54000, 0) = 54000^3 - 157464000000000
//! = 0`.

use num_bigint::{BigInt, BigUint};
use num_traits::{ToPrimitive, Zero};

use super::field::{Fp, Fp2};

/// A curve `y^2 = x^3 + ax + b` over `F_{p^2}` (short Weierstrass).
#[derive(Clone, Debug)]
pub struct Curve2 {
    pub a: Fp2,
    pub b: Fp2,
}

impl Curve2 {
    pub fn new(a: Fp2, b: Fp2) -> Curve2 {
        Curve2 { a, b }
    }

    /// The j-invariant `1728 * 4a^3 / (4a^3 + 27b^2)`.
    pub fn j_invariant(&self) -> Fp2 {
        let p = self.a.modulus().clone();
        let a3 = self.a.sqr().mul(&self.a);
        let b2 = self.b.sqr();
        let num = a3
            .mul_fp(&integer_as_fp(&p, 4))
            .mul_fp(&integer_as_fp(&p, 1728));
        let den = a3
            .mul_fp(&integer_as_fp(&p, 4))
            .add(&b2.mul_fp(&integer_as_fp(&p, 27)));
        num.mul(&den.inv().expect("nonzero discriminant"))
    }

    /// Discriminant factor `4a^3 + 27b^2` (must be nonzero).
    pub fn discriminant(&self) -> Fp2 {
        let p = self.a.modulus().clone();
        let a3 = self.a.sqr().mul(&self.a);
        let b2 = self.b.sqr();
        a3.mul_fp(&integer_as_fp(&p, 4))
            .add(&b2.mul_fp(&integer_as_fp(&p, 27)))
    }
}

fn integer_as_fp(p: &BigUint, v: i64) -> Fp {
    if v >= 0 {
        Fp::new(p.clone(), BigUint::from(v as u64))
    } else {
        let av = Fp::new(p.clone(), BigUint::from((-v) as u64));
        av.neg()
    }
}

fn integer_fp2(p: &BigUint, nu: &BigUint, v: i64) -> Fp2 {
    Fp2::from_fp(
        p.clone(),
        nu.clone(),
        integer_as_fp(p, v),
        Fp::zero(p.clone()),
    )
}

/// Build a curve with the given j-invariant.
///
/// For `j != 0, 1728` (mod p): `y^2 = x^3 + 27j(1728-j)x + 54j(1728-j)^2`
/// has j-invariant `j` (hand-verified: `4A^3/(4A^3+27B^2) = j/1728`).
/// For `j = 0`: `y^2 = x^3 + 1`; for `j = 1728`: `y^2 = x^3 + x`.
pub fn curve_from_j(j: &Fp2) -> Option<Curve2> {
    let p = j.modulus().clone();
    let nu = j.nonresidue().clone();
    if j.is_zero() {
        return Some(Curve2::new(
            Fp2::zero(p.clone(), nu.clone()),
            Fp2::one(p.clone(), nu.clone()),
        ));
    }
    let j1728 = integer_fp2(&p, &nu, 1728);
    if *j == j1728 {
        return Some(Curve2::new(
            Fp2::one(p.clone(), nu.clone()),
            Fp2::zero(p.clone(), nu.clone()),
        ));
    }
    let m = j1728.sub(j);
    let a = integer_fp2(&p, &nu, 27).mul(j).mul(&m);
    let b = integer_fp2(&p, &nu, 54).mul(j).mul(&m.sqr());
    Some(Curve2::new(a, b))
}

/// Number of `F_{p^2}`-points by brute force: `1 + sum_x (1 + chi(x^3+ax+b))`
/// where `chi` is the quadratic character of `F_{p^2}` (equals the Legendre
/// symbol of the norm).  Only for toy characteristics.
pub fn point_count_fq2(curve: &Curve2, p: &BigUint) -> BigInt {
    let nu = curve.a.nonresidue().clone();
    let pb = p.to_u64().expect("toy p fits u64");
    let mut total = BigInt::from(1i64); // point at infinity
    for re in 0..pb {
        for im in 0..pb {
            let x = Fp2::new(p.clone(), nu.clone(), re.into(), im.into());
            let rhs = x.sqr().mul(&x).add(&curve.a.mul(&x)).add(&curve.b);
            if rhs.is_zero() {
                total += BigInt::from(1i64);
            } else {
                let n = rhs.norm();
                match n.legendre_residue() {
                    Some(1) => total += BigInt::from(2i64),
                    Some(2) => {} // 0 points
                    _ => unreachable!(),
                }
            }
        }
    }
    total
}

/// Number of `F_p`-points of `y^2 = x^3 + ax + b` by brute force.
pub fn point_count_fp(a: &Fp, b: &Fp) -> BigInt {
    let p = a.modulus();
    let pb = p.to_u64().expect("toy p fits u64");
    let mut total = BigInt::from(1i64);
    for x in 0..pb {
        let xx = Fp::new(p.clone(), x.into());
        let rhs = xx.sqr().mul(&xx).add(&a.mul(&xx)).add(b);
        if rhs.is_zero() {
            total += BigInt::from(1i64);
        } else if rhs.is_square() {
            total += BigInt::from(2i64);
        }
    }
    total
}

/// A curve over `F_p` with the given `F_p`-rational j-invariant (same
/// construction as [`curve_from_j`], restricted to `F_p`).
pub fn curve_from_j_fp(j: &Fp) -> Option<(Fp, Fp)> {
    let p = j.modulus().clone();
    if j.is_zero() {
        return Some((Fp::zero(p.clone()), Fp::one(p.clone())));
    }
    let j1728 = integer_as_fp(&p, 1728);
    if *j == j1728 {
        return Some((Fp::one(p.clone()), Fp::zero(p.clone())));
    }
    let m = j1728.sub(j);
    let a = integer_as_fp(&p, 27).mul(j).mul(&m);
    let b = integer_as_fp(&p, 54).mul(j).mul(&m.sqr());
    Some((a, b))
}

/// Supersingularity test over `F_{p^2}`: `t' = p^2 + 1 - #E` must satisfy
/// `t' ≡ 0 mod p` (equivalently `#E ≡ 1 mod p`).
pub fn is_supersingular_fq2(curve: &Curve2, p: &BigUint) -> bool {
    let n = point_count_fq2(curve, p);
    let pb = BigInt::from(p.clone());
    let p2 = &pb * &pb + BigInt::from(1i64);
    let t = &p2 - &n;
    (&t % &pb).is_zero()
}

/// A rational point on `Curve2` (affine), for the homomorphism test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pt {
    pub x: Fp2,
    pub y: Fp2,
}

/// Point doubling on `Curve2`.
pub fn pt_double(curve: &Curve2, pt: &Pt) -> Option<Pt> {
    if pt.y.is_zero() {
        return None;
    }
    let p = curve.a.modulus().clone();
    let nu = curve.a.nonresidue().clone();
    let num = pt.x.sqr().mul_fp(&integer_as_fp(&p, 3)).add(&curve.a);
    let den = integer_fp2(&p, &nu, 2).mul(&pt.y);
    let den_inv = den.inv()?;
    let lambda = num.mul(&den_inv);
    let x3 = lambda.sqr().sub(&pt.x).sub(&pt.x);
    let y3 = lambda.mul(&pt.x.sub(&x3)).sub(&pt.y);
    Some(Pt { x: x3, y: y3 })
}

/// Point addition on `Curve2`.
pub fn pt_add(curve: &Curve2, p1: &Pt, p2: &Pt) -> Option<Pt> {
    if p1.x == p2.x {
        if p1.y.add(&p2.y).is_zero() {
            return None; // point at infinity
        }
        return pt_double(curve, p1);
    }
    let lambda = p2.y.sub(&p1.y).mul(&p2.x.sub(&p1.x).inv()?);
    let x3 = lambda.sqr().sub(&p1.x).sub(&p2.x);
    let y3 = lambda.mul(&p1.x.sub(&x3)).sub(&p1.y);
    Some(Pt { x: x3, y: y3 })
}

/// Scalar multiplication `[k]P` on `Curve2` (double-and-add over the
/// big-endian bytes of `k`; `k >= 0`; `k = 0` gives None = infinity).
pub fn pt_mul(curve: &Curve2, pt: &Pt, k: &BigInt) -> Option<Pt> {
    if k.is_zero() {
        return None;
    }
    let kb = k.to_bytes_be().1;
    let mut acc: Option<Pt> = None;
    for &byte in kb.iter() {
        for bit in (0..8).rev() {
            if let Some(a) = acc.take() {
                acc = pt_double(curve, &a);
            }
            if (byte >> bit) & 1 == 1 {
                acc = Some(match acc {
                    Some(a) => pt_add(curve, &a, pt)?,
                    None => pt.clone(),
                });
            }
        }
    }
    acc
}

/// Random point on `Curve2` (random x, test for y).  Retries.
pub fn random_point(curve: &Curve2, p: &BigUint, rng: &mut impl rand::Rng) -> Option<Pt> {
    let nu = curve.a.nonresidue().clone();
    let nbits = p.bits() as usize;
    let nbytes = nbits.div_ceil(8) + 1;
    for _ in 0..1000 {
        let bytes1: Vec<u8> = (0..nbytes).map(|_| rng.gen()).collect();
        let bytes2: Vec<u8> = (0..nbytes).map(|_| rng.gen()).collect();
        let x = Fp2::new(
            p.clone(),
            nu.clone(),
            Fp::random(p, &bytes1).to_biguint(),
            Fp::random(p, &bytes2).to_biguint(),
        );
        let rhs = x.sqr().mul(&x).add(&curve.a.mul(&x)).add(&curve.b);
        if let Some(y) = rhs.sqrt() {
            return Some(Pt { x, y });
        }
    }
    None
}

/// The 2-isogeny with kernel `{O, (e,0)}` on `y^2 = x^3 + ax + b`:
/// codomain curve and the evaluation map.
pub struct Iso2 {
    /// Codomain `(a', b')`.
    pub codomain: (Fp2, Fp2),
    /// `c1 = 3e^2 + a`; the map is `x' = x + c1/(x-e)`,
    /// `y' = y*(1 - c1/(x-e)^2)`.
    pub c1: Fp2,
    pub e: Fp2,
}

impl Iso2 {
    pub fn new(curve: &Curve2, e: &Fp2) -> Option<Iso2> {
        // check e is a root of x^3 + ax + b
        let lhs = e.sqr().mul(e).add(&curve.a.mul(e)).add(&curve.b);
        if !lhs.is_zero() {
            return None;
        }
        let p = curve.a.modulus().clone();
        let c1 = e.sqr().mul_fp(&integer_as_fp(&p, 3)).add(&curve.a);
        let e2 = e.sqr();
        let e3 = e2.mul(e);
        let a_prime = curve
            .a
            .mul_fp(&integer_as_fp(&p, -4))
            .sub(&e2.mul_fp(&integer_as_fp(&p, 15)));
        let b_prime = curve
            .a
            .mul(e)
            .mul_fp(&integer_as_fp(&p, -8))
            .sub(&e3.mul_fp(&integer_as_fp(&p, 22)));
        Some(Iso2 {
            codomain: (a_prime, b_prime),
            c1,
            e: e.clone(),
        })
    }

    /// Evaluate the isogeny at a point (None at the kernel point and O).
    pub fn eval(&self, pt: &Pt) -> Option<(Fp2, Fp2)> {
        let u = pt.x.sub(&self.e);
        let u_inv = u.inv()?;
        let xp = pt.x.add(&self.c1.mul(&u_inv));
        let u2_inv = u_inv.sqr();
        let one = Fp2::one(self.e.modulus().clone(), self.e.nonresidue().clone());
        let factor = one.sub(&self.c1.mul(&u2_inv));
        let yp = pt.y.mul(&factor);
        Some((xp, yp))
    }
}

#[cfg(test)]
mod tests {
    use super::super::field::find_nonresidue;
    use super::*;
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};

    fn setup(p_val: u64) -> (BigUint, BigUint) {
        let p = BigUint::from(p_val);
        let nu = find_nonresidue(&p);
        (p, nu)
    }

    fn rand_fp(p: &BigUint, rng: &mut StdRng) -> BigUint {
        let nbits = p.bits() as usize;
        let nbytes = nbits.div_ceil(8) + 1;
        let bytes: Vec<u8> = (0..nbytes).map(|_| rng.gen()).collect();
        Fp::random(p, &bytes).to_biguint()
    }

    #[test]
    fn curve_from_j_has_correct_j() {
        let (p, nu) = setup(1009);
        let mut rng = StdRng::seed_from_u64(3);
        for _ in 0..20 {
            let j = Fp2::new(
                p.clone(),
                nu.clone(),
                rand_fp(&p, &mut rng),
                BigUint::zero(),
            );
            let curve = curve_from_j(&j).expect("curve exists");
            assert!(!curve.discriminant().is_zero(), "nonsingular");
            assert_eq!(curve.j_invariant(), j, "curve_from_j(j) has j-invariant j");
        }
    }

    #[test]
    fn j0_and_1728_special_cases() {
        let (p, nu) = setup(1009);
        let zero = Fp2::zero(p.clone(), nu.clone());
        let c0 = curve_from_j(&zero).unwrap();
        assert_eq!(c0.j_invariant(), zero);
        let j1728 = integer_fp2(&p, &nu, 1728);
        let c1 = curve_from_j(&j1728).unwrap();
        assert_eq!(c1.j_invariant(), j1728);
    }

    #[test]
    fn velu2_is_a_homomorphism() {
        let (p, nu) = setup(1009);
        let mut rng = StdRng::seed_from_u64(5);
        for trial in 0..6 {
            // random curve with a rational 2-torsion point: pick e and a,
            // then b = -(e^3 + a e)
            let e = Fp2::new(
                p.clone(),
                nu.clone(),
                rand_fp(&p, &mut rng),
                BigUint::zero(),
            );
            let a = Fp2::new(
                p.clone(),
                nu.clone(),
                rand_fp(&p, &mut rng),
                BigUint::zero(),
            );
            let b = e.sqr().mul(&e).add(&a.mul(&e)).neg();
            let curve = Curve2::new(a, b);
            if curve.discriminant().is_zero() {
                continue;
            }
            let iso = Iso2::new(&curve, &e).expect("e is a root");
            let codomain = Curve2::new(iso.codomain.0.clone(), iso.codomain.1.clone());
            // kernel point maps to infinity
            let kpt = Pt {
                x: e.clone(),
                y: Fp2::zero(p.clone(), nu.clone()),
            };
            assert!(iso.eval(&kpt).is_none(), "kernel point -> O");
            // homomorphism on random points
            for _ in 0..4 {
                let (p1, p2) = match (
                    random_point(&curve, &p, &mut rng),
                    random_point(&curve, &p, &mut rng),
                ) {
                    (Some(a), Some(b)) => (a, b),
                    _ => continue,
                };
                let img1 = iso.eval(&p1).expect("p1 not in kernel");
                let img2 = iso.eval(&p2).expect("p2 not in kernel");
                let on_cod = |x: &Fp2, y: &Fp2| -> bool {
                    let lhs = y.sqr();
                    let rhs = x.sqr().mul(x).add(&codomain.a.mul(x)).add(&codomain.b);
                    lhs == rhs
                };
                assert!(on_cod(&img1.0, &img1.1), "image on codomain");
                assert!(on_cod(&img2.0, &img2.1), "image on codomain");
                if let Some(sum) = pt_add(&curve, &p1, &p2) {
                    let img_sum = iso.eval(&sum);
                    let sum_img = pt_add(
                        &codomain,
                        &Pt {
                            x: img1.0,
                            y: img1.1,
                        },
                        &Pt {
                            x: img2.0,
                            y: img2.1,
                        },
                    )
                    .map(|pt| (pt.x, pt.y));
                    match (img_sum, sum_img) {
                        (Some(a), Some(b)) => assert_eq!(a, b, "homomorphism (trial {trial})"),
                        (None, None) => {}
                        _ => panic!("mixed infinity (trial {trial})"),
                    }
                }
            }
        }
    }

    #[test]
    fn point_count_supersingular_small_prime() {
        // p = 23 (3 mod 4): y^2 = x^3 + x is supersingular (t = 0 over F_p,
        // hence t' = t^2 - 2p = -2p = 0 mod p over F_{p^2}).
        let (p, nu) = setup(23);
        let curve = Curve2::new(
            Fp2::one(p.clone(), nu.clone()),
            Fp2::zero(p.clone(), nu.clone()),
        );
        assert!(
            is_supersingular_fq2(&curve, &p),
            "y^2=x^3+x is supersingular for p=23"
        );
        // and there exist ordinary curves over F_{23^2}
        let mut rng = StdRng::seed_from_u64(9);
        let mut found_ordinary = false;
        for _ in 0..200 {
            let a = Fp2::new(
                p.clone(),
                nu.clone(),
                rand_fp(&p, &mut rng),
                rand_fp(&p, &mut rng),
            );
            let b = Fp2::new(
                p.clone(),
                nu.clone(),
                rand_fp(&p, &mut rng),
                rand_fp(&p, &mut rng),
            );
            let c = Curve2::new(a, b);
            if c.discriminant().is_zero() {
                continue;
            }
            if !is_supersingular_fq2(&c, &p) {
                found_ordinary = true;
                break;
            }
        }
        assert!(found_ordinary, "found an ordinary curve over F_23^2");
    }

    #[test]
    fn pt_mul_matches_repeated_addition() {
        let (p, nu) = setup(101);
        let curve = Curve2::new(
            Fp2::from_fp(
                p.clone(),
                nu.clone(),
                Fp::from_u64(p.clone(), 1),
                Fp::zero(p.clone()),
            ),
            Fp2::from_fp(
                p.clone(),
                nu.clone(),
                Fp::from_u64(p.clone(), 1),
                Fp::zero(p.clone()),
            ),
        );
        let mut rng = StdRng::seed_from_u64(13);
        let pt = random_point(&curve, &p, &mut rng).expect("point");
        let mut acc = pt.clone();
        for k in 1..8 {
            let via_mul = pt_mul(&curve, &pt, &BigInt::from(k)).expect("mul");
            assert_eq!(via_mul, acc, "[{k}]P matches repeated addition");
            acc = pt_add(&curve, &acc, &pt).expect("add");
        }
    }
}
