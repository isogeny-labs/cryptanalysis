//! `F_p` for `p < 2^20` with explicit, separately tallied operation counters, plus
//! the two per-prime lookup tables the protocol charges to `C_base`:
//! the inverse table and the quadratic-character table.
//!
//! Counting policy (PROTOCOL.md §8): additions, multiplications and inversions are
//! tallied separately. An inversion served from the table is still counted as one
//! inversion; the table's own construction cost is reported on its own line, never
//! folded into the per-curve totals and never dropped.

use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
    pub adds: u64,
    pub muls: u64,
    pub invs: u64,
    pub chi_lookups: u64,
    pub group_ops: u64,
}

impl Counters {
    pub fn minus(self, other: Counters) -> Counters {
        Counters {
            adds: self.adds - other.adds,
            muls: self.muls - other.muls,
            invs: self.invs - other.invs,
            chi_lookups: self.chi_lookups - other.chi_lookups,
            group_ops: self.group_ops - other.group_ops,
        }
    }

    pub fn plus(self, other: Counters) -> Counters {
        Counters {
            adds: self.adds + other.adds,
            muls: self.muls + other.muls,
            invs: self.invs + other.invs,
            chi_lookups: self.chi_lookups + other.chi_lookups,
            group_ops: self.group_ops + other.group_ops,
        }
    }
}

/// Prime field with counters and the two frozen tables.
pub struct Fp {
    pub p: u64,
    /// `inv[i] = i^{-1} mod p` for `1 <= i < p`; `inv[0]` is unused.
    inv_table: Vec<u32>,
    /// `chi[i] = 1` if `i` is a nonzero square, `255` (read as `-1`) if a non-square, `0` at 0.
    chi_table: Vec<u8>,
    /// Field operations charged to building the two tables, reported separately.
    pub table_build: Counters,
    adds: Cell<u64>,
    muls: Cell<u64>,
    invs: Cell<u64>,
    chis: Cell<u64>,
    group_ops: Cell<u64>,
}

impl Fp {
    pub fn new(p: u64) -> Self {
        assert!((3..(1 << 20)).contains(&p), "p out of the protocol's range");
        let n = p as usize;

        // inv[1] = 1; inv[i] = -(p/i) * inv[p mod i] mod p. One multiplication and one
        // negation (an addition) per element.
        let mut inv_table = vec![0u32; n];
        if n > 1 {
            inv_table[1] = 1;
        }
        for i in 2..n {
            let q = p / (i as u64);
            let r = (p % (i as u64)) as usize;
            let v = (p - (q * inv_table[r] as u64) % p) % p;
            inv_table[i] = v as u32;
        }

        // chi via the squares sieve: one multiplication per element.
        let mut chi_table = vec![255u8; n]; // 255 reads as -1
        chi_table[0] = 0;
        let mut i: u64 = 1;
        while i < p {
            chi_table[((i * i) % p) as usize] = 1;
            i += 1;
        }

        let table_build = Counters {
            adds: p.saturating_sub(2),
            muls: p.saturating_sub(2) + (p - 1),
            invs: 0,
            chi_lookups: 0,
            group_ops: 0,
        };

        Self {
            p,
            inv_table,
            chi_table,
            table_build,
            adds: Cell::new(0),
            muls: Cell::new(0),
            invs: Cell::new(0),
            chis: Cell::new(0),
            group_ops: Cell::new(0),
        }
    }

    pub fn counters(&self) -> Counters {
        Counters {
            adds: self.adds.get(),
            muls: self.muls.get(),
            invs: self.invs.get(),
            chi_lookups: self.chis.get(),
            group_ops: self.group_ops.get(),
        }
    }

    pub fn note_group_op(&self) {
        self.group_ops.set(self.group_ops.get() + 1);
    }

    #[inline]
    pub fn add(&self, a: u64, b: u64) -> u64 {
        self.adds.set(self.adds.get() + 1);
        let s = a + b;
        if s >= self.p {
            s - self.p
        } else {
            s
        }
    }

    #[inline]
    pub fn sub(&self, a: u64, b: u64) -> u64 {
        self.adds.set(self.adds.get() + 1);
        if a >= b {
            a - b
        } else {
            a + self.p - b
        }
    }

    #[inline]
    pub fn neg(&self, a: u64) -> u64 {
        self.adds.set(self.adds.get() + 1);
        if a == 0 {
            0
        } else {
            self.p - a
        }
    }

    #[inline]
    pub fn mul(&self, a: u64, b: u64) -> u64 {
        self.muls.set(self.muls.get() + 1);
        (a * b) % self.p
    }

    /// Table-served inversion. Counted as one inversion; the table build is on its own line.
    #[inline]
    pub fn inv(&self, a: u64) -> u64 {
        assert!(!a.is_multiple_of(self.p), "inversion of zero");
        self.invs.set(self.invs.get() + 1);
        self.inv_table[(a % self.p) as usize] as u64
    }

    /// Quadratic character: `0`, `1` or `-1`. Counted as a chi lookup, not a multiplication.
    #[inline]
    pub fn chi(&self, a: u64) -> i64 {
        self.chis.set(self.chis.get() + 1);
        match self.chi_table[(a % self.p) as usize] {
            0 => 0,
            1 => 1,
            _ => -1,
        }
    }

    /// Character value without touching the counters (used only by the table self-check).
    pub fn chi_uncounted(&self, a: u64) -> i64 {
        match self.chi_table[(a % self.p) as usize] {
            0 => 0,
            1 => 1,
            _ => -1,
        }
    }

    pub fn pow(&self, mut a: u64, mut e: u64) -> u64 {
        let mut r = 1u64;
        a %= self.p;
        while e > 0 {
            if e & 1 == 1 {
                r = self.mul(r, a);
            }
            a = self.mul(a, a);
            e >>= 1;
        }
        r
    }

    /// A square root of `a` when one exists (Tonelli-Shanks; any characteristic `p > 2`).
    pub fn sqrt(&self, a: u64) -> Option<u64> {
        let a = a % self.p;
        if a == 0 {
            return Some(0);
        }
        if self.chi(a) != 1 {
            return None;
        }
        if self.p % 4 == 3 {
            let r = self.pow(a, (self.p + 1) / 4);
            return Some(r);
        }
        let mut q = self.p - 1;
        let mut s = 0u32;
        while q.is_multiple_of(2) {
            q /= 2;
            s += 1;
        }
        let mut z = 2u64;
        while self.chi(z) != -1 {
            z += 1;
        }
        let mut m = s;
        let mut c = self.pow(z, q);
        let mut t = self.pow(a, q);
        let mut r = self.pow(a, q.div_ceil(2));
        while t != 1 {
            let mut i = 0u32;
            let mut t2 = t;
            while t2 != 1 {
                t2 = self.mul(t2, t2);
                i += 1;
                assert!(i < m, "Tonelli-Shanks did not terminate");
            }
            let mut b = c;
            for _ in 0..(m - i - 1) {
                b = self.mul(b, b);
            }
            m = i;
            c = self.mul(b, b);
            t = self.mul(t, c);
            r = self.mul(r, b);
        }
        Some(r)
    }

    /// Least quadratic non-residue, the protocol's canonical twisting constant.
    pub fn least_non_residue(&self) -> u64 {
        let mut d = 2u64;
        while self.chi(d) != -1 {
            d += 1;
            assert!(d < self.p, "no non-residue found");
        }
        d
    }

    /// Self-check of both tables against independent definitions, on a bounded sample.
    pub fn self_check(&self, sample: usize) -> Result<(), String> {
        let step = std::cmp::max(1, (self.p as usize) / sample.max(1));
        let mut i = 1usize;
        while i < self.p as usize {
            let v = self.inv_table[i] as u64;
            if (v * i as u64) % self.p != 1 {
                return Err(format!("inverse table wrong at {}", i));
            }
            let expected = {
                // Euler's criterion, independent of the squares sieve.
                let e = self.pow(i as u64, (self.p - 1) / 2);
                if e == 1 {
                    1
                } else {
                    -1
                }
            };
            if self.chi_uncounted(i as u64) != expected {
                return Err(format!("chi table wrong at {}", i));
            }
            i += step;
        }
        Ok(())
    }
}

/// Deterministic Miller-Rabin; bases 2 and 3 decide primality below 1,373,653.
pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for q in [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n == q {
            return true;
        }
        if n.is_multiple_of(q) {
            return false;
        }
    }
    let mut d = n - 1;
    let mut s = 0u32;
    while d.is_multiple_of(2) {
        d /= 2;
        s += 1;
    }
    for a in [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        let mut x = pow_mod(a % n, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        let mut composite = true;
        for _ in 1..s {
            x = mul_mod(x, x, n);
            if x == n - 1 {
                composite = false;
                break;
            }
        }
        if composite {
            return false;
        }
    }
    true
}

fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}

fn pow_mod(mut a: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1u64;
    a %= m;
    while e > 0 {
        if e & 1 == 1 {
            r = mul_mod(r, a, m);
        }
        a = mul_mod(a, a, m);
        e >>= 1;
    }
    r
}

pub fn next_prime(mut n: u64) -> u64 {
    if n <= 2 {
        return 2;
    }
    if n.is_multiple_of(2) {
        n += 1;
    }
    while !is_prime(n) {
        n += 2;
    }
    n
}

/// Trial-division factorization; `n < 2^20` in this study.
pub fn factor(mut n: u64) -> Vec<(u64, u32)> {
    let mut out = Vec::new();
    let mut d = 2u64;
    while d * d <= n {
        if n.is_multiple_of(d) {
            let mut e = 0;
            while n.is_multiple_of(d) {
                n /= d;
                e += 1;
            }
            out.push((d, e));
        }
        d += if d == 2 { 1 } else { 2 };
    }
    if n > 1 {
        out.push((n, 1));
    }
    out
}

pub fn largest_prime_factor(n: u64) -> u64 {
    factor(n).last().map(|f| f.0).unwrap_or(1)
}

pub fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

pub fn lcm(a: u64, b: u64) -> u64 {
    if a == 0 || b == 0 {
        0
    } else {
        a / gcd(a, b) * b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_agree_with_independent_definitions() {
        for p in [37u64, 101, 1009, 65537, 65539] {
            let f = Fp::new(p);
            f.self_check(p as usize).expect("tables self-check");
        }
    }

    #[test]
    fn sqrt_round_trips_in_both_residue_classes() {
        for p in [65537u64 /* 1 mod 4 */, 65543 /* 3 mod 4 */] {
            assert!(is_prime(p), "test prime {} must be prime", p);
            let f = Fp::new(p);
            let mut found = 0;
            for a in 1..200u64 {
                if let Some(r) = f.sqrt(a) {
                    assert_eq!(f.mul(r, r), a % p);
                    found += 1;
                } else {
                    assert_eq!(f.chi_uncounted(a), -1);
                }
            }
            assert!(found > 50, "expected many squares below 200 mod {}", p);
        }
    }

    #[test]
    fn counters_tally_each_kind_separately() {
        let f = Fp::new(101);
        let c0 = f.counters();
        let _ = f.add(3, 4);
        let _ = f.mul(3, 4);
        let _ = f.inv(3);
        let _ = f.chi(3);
        let d = f.counters().minus(c0);
        assert_eq!(d.adds, 1);
        assert_eq!(d.muls, 1);
        assert_eq!(d.invs, 1);
        assert_eq!(d.chi_lookups, 1);
    }

    #[test]
    fn primes_factors_and_next_prime() {
        assert!(is_prime(65537));
        assert!(!is_prime(65536));
        assert_eq!(next_prime(65536), 65537);
        assert_eq!(factor(360), vec![(2, 3), (3, 2), (5, 1)]);
        assert_eq!(largest_prime_factor(65536 + 1 - 1), 2); // 65536 = 2^16
        assert_eq!(lcm(4, 6), 12);
    }
}
