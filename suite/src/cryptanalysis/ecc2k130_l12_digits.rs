//! Section 2.1 / 4.5 formal-paper digit schedule and odd-digit chain for
//! ECC2K-130.
//!
//! The formal proof uses rectangular base-`B` digits of length `d`:
//!
//! ```text
//!   n = 3 + ceil(log2 q),
//!   d = floor(sqrt(n / ceil(log2 n))),
//!   B = 2^{ceil(n/d)} + 1.
//! ```
//!
//! For ECC2K-130 (`q = 2^131`, `n = 134`) this gives `d = 4` and
//! `B = 2^34 + 1 = 17,179,869,185`.  An even base-`B` digit `c` is split as
//! `(c-1) + 1` at the same place, producing a chain of at most `2d` odd
//! increments `0 = a_0 < ... < a_l = m` (Section 4.5, equation (4.10)).

use num_bigint::BigUint;
use num_traits::{ToPrimitive, Zero};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormalSchedule {
    pub n: u64,
    pub d: u64,
    pub log2_n: u64,
    pub b: u64,
}

fn ceil_log2_u64(n: u64) -> u64 {
    if n <= 1 {
        0
    } else {
        64 - (n - 1).leading_zeros() as u64
    }
}

fn isqrt_u64(n: u64) -> u64 {
    if n < 2 {
        return n;
    }
    let mut x = (n as f64).sqrt() as u64;
    while (x + 1).saturating_mul(x + 1) <= n {
        x += 1;
    }
    while x.saturating_mul(x) > n {
        x -= 1;
    }
    x
}

/// Formal-paper digit parameters for the exact ECC2K-130 field
/// `q = 2^131` (`log2 q = 131`, `n = 134`).
pub fn ecc2k130_formal_schedule() -> FormalSchedule {
    let n = 3 + 131; // 134
    let log2_n = ceil_log2_u64(n); // 8
    let d = isqrt_u64(n / log2_n).max(1); // floor(sqrt(16.75)) = 4
    let bit_shift = (n + d - 1) / d; // ceil(134/4) = 34
    let b = (1u64 << bit_shift) + 1; // 2^34 + 1
    FormalSchedule {
        n,
        d,
        log2_n,
        b,
    }
}

/// One odd increment of the split chain: `b * B^place`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DigitStep {
    pub place: u32,
    pub odd_digit: u64,
    pub increment: BigUint,
    /// Cumulative endpoint after adding this increment.
    pub endpoint: BigUint,
}

fn pow_u64(base: u64, exp: u32) -> BigUint {
    BigUint::from(base).pow(exp)
}

/// Split the base-`B` digits of odd `m` by skipping zeros and replacing each
/// positive even digit `c` with `(c-1, 1)` at the same place.
///
/// Returns the chain `a_0 = 0 < a_1 < ... < a_l = m`; `l <= 2 * number_of_digits`.
pub fn split_odd_digit_chain(m: &BigUint, radix: u64) -> Vec<DigitStep> {
    assert!(radix > 1 && !radix.is_multiple_of(2), "radix B must be odd and > 1");
    let b_big = BigUint::from(radix);
    let mut work = m.clone();
    let mut raw_digits: Vec<(u32, u64)> = Vec::new();
    let mut place = 0u32;
    while !work.is_zero() {
        let rem = &work % &b_big;
        let digit = rem
            .to_u64()
            .expect("base-B digit must fit in u64 (formal B=2^34+1)");
        raw_digits.push((place, digit));
        work /= &b_big;
        place += 1;
    }

    let mut out: Vec<DigitStep> = Vec::new();
    let mut endpoint = BigUint::zero();
    for (pl, digit) in raw_digits {
        if digit == 0 {
            continue;
        }
        let mut pieces: Vec<u64> = Vec::new();
        if digit % 2 == 0 {
            pieces.push(digit - 1);
            pieces.push(1);
        } else {
            pieces.push(digit);
        }
        for piece in pieces {
            assert!(piece > 0 && piece % 2 == 1);
            let increment = BigUint::from(piece) * pow_u64(radix, pl);
            endpoint += &increment;
            out.push(DigitStep {
                place: pl,
                odd_digit: piece,
                increment,
                endpoint: endpoint.clone(),
            });
        }
    }
    assert_eq!(
        &endpoint, m,
        "split digit chain must reconstruct m exactly"
    );
    out
}

/// Prefix-request budget from Section 4.6: doubling plus order bisection,
/// absence check, and logarithm bisection, at most `3*j* + 3` with
/// `j* = ceil(log2(r+1))` conservatively.
pub fn formal_prefix_query_bound(r: &BigUint) -> u64 {
    let bits = r.bits();
    let j_star = if r.is_zero() { 0 } else { bits };
    3 * j_star + 3
}

#[cfg(test)]
mod tests {
    use super::*;
    use num_traits::One;

    #[test]
    fn ecc2k130_formal_schedule_exact() {
        let s = ecc2k130_formal_schedule();
        assert_eq!(s.n, 134);
        assert_eq!(s.log2_n, 8);
        assert_eq!(s.d, 4);
        assert_eq!(s.b, 17_179_869_185);
        // B^d > 2^n.
        let bd = BigUint::from(s.b).pow(s.d as u32);
        assert!(bd > (BigUint::one() << 134u32));
    }

    #[test]
    fn formal_f47_example_digit_chain() {
        // m = 53, B = 5: 53 = 3 + 0*5 + 2*25 -> split (3, 25, 25).
        let m = BigUint::from(53u8);
        let steps = split_odd_digit_chain(&m, 5);
        assert_eq!(steps.len(), 3);
        let increments: Vec<BigUint> = steps.iter().map(|s| s.increment.clone()).collect();
        assert_eq!(
            increments,
            vec![
                BigUint::from(3u8),
                BigUint::from(25u8),
                BigUint::from(25u8)
            ]
        );
        assert_eq!(
            steps.iter().map(|s| s.endpoint.clone()).collect::<Vec<_>>(),
            vec![
                BigUint::from(3u8),
                BigUint::from(28u8),
                BigUint::from(53u8)
            ]
        );
        for s in &steps {
            assert!(s.odd_digit % 2 == 1);
        }
    }

    #[test]
    fn ecc2k130_subgroup_order_chain_length() {
        let m = BigUint::parse_bytes(
            b"680564733841876926932320129493409985129",
            10,
        )
        .unwrap();
        let s = ecc2k130_formal_schedule();
        let steps = split_odd_digit_chain(&m, s.b);
        assert!(!steps.is_empty());
        assert!(steps.len() <= 2 * s.d as usize);
        assert_eq!(steps.last().unwrap().endpoint, m);
        assert_eq!(
            steps
                .iter()
                .fold(BigUint::zero(), |acc, st| acc + &st.increment),
            m
        );
    }
}
