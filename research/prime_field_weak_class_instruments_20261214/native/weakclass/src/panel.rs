//! Instance freezing: the 24 primes, then the 3600 curves.
//! Both stages are deterministic functions of the frozen root and produce no
//! outcome statistic, so running them before the measurement is a freeze, not a peek.

use crate::curve::{canonical_model, twist, Curve, Pt};
use crate::field::{largest_prime_factor, next_prime, Counters, Fp};
use crate::rng::{Stream, root};

pub const BITS: [u32; 3] = [16, 17, 18];
pub const PRIMES_PER_BITS: usize = 8;
pub const CURVES_PER_CLASS_PER_PRIME: usize = 25;
pub const CLASS_IDS: [&str; 6] = ["A", "K1", "S", "B", "O", "O2"];
pub const SCAN_BUDGET: usize = 200_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    A = 0,
    K1 = 1,
    S = 2,
    B = 3,
    O = 4,
    O2 = 5,
}

impl Class {
    pub fn id(&self) -> &'static str {
        CLASS_IDS[*self as usize]
    }
}

#[derive(Clone, Debug)]
pub struct Instance {
    pub bits: u32,
    pub p: u64,
    pub class: Class,
    pub j: u64,
    pub t: i64,
    pub a: u64,
    pub b: u64,
    pub n: u64,
    pub r: u64,
    pub cofactor: u64,
    pub gx: u64,
    pub gy: u64,
    pub scan_index: usize,
}

/// Subgroup floor of the protocol: the measured prime-order subgroup must satisfy
/// `r >= 2^ceil(b/2)`.
pub fn subgroup_floor(bits: u32) -> u64 {
    1u64 << bits.div_ceil(2)
}

/// Admissibility of a prime, AMENDMENT-20261214 (pre-outcome, a function of `p` alone).
///
/// Every curve of class `K1` at a prime shares `N = p - 1` and every curve of class `S`
/// shares `N = p + 1`, so the subgroup floor admits either all of a class at a prime or
/// none of it. A prime is admissible only when both classes can exist there, which keeps
/// the same eight primes carrying all six classes at each bit size. It is also what makes
/// the supersingular cell a real DLP instance rather than a Pohlig-Hellman walkover.
pub fn prime_is_admissible(bits: u32, p: u64) -> bool {
    let floor = subgroup_floor(bits);
    largest_prime_factor(p - 1) >= floor && largest_prime_factor(p + 1) >= floor
}

/// The 24 frozen primes (AMENDMENT-20261214: admissible primes only).
pub fn freeze_primes() -> Vec<(u32, u64)> {
    let s = Stream::new("curve", root());
    let mut out = Vec::new();
    for &b in BITS.iter() {
        let lo: u64 = 1u64 << (b - 1);
        let mut taken: Vec<u64> = Vec::new();
        let mut j = 0usize;
        while taken.len() < PRIMES_PER_BITS {
            let mut g = s.at(&format!("prime|b={}|j={}", b, j));
            let cand = next_prime(lo + g.below(lo));
            // nextprime can leave the band at the very top; redraw if so
            if cand < (1u64 << b) && !taken.contains(&cand) && prime_is_admissible(b, cand) {
                taken.push(cand);
                out.push((b, cand));
            }
            j += 1;
            assert!(j < 100_000, "prime selection did not converge");
        }
    }
    out
}

/// `ceil(p^(1/4))`, the small-trace boundary.
pub fn quartic_bound(p: u64) -> u64 {
    let mut q = (p as f64).powf(0.25) as u64;
    while q * q * q * q < p {
        q += 1;
    }
    while q > 1 && (q - 1) * (q - 1) * (q - 1) * (q - 1) >= p {
        q -= 1;
    }
    q
}

#[derive(Clone, Debug, Default)]
pub struct ScanStats {
    pub candidates: usize,
    pub singular_or_excluded_j: usize,
    pub repeat_j: usize,
    pub order_failures: usize,
    pub subgroup_rejects: [usize; 6],
    pub generator_failures: usize,
    pub accepted: [usize; 6],
    pub cost: Counters,
}

/// Scan one prime and return its accepted instances plus the scan bookkeeping.
pub fn freeze_curves_for_prime(bits: u32, p: u64) -> (Vec<Instance>, ScanStats, Counters) {
    let f = Fp::new(p);
    f.self_check(256).expect("per-prime table self-check");
    let table_build = f.table_build;
    let before = f.counters();

    let curve_stream = Stream::new("curve", root());
    let fb_stream = Stream::new("factor_base", root());
    let d = f.least_non_residue();
    let q4 = quartic_bound(p);
    let r_floor: u64 = subgroup_floor(bits);

    let mut stats = ScanStats::default();
    let mut out: Vec<Instance> = Vec::new();
    let mut seen_j: std::collections::HashSet<u64> = std::collections::HashSet::new();
    let mut parity = 0usize;

    let mut i = 0usize;
    while i < SCAN_BUDGET {
        if stats.accepted.iter().all(|&n| n >= CURVES_PER_CLASS_PER_PRIME) {
            break;
        }
        let mut g = curve_stream.at(&format!("j|p={}|i={}", p, i));
        let j = g.below(p);
        i += 1;
        stats.candidates += 1;
        if !seen_j.insert(j) {
            stats.repeat_j += 1;
            continue;
        }
        let (a0, b0) = match canonical_model(&f, j) {
            Some(v) => v,
            None => {
                stats.singular_or_excluded_j += 1;
                continue;
            }
        };
        if j.is_multiple_of(p) || j % p == 1728 % p {
            stats.singular_or_excluded_j += 1;
            continue;
        }
        let c0 = Curve::new(&f, a0, b0);
        if !c0.is_smooth() {
            stats.singular_or_excluded_j += 1;
            continue;
        }
        let n0 = match c0.order(&mut curve_stream.at(&format!("order|p={}|j={}", p, j))) {
            Some(n) => n,
            None => {
                stats.order_failures += 1;
                continue;
            }
        };
        let t0 = p as i64 + 1 - n0 as i64;
        let at = t0.unsigned_abs();

        // class by |t|
        let class = if at == 0 {
            Class::S
        } else if at == 1 {
            Class::A
        } else if at == 2 {
            Class::K1
        } else if at <= q4 {
            Class::B
        } else {
            let c = if parity.is_multiple_of(2) { Class::O } else { Class::O2 };
            parity += 1;
            c
        };
        let ci = class as usize;
        if stats.accepted[ci] >= CURVES_PER_CLASS_PER_PRIME {
            continue;
        }

        // required trace sign: +|t| for every class (t = 0 for S)
        let want: i64 = at as i64;
        let (a, b) = if t0 == want {
            (a0, b0)
        } else {
            twist(&f, a0, b0, d)
        };
        let c = Curve::new(&f, a, b);
        let n = (p as i64 + 1 - want) as u64;
        debug_assert!(c.is_smooth());

        let r = largest_prime_factor(n);
        if r < r_floor {
            stats.subgroup_rejects[ci] += 1;
            continue;
        }
        let gen = match c.point_of_order(
            n,
            r,
            &mut fb_stream.at(&format!("gen|p={}|a={}|b={}", p, a, b)),
            256,
        ) {
            Some(g) => g,
            None => {
                stats.generator_failures += 1;
                continue;
            }
        };
        let (gx, gy) = match gen {
            Pt::Aff(x, y) => (x, y),
            Pt::Inf => {
                stats.generator_failures += 1;
                continue;
            }
        };
        // independent confirmation of the frozen record
        assert_eq!(c.j_invariant(), j % p, "model/j mismatch");
        assert!(c.contains(&gen), "generator not on the curve");
        assert_eq!(c.mul(r, &gen), Pt::Inf, "generator order mismatch");

        stats.accepted[ci] += 1;
        out.push(Instance {
            bits,
            p,
            class,
            j,
            t: want,
            a,
            b,
            n,
            r,
            cofactor: n / r,
            gx,
            gy,
            scan_index: i - 1,
        });
    }
    stats.cost = f.counters().minus(before);
    (out, stats, table_build)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primes_are_in_band_distinct_and_reproducible() {
        let a = freeze_primes();
        let b = freeze_primes();
        assert_eq!(a, b, "prime freeze must be deterministic");
        assert_eq!(a.len(), BITS.len() * PRIMES_PER_BITS);
        for (bits, p) in a {
            assert!(p >= 1 << (bits - 1) && p < 1 << bits, "p={} out of band {}", p, bits);
            assert!(crate::field::is_prime(p));
            // AMENDMENT-20261214: both p-1 and p+1 must clear the subgroup floor, so the
            // K1 (N = p-1) and S (N = p+1) classes exist at every panel prime.
            assert!(
                prime_is_admissible(bits, p),
                "p={} is not admissible at {} bits",
                p,
                bits
            );
            assert!(largest_prime_factor(p - 1) >= subgroup_floor(bits));
            assert!(largest_prime_factor(p + 1) >= subgroup_floor(bits));
        }
    }

    #[test]
    fn quartic_bound_is_the_integer_fourth_root_ceiling() {
        assert_eq!(quartic_bound(16), 2);
        assert_eq!(quartic_bound(17), 3);
        assert_eq!(quartic_bound(65537), 17);
        for p in [1009u64, 4001, 65537, 262139] {
            let q = quartic_bound(p);
            assert!(q * q * q * q >= p);
            assert!((q - 1) * (q - 1) * (q - 1) * (q - 1) < p);
        }
    }

    #[test]
    fn a_small_prime_scan_yields_classified_curves_with_the_declared_trace() {
        // 1009 is far below the study band; this only checks the machinery.
        let (inst, stats, tb) = freeze_curves_for_prime(10, 1009);
        assert!(tb.muls > 0, "table build must be charged");
        assert!(stats.candidates > 0);
        assert!(!inst.is_empty());
        let f = Fp::new(1009);
        for it in &inst {
            let c = Curve::new(&f, it.a, it.b);
            let n = c.order(&mut Stream::new("curve", root()).at("verify")).unwrap();
            assert_eq!(n, it.n, "recorded N must be the real group order");
            assert_eq!(1009i64 + 1 - n as i64, it.t);
            assert!(it.t >= 0, "the frozen model always carries t = +|t|");
            match it.class {
                Class::S => assert_eq!(it.t, 0),
                Class::A => assert_eq!(it.t, 1),
                Class::K1 => assert_eq!(it.t, 2),
                Class::B => assert!(it.t >= 3 && it.t as u64 <= quartic_bound(1009)),
                Class::O | Class::O2 => assert!(it.t as u64 > quartic_bound(1009)),
            }
        }
    }
}
