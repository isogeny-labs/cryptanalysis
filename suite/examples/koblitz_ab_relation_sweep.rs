//! (a,b) index-calculus relation-collection sweep for binary Koblitz curves.
//!
//! Collects relations of the form
//!
//!     [a]G + [b]Q = P_1 + ... + P_m        (P_i in the factor base)
//!
//! across a sweep of divisor factor bases, storing every successful
//! decomposition with its probe scalars (a, b) and its witness.  This is the
//! relation store for the later a/b pattern examination.
//!
//!     cargo run --release --example koblitz_ab_relation_sweep -- \
//!         <n> <curve_a> <max_dim> <targets_per_base> <out.jsonl>
//!
//! This is the toy-degree proxy for the ECC2K-130 factor-base sweep: the
//! exhaustive and algebraic oracles wired here run up to `MAX_N`.  The n=131
//! cell needs the wide-field path (see
//! `problems/ecc2k130-index-calculus-relation-yield.md` and the n131
//! structure grid in `experiments/pdp-degree-heuristics`).
//!
//! Q is a fixed known-scalar subgroup point so every collected relation can be
//! re-checked in the group; the probe scalars a, b are drawn uniformly and are
//! what the sweep varies.
use cryptanalysis_suite::binary_ecc::BinaryPoint;
use cryptanalysis_suite::cryptanalysis::koblitz_index_calculus::*;
use num_bigint::BigUint;
use num_traits::ToPrimitive;
use rand::{Rng, SeedableRng};
use serde_json::json;
use std::fs::File;
use std::io::{BufWriter, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let n = args.get(1).map(|s| s.parse().unwrap()).unwrap_or(15u32);
    let curve_a = args.get(2).map(|s| s.parse().unwrap()).unwrap_or(1u8);
    let max_dim = args.get(3).map(|s| s.parse().unwrap()).unwrap_or(8usize);
    let per_base = args.get(4).map(|s| s.parse().unwrap()).unwrap_or(64usize);
    let out = args
        .get(5)
        .cloned()
        .unwrap_or_else(|| "ab_relations.jsonl".into());
    let stats = args.get(6);
    let probe_log = args.get(7);
    // Exhaustive mode (only sensible when r is small): probe every target
    // scalar s in 1..r-1 exactly once per (base, m) instead of sampling.
    let exhaustive = args.get(8).map(|s| s == "exhaustive").unwrap_or(false);
    assert!(n % 2 == 1 && n <= MAX_N && max_dim <= 8 && per_base > 0);

    let kc = KoblitzCurve::new(curve_a, n).expect("usable curve");
    let r = kc.subgroup_order.to_u64().expect("r fits u64");
    // Fixed target Q = [Q_SCALAR]G with a known scalar; anchors verification.
    // The effective target scalar of a probe is s = (a + b * Q_SCALAR) mod r,
    // so decomposability depends on s alone; the record stores Q_SCALAR so the
    // a/b analysis can recover s without re-running the probe law.
    const Q_SCALAR: u64 = 0x1234567;
    let q_point = kc.mul(kc.generator(), &BigUint::from(Q_SCALAR));

    let factors = all_factors_of_x_n_minus_1(n);
    assert!(factors.len() < 20);
    let mut rng = rand::rngs::StdRng::seed_from_u64(0xC0FFEE_AB);
    let mut writer = BufWriter::new(File::create(&out).expect("create output"));
    let mut probe_writer = probe_log.map(|p| BufWriter::new(File::create(p).expect("create probe log")));
    let mut bases = 0usize;
    let mut relations = 0usize;
    let mut probes = 0usize;
    let mut stats_rows: Vec<serde_json::Value> = Vec::new();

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
            if !fb.m_can_decompose(&kc, m) {
                continue;
            }
            let mut probes_m = 0usize;
            let mut rel_m = 0usize;
            // Probe scalars.  Random mode preserves the original gen_range
            // order (determinism across runs).  Exhaustive mode hits every
            // s in 1..r-1 once: target = [a]G + [b]Q = [a + b*k]G, so choose
            // b = 1, a = s - k mod r (b = 2 when that gives a = 0).
            let k_mod = Q_SCALAR % r;
            let scalars: Box<dyn Iterator<Item = (u64, u64)>> = if exhaustive {
                Box::new((1..r).map(move |s| {
                    let a1 = (s + r - k_mod) % r;
                    if a1 != 0 {
                        (a1, 1u64)
                    } else {
                        ((s + r - 2 * k_mod) % r, 2u64)
                    }
                }))
            } else {
                Box::new((0..per_base).map(|_| {
                    (rng.gen_range(1..r), rng.gen_range(1..r))
                }))
            };
            for (trial, (coef_a, coef_b)) in scalars.enumerate() {
                let ag = kc.mul(kc.generator(), &BigUint::from(coef_a));
                let bq = kc.mul(&q_point, &BigUint::from(coef_b));
                let target = kc.add(&ag, &bq);
                probes += 1;
                probes_m += 1;
                // Effective target scalar: target = [eff]G, so decomposability
                // depends on eff alone.  u128: coef_b * Q_SCALAR overflows u64.
                let eff = ((coef_a as u128 + (coef_b as u128) * (Q_SCALAR as u128)) % (r as u128)) as u64;
                let witness = if target == BinaryPoint::Infinity {
                    None
                } else {
                    enumerate_decompose(&kc, &fb, &index, &target, m)
                };
                let found = witness.is_some();
                if let Some(w) = witness {
                    // Independent group re-check of the collected relation.
                    let sum = w.iter().fold(BinaryPoint::Infinity, |p, &i| {
                        kc.add(&p, &fb.points[i])
                    });
                    assert_eq!(&sum, &target, "decomposition must verify in the group");
                    relations += 1;
                    rel_m += 1;
                    let rec = json!({
                        "n": n, "curve_a": curve_a, "r": r.to_string(),
                        "q_scalar": Q_SCALAR,
                        "divisor_indices": indices, "ell": dim, "m": m,
                        "base_points": fb.points.len(), "orbits": fb.unknowns(),
                        "trial": trial,
                        "coef_a": coef_a.to_string(), "coef_b": coef_b.to_string(),
                        "witness": w,
                    });
                    writeln!(writer, "{}", rec).expect("write relation");
                }
                if let Some(pw) = probe_writer.as_mut() {
                    let prec = json!({
                        "n": n, "curve_a": curve_a, "r": r.to_string(),
                        "q_scalar": Q_SCALAR,
                        "divisor_indices": indices, "ell": dim, "m": m,
                        "trial": trial,
                        "coef_a": coef_a.to_string(), "coef_b": coef_b.to_string(),
                        "s": eff, "ok": found,
                    });
                    writeln!(pw, "{prec}").expect("write probe log");
                }
            }
            stats_rows.push(json!({
                "n": n, "curve_a": curve_a, "r": r.to_string(),
                "divisor_indices": indices, "ell": dim, "m": m,
                "base_points": fb.points.len(), "orbits": fb.unknowns(),
                "probes": probes_m, "relations": rel_m,
            }));
        }
    }
    drop(writer);
    drop(probe_writer);
    if let Some(path) = stats {
        let mut sw = BufWriter::new(File::create(path).expect("create stats output"));
        for row in &stats_rows {
            writeln!(sw, "{row}").expect("write stats");
        }
        drop(sw);
        println!("stats={path}");
    }
    println!("bases={bases} probes={probes} relations={relations} out={out}");
}
