//! Port of the Gaussian-integer modular/centered recovery definitions from
//! Lean `certified/auxiliary/Moment.lean`: `bits`, `amplitude`,
//! `Centered`, and modular arithmetic in `Z[i]/(2^k)`.

use num_bigint::{BigInt, BigUint, Sign};
use num_rational::BigRational;
use num_traits::{One, Signed, Zero};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GaussianInt {
    pub re: BigInt,
    pub im: BigInt,
}

impl GaussianInt {
    pub fn new(re: BigInt, im: BigInt) -> Self { Self { re, im } }
    pub fn zero() -> Self { Self { re: BigInt::zero(), im: BigInt::zero() } }
    pub fn one() -> Self { Self { re: BigInt::one(), im: BigInt::zero() } }
    pub fn add(&self, o: &Self) -> Self { Self { re: &self.re + &o.re, im: &self.im + &o.im } }
    pub fn sub(&self, o: &Self) -> Self { Self { re: &self.re - &o.re, im: &self.im - &o.im } }
    pub fn mul(&self, o: &Self) -> Self {
        Self {
            re: &self.re * &o.re - &self.im * &o.im,
            im: &self.re * &o.im + &self.im * &o.re,
        }
    }
    pub fn norm(&self) -> f64 {
        let r = self.re.to_string().parse::<f64>().unwrap_or(0.0);
        let i = self.im.to_string().parse::<f64>().unwrap_or(0.0);
        (r * r + i * i).sqrt()
    }
}

/// `Nat.clog 2 D`: least `b` with `D <= 2^b`.
pub fn nat_clog2(d: u64) -> u64 {
    if d <= 1 { 0 } else { 64 - (d - 1).leading_zeros() as u64 }
}

/// Lean `Moment.bits s h D = h*(s+1) + ceil(log2 D) + 4`.
pub fn recovery_bits(s: u64, h: u64, d: u64) -> u64 {
    h * (s + 1) + nat_clog2(d) + 4
}

/// Lean `Moment.amplitude s h D = 2^(h*(s+1)) * D`.
pub fn recovery_amplitude(s: u64, h: u64, d: u64) -> BigUint {
    (BigUint::one() << (h * (s + 1))) * BigUint::from(d)
}

/// `Nat.clog 2 D` for an arbitrary positive `BigInt`.
pub fn nat_clog2_big(d: &BigInt) -> u64 {
    if *d <= BigInt::one() { return 0; }
    let x = (d - BigInt::one()).magnitude().clone();
    x.bits()
}

/// Lean `Moment.bits s h D` with arbitrary-precision `D`.
pub fn recovery_bits_big(s: u64, h: u64, d: &BigInt) -> u64 {
    h * (s + 1) + nat_clog2_big(d) + 4
}

/// Lean `Moment.amplitude s h D` with arbitrary-precision `D`.
pub fn recovery_amplitude_big(s: u64, h: u64, d: &BigInt) -> BigInt {
    (BigInt::one() << (h * (s + 1)) as usize) * d
}

/// Lean `Moment.Centered k z`: strict centred signed range in both parts.
pub fn centered(k: u64, z: &GaussianInt) -> bool {
    let bound = BigInt::one() << k;
    let two = BigInt::from(2i64);
    &two * z.re.abs() < bound && &two * z.im.abs() < bound
}

/// Reduced representative in `Z[i]/(2^k)`.
pub fn reduce_gaussian(k: u64, z: &GaussianInt) -> GaussianInt {
    let m = BigInt::one() << k;
    GaussianInt { re: z.re.modpow(&BigInt::one(), &m), im: z.im.modpow(&BigInt::one(), &m) }
}

/// Lean `Moment.amplitude_bound`: `2 * (amplitude * 2) < 2^bits`.
pub fn amplitude_bound_holds(s: u64, h: u64, d: u64) -> bool {
    let amp = recovery_amplitude(s, h, d);
    let lhs = BigUint::from(4u8) * amp;
    let rhs = BigUint::one() << recovery_bits(s, h, d);
    lhs < rhs
}


fn mod_pow2(x: &BigInt, k: u64) -> BigInt {
    let m = BigInt::one() << k;
    let mut r = x % &m;
    if r.is_negative() { r += &m; }
    r
}

/// Signed centered lift from `Z[i]/(2^k)`, if the residue lies strictly
/// within the centered box `2|Re|,2|Im| < 2^k`.
pub fn centered_lift(k: u64, residue: &GaussianInt) -> Option<GaussianInt> {
    let m = BigInt::one() << k;
    let half = &m >> 1u32;
    let lift = |x: &BigInt| -> Option<BigInt> {
        let r = mod_pow2(x, k);
        if r < half {
            Some(r)
        } else {
            let neg = &m - &r;
            if neg < half { Some(-neg) } else { None } // boundary not strictly centered
        }
    };
    Some(GaussianInt {
        re: lift(&residue.re)?,
        im: lift(&residue.im)?,
    })
}

/// Inverse of an odd integer modulo `2^k`.
pub fn invert_odd_mod_2k(d: &BigInt, k: u64) -> Result<BigInt, String> {
    if (d % 2i32).is_zero() {
        return Err("denominator is not odd".into());
    }
    let m = BigInt::one() << k;
    let (mut old_r, mut r) = (mod_pow2(d, k), m.clone());
    let (mut old_s, mut s) = (BigInt::one(), BigInt::zero());
    while !r.is_zero() {
        let q = &old_r / &r;
        let nr = &old_r - &q * &r;
        old_r = r;
        r = nr;
        let ns = &old_s - &q * &s;
        old_s = s;
        s = ns;
    }
    if old_r != BigInt::one() {
        return Err("denominator is not invertible modulo 2^k".into());
    }
    Ok(mod_pow2(&old_s, k))
}

/// Port of the readout step in Lean `Moment.recover_of_total`: given the
/// path-total residue `P = pathTotal L W mod 2^k`, return the unique centered
/// Gaussian integer `z` satisfying `reduce_k z = D * P`.
pub fn recover_centered_from_path_total(
    k: u64,
    denominator: &BigInt,
    path_total_residue: &GaussianInt,
) -> Result<GaussianInt, String> {
    let scaled = GaussianInt {
        re: mod_pow2(&(denominator * &path_total_residue.re), k),
        im: mod_pow2(&(denominator * &path_total_residue.im), k),
    };
    centered_lift(k, &scaled).ok_or_else(|| "residue has no strict centered lift".into())
}


/// Gaussian rational `a+bi` with exact `BigRational` coordinates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GaussianQ {
    pub re: BigRational,
    pub im: BigRational,
}

fn v2_big(n: BigInt) -> u64 {
    if n.is_zero() { return 0; }
    let mut x = n.magnitude().clone();
    let mut c = 0u64;
    while !x.is_zero() && !x.bit(0) {
        x >>= 1u32;
        c += 1;
    }
    c
}

impl GaussianQ {
    pub fn new(re: BigRational, im: BigRational) -> Self { Self { re, im } }
    pub fn zero() -> Self { Self { re: BigRational::zero(), im: BigRational::zero() } }
    pub fn one() -> Self { Self { re: BigRational::one(), im: BigRational::zero() } }
    pub fn from_rat(r: BigRational) -> Self { Self { re: r, im: BigRational::zero() } }
    pub fn from_i64(v: i64) -> Self {
        Self::from_rat(BigRational::from_integer(BigInt::from(v)))
    }
    pub fn add(&self, o: &Self) -> Self { Self { re: &self.re + &o.re, im: &self.im + &o.im } }
    pub fn sub(&self, o: &Self) -> Self { Self { re: &self.re - &o.re, im: &self.im - &o.im } }
    pub fn mul(&self, o: &Self) -> Self {
        Self {
            re: &self.re * &o.re - &self.im * &o.im,
            im: &self.re * &o.im + &self.im * &o.re,
        }
    }
    pub fn scale(&self, r: &BigRational) -> Self { Self { re: &self.re * r, im: &self.im * r } }
    pub fn inv(&self) -> Option<Self> {
        let den = &self.re * &self.re + &self.im * &self.im;
        if den.is_zero() { return None; }
        Some(Self { re: &self.re / &den, im: -&self.im / &den })
    }
    pub fn div(&self, o: &Self) -> Option<Self> { Some(self.mul(&o.inv()?)) }

    /// Minimal `h` such that `2^h * z` has odd denominator in both
    /// coordinates (the Lean `Moment.height` for Gaussian rationals).
    pub fn height(&self) -> u64 {
        let dr = v2_big(self.re.denom().clone());
        let di = v2_big(self.im.denom().clone());
        dr.max(di)
    }

    /// Whether after scaling by `2^h` both coordinates have odd denominator.
    pub fn has_odd_den_after_scale(&self, h: u64) -> bool {
        let scale = BigRational::from_integer(BigInt::one() << h);
        let r = &self.re * &scale;
        let i = &self.im * &scale;
        v2_big(r.denom().clone()) == 0 && v2_big(i.denom().clone()) == 0
    }
}

/// Lean `Moment.commonScale`: maximum binary denominator height over all
/// transfer blocks and vertex vectors.
pub fn common_scale_gaussian_q(blocks: &[GaussianQ], vertices: &[GaussianQ]) -> u64 {
    blocks.iter().chain(vertices.iter()).map(GaussianQ::height).max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lean_moment_bits_and_amplitude_bounds() {
        for &(s, h, d) in &[(1u64, 0u64, 1u64), (4, 3, 17), (11, 20, 12345)] {
            assert!(amplitude_bound_holds(s, h, d), "s={s} h={h} d={d}");
            let amp = recovery_amplitude(s, h, d);
            let bits = recovery_bits(s, h, d);
            assert_eq!(bits, h * (s + 1) + nat_clog2(d) + 4);
            assert!(BigUint::from(4u8) * &amp < (BigUint::one() << bits));
        }
        // Centered range check and Gaussian multiplication/mod reduction.
        let z = GaussianInt::new(BigInt::from(-3i64), BigInt::from(2i64));
        assert!(centered(4, &z)); // 2*3=6<16
        assert!(!centered(2, &z)); // 6 !< 4
        let w = GaussianInt::new(BigInt::from(1i64), BigInt::from(-1i64));
        let prod = z.mul(&w); // (-3+2i)(1-i)= -1+5i
        assert_eq!(prod.re, BigInt::from(-1i64));
        assert_eq!(prod.im, BigInt::from(5u8));
        let r = reduce_gaussian(3, &prod); // mod 8
        assert_eq!(r.re, BigInt::from(7u8));
        assert_eq!(r.im, BigInt::from(5u8));
    }
    #[test]
    fn centered_recovery_inverts_denominator_on_gaussian_residues() {
        let k = 12u64;
        let d = BigInt::from(7u8);
        let z = GaussianInt::new(BigInt::from(-17i64), BigInt::from(23i64));
        assert!(centered(k, &z));
        let inv_d = invert_odd_mod_2k(&d, k).unwrap();
        let path = GaussianInt {
            re: mod_pow2(&(&z.re * &inv_d), k),
            im: mod_pow2(&(&z.im * &inv_d), k),
        };
        let recovered = recover_centered_from_path_total(k, &d, &path).unwrap();
        assert_eq!(recovered, z);
        // Boundary half-residue has no strict centered lift.
        let boundary = GaussianInt::new(BigInt::one() << (k - 1), BigInt::zero());
        assert!(centered_lift(k, &boundary).is_none());
    }

    #[test]
    fn gaussian_rational_height_and_common_scale() {
        let r = BigRational::new(BigInt::from(3u8), BigInt::from(8u8)); // 2^3 denom
        let i = BigRational::new(BigInt::from(5u8), BigInt::from(4u8)); // 2^2 denom
        let z = GaussianQ::new(r, i);
        assert_eq!(z.height(), 3);
        assert!(!z.has_odd_den_after_scale(2));
        assert!(z.has_odd_den_after_scale(3));
        let common = common_scale_gaussian_q(&[z.clone()], &[GaussianQ::zero()]);
        assert_eq!(common, 3);
    }

}
