//! Lane 4: coordinate-specific six-term multi-output locator controls.
//!
//! The locator never receives a target scalar or a factor-base logarithm.
//! `generic_full` is the cubic 3+3 control. `cascade_full` replaces the triple
//! table with Semaev-S3/pair-table queries; `cascade_smallx` is a hit-only
//! coordinate filter and cannot certify misses. See the frozen lane protocol.

use cryptanalysis_suite::cryptanalysis::residual_walk::{
    generate_instance, inv_mod, pow_mod, s3_in_x3, sqrt_mod, Curve, FactorBase, Instance, Pt,
};
use cryptanalysis_suite::ecc::{field::FieldElement, point::Point};
use num_bigint::BigUint;
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::io::Write;

const PARENT_COMMIT: &str = "0ec8a6ce0578426ecbdac91cdeababeeb54aaec1";
const MASTER_LOW64: u64 = 0x2026_1210_0004;
const NATURAL_DOMAIN: u64 = 0x4c04_0001_0000_0000;
const COLLISION_DOMAIN: u64 = 0x4c04_0002_0000_0000;
const CURVE_SEEDS: [u64; 3] = [
    0x4c04_0000_0000_0001,
    0x4c04_0000_0000_0002,
    0x4c04_0000_0000_0003,
];
const BASE_PANEL: [usize; 3] = [12, 20, 28];

#[inline]
fn mm(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}
#[inline]
fn am(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 + b as u128) % m as u128) as u64
}
#[inline]
fn sm(a: u64, b: u64, m: u64) -> u64 {
    if a >= b {
        a - b
    } else {
        m - (b - a)
    }
}

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn derived_seed(domain: u64, curve_seed: u64, base_size: usize, residual_count: u64) -> u64 {
    let mut state =
        MASTER_LOW64 ^ domain ^ curve_seed ^ ((base_size as u64) << 32) ^ residual_count;
    splitmix64(&mut state)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SignMode {
    AllPositive,
    Signed,
}

impl SignMode {
    fn label(self) -> &'static str {
        match self {
            SignMode::AllPositive => "all_positive_distinct_six",
            SignMode::Signed => "signed_distinct_six",
        }
    }
    fn second_signs(self) -> &'static [i8] {
        match self {
            SignMode::AllPositive => &[1],
            SignMode::Signed => &[1, -1],
        }
    }
    fn outer_signs(self) -> &'static [i8] {
        self.second_signs()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Witness {
    ids: Vec<u16>,
    signs: Vec<i8>,
}

impl Witness {
    fn new(ids: &[usize], signs: &[i8]) -> Witness {
        assert_eq!(ids.len(), signs.len());
        let mut terms: Vec<(u16, i8)> = ids
            .iter()
            .map(|&i| i as u16)
            .zip(signs.iter().copied())
            .collect();
        terms.sort_unstable();
        let (ids, signs) = terms.into_iter().unzip();
        Witness { ids, signs }
    }

    fn h(&self) -> i64 {
        self.signs.iter().map(|&s| s as i64).sum()
    }
}

#[derive(Clone, Debug)]
struct Pair {
    ids: [usize; 2],
    signs: [i8; 2],
    point: Pt,
}

#[derive(Clone, Debug)]
struct Triple {
    ids: [usize; 3],
    signs: [i8; 3],
    point: Pt,
}

#[derive(Clone, Debug, Default, Serialize)]
struct LocateStats {
    outer_pairs: u64,
    outer_pairs_admitted: u64,
    outer_triples: u64,
    quadratics: u64,
    degenerate_queries: u64,
    pair_lookups: u64,
    probes: u64,
    candidate_checks: u64,
    group_ops: u64,
    verified_witnesses: u64,
}

impl LocateStats {
    fn add(&mut self, other: &LocateStats) {
        self.outer_pairs += other.outer_pairs;
        self.outer_pairs_admitted += other.outer_pairs_admitted;
        self.outer_triples += other.outer_triples;
        self.quadratics += other.quadratics;
        self.degenerate_queries += other.degenerate_queries;
        self.pair_lookups += other.pair_lookups;
        self.probes += other.probes;
        self.candidate_checks += other.candidate_checks;
        self.group_ops += other.group_ops;
        self.verified_witnesses += other.verified_witnesses;
    }
}

#[derive(Clone, Debug)]
struct Batch {
    alpha: u64,
    beta: u64,
    residual: Pt,
    witnesses: Vec<Witness>,
}

#[derive(Clone, Debug)]
struct ArmResult {
    batches: Vec<Batch>,
    stats: LocateStats,
    found: Vec<bool>,
    witness_counts: Vec<usize>,
    digests: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arm {
    Generic,
    Cascade,
    SmallX,
}

fn signed(curve: &Curve, point: &Pt, sign: i8) -> Pt {
    if sign == 1 {
        *point
    } else {
        curve.neg(point)
    }
}

fn eval_terms(curve: &Curve, base: &[Pt], ids: &[usize], signs: &[i8]) -> Pt {
    let mut out = Pt::INFINITY;
    for (&i, &s) in ids.iter().zip(signs.iter()) {
        out = curve.add(&out, &signed(curve, &base[i], s));
    }
    out
}

fn xkey(point: &Pt) -> Option<u64> {
    if point.inf {
        None
    } else {
        Some(point.x)
    }
}

fn canonical(mut witnesses: Vec<Witness>) -> Vec<Witness> {
    witnesses.sort();
    witnesses.dedup();
    witnesses
}

fn witness_digest(witnesses: &[Witness]) -> String {
    let mut hash = Sha256::new();
    for w in witnesses {
        hash.update((w.ids.len() as u8).to_le_bytes());
        for (&i, &s) in w.ids.iter().zip(w.signs.iter()) {
            hash.update(i.to_le_bytes());
            hash.update((s as i8).to_le_bytes());
        }
    }
    hex::encode(hash.finalize())
}

fn verify_witness(curve: &Curve, base: &[Pt], residual: &Pt, w: &Witness) -> bool {
    if w.ids.len() != 6 || w.signs.len() != 6 {
        return false;
    }
    let mut seen = HashSet::new();
    for (&i, &s) in w.ids.iter().zip(w.signs.iter()) {
        if i as usize >= base.len() || (s != 1 && s != -1) || !seen.insert(i) {
            return false;
        }
    }
    let ids: Vec<usize> = w.ids.iter().map(|&i| i as usize).collect();
    eval_terms(curve, base, &ids, &w.signs) == *residual
}

fn build_pairs(curve: &Curve, base: &[Pt], mode: SignMode) -> HashMap<Option<u64>, Vec<Pair>> {
    let mut map: HashMap<Option<u64>, Vec<Pair>> = HashMap::new();
    for i in 0..base.len() {
        for j in (i + 1)..base.len() {
            for &sj in mode.second_signs() {
                let ids = [i, j];
                let signs = [1, sj];
                let point = eval_terms(curve, base, &ids, &signs);
                map.entry(xkey(&point))
                    .or_default()
                    .push(Pair { ids, signs, point });
            }
        }
    }
    map
}

fn build_triples(
    curve: &Curve,
    base: &[Pt],
    mode: SignMode,
) -> (Vec<Triple>, HashMap<Option<u64>, Vec<usize>>) {
    let mut triples = Vec::new();
    let mut map: HashMap<Option<u64>, Vec<usize>> = HashMap::new();
    for i in 0..base.len() {
        for j in (i + 1)..base.len() {
            for k in (j + 1)..base.len() {
                for &sj in mode.second_signs() {
                    for &sk in mode.second_signs() {
                        let ids = [i, j, k];
                        let signs = [1, sj, sk];
                        let point = eval_terms(curve, base, &ids, &signs);
                        let index = triples.len();
                        triples.push(Triple { ids, signs, point });
                        map.entry(xkey(&point)).or_default().push(index);
                    }
                }
            }
        }
    }
    (triples, map)
}

fn generic_query(
    curve: &Curve,
    base: &[Pt],
    residual: &Pt,
    triples: &[Triple],
    map: &HashMap<Option<u64>, Vec<usize>>,
    mode: SignMode,
) -> (Vec<Witness>, LocateStats) {
    let mut stats = LocateStats::default();
    let mut found = Vec::new();
    for t in triples {
        for &st in mode.outer_signs() {
            let tp = signed(curve, &t.point, st);
            let rem = curve.sub(residual, &tp);
            stats.probes += 1;
            let Some(hits) = map.get(&xkey(&rem)) else {
                continue;
            };
            for &ui in hits {
                let u = &triples[ui];
                if t.ids.iter().any(|i| u.ids.contains(i)) {
                    continue;
                }
                for &su in mode.outer_signs() {
                    if rem != signed(curve, &u.point, su) {
                        continue;
                    }
                    stats.candidate_checks += 1;
                    let ids = [t.ids[0], t.ids[1], t.ids[2], u.ids[0], u.ids[1], u.ids[2]];
                    let signs = [
                        st * t.signs[0],
                        st * t.signs[1],
                        st * t.signs[2],
                        su * u.signs[0],
                        su * u.signs[1],
                        su * u.signs[2],
                    ];
                    let w = Witness::new(&ids, &signs);
                    if verify_witness(curve, base, residual, &w) {
                        found.push(w);
                    }
                }
            }
        }
    }
    let found = canonical(found);
    stats.verified_witnesses = found.len() as u64;
    stats.group_ops = curve.ops();
    (found, stats)
}

fn s3_roots(curve: &Curve, x1: u64, x2: u64) -> Vec<u64> {
    if x1 == x2 {
        return Vec::new();
    }
    let p = curve.p;
    let (a, b, c) = s3_in_x3(curve, x1, x2);
    let disc = sm(mm(b, b, p), mm(4, mm(a, c, p), p), p);
    let Some(root) = (if disc == 0 {
        Some(0)
    } else if p % 4 == 3 {
        let r = pow_mod(disc, (p + 1) / 4, p);
        if mm(r, r, p) == disc {
            Some(r)
        } else {
            None
        }
    } else {
        sqrt_mod(disc, p)
    }) else {
        return Vec::new();
    };
    let inv2a = inv_mod(mm(2, a, p), p);
    let mut roots = vec![mm(sm(p - b, root, p), inv2a, p)];
    if root != 0 {
        roots.push(mm(am(p - b, root, p), inv2a, p));
    }
    roots
}

#[allow(clippy::too_many_arguments)]
fn complementary_triples(
    curve: &Curve,
    base: &[Pt],
    pairs: &HashMap<Option<u64>, Vec<Pair>>,
    residual: &Pt,
    mode: SignMode,
    smallx_bound: Option<u64>,
    stats: &mut LocateStats,
) -> Vec<Triple> {
    let mut out = Vec::new();
    for (k, pk) in base.iter().enumerate() {
        let roots = if residual.inf || residual.x == pk.x {
            stats.degenerate_queries += 1;
            Vec::new()
        } else {
            stats.quadratics += 1;
            s3_roots(curve, residual.x, pk.x)
        };
        if residual.inf || residual.x == pk.x {
            for &sk in mode.second_signs() {
                let rem = curve.sub(residual, &signed(curve, pk, sk));
                stats.pair_lookups += 1;
                let Some(hits) = pairs.get(&xkey(&rem)) else {
                    continue;
                };
                for pair in hits {
                    if pair.ids.contains(&k) {
                        continue;
                    }
                    for &su in mode.outer_signs() {
                        if rem != signed(curve, &pair.point, su) {
                            continue;
                        }
                        out.push(Triple {
                            ids: [k, pair.ids[0], pair.ids[1]],
                            signs: [sk, su * pair.signs[0], su * pair.signs[1]],
                            point: *residual,
                        });
                    }
                }
            }
            continue;
        }
        for root in roots {
            if smallx_bound.is_some_and(|bound| root > bound) {
                continue;
            }
            stats.pair_lookups += 1;
            let Some(hits) = pairs.get(&Some(root)) else {
                continue;
            };
            for pair in hits {
                if pair.ids.contains(&k) {
                    continue;
                }
                for &sk in mode.second_signs() {
                    let rem = curve.sub(residual, &signed(curve, pk, sk));
                    if rem.inf || rem.x != root {
                        continue;
                    }
                    for &su in mode.outer_signs() {
                        if rem != signed(curve, &pair.point, su) {
                            continue;
                        }
                        out.push(Triple {
                            ids: [k, pair.ids[0], pair.ids[1]],
                            signs: [sk, su * pair.signs[0], su * pair.signs[1]],
                            point: *residual,
                        });
                    }
                }
            }
        }
    }
    out.sort_by_key(|t| {
        let w = Witness::new(&t.ids, &t.signs);
        (w.ids, w.signs)
    });
    out.dedup_by(|a, b| Witness::new(&a.ids, &a.signs) == Witness::new(&b.ids, &b.signs));
    out
}

fn cascade_query(
    curve: &Curve,
    base: &[Pt],
    residual: &Pt,
    pairs: &HashMap<Option<u64>, Vec<Pair>>,
    mode: SignMode,
    smallx_bound: Option<u64>,
) -> (Vec<Witness>, LocateStats) {
    let mut stats = LocateStats::default();
    let mut found = Vec::new();
    for i in 0..base.len() {
        for j in (i + 1)..base.len() {
            for &sj in mode.second_signs() {
                stats.outer_pairs += 1;
                let ij = eval_terms(curve, base, &[i, j], &[1, sj]);
                if smallx_bound.is_some_and(|bound| ij.inf || ij.x > bound) {
                    continue;
                }
                stats.outer_pairs_admitted += 1;
                for k in (j + 1)..base.len() {
                    for &sk in mode.second_signs() {
                        stats.outer_triples += 1;
                        let t = Triple {
                            ids: [i, j, k],
                            signs: [1, sj, sk],
                            point: curve.add(&ij, &signed(curve, &base[k], sk)),
                        };
                        for &st in mode.outer_signs() {
                            let tp = signed(curve, &t.point, st);
                            let rem = curve.sub(residual, &tp);
                            let complements = complementary_triples(
                                curve,
                                base,
                                pairs,
                                &rem,
                                mode,
                                smallx_bound,
                                &mut stats,
                            );
                            for u in complements {
                                if t.ids.iter().any(|id| u.ids.contains(id)) {
                                    continue;
                                }
                                stats.candidate_checks += 1;
                                let ids =
                                    [t.ids[0], t.ids[1], t.ids[2], u.ids[0], u.ids[1], u.ids[2]];
                                let signs = [
                                    st * t.signs[0],
                                    st * t.signs[1],
                                    st * t.signs[2],
                                    u.signs[0],
                                    u.signs[1],
                                    u.signs[2],
                                ];
                                let w = Witness::new(&ids, &signs);
                                if verify_witness(curve, base, residual, &w) {
                                    found.push(w);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let found = canonical(found);
    stats.verified_witnesses = found.len() as u64;
    stats.group_ops = curve.ops();
    (found, stats)
}

#[allow(clippy::too_many_arguments)]
fn run_arm(
    arm: Arm,
    curve: &Curve,
    base: &[Pt],
    residuals: &[(u64, u64, Pt)],
    triples: &[Triple],
    triple_map: &HashMap<Option<u64>, Vec<usize>>,
    pair_map: &HashMap<Option<u64>, Vec<Pair>>,
    mode: SignMode,
    smallx_bound: u64,
) -> ArmResult {
    let mut batches = Vec::new();
    let mut total = LocateStats::default();
    let mut found_flags = Vec::new();
    let mut counts = Vec::new();
    let mut digests = Vec::new();
    for &(alpha, beta, residual) in residuals {
        curve.reset_ops();
        let (witnesses, stats) = match arm {
            Arm::Generic => generic_query(curve, base, &residual, triples, triple_map, mode),
            Arm::Cascade => cascade_query(curve, base, &residual, pair_map, mode, None),
            Arm::SmallX => {
                cascade_query(curve, base, &residual, pair_map, mode, Some(smallx_bound))
            }
        };
        found_flags.push(!witnesses.is_empty());
        counts.push(witnesses.len());
        digests.push(witness_digest(&witnesses));
        total.add(&stats);
        batches.push(Batch {
            alpha,
            beta,
            residual,
            witnesses,
        });
    }
    ArmResult {
        batches,
        stats: total,
        found: found_flags,
        witness_counts: counts,
        digests,
    }
}

fn rref(
    rows: &[Vec<u64>],
    width: usize,
    modulus: u64,
    augmented: bool,
) -> (Vec<Vec<u64>>, Vec<usize>) {
    let mut a: Vec<Vec<u64>> = rows
        .iter()
        .map(|row| row.iter().map(|&x| x % modulus).collect())
        .collect();
    let mut pivots = Vec::new();
    let mut r = 0;
    for col in 0..width {
        let Some(k) = (r..a.len()).find(|&k| a[k][col] != 0) else {
            continue;
        };
        a.swap(r, k);
        let inv = inv_mod(a[r][col], modulus);
        for x in &mut a[r] {
            *x = mm(*x, inv, modulus);
        }
        let pivot_row = a[r].clone();
        for j in 0..a.len() {
            if j == r || a[j][col] == 0 {
                continue;
            }
            let factor = a[j][col];
            for c in 0..a[j].len() {
                a[j][c] = sm(a[j][c], mm(factor, pivot_row[c], modulus), modulus);
            }
        }
        pivots.push(col);
        r += 1;
        if r == a.len() {
            break;
        }
    }
    if augmented {
        // The caller checks inconsistency; this branch only documents the format.
    }
    (a, pivots)
}

#[derive(Clone, Debug, Serialize)]
struct TargetAnalysis {
    matrix_rank: usize,
    consistent: bool,
    target_unique: bool,
    recovered: Option<u64>,
    verified_u64: bool,
    verified_biguint: bool,
}

fn analyze_target(curve: &Curve, q: &Pt, base_size: usize, rows: &[Vec<u64>]) -> TargetAnalysis {
    let n = curve.n;
    let width = base_size + 1;
    if rows.is_empty() {
        return TargetAnalysis {
            matrix_rank: 0,
            consistent: true,
            target_unique: false,
            recovered: None,
            verified_u64: false,
            verified_biguint: false,
        };
    }
    let (rr, pivots) = rref(rows, width, n, true);
    let consistent = !rr
        .iter()
        .any(|row| row[..width].iter().all(|&x| x == 0) && row[width] != 0);
    let mut particular = vec![0u64; width];
    for (i, &col) in pivots.iter().enumerate() {
        particular[col] = rr[i][width];
    }
    let free: Vec<usize> = (0..width).filter(|c| !pivots.contains(c)).collect();
    let mut target_changes = false;
    for f in free {
        let mut v = vec![0u64; width];
        v[f] = 1;
        for (i, &col) in pivots.iter().enumerate() {
            v[col] = sm(0, rr[i][f], n);
        }
        if v[base_size] != 0 {
            target_changes = true;
            break;
        }
    }
    let target_unique = consistent && !target_changes;
    let recovered = if target_unique {
        Some(particular[base_size])
    } else {
        None
    };
    let verified_u64 = recovered.is_some_and(|d| curve.mul(&curve.g, d) == *q);
    let verified_biguint = recovered.is_some_and(|d| verify_biguint(curve, q, d));
    TargetAnalysis {
        matrix_rank: pivots.len(),
        consistent,
        target_unique,
        recovered,
        verified_u64,
        verified_biguint,
    }
}

fn to_big(point: &Pt, p: u64) -> Point {
    if point.inf {
        Point::Infinity
    } else {
        let modulus = BigUint::from(p);
        Point::Affine {
            x: FieldElement::new(BigUint::from(point.x), modulus.clone()),
            y: FieldElement::new(BigUint::from(point.y), modulus),
        }
    }
}

fn verify_biguint(curve: &Curve, q: &Pt, d: u64) -> bool {
    let a = FieldElement::new(BigUint::from(curve.a), BigUint::from(curve.p));
    to_big(&curve.g, curve.p).scalar_mul(&BigUint::from(d), &a) == to_big(q, curve.p)
}

fn analyze_batches(curve: &Curve, q: &Pt, base_size: usize, batches: &[Batch]) -> Value {
    let n = curve.n;
    let mut rows = Vec::new();
    let mut descriptors = HashSet::new();
    for batch in batches {
        for w in &batch.witnesses {
            let mut row = vec![0u64; base_size + 2];
            for (&i, &s) in w.ids.iter().zip(w.signs.iter()) {
                let v = if s == 1 { 1 } else { n - 1 };
                row[i as usize] = am(row[i as usize], v, n);
            }
            row[base_size] = sm(0, batch.beta, n);
            row[base_size + 1] = batch.alpha;
            rows.push(row);
            let h = w.h().rem_euclid(n as i64) as u64;
            descriptors.insert((batch.alpha, h, sm(0, batch.beta, n)));
        }
    }
    let descriptor_rows: Vec<Vec<u64>> = descriptors
        .into_iter()
        .map(|(a, h, b)| vec![a, h, b])
        .collect();
    let (_, descriptor_pivots) = rref(&descriptor_rows, 3, n, false);
    let target = analyze_target(curve, q, base_size, &rows);

    let mut special: Option<(usize, usize, u64, bool, bool)> = None;
    for i in 0..batches.len() {
        for j in (i + 1)..batches.len() {
            if batches[i].residual != batches[j].residual
                || batches[i].beta == batches[j].beta
                || batches[i].witnesses.is_empty()
                || batches[j].witnesses.is_empty()
            {
                continue;
            }
            let denominator = sm(batches[i].beta, batches[j].beta, n);
            let d = mm(
                sm(batches[j].alpha, batches[i].alpha, n),
                inv_mod(denominator, n),
                n,
            );
            let ok_u64 = curve.mul(&curve.g, d) == *q;
            let ok_big = verify_biguint(curve, q, d);
            if special.is_none() {
                special = Some((i, j, d, ok_u64, ok_big));
            }
        }
    }
    let special_verified = special.is_some_and(|(_, _, _, a, b)| a && b);
    let rank_valid = descriptor_pivots.len() >= 3 || special_verified;
    let recovered = if special_verified {
        special.map(|(_, _, d, _, _)| d)
    } else {
        target.recovered
    };
    let scalar_verified =
        recovered.is_some_and(|d| curve.mul(&curve.g, d) == *q && verify_biguint(curve, q, d));
    json!({
        "witness_rows": rows.len(),
        "descriptor_rank": descriptor_pivots.len(),
        "matrix": target,
        "special_collision": special.map(|(i,j,d,a,b)| json!({
            "batch_i": i,
            "batch_j": j,
            "alpha_i": batches[i].alpha,
            "beta_i": batches[i].beta,
            "alpha_j": batches[j].alpha,
            "beta_j": batches[j].beta,
            "residual": [batches[i].residual.x, batches[i].residual.y],
            "recovered": d,
            "verified_u64": a,
            "verified_biguint": b
        })),
        "rank_valid": rank_valid,
        "recovered": recovered,
        "scalar_verified": scalar_verified,
        "accepted": rank_valid && scalar_verified
    })
}

fn direct_truth(curve: &Curve, base: &[Pt], mode: SignMode) -> HashMap<Pt, Vec<Witness>> {
    let mut out: HashMap<Pt, Vec<Witness>> = HashMap::new();
    let b = base.len();
    for i0 in 0..b {
        for i1 in (i0 + 1)..b {
            for i2 in (i1 + 1)..b {
                for i3 in (i2 + 1)..b {
                    for i4 in (i3 + 1)..b {
                        for i5 in (i4 + 1)..b {
                            let ids = [i0, i1, i2, i3, i4, i5];
                            let sign_count = if mode == SignMode::Signed { 64 } else { 1 };
                            for bits in 0..sign_count {
                                let signs: Vec<i8> = (0..6)
                                    .map(|k| {
                                        if mode == SignMode::AllPositive || bits & (1 << k) == 0 {
                                            1
                                        } else {
                                            -1
                                        }
                                    })
                                    .collect();
                                let point = eval_terms(curve, base, &ids, &signs);
                                out.entry(point)
                                    .or_default()
                                    .push(Witness::new(&ids, &signs));
                            }
                        }
                    }
                }
            }
        }
    }
    for witnesses in out.values_mut() {
        *witnesses = canonical(std::mem::take(witnesses));
    }
    out
}

fn public_curve() -> Curve {
    Curve::new(101, 98, 6, 109, Pt::affine(1, 2))
}

fn residuals_from_seed(curve: &Curve, q: &Pt, seed: u64, count: u64) -> Vec<(u64, u64, Pt)> {
    let mut state = seed;
    (0..count)
        .map(|_| {
            let alpha = 1 + splitmix64(&mut state) % (curve.n - 1);
            let beta = 1 + splitmix64(&mut state) % (curve.n - 1);
            (alpha, beta, curve.combine(q, alpha, beta))
        })
        .collect()
}

fn file_sha256(path: &str) -> String {
    let bytes = fs::read(path).unwrap_or_default();
    hex::encode(Sha256::digest(&bytes))
}

fn arm_json(result: &ArmResult, curve: &Curve, q: &Pt, base_size: usize) -> Value {
    let mut stream_hash = Sha256::new();
    for digest in &result.digests {
        stream_hash.update((digest.len() as u64).to_le_bytes());
        stream_hash.update(digest.as_bytes());
    }
    json!({
        "stats": result.stats,
        "found": result.found,
        "witness_counts": result.witness_counts,
        "witness_stream_sha256": hex::encode(stream_hash.finalize()),
        "analysis": analyze_batches(curve, q, base_size, &result.batches)
    })
}

#[allow(clippy::too_many_arguments)]
fn run_exhaustive(out: &mut dyn Write, triple_setup_ops: u64, pair_setup_ops: u64) -> bool {
    let curve = public_curve();
    let base = FactorBase::build(&curve, 8).points;
    let bound = base.iter().map(|p| p.x).max().unwrap();
    let (triples, triple_map) = build_triples(&curve, &base, SignMode::Signed);
    let pair_map = build_pairs(&curve, &base, SignMode::Signed);
    let truth = direct_truth(&curve, &base, SignMode::Signed);
    let residuals: Vec<(u64, u64, Pt)> = (1..curve.n)
        .map(|delta| (0, 0, curve.mul(&curve.g, delta)))
        .collect();
    let generic = run_arm(
        Arm::Generic,
        &curve,
        &base,
        &residuals,
        &triples,
        &triple_map,
        &pair_map,
        SignMode::Signed,
        bound,
    );
    let cascade = run_arm(
        Arm::Cascade,
        &curve,
        &base,
        &residuals,
        &triples,
        &triple_map,
        &pair_map,
        SignMode::Signed,
        bound,
    );
    let smallx = run_arm(
        Arm::SmallX,
        &curve,
        &base,
        &residuals,
        &triples,
        &triple_map,
        &pair_map,
        SignMode::Signed,
        bound,
    );
    let mut ok = true;
    for (name, result) in [
        ("generic_full", &generic),
        ("cascade_full", &cascade),
        ("cascade_smallx", &smallx),
    ] {
        let mut truth_mismatches = 0;
        let mut subset_violations = 0;
        let mut exact_misses = 0;
        let mut unknown_filtered = 0;
        for (i, batch) in result.batches.iter().enumerate() {
            let expected = truth.get(&batch.residual).cloned().unwrap_or_default();
            if name != "cascade_smallx" && batch.witnesses != expected {
                truth_mismatches += 1;
            }
            if name == "cascade_smallx" && !batch.witnesses.iter().all(|w| expected.contains(w)) {
                subset_violations += 1;
            }
            if batch.witnesses.is_empty() {
                if name == "cascade_smallx" {
                    unknown_filtered += 1;
                } else {
                    exact_misses += 1;
                }
            }
            if batch
                .witnesses
                .iter()
                .any(|w| !verify_witness(&curve, &base, &batch.residual, w))
            {
                ok = false;
            }
            let _ = i;
        }
        if truth_mismatches != 0 || subset_violations != 0 {
            ok = false;
        }
        let row = json!({
            "kind": "exhaustive_arm",
            "arm": name,
            "p": curve.p,
            "n": curve.n,
            "base_size": base.len(),
            "sign_mode": SignMode::Signed.label(),
            "targets": residuals.len(),
            "truth_mismatches": truth_mismatches,
            "subset_violations": subset_violations,
            "exact_misses": exact_misses,
            "unknown_filtered": unknown_filtered,
            "stats": result.stats,
            "triple_setup_ops": if name == "generic_full" { triple_setup_ops } else { 0 },
            "pair_setup_ops": if name == "generic_full" { 0 } else { pair_setup_ops }
        });
        writeln!(out, "{}", row).unwrap();
    }
    for (a, b) in generic.batches.iter().zip(cascade.batches.iter()) {
        if a.witnesses != b.witnesses {
            ok = false;
        }
    }
    writeln!(
        out,
        "{}",
        json!({"kind":"exhaustive_comparison","generic_cascade_set_equal":ok})
    )
    .unwrap();
    ok
}

#[allow(clippy::too_many_arguments)]
fn run_rank_control(out: &mut dyn Write, triple_setup_ops: u64, pair_setup_ops: u64) -> bool {
    let curve = public_curve();
    let q = curve.mul(&curve.g, 17);
    let base = FactorBase::build(&curve, 35).points;
    let bound = base.iter().map(|p| p.x).max().unwrap();
    let (triples, triple_map) = build_triples(&curve, &base, SignMode::AllPositive);
    let pair_map = build_pairs(&curve, &base, SignMode::AllPositive);
    let residuals = vec![
        (95, 1, curve.combine(&q, 95, 1)),
        (96, 2, curve.combine(&q, 96, 2)),
        (5, 3, curve.combine(&q, 5, 3)),
    ];
    let generic = run_arm(
        Arm::Generic,
        &curve,
        &base,
        &residuals,
        &triples,
        &triple_map,
        &pair_map,
        SignMode::AllPositive,
        bound,
    );
    let cascade = run_arm(
        Arm::Cascade,
        &curve,
        &base,
        &residuals,
        &triples,
        &triple_map,
        &pair_map,
        SignMode::AllPositive,
        bound,
    );
    let smallx = run_arm(
        Arm::SmallX,
        &curve,
        &base,
        &residuals,
        &triples,
        &triple_map,
        &pair_map,
        SignMode::AllPositive,
        bound,
    );
    let mut ok = true;
    for (a, b) in generic.batches.iter().zip(cascade.batches.iter()) {
        if a.witnesses != b.witnesses {
            ok = false;
        }
    }
    for (name, result) in [
        ("generic_full", &generic),
        ("cascade_full", &cascade),
        ("cascade_smallx", &smallx),
    ] {
        for prefix in 1..=3 {
            let analysis = analyze_batches(&curve, &q, base.len(), &result.batches[..prefix]);
            if prefix < 3
                && result.batches[..prefix]
                    .iter()
                    .any(|b| !b.witnesses.is_empty())
                && analysis["matrix"]["target_unique"] == true
            {
                ok = false;
            }
            writeln!(
                out,
                "{}",
                json!({
                    "kind": "affine_rank_prefix",
                    "arm": name,
                    "prefix": prefix,
                    "base_size": base.len(),
                    "sign_mode": SignMode::AllPositive.label(),
                    "analysis": analysis,
                    "stats": result.stats,
                    "triple_setup_ops": if name == "generic_full" { triple_setup_ops } else { 0 },
                    "pair_setup_ops": if name == "generic_full" { 0 } else { pair_setup_ops }
                })
            )
            .unwrap();
        }
    }
    ok
}

#[allow(clippy::too_many_arguments)]
fn run_natural_cell(
    out: &mut dyn Write,
    inst: &Instance,
    curve_seed: u64,
    base_size: usize,
    residual_count: u64,
    collision_panel: bool,
) -> bool {
    let curve = &inst.curve;
    let base = FactorBase::build(curve, base_size).points;
    let bound = base.iter().map(|p| p.x).max().unwrap();
    curve.reset_ops();
    let (triples, triple_map) = build_triples(curve, &base, SignMode::AllPositive);
    let triple_setup_ops = curve.ops();
    curve.reset_ops();
    let pair_map = build_pairs(curve, &base, SignMode::AllPositive);
    let pair_setup_ops = curve.ops();
    let domain = if collision_panel {
        COLLISION_DOMAIN
    } else {
        NATURAL_DOMAIN
    };
    let stream_curve_seed = if collision_panel { 101 } else { curve_seed };
    let seed = derived_seed(domain, stream_curve_seed, base_size, residual_count);
    let residuals = residuals_from_seed(curve, &inst.q, seed, residual_count);
    let generic = run_arm(
        Arm::Generic,
        curve,
        &base,
        &residuals,
        &triples,
        &triple_map,
        &pair_map,
        SignMode::AllPositive,
        bound,
    );
    let cascade = run_arm(
        Arm::Cascade,
        curve,
        &base,
        &residuals,
        &triples,
        &triple_map,
        &pair_map,
        SignMode::AllPositive,
        bound,
    );
    let smallx = run_arm(
        Arm::SmallX,
        curve,
        &base,
        &residuals,
        &triples,
        &triple_map,
        &pair_map,
        SignMode::AllPositive,
        bound,
    );
    let mut ok = true;
    let mut subset_violations = 0;
    for ((g, c), s) in generic
        .batches
        .iter()
        .zip(cascade.batches.iter())
        .zip(smallx.batches.iter())
    {
        if g.witnesses != c.witnesses {
            ok = false;
        }
        if !s.witnesses.iter().all(|w| g.witnesses.contains(w)) {
            subset_violations += 1;
            ok = false;
        }
    }
    writeln!(
        out,
        "{}",
        json!({
            "kind": if collision_panel { "special_collision_cell" } else { "natural_cell" },
            "curve_seed": format!("0x{curve_seed:016x}"),
            "p": curve.p,
            "n": curve.n,
            "a": curve.a,
            "b": curve.b,
            "g": [curve.g.x, curve.g.y],
            "q": [inst.q.x, inst.q.y],
            "base_size": base_size,
            "smallx_bound": bound,
            "residual_count": residual_count,
            "residual_seed": format!("0x{seed:016x}"),
            "sign_mode": SignMode::AllPositive.label(),
            "generic_cascade_set_equal": generic.batches.iter().zip(cascade.batches.iter()).all(|(a,b)| a.witnesses == b.witnesses),
            "smallx_subset_violations": subset_violations,
            "triple_table_entries": triples.len(),
            "pair_table_entries": pair_map.values().map(Vec::len).sum::<usize>(),
            "triple_setup_ops": triple_setup_ops,
            "pair_setup_ops": pair_setup_ops,
            "arms": {
                "generic_full": arm_json(&generic, curve, &inst.q, base_size),
                "cascade_full": arm_json(&cascade, curve, &inst.q, base_size),
                "cascade_smallx": arm_json(&smallx, curve, &inst.q, base_size)
            }
        })
    )
    .unwrap();
    ok
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let lane = "research/prime_field_relation_execution_20261210/lanes/lane4";
    let protocol = format!("{lane}/PROTOCOL.md");
    let inputs = format!("{lane}/INPUTS.json");
    let seeds = format!("{lane}/SEED_MANIFEST.json");
    let output_path = args
        .windows(2)
        .find(|pair| pair[0] == "--out")
        .map(|pair| pair[1].clone());
    let mut output: Box<dyn Write> = match output_path {
        Some(path) => Box::new(fs::File::create(path).expect("create raw output")),
        None => Box::new(std::io::stdout()),
    };
    writeln!(
        output,
        "{}",
        json!({
            "kind": "run_header",
            "study_id": "prime-field-relation-lane-4-20261210",
            "parent_commit": PARENT_COMMIT,
            "protocol_sha256": file_sha256(&protocol),
            "inputs_sha256": file_sha256(&inputs),
            "seed_manifest_sha256": file_sha256(&seeds),
            "rustc": "1.100.1",
            "wall_time_claim": false
        })
    )
    .unwrap();

    let curve = public_curve();
    let base8 = FactorBase::build(&curve, 8).points;
    curve.reset_ops();
    let _ = build_triples(&curve, &base8, SignMode::Signed);
    let exhaustive_triple_setup = curve.ops();
    curve.reset_ops();
    let _ = build_pairs(&curve, &base8, SignMode::Signed);
    let exhaustive_pair_setup = curve.ops();
    let mut ok = run_exhaustive(&mut output, exhaustive_triple_setup, exhaustive_pair_setup);

    let base35 = FactorBase::build(&curve, 35).points;
    curve.reset_ops();
    let _ = build_triples(&curve, &base35, SignMode::AllPositive);
    let rank_triple_setup = curve.ops();
    curve.reset_ops();
    let _ = build_pairs(&curve, &base35, SignMode::AllPositive);
    let rank_pair_setup = curve.ops();
    ok &= run_rank_control(&mut output, rank_triple_setup, rank_pair_setup);

    for &curve_seed in &CURVE_SEEDS {
        let inst = generate_instance(12, curve_seed);
        for &base_size in &BASE_PANEL {
            ok &= run_natural_cell(&mut output, &inst, curve_seed, base_size, 8, false);
        }
    }

    let collision_curve = public_curve();
    let collision_q = collision_curve.mul(&collision_curve.g, 17);
    let collision_inst = Instance {
        curve: collision_curve,
        q: collision_q,
        d: 17,
        aut: None,
    };
    ok &= run_natural_cell(&mut output, &collision_inst, 101, 12, 24, true);
    writeln!(
        output,
        "{}",
        json!({"kind":"run_complete","controls_valid":ok})
    )
    .unwrap();
    if !ok {
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix_vector() {
        let mut state = 0;
        assert_eq!(splitmix64(&mut state), 0xe220_a839_7b1d_cdaf);
    }

    #[test]
    fn s3_roots_match_both_group_signs() {
        let curve = public_curve();
        let base = FactorBase::build(&curve, 2).points;
        let (p, q) = (base[0], base[1]);
        let roots = s3_roots(&curve, p.x, q.x);
        assert!(roots.contains(&curve.add(&p, &q).x));
        assert!(roots.contains(&curve.sub(&p, &q).x));
    }

    #[test]
    fn special_collision_formula_uses_coordinates_only_for_verification() {
        let curve = public_curve();
        let q = curve.mul(&curve.g, 17);
        let (alpha1, beta1) = (95, 1);
        let (alpha2, beta2) = (78, 2);
        let r1 = curve.combine(&q, alpha1, beta1);
        let r2 = curve.combine(&q, alpha2, beta2);
        assert_eq!(r1, r2);
        let d = mm(
            sm(alpha2, alpha1, curve.n),
            inv_mod(sm(beta1, beta2, curve.n), curve.n),
            curve.n,
        );
        assert_eq!(d, 17);
        assert!(verify_biguint(&curve, &q, d));
    }

    #[test]
    fn target_analysis_rejects_a_free_target_coordinate() {
        let curve = public_curve();
        let q = curve.mul(&curve.g, 17);
        // Two unknowns (one base log and d), one equation with free d.
        let rows = vec![vec![1, 0, 0]];
        let analysis = analyze_target(&curve, &q, 1, &rows);
        assert!(!analysis.target_unique);
    }
}
