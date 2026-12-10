//! Probe: which field degrees admit a usable `KoblitzCurve::new(1, n)`, and
//! how many divisor factor bases of dimension 3..=max_dim each supports.
//!
//!     cargo run --release --example koblitz_sweep_degrees_probe -- 6
//!
//! The (a,b) relation sweep (`koblitz_ab_relation_sweep`) needs a curve the
//! suite accepts plus a factor-rich `x^n - 1`; this records both per degree.
use cryptanalysis_suite::cryptanalysis::koblitz_index_calculus::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let max_dim: usize = args.get(1).map(|s| s.parse().unwrap()).unwrap_or(6);
    for n in (3..=MAX_N).step_by(2) {
        let Some(kc) = KoblitzCurve::new(1, n) else {
            println!("n={n} UNUSABLE");
            continue;
        };
        let factors = all_factors_of_x_n_minus_1(n);
        let bases = (1..(1usize << factors.len()))
            .filter(|mask| {
                let dim: usize = (0..factors.len())
                    .filter(|i| (mask >> i) & 1 == 1)
                    .map(|i| (63 - factors[i].leading_zeros()) as usize)
                    .sum();
                (3..=max_dim).contains(&dim) && dim < n as usize
            })
            .count();
        let r_bits = kc.subgroup_order.bits();
        let h_bits = kc.cofactor.bits();
        println!(
            "n={n} usable r={r_bits}bit cofactor={h_bits}bit factors={} bases(dim 3..={max_dim})={bases}",
            factors.len()
        );
    }
}
