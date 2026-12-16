//! Section 4.6 prefix-recovery driver for the formal ECCSolve algorithm.
//!
//! The Lean development (Verification.lean, `Chart.Input.odd_search`) reduces
//! order and discrete-log recovery to exact prefix sums of a weight `A`:
//!
//! ```text
//!   S_u(N) = sum_{0 <= i < N} A(i*e + u),   u in {0, -e2}.
//! ```
//!
//! This module implements that reduction once, independently of how the
//! prefix sums are evaluated.  The analytic evaluator (Sections 5-7) or a
//! direct small-field evaluator plugs in through [`PrefixOracle`].
//!
//! The formal driver makes at most `3*j* + 3` prefix requests for
//! `j* = ceil(log2 r)`: doubling tests for `S_0`, one bisection for the
//! order, one `S_-e2(r)` absence check, and at most `j*` bisection queries
//! for the least logarithm.

use num_bigint::BigUint;
use num_traits::{One, Zero};

/// Which shifted weight prefix is requested (`u = 0` or `u = -e2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrefixShift {
    Zero,
    MinusE2,
}

/// Coefficient ring operations needed by the prefix loop.
pub trait PrefixWeight: Clone + PartialEq {
    fn zero() -> Self;
    fn add(&self, other: &Self) -> Self;
    fn sub(&self, other: &Self) -> Self;
    fn is_zero(&self) -> bool;
}

/// Exact prefix-sum provider for the formal odd-component search.
pub trait PrefixOracle {
    type Weight: PrefixWeight;

    /// Return `S_u(N) = sum_{0 <= i < N} A(i*e + u)` for `u = 0` or `-e2`.
    fn prefix(&mut self, shift: PrefixShift, n: &BigUint) -> Self::Weight;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrefixSearchOutcome {
    pub value: BigUint,
    pub prefix_queries: u64,
    pub used_doubling: bool,
}

/// First positive witness of `A(i*e)` for `1 <= i <= m`, using the formal
/// doubling and bisection transcript.  This is the order `r = ord(P)`.
///
/// We test `D(U) = S_0(U+1) - S_0(1) = sum_{1 <= i <= U} A(i*e)` at
/// `U = min(2^j, m)`.  The first `U >= r` has `U < 2r`, so only `r`
/// survives and `D(U) != 0`; earlier tests vanish.
pub fn search_order_from_prefix<O: PrefixOracle>(
    oracle: &mut O,
    m: &BigUint,
) -> Option<PrefixSearchOutcome> {
    if m.is_zero() {
        return None;
    }
    let mut queries = 0u64;
    let one = BigUint::one();
    let base = {
        queries += 1;
        oracle.prefix(PrefixShift::Zero, &one)
    };

    let mut u = BigUint::one();
    loop {
        let up1 = &u + &one;
        queries += 1;
        let pref = oracle.prefix(PrefixShift::Zero, &up1);
        let diff = pref.sub(&base);
        if !diff.is_zero() {
            // S(N) - S(1) = sum_{1 <= i < N} A(i*e).  It is zero at N=1
            // and nonzero at N=U+1; the least nonzero N is r+1.
            let mut lo = BigUint::one();
            let mut hi = up1.clone();
            while &hi - &lo > one {
                let mid = (&lo + &hi) >> 1u32;
                queries += 1;
                let s = oracle.prefix(PrefixShift::Zero, &mid);
                if s.sub(&base).is_zero() {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            return Some(PrefixSearchOutcome {
                value: &hi - &one,
                prefix_queries: queries,
                used_doubling: true,
            });
        }
        if u == *m {
            return None;
        }
        let next = &u << 1u32;
        u = if next > *m { m.clone() } else { next };
    }
}

/// Find the least `i in [0, r)` with `[i]P = Q` from `S_-e2` prefixes.
///
/// `S_-e2(r)` has at most one surviving term.  If it vanishes, absence is
/// certified.  Otherwise bisection returns the last zero prefix length,
/// which is exactly the least solution index.
pub fn search_log_from_prefix<O: PrefixOracle>(
    oracle: &mut O,
    r: &BigUint,
) -> Option<PrefixSearchOutcome> {
    if r.is_zero() {
        return None;
    }
    let mut queries = 0u64;
    let one = BigUint::one();
    queries += 1;
    let total = oracle.prefix(PrefixShift::MinusE2, r);
    if total.is_zero() {
        return Some(PrefixSearchOutcome {
            value: r.clone() + BigUint::one(),
            prefix_queries: queries,
            used_doubling: false,
        });
    }
    // Largest N in [0, r) whose prefix is zero.
    let mut lo = BigUint::zero(); // S(0) = 0
    let mut hi = r.clone();       // S(r) != 0
    while &hi - &lo > one {
        let mid = (&lo + &hi) >> 1u32;
        queries += 1;
        let s = oracle.prefix(PrefixShift::MinusE2, &mid);
        if s.is_zero() {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(PrefixSearchOutcome {
        value: lo,
        prefix_queries: queries,
        used_doubling: false,
    })
}

/// Outcome of the log search that distinguishes absence from an index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LogPrefixOutcome {
    Found(PrefixSearchOutcome),
    Absent { prefix_queries: u64 },
}

/// Same as [`search_log_from_prefix`], but keeps the formal absence word
/// distinct from any integer answer.
pub fn search_log_from_prefix_distinguished<O: PrefixOracle>(
    oracle: &mut O,
    r: &BigUint,
) -> LogPrefixOutcome {
    let mut queries = 0u64;
    let one = BigUint::one();
    queries += 1;
    let total = oracle.prefix(PrefixShift::MinusE2, r);
    if total.is_zero() {
        return LogPrefixOutcome::Absent {
            prefix_queries: queries,
        };
    }
    let mut lo = BigUint::zero();
    let mut hi = r.clone();
    while &hi - &lo > one {
        let mid = (&lo + &hi) >> 1u32;
        queries += 1;
        let s = oracle.prefix(PrefixShift::MinusE2, &mid);
        if s.is_zero() {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    LogPrefixOutcome::Found(PrefixSearchOutcome {
        value: lo,
        prefix_queries: queries,
        used_doubling: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mock weight over F_53 with a single nonzero entry at `support`.
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct MockW(u64);

    impl PrefixWeight for MockW {
        fn zero() -> Self {
            MockW(0)
        }
        fn add(&self, other: &Self) -> Self {
            MockW((self.0 + other.0) % 53)
        }
        fn sub(&self, other: &Self) -> Self {
            MockW((self.0 + 53 - other.0) % 53)
        }
        fn is_zero(&self) -> bool {
            self.0 == 0
        }
    }

    struct MockOracle {
        r: BigUint,
        log: Option<BigUint>,
        order_queries: u64,
        log_queries: u64,
    }

    impl PrefixOracle for MockOracle {
        type Weight = MockW;
        fn prefix(&mut self, shift: PrefixShift, n: &BigUint) -> MockW {
            match shift {
                PrefixShift::Zero => {
                    self.order_queries += 1;
                    // A(0) and A(i e) at multiples of r: use nonzero 1 mod 53.
                    let mut count = if n > &BigUint::zero() { 1u64 } else { 0u64 };
                    // number of positive multiples i <= n-1 of r
                    if n > &BigUint::one() {
                        let upper = n - BigUint::one();
                        count += (&upper / &self.r).to_string().parse::<u64>().unwrap_or(0);
                    }
                    MockW(count % 53)
                }
                PrefixShift::MinusE2 => {
                    self.log_queries += 1;
                    let mut v = 0u64;
                    if let Some(i0) = &self.log {
                        // included iff i0 < n (support at index i0)
                        if n > i0 {
                            v = 1;
                        }
                    }
                    MockW(v)
                }
            }
        }
    }

    #[test]
    fn mock_order_and_log_f47_like() {
        // Formal paper: r = 53, solution i = 17, B = 5, d = 3.
        let r = BigUint::from(53u8);
        let mut o = MockOracle {
            r: r.clone(),
            log: Some(BigUint::from(17u8)),
            order_queries: 0,
            log_queries: 0,
        };
        let ord = search_order_from_prefix(&mut o, &BigUint::from(53u8)).unwrap();
        assert_eq!(ord.value, r);
        assert!(ord.prefix_queries <= 3 * 8 + 4);

        let lr = search_log_from_prefix_distinguished(&mut o, &r);
        match lr {
            LogPrefixOutcome::Found(l) => {
                assert_eq!(l.value, BigUint::from(17u8));
            }
            LogPrefixOutcome::Absent { .. } => panic!("expected solution"),
        }
    }

    #[test]
    fn mock_absent_target() {
        let r = BigUint::from(53u8);
        let mut o = MockOracle {
            r: r.clone(),
            log: None,
            order_queries: 0,
            log_queries: 0,
        };
        assert!(matches!(
            search_log_from_prefix_distinguished(&mut o, &r),
            LogPrefixOutcome::Absent { .. }
        ));
    }
}
