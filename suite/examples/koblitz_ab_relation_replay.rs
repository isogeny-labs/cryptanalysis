//! Independent replay verifier for the (a,b) relation store.
//!
//!     cargo run --release --example koblitz_ab_relation_replay -- \
//!         <relations.jsonl> [probe_log.jsonl]
//!
//! Rebuilds the curve and factor base per (n, curve_a, divisor_indices)
//! group and re-verifies every stored relation in the group:
//!
//!     [coef_a]G + [coef_b]Q  ==  sum of fb.points[witness[i]]
//!
//! with Q = [q_scalar]G.  This is a second pass over the stored rows, not
//! the collector's own assert: it re-derives the target from the probe
//! scalars alone.  When a probe log is given, every relation row is also
//! cross-checked against it (the matching probe must exist, carry ok=true,
//! and its recorded s must equal (a + b*q_scalar) mod r).
use cryptanalysis_suite::binary_ecc::BinaryPoint;
use cryptanalysis_suite::cryptanalysis::koblitz_index_calculus::*;
use num_bigint::BigUint;
use serde_json::Value;
use std::collections::HashMap;
use std::fs::File;
use std::io::BufRead;

fn load(path: &str) -> Vec<Value> {
    let fh = File::open(path).unwrap_or_else(|e| panic!("open {path}: {e}"));
    std::io::BufReader::new(fh)
        .lines()
        .filter_map(|l| l.ok())
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<Value>(&l).ok())
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).expect("usage: koblitz_ab_relation_replay <relations.jsonl> [probe_log.jsonl]");
    let rows = load(path);
    let probe_map: HashMap<(String, usize, usize, u64, u64), (u64, bool)> =
        match args.get(2) {
            Some(pp) => load(pp)
                .into_iter()
                .map(|p| {
                    (
                        (
                            p["divisor_indices"].to_string(),
                            p["m"].as_u64().unwrap() as usize,
                            p["trial"].as_u64().unwrap() as usize,
                            p["coef_a"].as_str().unwrap().parse().unwrap(),
                            p["coef_b"].as_str().unwrap().parse().unwrap(),
                        ),
                        (p["s"].as_u64().unwrap(), p["ok"].as_bool().unwrap()),
                    )
                })
                .collect(),
            None => HashMap::new(),
        };

    // group by (n, curve_a, divisor_indices)
    let mut groups: HashMap<(u32, u8, String), Vec<Value>> = HashMap::new();
    for row in &rows {
        let key = (
            row["n"].as_u64().unwrap() as u32,
            row["curve_a"].as_u64().unwrap() as u8,
            row["divisor_indices"].to_string(),
        );
        groups.entry(key).or_default().push(row.clone());
    }

    let mut verified = 0usize;
    let mut cross_checked = 0usize;
    for ((n, curve_a, idx_json), group) in &groups {
        let indices: Vec<usize> = serde_json::from_str(&idx_json).unwrap();
        let kc = KoblitzCurve::new(*curve_a, *n).expect("usable curve");
        let fb =
            build_frobenius_factor_base_from_divisor(&kc, &indices).expect("valid divisor");
        for row in group {
            let a: u64 = row["coef_a"].as_str().unwrap().parse().unwrap();
            let b: u64 = row["coef_b"].as_str().unwrap().parse().unwrap();
            let k: u64 = row["q_scalar"].as_u64().unwrap();
            let m = row["m"].as_u64().unwrap() as usize;
            let trial = row["trial"].as_u64().unwrap() as usize;
            let r: u128 = row["r"].as_str().unwrap().parse().unwrap();

            // re-derive the target from the probe scalars alone
            let q = kc.mul(kc.generator(), &BigUint::from(k));
            let target = kc.add(
                &kc.mul(kc.generator(), &BigUint::from(a)),
                &kc.mul(&q, &BigUint::from(b)),
            );
            let witness: Vec<usize> =
                serde_json::from_value(row["witness"].clone()).unwrap();
            assert_eq!(witness.len(), m, "witness length must equal m");
            let sum = witness.iter().fold(BinaryPoint::Infinity, |p, &i| {
                kc.add(&p, &fb.points[i])
            });
            assert_eq!(&sum, &target, "relation {a},{b} must replay in the group");
            verified += 1;

            if !probe_map.is_empty() {
                let key = (idx_json.clone(), m, trial, a, b);
                let (s, ok) = *probe_map
                    .get(&key)
                    .unwrap_or_else(|| panic!("probe log missing row for {key:?}"));
                assert!(ok, "relation row must correspond to an ok probe");
                let s_expected =
                    ((a as u128 + (b as u128) * (k as u128)) % r) as u64;
                assert_eq!(s, s_expected, "probe log s must match (a + b*k) mod r");
                cross_checked += 1;
            }
        }
    }
    println!(
        "replay OK: groups={} relations={} cross_checked={}",
        groups.len(),
        verified,
        cross_checked
    );
}
