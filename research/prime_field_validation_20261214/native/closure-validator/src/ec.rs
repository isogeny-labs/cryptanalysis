//! Prime-field arithmetic written for this validator (no producer code).
//!
//! `curve_order` counts #E(F_p) for `y^2 = x^3 + a x + b` by a Legendre-symbol
//! sum, so every group order `N`/`r` used below is re-derived here from the
//! frozen curve parameters instead of being read from a producer's receipt.
//! `SplitMix64` drives the pre-committed `msolve_recheck` stream of
//! `SEEDS.json` (the stream's SHA-256 is pinned there; its first 8 bytes
//! big-endian are the state).

/// (a * b) mod p without overflow on 64-bit primes below 2^63.
pub fn mul_mod(a: u64, b: u64, p: u64) -> u64 {
    ((a as u128 * b as u128) % p as u128) as u64
}

pub fn pow_mod(mut b: u64, mut e: u64, p: u64) -> u64 {
    let mut r = 1u64 % p;
    b %= p;
    while e > 0 {
        if e & 1 == 1 {
            r = mul_mod(r, b, p);
        }
        b = mul_mod(b, b, p);
        e >>= 1;
    }
    r
}

/// Legendre symbol of x mod p (p an odd prime): -1, 0 or 1. Returns 2 if p
/// is not prime (Euler's criterion fails), so a wrong modulus is never silent.
pub fn legendre(x: u64, p: u64) -> i32 {
    let x = x % p;
    if x == 0 {
        return 0;
    }
    match pow_mod(x, (p - 1) / 2, p) {
        1 => 1,
        t if t == p - 1 => -1,
        _ => 2,
    }
}

/// #E(F_p) = p + 1 + sum_x chi(x^3 + a x + b). Valid for p < 2^21 so x^3 fits.
pub fn curve_order(p: u64, a: u64, b: u64) -> u64 {
    assert!(p < (1 << 21), "x^3 must fit in u64");
    let mut s: i64 = 0;
    for x in 0..p {
        let v = (x * x % p * x + a % p * x + b % p) % p;
        s += legendre(v, p) as i64;
    }
    (p as i64 + 1 + s) as u64
}

pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2u64;
    while d * d <= n {
        if n.is_multiple_of(d) {
            return false;
        }
        d += 1;
    }
    true
}

pub fn hex_bytes(hex: &str) -> Option<Vec<u8>> {
    let h = hex.trim();
    if !h.len().is_multiple_of(2) || !h.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    (0..h.len() / 2)
        .map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).ok())
        .collect()
}

pub struct SplitMix64(pub u64);

impl SplitMix64 {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform enough for n << 2^64 (rejection-free; bias below 2^-48).
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }

    /// First 8 bytes big-endian of a 32-byte stream hash (`SEEDS.json` rule).
    pub fn from_stream_hash(hex: &str) -> Option<SplitMix64> {
        let b = hex_bytes(hex)?;
        if b.len() != 32 {
            return None;
        }
        let mut s = 0u64;
        for x in &b[..8] {
            s = (s << 8) | *x as u64;
        }
        Some(SplitMix64(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legendre_and_order_on_a_textbook_curve() {
        // y^2 = x^3 + 2x + 2 over F_5: chi(2)=-1, chi(0)=0, chi(4)=+1, chi(0)=0,
        // chi(4)=+1, so #E = 5 + 1 + 1 = 7.
        assert_eq!(curve_order(5, 2, 2), 7);
        // Hasse: |N - (p+1)| <= 2 sqrt(p) for every curve.
        let n = curve_order(11, 1, 6);
        assert!((7..=17).contains(&n), "N={n} outside Hasse interval");
        assert_eq!(curve_order(5, 0, 1), 6, "y^2 = x^3 + 1 over F_5 supersingular: N = p + 1");
        assert_eq!(legendre(0, 7), 0);
        assert_eq!(legendre(1, 7), 1);
        assert_eq!(legendre(2, 7), 1);
        assert_eq!(legendre(3, 7), -1);
        // 15 is not prime: Euler's criterion breaks and must be reported.
        assert_eq!(legendre(2, 15), 2);
    }

    #[test]
    fn primes_and_hex() {
        assert!(is_prime(139) && is_prime(997) && is_prime(4129) && is_prime(8219));
        assert!(!is_prime(1) && !is_prime(1954));
        assert_eq!(hex_bytes("00ff").unwrap(), vec![0u8, 255]);
        assert!(hex_bytes("abc").is_none());
        let s = SplitMix64::from_stream_hash("0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20").unwrap();
        assert_eq!(s.0, 0x0102_0304_0506_0708);
        // splitmix64 reference vector: state 0 -> first output 0xE220_A839_7B1D_CDaf
        let mut g = SplitMix64(0);
        assert_eq!(g.next_u64(), 0xE220_A839_7B1D_CDAF);
    }
}
