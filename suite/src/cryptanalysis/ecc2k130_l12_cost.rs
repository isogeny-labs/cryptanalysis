//! Section 8 cost/program assembly helpers and ECC2K-130 parameter bounds.

use num_bigint::BigUint;
use num_traits::{One, Zero};

use crate::cryptanalysis::ecc2k130_l12_digits::{ecc2k130_formal_schedule, FormalSchedule};
use crate::cryptanalysis::ecc2k130_l12_phase::phase_cost;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Budget {
    pub n: u64,
    pub d: u64,
    pub b_radix: u64,
    pub s0: u64,
    pub h_n_floor: u64,
    pub u_expansion: BigUint,
    pub phase_cost_bound: BigUint,
}

/// Assemble the Section 8.2/8.3 finite parameters for ECC2K-130.
pub fn ecc2k130_budget() -> Budget {
    let s: FormalSchedule = ecc2k130_formal_schedule();
    let s0 = 3 * s.d - 1;
    let h_n_floor = s.n / s.log2_n;
    // U = B + (d+1)^{d+1}; for d=4 this is B + 5^5 = B + 3125.
    let u_expansion = BigUint::from(s.b)
        + BigUint::from(s.d + 1).pow((s.d + 1) as u32);
    // A uniform upper bound for phase resource (D=s0, L ~ B, M ~ ..., T* symbolic).
    // Use Section 8.3's explicit formula with d=4 and the exact schedule:
    let d_arg = s0;
    let l_arg = s.b;
    let m_arg = s.b;
    let t_arg = 2 * s0;
    let pc = phase_cost(d_arg, l_arg, m_arg, t_arg);
    Budget {
        n: s.n,
        d: s.d,
        b_radix: s.b,
        s0,
        h_n_floor,
        u_expansion,
        phase_cost_bound: pc,
    }
}

/// Section 8.3 single-tape stack transition bound
/// `(42n+25)^a + 24U + (42n+3U+32)^k`, with explicit chosen exponents for a
/// conservative finite assembly (the theorem's k is existential; callers
/// can pass their own exponents).
pub fn stack_transition_bound(budget: &Budget, a: u32, k: u32) -> BigUint {
    let n42 = BigUint::from(42u64 * budget.n);
    let term1 = (n42.clone() + BigUint::from(25u8)).pow(a);
    let term2 = BigUint::from(24u8) * &budget.u_expansion;
    let base3 = n42 + BigUint::from(3u8) * &budget.u_expansion + BigUint::from(32u8);
    term1 + term2 + base3.pow(k)
}

/// Section 8.1 rate check: `(ln 2)X / L(q) -> 1`, represented by the exact
/// per-bit ratio for a finite `q` (for documentation/tests).
pub fn normalized_log_ratio(q_log2: u64) -> f64 {
    let n = 3 + q_log2;
    let x = ((n as f64) * ((n as f64).log2())).sqrt();
    let lq = ((q_log2 as f64) * 2.0_f64.ln() * ((q_log2 as f64) * 2.0_f64.ln()).ln()).sqrt();
    2.0_f64.ln() * x / lq
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_assembly_is_exact() {
        let b = ecc2k130_budget();
        assert_eq!(b.n, 134);
        assert_eq!(b.d, 4);
        assert_eq!(b.b_radix, 17_179_869_185);
        assert_eq!(b.s0, 11);
        assert_eq!(b.h_n_floor, 134 / 8);
        assert_eq!(b.u_expansion, BigUint::from(17_179_869_185u64 + 3125));
        assert!(!b.phase_cost_bound.is_zero());
        let t = stack_transition_bound(&b, 2, 1);
        assert!(t > BigUint::one());
        // Rate approaches 1 at large bit length.
        let r = normalized_log_ratio(131);
        assert!((r - 1.0).abs() < 0.1, "finite ratio {r}");
    }
}
