//! Planted-decomposition control for the (a,b) sweep's oracle.
//!
//!     cargo run --release --example koblitz_ab_planted_control -- <n> <curve_a> <max_dim>
//!
//! For every divisor factor base the sweep would use, plant a target that is
//! a known m-sum of distinct factor-base points (m = 2, 3) and require the
//! same `enumerate_decompose` oracle the sweep uses to find it.  A zero-yield
//! sweep run is only interpretable once this control passes at that degree:
//! it separates "the oracle is broken here" from "the base genuinely
//! decomposes almost nothing".
use cryptanalysis_suite::binary_ecc::BinaryPoint;
use cryptanalysis_suite::cryptanalysis::koblitz_index_calculus::*;
use rand::{Rng, SeedableRng};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let n = args.get(1).map(|s| s.parse().unwrap()).unwrap_or(15u32);
    let curve_a = args.get(2).map(|s| s.parse().unwrap()).unwrap_or(1u8);
    let max_dim = args.get(3).map(|s| s.parse().unwrap()).unwrap_or(8usize);

    let kc = KoblitzCurve::new(curve_a, n).expect("usable curve");
    let factors = all_factors_of_x_n_minus_1(n);
    let mut rng = rand::rngs::StdRng::seed_from_u64(0x5EED_C0DE);
    let mut bases = 0usize;
    let mut planted = 0usize;
    let mut found = 0usize;

    for mask in 1..(1usize << factors.len()) {
        let indices: Vec<usize> = (0..factors.len())
            .filter(|i| (mask >> i) & 1 == 1)
            .collect();
        let dim: usize = indices
            .iter()
            .map(|&i| (63 - factors[i].leading_zeros()) as usize)
            .sum();
        if dim < 3 || dim > max_dim || dim >= n as usize {
            continue;
        }
        let fb = build_frobenius_factor_base_from_divisor(&kc, &indices).expect("valid divisor");
        let index = fb.index_map();
        bases += 1;
        for m in [2usize, 3] {
            if !fb.m_can_decompose(&kc, m) || fb.points.len() < m {
                continue;
            }
            for _ in 0..16 {
                // Distinct indices -> a planted m-sum with no cancelling pair
                // (the base is closed under negation, so distinctness matters).
                let mut picks: Vec<usize> = Vec::with_capacity(m);
                while picks.len() < m {
                    let i = rng.gen_range(0..fb.points.len());
                    if !picks.contains(&i) {
                        picks.push(i);
                    }
                }
                let mut target = BinaryPoint::Infinity;
                for &i in &picks {
                    target = kc.add(&target, &fb.points[i]);
                }
                planted += 1;
                let got = enumerate_decompose(&kc, &fb, &index, &target, m);
                if let Some(w) = &got {
                    // Verify the found decomposition really sums to the target.
                    let sum = w.iter().fold(BinaryPoint::Infinity, |p, &i| {
                        kc.add(&p, &fb.points[i])
                    });
                    assert_eq!(&sum, &target, "planted decomposition must verify");
                    found += 1;
                }
            }
        }
    }
    println!("n={n} bases={bases} planted={planted} found={found}");
    assert!(bases > 0 && planted > 0);
    assert_eq!(found, planted, "every planted target must decompose");
    println!("PLANTED CONTROL PASS");
}
