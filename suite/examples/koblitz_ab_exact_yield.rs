//! Exact decomposable-set computation for the (a,b) sweep at one degree.
//!
//!     cargo run --release --example koblitz_ab_exact_yield -- <n> <curve_a> <max_dim>
//!
//! For m = 2, 3 the sweep's enumerator is exhaustive over multisets (the
//! planted control at the same degree gates that), so the decomposable set
//! is exactly
//!
//!     S = { s in 1..r-1 : [s]G = P_1 + ... + P_m  (multiset of base points) }.
//!
//! This example computes S exactly, without probing:
//!
//!   * [r]P_i is precomputed per base point, so membership of a sum T in
//!     <G> (= E[r], r prime) is a few additions: [r]T == O;
//!   * all multiset sums are enumerated (C(F+m-1, m) per base);
//!   * each hit's scalar s = log_G(T) is recovered by BSGS (~sqrt(r));
//!   * per base: |S|, exact yield, the multiplicative invariance group of S
//!     (brute force over (Z/rZ)* when 0 < |S| < r-1), and constancy of
//!     membership on the fibres of s -> s^30 (when 30 | r-1).
//!
//! This is the exact counterpart of the n=15 exhaustive probe mode: it
//! answers "is S empty, or just missed?" and tests whether the n=15 coset
//! quantization survives at a second degree.
use cryptanalysis_suite::binary_ecc::BinaryPoint;
use cryptanalysis_suite::cryptanalysis::koblitz_index_calculus::*;
use num_bigint::BigUint;
use num_traits::{ToPrimitive, Zero};
use std::collections::{HashMap, HashSet};
use std::time::Instant;

/// Characteristic-2 negation: -(x, y) = (x, x + y); -O = O.
fn neg2(p: &BinaryPoint) -> BinaryPoint {
    match p {
        BinaryPoint::Infinity => BinaryPoint::Infinity,
        BinaryPoint::Affine { x, y } => BinaryPoint::Affine {
            x: x.clone(),
            y: x.clone().add(y),
        },
    }
}

fn bsgs_log(
    kc: &KoblitzCurve,
    table: &HashMap<(BigUint, BigUint), u64>,
    neg_bg: &BinaryPoint,
    target: &BinaryPoint,
    r: &BigUint,
) -> Option<u64> {
    // Solve [s]G = target.  table holds [j]G for j < b; neg_bg = -[b]G.
    let b = table.len() as u64;
    let mut cur = target.clone();
    for i in 0..b {
        if let Some(&j) = table.get(&point_key(&cur)) {
            let s = BigUint::from(i) * BigUint::from(b) + BigUint::from(j);
            let s_mod = &s % r;
            let chk = kc.mul(kc.generator(), &s_mod);
            if &chk == target {
                return Some(s_mod.to_u64().unwrap());
            }
        }
        cur = kc.add(&cur, neg_bg);
    }
    None
}

fn multiset_count(f: usize, m: usize) -> f64 {
    // C(f + m - 1, m) as f64 (f, m small enough for exact usize arithmetic)
    let n = f + m - 1;
    let mut res: usize = 1;
    for i in 1..=m {
        res = res * (n - m + i) / i;
    }
    res as f64
}

fn pow_mod(mut b: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1u64;
    b %= m;
    while e > 0 {
        if e & 1 == 1 {
            r = (r * b) % m;
        }
        b = (b * b) % m;
        e >>= 1;
    }
    r
}

fn ord_mod(u: u64, r: u64) -> u64 {
    let mut v = u % r;
    let mut k = 1u64;
    while v != 1 {
        v = (v * u) % r;
        k += 1;
    }
    k
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let n = args.get(1).map(|s| s.parse().unwrap()).unwrap_or(45u32);
    let curve_a = args.get(2).map(|s| s.parse().unwrap()).unwrap_or(1u8);
    let max_dim = args.get(3).map(|s| s.parse().unwrap()).unwrap_or(8usize);

    let kc = KoblitzCurve::new(curve_a, n).expect("usable curve");
    let r_big = kc.subgroup_order.clone();
    let r = r_big.to_u64().expect("r fits u64");
    println!(
        "n={n} r={r}  30 | r-1: {}  (r-1)/30 = {}",
        (r - 1) % 30 == 0,
        (r - 1) / 30
    );

    let factors = all_factors_of_x_n_minus_1(n);
    // BSGS baby-step table, shared across all hits
    let b = ((r as f64).sqrt() as u64) + 1;
    let mut table: HashMap<(BigUint, BigUint), u64> = HashMap::with_capacity(b as usize);
    let mut acc = BinaryPoint::Infinity;
    for j in 0..b {
        table.insert(point_key(&acc), j);
        acc = kc.add(&acc, kc.generator());
    }
    let neg_bg = neg2(&acc); // -[b]G
    println!("BSGS table: {b} baby steps");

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
        let f = fb.points.len();
        let r_times: Vec<BinaryPoint> = fb.points.iter().map(|p| kc.mul(p, &r_big)).collect();
        for m in [2usize, 3] {
            if !fb.m_can_decompose(&kc, m) {
                continue;
            }
            let t0 = Instant::now();
            let mut hits: Vec<u64> = Vec::new();
            let mut idx = vec![0usize; m];
            loop {
                // [r]T == O  <=>  sum of [r]P_i == O  (T in <G> = E[r])
                let mut rt = r_times[idx[0]].clone();
                for &i in &idx[1..] {
                    rt = kc.add(&rt, &r_times[i]);
                }
                if rt == BinaryPoint::Infinity {
                    let mut tt = fb.points[idx[0]].clone();
                    for &i in &idx[1..] {
                        tt = kc.add(&tt, &fb.points[i]);
                    }
                    if let Some(s) = bsgs_log(&kc, &table, &neg_bg, &tt, &r_big) {
                        if s != 0 {
                            hits.push(s);
                        }
                    }
                }
                // advance to the next non-decreasing tuple
                let mut done = true;
                for pos in (0..m).rev() {
                    if idx[pos] + 1 < f {
                        idx[pos] += 1;
                        for q in (pos + 1)..m {
                            idx[q] = idx[q - 1];
                        }
                        done = false;
                        break;
                    }
                }
                if done {
                    break;
                }
            }
            let elapsed = t0.elapsed();
            let distinct: HashSet<u64> = hits.iter().copied().collect();
            println!(
                "ell={dim} m={m} F={f} multiset_sums={:.2}M |S|={} (hits {}, distinct {}) yield={:.3e} [{:.1}s]",
                multiset_count(f, m) / 1e6,
                distinct.len(),
                hits.len(),
                distinct.len(),
                distinct.len() as f64 / (r - 1) as f64,
                elapsed.as_secs_f64()
            );
            if !distinct.is_empty() && distinct.len() < r as usize {
                let s_set: HashSet<u64> = distinct;
                let mut g: Vec<u64> = Vec::new();
                for u in 1..r {
                    let us: HashSet<u64> = s_set.iter().map(|&s| (u * s) % r).collect();
                    if us.len() == s_set.len() && us.is_subset(&s_set) {
                        g.push(u);
                    }
                }
                let mut orders: Vec<u64> = g.iter().map(|&u| ord_mod(u, r)).collect();
                orders.sort_unstable();
                orders.dedup();
                println!(
                    "  |G_S|={} member-orders={:?} sample={:?}",
                    g.len(),
                    orders,
                    &g[..g.len().min(5)]
                );
                if (r - 1) % 30 == 0 {
                    let mut fibres: HashMap<u64, HashSet<bool>> = HashMap::new();
                    for s in 1..r {
                        fibres
                            .entry(pow_mod(s, 30, r))
                            .or_default()
                            .insert(s_set.contains(&s));
                    }
                    let constant = fibres.values().all(|v| v.len() == 1);
                    println!(
                        "  s^30-fibre constancy: {constant} over {} fibres",
                        fibres.len()
                    );
                }
            }
        }
    }
}
