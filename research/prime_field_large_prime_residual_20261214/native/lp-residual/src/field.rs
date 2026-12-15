//! Modular arithmetic over a prime modulus below 2^32, with charged counters.
//!
//! Every multiplication and every inversion performed anywhere in this crate
//! goes through this module, so the counters are the cost accounting boundary.
//! `mul` and `inv` are counted separately, as the repository's cost-accounting
//! rule requires; additions are counted too but are never reported as a
//! headline unit. The counters are process-global for a single thread and are
//! read and reset explicitly around each charged interval.

use std::cell::Cell;

thread_local! {
    static F_MUL: Cell<u64> = const { Cell::new(0) };
    static F_INV: Cell<u64> = const { Cell::new(0) };
    static F_ADD: Cell<u64> = const { Cell::new(0) };
    static G_OPS: Cell<u64> = const { Cell::new(0) };
    static LOOKUPS: Cell<u64> = const { Cell::new(0) };
}

/// A snapshot of the charged counters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
    /// Field multiplications (and squarings).
    pub fmul: u64,
    /// Field inversions.
    pub finv: u64,
    /// Field additions and subtractions.
    pub fadd: u64,
    /// Elliptic-curve group operations (one addition or one doubling).
    pub gops: u64,
    /// Table lookups (one probe of an abscissa-indexed index). Counted
    /// separately from arithmetic, as the lead's frozen protocol requires.
    pub lookups: u64,
}

impl Counters {
    /// Read the live counters.
    pub fn read() -> Self {
        Self {
            fmul: F_MUL.with(|c| c.get()),
            finv: F_INV.with(|c| c.get()),
            fadd: F_ADD.with(|c| c.get()),
            gops: G_OPS.with(|c| c.get()),
            lookups: LOOKUPS.with(|c| c.get()),
        }
    }

    /// `self - earlier`, the work charged between two snapshots.
    pub fn since(&self, earlier: &Counters) -> Counters {
        Counters {
            fmul: self.fmul - earlier.fmul,
            finv: self.finv - earlier.finv,
            fadd: self.fadd - earlier.fadd,
            gops: self.gops - earlier.gops,
            lookups: self.lookups - earlier.lookups,
        }
    }

    /// Componentwise sum.
    pub fn plus(&self, other: &Counters) -> Counters {
        Counters {
            fmul: self.fmul + other.fmul,
            finv: self.finv + other.finv,
            fadd: self.fadd + other.fadd,
            gops: self.gops + other.gops,
            lookups: self.lookups + other.lookups,
        }
    }

    /// Field-operation total with inversions charged at `inv_cost` multiplications.
    ///
    /// `inv_cost` is a declared conversion, not a measurement; the raw `fmul`
    /// and `finv` columns are always reported next to it.
    pub fn field_ops(&self, inv_cost: u64) -> u64 {
        self.fmul + self.finv * inv_cost + self.fadd
    }

    /// The lead's charged unit: adds + muls + invs, each counted once, with
    /// lookups reported separately and never folded in.
    pub fn charged_ops(&self) -> u64 {
        self.fmul + self.finv + self.fadd
    }
}

/// Charge one group operation.
#[inline]
pub fn charge_group_op() {
    G_OPS.with(|c| c.set(c.get() + 1));
}

/// Charge one table lookup.
#[inline]
pub fn charge_lookup() {
    LOOKUPS.with(|c| c.set(c.get() + 1));
}

/// `a * b mod p`, charged.
#[inline]
pub fn mulmod(a: u64, b: u64, p: u64) -> u64 {
    F_MUL.with(|c| c.set(c.get() + 1));
    (a as u128 * b as u128 % p as u128) as u64
}

/// `a + b mod p`, charged.
#[inline]
pub fn addmod(a: u64, b: u64, p: u64) -> u64 {
    F_ADD.with(|c| c.set(c.get() + 1));
    let s = a + b;
    if s >= p {
        s - p
    } else {
        s
    }
}

/// `a - b mod p`, charged.
#[inline]
pub fn submod(a: u64, b: u64, p: u64) -> u64 {
    F_ADD.with(|c| c.set(c.get() + 1));
    if a >= b {
        a - b
    } else {
        a + p - b
    }
}

/// `-a mod p`, charged as one addition when nonzero.
#[inline]
pub fn negmod(a: u64, p: u64) -> u64 {
    if a == 0 {
        0
    } else {
        F_ADD.with(|c| c.set(c.get() + 1));
        p - a
    }
}

/// `a^e mod p` by square and multiply, every multiplication charged.
pub fn powmod(a: u64, e: u64, p: u64) -> u64 {
    let mut base = a % p;
    let mut acc = 1u64;
    let mut e = e;
    while e > 0 {
        if e & 1 == 1 {
            acc = mulmod(acc, base, p);
        }
        base = mulmod(base, base, p);
        e >>= 1;
    }
    acc
}

/// `a^{-1} mod p` by the binary extended Euclidean algorithm. Charged as one
/// inversion; its internal shifts and subtractions are not charged again, so
/// `finv` must be converted with an explicit `inv_cost` before being added to
/// `fmul`. Panics when `a mod p == 0`.
pub fn invmod(a: u64, p: u64) -> u64 {
    F_INV.with(|c| c.set(c.get() + 1));
    let a = a % p;
    assert!(a != 0, "invmod(0)");
    // Extended Euclid on (a, p).
    let (mut old_r, mut r) = (a as i128, p as i128);
    let (mut old_s, mut s) = (1i128, 0i128);
    while r != 0 {
        let q = old_r / r;
        let nr = old_r - q * r;
        old_r = r;
        r = nr;
        let ns = old_s - q * s;
        old_s = s;
        s = ns;
    }
    debug_assert_eq!(old_r, 1, "invmod of a non-unit");
    let m = p as i128;
    (((old_s % m) + m) % m) as u64
}

/// Deterministic Miller-Rabin for every `u64` (the first 12 prime bases are a
/// complete witness set below 3.3 * 10^24). Not charged: it is fixture
/// construction, outside every measured interval.
pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for p in [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n.is_multiple_of(p) {
            return n == p;
        }
    }
    let mut d = n - 1;
    let mut s = 0u32;
    while d.is_multiple_of(2) {
        d /= 2;
        s += 1;
    }
    'base: for a in [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        let mut x = pow_uncharged(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = (x as u128 * x as u128 % n as u128) as u64;
            if x == n - 1 {
                continue 'base;
            }
        }
        return false;
    }
    true
}

/// Uncharged modular exponentiation, for fixture construction only.
pub fn pow_uncharged(a: u64, e: u64, p: u64) -> u64 {
    let mut base = a % p;
    let mut acc = 1u64;
    let mut e = e;
    while e > 0 {
        if e & 1 == 1 {
            acc = (acc as u128 * base as u128 % p as u128) as u64;
        }
        base = (base as u128 * base as u128 % p as u128) as u64;
        e >>= 1;
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modular_arithmetic_is_exact() {
        let p = 1_000_003u64;
        assert_eq!(mulmod(999_999, 999_998, p), {
            (999_999u128 * 999_998u128 % p as u128) as u64
        });
        assert_eq!(addmod(p - 1, 5, p), 4);
        assert_eq!(submod(3, 10, p), p - 7);
        assert_eq!(negmod(0, p), 0);
        assert_eq!(negmod(9, p), p - 9);
        for a in [1u64, 2, 3, 17, 1024, p - 1] {
            assert_eq!(mulmod(a, invmod(a, p), p), 1);
        }
        assert_eq!(pow_uncharged(2, 10, p), 1024);
        assert_eq!(pow_uncharged(3, p - 1, p), 1);
    }

    #[test]
    fn primality_matches_a_sieve() {
        let n = 5000usize;
        let mut sieve = vec![true; n];
        sieve[0] = false;
        sieve[1] = false;
        let mut i = 2;
        while i * i < n {
            if sieve[i] {
                let mut j = i * i;
                while j < n {
                    sieve[j] = false;
                    j += i;
                }
            }
            i += 1;
        }
        for (k, &s) in sieve.iter().enumerate() {
            assert_eq!(is_prime(k as u64), s, "disagreement at {k}");
        }
        assert!(is_prime(67_108_859));
        assert!(!is_prime(67_108_861));
    }

    #[test]
    fn counters_track_charged_work() {
        let before = Counters::read();
        let p = 1_000_003u64;
        let _ = mulmod(7, 9, p);
        let _ = mulmod(7, 9, p);
        let _ = invmod(7, p);
        let _ = addmod(7, 9, p);
        charge_group_op();
        charge_lookup();
        charge_lookup();
        let d = Counters::read().since(&before);
        assert_eq!(d.lookups, 2);
        assert_eq!(d.charged_ops(), 2 + 1 + 1);
        assert_eq!(d.fmul, 2);
        assert_eq!(d.finv, 1);
        assert_eq!(d.fadd, 1);
        assert_eq!(d.gops, 1);
        assert_eq!(d.field_ops(30), 2 + 30 + 1);
    }
}
