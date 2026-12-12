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

// The successor is opt-in so the original lane-4 command and frozen evidence
// retain their old execution path.
const SUCCESSOR_PARENT_COMMIT: &str = "4243f4d4080ea2eba3ee2d27eeb45791501ba3df";
const SUCCESSOR_MASTER_LOW64: u64 = 0x2026_1211_0006;
const SUCCESSOR_NATURAL_DOMAIN: u64 = 0x4c06_0001_0000_0000;
const SUCCESSOR_COLLISION_DOMAIN: u64 = 0x4c06_0002_0000_0000;
const SUCCESSOR_CURVE_SEEDS: [u64; 3] = [
    0x4c06_0000_0000_0001,
    0x4c06_0000_0000_0002,
    0x4c06_0000_0000_0003,
];
const SUCCESSOR_FRESH_CURVE_SEED: u64 = 0x4c06_0000_0000_0011;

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

fn successor_derived_seed(
    domain: u64,
    curve_seed: u64,
    base_size: usize,
    residual_count: u64,
) -> u64 {
    let mut state =
        SUCCESSOR_MASTER_LOW64 ^ domain ^ curve_seed ^ ((base_size as u64) << 32) ^ residual_count;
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

/// Accounting for the successor's compact `(D2,G,w)` circuit.  The block
/// entry count is the resident locator state; output and rank accounting are
/// deliberately separate so neither can be hidden in a probe ratio.
#[derive(Clone, Debug, Default, Serialize)]
struct CircuitAccount {
    target_w: Option<u64>,
    d2_entries: usize,
    g_columns: usize,
    triple_count: usize,
    block_count: usize,
    block_size_bound: usize,
    max_block_entries: usize,
    max_block_bytes: usize,
    total_block_entries: u64,
    circuit_emissions: u64,
    block_build_emissions: u64,
    target_stream_emissions: u64,
    target_probes: u64,
    output_candidates: u64,
    output_canonical: usize,
    output_scalar_entries: usize,
    output_bytes: usize,
    output_sort_comparisons: u64,
    output_dedup_scans: u64,
    witness_verifications: u64,
    charged_target_work: u64,
    query_group_ops: u64,
}

impl CircuitAccount {
    fn add(&mut self, other: &CircuitAccount) {
        self.d2_entries = self.d2_entries.max(other.d2_entries);
        self.g_columns = self.g_columns.max(other.g_columns);
        self.triple_count = self.triple_count.max(other.triple_count);
        self.block_count = self.block_count.max(other.block_count);
        self.block_size_bound = self.block_size_bound.max(other.block_size_bound);
        self.max_block_entries = self.max_block_entries.max(other.max_block_entries);
        self.max_block_bytes = self.max_block_bytes.max(other.max_block_bytes);
        self.total_block_entries += other.total_block_entries;
        self.circuit_emissions += other.circuit_emissions;
        self.block_build_emissions += other.block_build_emissions;
        self.target_stream_emissions += other.target_stream_emissions;
        self.target_probes += other.target_probes;
        self.output_candidates += other.output_candidates;
        self.output_canonical += other.output_canonical;
        self.output_scalar_entries += other.output_scalar_entries;
        self.output_bytes = self.output_bytes.max(other.output_bytes);
        self.output_sort_comparisons += other.output_sort_comparisons;
        self.output_dedup_scans += other.output_dedup_scans;
        self.witness_verifications += other.witness_verifications;
        self.charged_target_work += other.charged_target_work;
        self.query_group_ops += other.query_group_ops;
    }
}

/// A lazy evaluator for the ordered `(D2,G)` circuit.  Restricting the G
/// column to k>j is a support rule, not a filter: it emits each distinct
/// triple exactly once, including every allowed sign and infinity case.
struct CircuitCursor<'a> {
    curve: &'a Curve,
    base: &'a [Pt],
    pairs: &'a [Pair],
    mode: SignMode,
    pair_index: usize,
    k: usize,
    sign_index: usize,
}

impl<'a> CircuitCursor<'a> {
    fn new(curve: &'a Curve, base: &'a [Pt], pairs: &'a [Pair], mode: SignMode) -> Self {
        Self {
            curve,
            base,
            pairs,
            mode,
            pair_index: 0,
            k: 0,
            sign_index: 0,
        }
    }
}

impl Iterator for CircuitCursor<'_> {
    type Item = Triple;

    fn next(&mut self) -> Option<Self::Item> {
        while self.pair_index < self.pairs.len() {
            let pair = &self.pairs[self.pair_index];
            if self.k <= pair.ids[1] {
                self.k = pair.ids[1] + 1;
                self.sign_index = 0;
            }
            if self.k >= self.base.len() {
                self.pair_index += 1;
                self.k = 0;
                self.sign_index = 0;
                continue;
            }
            let k = self.k;
            let sk = self.mode.second_signs()[self.sign_index];
            self.sign_index += 1;
            if self.sign_index == self.mode.second_signs().len() {
                self.sign_index = 0;
                self.k += 1;
            }
            let point = self
                .curve
                .add(&pair.point, &signed(self.curve, &self.base[k], sk));
            return Some(Triple {
                ids: [pair.ids[0], pair.ids[1], k],
                signs: [pair.signs[0], pair.signs[1], sk],
                point,
            });
        }
        None
    }
}

fn circuit_pair_inventory(pair_map: &HashMap<Option<u64>, Vec<Pair>>) -> Vec<Pair> {
    let mut pairs: Vec<Pair> = pair_map
        .values()
        .flat_map(|entries| entries.iter().cloned())
        .collect();
    pairs.sort_by(|a, b| (a.ids, a.signs).cmp(&(b.ids, b.signs)));
    pairs
}

fn ceil_sqrt(value: usize) -> usize {
    let mut root: usize = 1;
    while root.saturating_mul(root) < value {
        root += 1;
    }
    root
}

fn circuit_triple_count(base_size: usize, pairs: &[Pair], mode: SignMode) -> usize {
    pairs
        .iter()
        .map(|pair| (base_size - pair.ids[1] - 1) * mode.second_signs().len())
        .sum()
}

/// Exact blocked target intersection.  A block is the only triple hash table
/// retained at once.  The second stream is complete, so an empty result is an
/// exact miss rather than an unknown filtered result.
fn circuit_blocked_query(
    curve: &Curve,
    base: &[Pt],
    residual: &Pt,
    w: Option<u64>,
    pairs: &[Pair],
    mode: SignMode,
) -> (Vec<Witness>, LocateStats, CircuitAccount) {
    assert_eq!(w, xkey(residual), "target w must be the residual x-key");
    let mut stats = LocateStats::default();
    let mut account = CircuitAccount {
        target_w: w,
        d2_entries: pairs.len(),
        g_columns: base.len(),
        ..CircuitAccount::default()
    };
    let triple_count = circuit_triple_count(base.len(), pairs, mode);
    let block_count = ceil_sqrt(base.len());
    let block_size = triple_count.div_ceil(block_count);
    account.triple_count = triple_count;
    account.block_count = block_count;
    account.block_size_bound = block_size;
    let mut found = Vec::new();

    for block_index in 0..block_count {
        let start = block_index * block_size;
        if start >= triple_count {
            break;
        }
        let end = (start + block_size).min(triple_count);
        let mut block = Vec::with_capacity(end - start);
        for (ordinal, triple) in CircuitCursor::new(curve, base, pairs, mode).enumerate() {
            account.circuit_emissions += 1;
            account.block_build_emissions += 1;
            if ordinal >= start && ordinal < end {
                block.push(triple);
            }
            if ordinal + 1 >= end {
                break;
            }
        }
        account.total_block_entries += block.len() as u64;
        account.max_block_entries = account.max_block_entries.max(block.len());
        let block_bytes =
            block.capacity() * (std::mem::size_of::<Triple>() + std::mem::size_of::<usize>());
        account.max_block_bytes = account.max_block_bytes.max(block_bytes);
        let mut block_map: HashMap<Option<u64>, Vec<usize>> = HashMap::new();
        for (index, triple) in block.iter().enumerate() {
            block_map
                .entry(xkey(&triple.point))
                .or_default()
                .push(index);
        }

        for triple in CircuitCursor::new(curve, base, pairs, mode) {
            account.circuit_emissions += 1;
            account.target_stream_emissions += 1;
            stats.outer_triples += 1;
            for &st in mode.outer_signs() {
                let tp = signed(curve, &triple.point, st);
                let rem = curve.sub(residual, &tp);
                stats.probes += 1;
                account.target_probes += 1;
                let Some(hits) = block_map.get(&xkey(&rem)) else {
                    continue;
                };
                for &ui in hits {
                    let u = &block[ui];
                    if triple.ids.iter().any(|id| u.ids.contains(id)) {
                        continue;
                    }
                    for &su in mode.outer_signs() {
                        if rem != signed(curve, &u.point, su) {
                            continue;
                        }
                        stats.candidate_checks += 1;
                        let ids = [
                            triple.ids[0],
                            triple.ids[1],
                            triple.ids[2],
                            u.ids[0],
                            u.ids[1],
                            u.ids[2],
                        ];
                        let signs = [
                            st * triple.signs[0],
                            st * triple.signs[1],
                            st * triple.signs[2],
                            su * u.signs[0],
                            su * u.signs[1],
                            su * u.signs[2],
                        ];
                        let witness = Witness::new(&ids, &signs);
                        account.output_candidates += 1;
                        account.witness_verifications += 1;
                        if verify_witness(curve, base, residual, &witness) {
                            found.push(witness);
                        }
                    }
                }
            }
        }
    }
    found.sort_by(|left, right| {
        account.output_sort_comparisons += 1;
        left.cmp(right)
    });
    account.output_dedup_scans = found.len() as u64;
    found.dedup();
    stats.verified_witnesses = found.len() as u64;
    stats.group_ops = curve.ops();
    account.output_canonical = found.len();
    account.output_scalar_entries = found.len() * 12;
    account.output_bytes = found.capacity() * std::mem::size_of::<Witness>()
        + found
            .iter()
            .map(|witness| {
                witness.ids.capacity() * std::mem::size_of::<u16>()
                    + witness.signs.capacity() * std::mem::size_of::<i8>()
            })
            .sum::<usize>();
    account.charged_target_work = account.circuit_emissions
        + account.target_probes
        + stats.candidate_checks
        + account.witness_verifications
        + account.output_sort_comparisons
        + account.output_dedup_scans;
    account.query_group_ops = stats.group_ops;
    (found, stats, account)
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

/// Incremental reduced row echelon form used only by the successor.  It keeps
/// the same augmented-system semantics as `analyze_target` without retaining
/// one dense row per returned witness.
#[derive(Clone, Debug)]
struct StreamingRref {
    width: usize,
    modulus: u64,
    augmented: bool,
    rows: Vec<Vec<u64>>,
    pivots: Vec<usize>,
    consistent: bool,
    field_ops: u64,
    inversions: u64,
    insertions: u64,
    max_rows: usize,
}

impl StreamingRref {
    fn new(width: usize, modulus: u64, augmented: bool) -> Self {
        Self {
            width,
            modulus,
            augmented,
            rows: Vec::new(),
            pivots: Vec::new(),
            consistent: true,
            field_ops: 0,
            inversions: 0,
            insertions: 0,
            max_rows: 0,
        }
    }

    fn insert(&mut self, mut row: Vec<u64>) {
        assert_eq!(row.len(), self.width + usize::from(self.augmented));
        self.insertions += 1;
        for i in 0..self.pivots.len() {
            let pivot = self.pivots[i];
            let factor = row[pivot] % self.modulus;
            if factor == 0 {
                continue;
            }
            for c in 0..row.len() {
                row[c] = sm(
                    row[c],
                    mm(factor, self.rows[i][c], self.modulus),
                    self.modulus,
                );
                self.field_ops += 1;
            }
        }
        let Some(pivot) = (0..self.width).find(|&col| row[col] % self.modulus != 0) else {
            if self.augmented && row[self.width] % self.modulus != 0 {
                self.consistent = false;
            }
            return;
        };
        let inverse = inv_mod(row[pivot] % self.modulus, self.modulus);
        self.inversions += 1;
        for value in &mut row {
            *value = mm(*value, inverse, self.modulus);
            self.field_ops += 1;
        }
        for existing in &mut self.rows {
            let factor = existing[pivot];
            if factor == 0 {
                continue;
            }
            for c in 0..existing.len() {
                existing[c] = sm(existing[c], mm(factor, row[c], self.modulus), self.modulus);
                self.field_ops += 1;
            }
        }
        let position = self
            .pivots
            .iter()
            .position(|&existing| existing > pivot)
            .unwrap_or(self.pivots.len());
        self.pivots.insert(position, pivot);
        self.rows.insert(position, row);
        self.max_rows = self.max_rows.max(self.rows.len());
    }

    fn target_analysis(&self, curve: &Curve, q: &Pt, base_size: usize) -> TargetAnalysis {
        if self.rows.is_empty() {
            return TargetAnalysis {
                matrix_rank: 0,
                consistent: self.consistent,
                target_unique: false,
                recovered: None,
                verified_u64: false,
                verified_biguint: false,
            };
        }
        let width = base_size + 1;
        let mut particular = vec![0u64; width];
        for (i, &col) in self.pivots.iter().enumerate() {
            particular[col] = self.rows[i][width];
        }
        let free: Vec<usize> = (0..width).filter(|c| !self.pivots.contains(c)).collect();
        let mut target_changes = false;
        for f in free {
            let mut v = vec![0u64; width];
            v[f] = 1;
            for (i, &col) in self.pivots.iter().enumerate() {
                v[col] = sm(0, self.rows[i][f], self.modulus);
            }
            if v[base_size] != 0 {
                target_changes = true;
                break;
            }
        }
        let target_unique = self.consistent && !target_changes;
        let recovered = target_unique.then_some(particular[base_size]);
        let verified_u64 = recovered.is_some_and(|d| curve.mul(&curve.g, d) == *q);
        let verified_biguint = recovered.is_some_and(|d| verify_biguint(curve, q, d));
        TargetAnalysis {
            matrix_rank: self.pivots.len(),
            consistent: self.consistent,
            target_unique,
            recovered,
            verified_u64,
            verified_biguint,
        }
    }
}

#[derive(Clone, Debug)]
struct SuccessorBatch {
    alpha: u64,
    beta: u64,
    residual: Pt,
    witness_count: usize,
}

#[derive(Clone, Debug)]
struct SuccessorAnalyzer {
    base_size: usize,
    relation: StreamingRref,
    descriptor: StreamingRref,
    batches: Vec<SuccessorBatch>,
    witness_rows: usize,
}

impl SuccessorAnalyzer {
    fn new(base_size: usize, modulus: u64) -> Self {
        Self {
            base_size,
            relation: StreamingRref::new(base_size + 1, modulus, true),
            descriptor: StreamingRref::new(3, modulus, false),
            batches: Vec::new(),
            witness_rows: 0,
        }
    }

    fn observe(&mut self, alpha: u64, beta: u64, residual: Pt, witnesses: &[Witness], n: u64) {
        for witness in witnesses {
            let mut row = vec![0u64; self.base_size + 2];
            for (&i, &sign) in witness.ids.iter().zip(witness.signs.iter()) {
                let value = if sign == 1 { 1 } else { n - 1 };
                row[i as usize] = am(row[i as usize], value, n);
            }
            row[self.base_size] = sm(0, beta, n);
            row[self.base_size + 1] = alpha;
            self.relation.insert(row);
            let h = witness.h().rem_euclid(n as i64) as u64;
            self.descriptor.insert(vec![alpha, h, sm(0, beta, n)]);
            self.witness_rows += 1;
        }
        self.batches.push(SuccessorBatch {
            alpha,
            beta,
            residual,
            witness_count: witnesses.len(),
        });
    }

    fn finish(&self, curve: &Curve, q: &Pt) -> Value {
        let n = curve.n;
        let target = self.relation.target_analysis(curve, q, self.base_size);
        let target_scalar_replays = usize::from(target.recovered.is_some());
        let mut special_scalar_replays = 0usize;
        let mut special: Option<(usize, usize, u64, bool, bool)> = None;
        for i in 0..self.batches.len() {
            for j in (i + 1)..self.batches.len() {
                let left = &self.batches[i];
                let right = &self.batches[j];
                if left.residual != right.residual
                    || left.beta == right.beta
                    || left.witness_count == 0
                    || right.witness_count == 0
                {
                    continue;
                }
                let denominator = sm(left.beta, right.beta, n);
                let d = mm(sm(right.alpha, left.alpha, n), inv_mod(denominator, n), n);
                let ok_u64 = curve.mul(&curve.g, d) == *q;
                let ok_big = verify_biguint(curve, q, d);
                special_scalar_replays += 1;
                if special.is_none() {
                    special = Some((i, j, d, ok_u64, ok_big));
                }
            }
        }
        let special_verified = special.is_some_and(|(_, _, _, a, b)| a && b);
        let rank_valid = self.descriptor.pivots.len() >= 3 || special_verified;
        let recovered = if special_verified {
            special.map(|(_, _, d, _, _)| d)
        } else {
            target.recovered
        };
        let scalar_verified =
            recovered.is_some_and(|d| curve.mul(&curve.g, d) == *q && verify_biguint(curve, q, d));
        let final_scalar_replays = usize::from(recovered.is_some());
        let total_scalar_replays =
            target_scalar_replays + special_scalar_replays + final_scalar_replays;
        let relation_basis_entries = self.relation.max_rows * (self.base_size + 2);
        let descriptor_basis_entries = self.descriptor.max_rows * 3;
        json!({
            "witness_rows": self.witness_rows,
            "descriptor_rank": self.descriptor.pivots.len(),
            "matrix": target,
            "special_collision": special.map(|(i,j,d,a,b)| json!({
                "batch_i": i,
                "batch_j": j,
                "alpha_i": self.batches[i].alpha,
                "beta_i": self.batches[i].beta,
                "alpha_j": self.batches[j].alpha,
                "beta_j": self.batches[j].beta,
                "residual": [self.batches[i].residual.x, self.batches[i].residual.y],
                "recovered": d,
                "verified_u64": a,
                "verified_biguint": b
            })),
            "rank_valid": rank_valid,
            "recovered": recovered,
            "scalar_verified": scalar_verified,
            "accepted": rank_valid && scalar_verified,
            "rank_accounting": {
                "relation_row_insertions": self.relation.insertions,
                "descriptor_row_insertions": self.descriptor.insertions,
                "relation_field_ops": self.relation.field_ops,
                "descriptor_field_ops": self.descriptor.field_ops,
                "relation_inversions": self.relation.inversions,
                "descriptor_inversions": self.descriptor.inversions,
                "relation_basis_rows": self.relation.rows.len(),
                "descriptor_basis_rows": self.descriptor.rows.len(),
                "max_relation_basis_scalar_entries": relation_basis_entries,
                "max_descriptor_basis_scalar_entries": descriptor_basis_entries,
                "consistent": self.relation.consistent
            },
            "scalar_replay_accounting": {
                "target_replays_per_arithmetic_path": target_scalar_replays,
                "special_collision_replays_per_arithmetic_path": special_scalar_replays,
                "final_replays_per_arithmetic_path": final_scalar_replays,
                "u64_replays": total_scalar_replays,
                "biguint_replays": total_scalar_replays
            }
        })
    }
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

fn choose3(base_size: usize) -> u64 {
    if base_size < 3 {
        return 0;
    }
    (base_size as u64 * (base_size as u64 - 1) * (base_size as u64 - 2)) / 6
}

#[allow(clippy::too_many_arguments)]
fn successor_query(
    circuit: bool,
    curve: &Curve,
    base: &[Pt],
    residual: &Pt,
    triples: &[Triple],
    triple_map: &HashMap<Option<u64>, Vec<usize>>,
    pairs: &[Pair],
    mode: SignMode,
) -> (Vec<Witness>, LocateStats, CircuitAccount) {
    if circuit {
        circuit_blocked_query(curve, base, residual, xkey(residual), pairs, mode)
    } else {
        let (witnesses, stats) = generic_query(curve, base, residual, triples, triple_map, mode);
        let account = CircuitAccount {
            query_group_ops: stats.group_ops,
            output_canonical: witnesses.len(),
            output_scalar_entries: witnesses.len() * 12,
            ..CircuitAccount::default()
        };
        (witnesses, stats, account)
    }
}

fn successor_stream_hash(digests: &[String]) -> String {
    let mut stream_hash = Sha256::new();
    for digest in digests {
        stream_hash.update((digest.len() as u64).to_le_bytes());
        stream_hash.update(digest.as_bytes());
    }
    hex::encode(stream_hash.finalize())
}

fn successor_object_gate(
    base_size: usize,
    account: &CircuitAccount,
    max_output_witnesses: usize,
    rank_basis_entries: usize,
) -> (usize, bool) {
    let largest = account
        .d2_entries
        .max(account.max_block_entries)
        .max(max_output_witnesses)
        .max(rank_basis_entries);
    (largest, largest < base_size.saturating_pow(3))
}

fn successor_probe_gate(
    base_size: usize,
    mode: SignMode,
    stats: &LocateStats,
    witnesses: usize,
) -> bool {
    // The bound is evaluated on exact misses only.  In particular, signed
    // mode does not divide by its eight global/sign representatives.
    let _ = mode;
    witnesses != 0 || stats.probes < base_size as u64 * choose3(base_size)
}

fn successor_work_gate(base_size: usize, account: &CircuitAccount, witnesses: usize) -> bool {
    // Unlike the probe-only diagnostic, this includes circuit regeneration,
    // candidate handling, witness verification and output canonicalization.
    witnesses != 0 || account.charged_target_work < base_size as u64 * choose3(base_size)
}

#[allow(clippy::too_many_arguments)]
fn run_successor_exhaustive(
    out: &mut dyn Write,
    curve: &Curve,
    base_size: usize,
    label: &str,
) -> bool {
    let base = FactorBase::build(curve, base_size).points;
    assert_eq!(base.len(), base_size, "fresh exhaustive base is too small");
    curve.reset_ops();
    let (triples, triple_map) = build_triples(curve, &base, SignMode::Signed);
    let triple_setup_ops = curve.ops();
    curve.reset_ops();
    let pair_map = build_pairs(curve, &base, SignMode::Signed);
    let pair_setup_ops = curve.ops();
    let pairs = circuit_pair_inventory(&pair_map);
    curve.reset_ops();
    let truth = direct_truth(curve, &base, SignMode::Signed);
    let truth_setup_ops = curve.ops();
    let residuals: Vec<(u64, u64, Pt)> = (1..curve.n)
        .map(|delta| (0, 0, curve.mul(&curve.g, delta)))
        .collect();

    let mut generic_stats = LocateStats::default();
    let mut circuit_stats = LocateStats::default();
    let mut circuit_account = CircuitAccount::default();
    let mut generic_digests = Vec::new();
    let mut circuit_digests = Vec::new();
    let mut generic_counts = Vec::new();
    let mut circuit_counts = Vec::new();
    let mut truth_mismatches = 0;
    let mut generic_circuit_mismatches = 0;
    let mut exact_misses = 0;
    let mut probe_gate = true;
    let mut work_gate = true;
    let mut max_output = 0;
    let mut ok = true;

    for &(_, _, residual) in &residuals {
        let expected = truth.get(&residual).cloned().unwrap_or_default();
        curve.reset_ops();
        let (generic, gs, _) = successor_query(
            false,
            curve,
            &base,
            &residual,
            &triples,
            &triple_map,
            &pairs,
            SignMode::Signed,
        );
        curve.reset_ops();
        let (circuit, cs, ca) = successor_query(
            true,
            curve,
            &base,
            &residual,
            &triples,
            &triple_map,
            &pairs,
            SignMode::Signed,
        );
        if generic != expected {
            truth_mismatches += 1;
        }
        if circuit != expected {
            truth_mismatches += 1;
        }
        if generic != circuit {
            generic_circuit_mismatches += 1;
        }
        if circuit.is_empty() {
            exact_misses += 1;
            probe_gate &= successor_probe_gate(base_size, SignMode::Signed, &cs, circuit.len());
            work_gate &= successor_work_gate(base_size, &ca, circuit.len());
        }
        if circuit
            .iter()
            .any(|witness| !verify_witness(curve, &base, &residual, witness))
        {
            ok = false;
        }
        max_output = max_output.max(circuit.len());
        generic_stats.add(&gs);
        circuit_stats.add(&cs);
        circuit_account.add(&ca);
        generic_counts.push(generic.len());
        circuit_counts.push(circuit.len());
        generic_digests.push(witness_digest(&generic));
        circuit_digests.push(witness_digest(&circuit));
    }
    ok &= truth_mismatches == 0 && generic_circuit_mismatches == 0;
    let (largest_object, object_gate) =
        successor_object_gate(base_size, &circuit_account, max_output, 0);
    for (arm, stats, counts, digests) in [
        (
            "generic_full",
            &generic_stats,
            &generic_counts,
            &generic_digests,
        ),
        (
            "circuit_blocked",
            &circuit_stats,
            &circuit_counts,
            &circuit_digests,
        ),
    ] {
        writeln!(
            out,
            "{}",
            json!({
                "kind": "successor_exhaustive_arm",
                "fresh_control": label,
                "arm": arm,
                "p": curve.p,
                "n": curve.n,
                "a": curve.a,
                "b": curve.b,
                "g": [curve.g.x, curve.g.y],
                "base_size": base_size,
                "sign_mode": SignMode::Signed.label(),
                "targets": residuals.len(),
                "truth_mismatches": truth_mismatches,
                "generic_circuit_mismatches": generic_circuit_mismatches,
                "exact_misses": exact_misses,
                "witness_counts": counts,
                "witness_stream_sha256": successor_stream_hash(digests),
                "stats": stats,
                "triple_setup_ops": if arm == "generic_full" { triple_setup_ops } else { 0 },
                "pair_setup_ops": if arm == "circuit_blocked" { pair_setup_ops } else { 0 },
                "truth_setup_ops": truth_setup_ops,
                "circuit": if arm == "circuit_blocked" { json!(circuit_account) } else { Value::Null },
                "exact_miss_probe_gate": if arm == "circuit_blocked" { json!(probe_gate) } else { Value::Null },
                "exact_miss_charged_work_gate": if arm == "circuit_blocked" { json!(work_gate) } else { Value::Null },
                "largest_resident_entries_including_output": largest_object,
                "resident_object_gate": if arm == "circuit_blocked" { json!(object_gate) } else { Value::Null }
            })
        )
        .unwrap();
    }
    writeln!(
        out,
        "{}",
        json!({
            "kind": "successor_exhaustive_comparison",
            "fresh_control": label,
            "generic_circuit_set_equal": generic_circuit_mismatches == 0,
            "direct_truth_set_equal": truth_mismatches == 0,
            "controls_valid": ok,
            "signed_unscaled_probe_gate": probe_gate,
            "signed_unscaled_charged_work_gate": work_gate,
            "resident_object_gate": object_gate
        })
    )
    .unwrap();
    ok
}

#[allow(clippy::too_many_arguments)]
fn run_successor_natural_cell(
    out: &mut dyn Write,
    inst: &Instance,
    curve_seed: u64,
    base_size: usize,
    residual_count: u64,
    collision_panel: bool,
) -> bool {
    let curve = &inst.curve;
    let base = FactorBase::build(curve, base_size).points;
    curve.reset_ops();
    let (triples, triple_map) = build_triples(curve, &base, SignMode::AllPositive);
    let triple_setup_ops = curve.ops();
    curve.reset_ops();
    let pair_map = build_pairs(curve, &base, SignMode::AllPositive);
    let pair_setup_ops = curve.ops();
    let pairs = circuit_pair_inventory(&pair_map);
    let domain = if collision_panel {
        SUCCESSOR_COLLISION_DOMAIN
    } else {
        SUCCESSOR_NATURAL_DOMAIN
    };
    let stream_curve_seed = if collision_panel { 101 } else { curve_seed };
    let seed = successor_derived_seed(domain, stream_curve_seed, base_size, residual_count);
    let residuals = residuals_from_seed(curve, &inst.q, seed, residual_count);
    let mut generic_analyzer = SuccessorAnalyzer::new(base_size, curve.n);
    let mut circuit_analyzer = SuccessorAnalyzer::new(base_size, curve.n);
    let mut generic_stats = LocateStats::default();
    let mut circuit_stats = LocateStats::default();
    let mut circuit_account = CircuitAccount::default();
    let mut generic_digests = Vec::new();
    let mut circuit_digests = Vec::new();
    let mut generic_counts = Vec::new();
    let mut circuit_counts = Vec::new();
    let mut generic_found = Vec::new();
    let mut circuit_found = Vec::new();
    let mut set_mismatches = 0;
    let mut exact_misses = 0;
    let mut probe_gate = true;
    let mut work_gate = true;
    let mut max_output = 0;

    for &(alpha, beta, residual) in &residuals {
        curve.reset_ops();
        let (generic, gs, _) = successor_query(
            false,
            curve,
            &base,
            &residual,
            &triples,
            &triple_map,
            &pairs,
            SignMode::AllPositive,
        );
        curve.reset_ops();
        let (circuit, cs, ca) = successor_query(
            true,
            curve,
            &base,
            &residual,
            &triples,
            &triple_map,
            &pairs,
            SignMode::AllPositive,
        );
        if generic != circuit {
            set_mismatches += 1;
        }
        if circuit.is_empty() {
            exact_misses += 1;
            probe_gate &=
                successor_probe_gate(base_size, SignMode::AllPositive, &cs, circuit.len());
            work_gate &= successor_work_gate(base_size, &ca, circuit.len());
        }
        generic_analyzer.observe(alpha, beta, residual, &generic, curve.n);
        circuit_analyzer.observe(alpha, beta, residual, &circuit, curve.n);
        max_output = max_output.max(circuit.len());
        generic_stats.add(&gs);
        circuit_stats.add(&cs);
        circuit_account.add(&ca);
        generic_counts.push(generic.len());
        circuit_counts.push(circuit.len());
        generic_found.push(!generic.is_empty());
        circuit_found.push(!circuit.is_empty());
        generic_digests.push(witness_digest(&generic));
        circuit_digests.push(witness_digest(&circuit));
    }
    curve.reset_ops();
    let generic_analysis = generic_analyzer.finish(curve, &inst.q);
    let generic_rank_group_ops = curve.ops();
    curve.reset_ops();
    let circuit_analysis = circuit_analyzer.finish(curve, &inst.q);
    let circuit_rank_group_ops = curve.ops();
    let rank_decision_equal = generic_analysis["accepted"] == circuit_analysis["accepted"]
        && generic_analysis["recovered"] == circuit_analysis["recovered"]
        && generic_analysis["descriptor_rank"] == circuit_analysis["descriptor_rank"]
        && generic_analysis["matrix"]["matrix_rank"] == circuit_analysis["matrix"]["matrix_rank"]
        && generic_analysis["special_collision"] == circuit_analysis["special_collision"];
    let rank_basis_entries = (base_size + 1) * (base_size + 2) + 12;
    let (largest_object, object_gate) =
        successor_object_gate(base_size, &circuit_account, max_output, rank_basis_entries);
    let ok = set_mismatches == 0 && rank_decision_equal;
    writeln!(
        out,
        "{}",
        json!({
            "kind": if collision_panel { "successor_special_collision_cell" } else { "successor_natural_cell" },
            "curve_seed": format!("0x{curve_seed:016x}"),
            "p": curve.p,
            "n": curve.n,
            "a": curve.a,
            "b": curve.b,
            "g": [curve.g.x, curve.g.y],
            "q": [inst.q.x, inst.q.y],
            "base_size": base_size,
            "residual_count": residual_count,
            "residual_seed": format!("0x{seed:016x}"),
            "sign_mode": SignMode::AllPositive.label(),
            "generic_circuit_set_equal": set_mismatches == 0,
            "rank_decision_equal": rank_decision_equal,
            "triple_table_entries": triples.len(),
            "pair_table_entries": pairs.len(),
            "triple_setup_ops": triple_setup_ops,
            "pair_setup_ops": pair_setup_ops,
            "exact_misses": exact_misses,
            "exact_miss_probe_gate": probe_gate,
            "exact_miss_charged_work_gate": work_gate,
            "largest_resident_entries_including_output_and_rank_bound": largest_object,
            "resident_object_gate": object_gate,
            "arms": {
                "generic_full": {
                    "stats": generic_stats,
                    "found": generic_found,
                    "witness_counts": generic_counts,
                    "witness_stream_sha256": successor_stream_hash(&generic_digests),
                    "analysis": generic_analysis,
                    "rank_group_ops": generic_rank_group_ops
                },
                "circuit_blocked": {
                    "stats": circuit_stats,
                    "circuit": circuit_account,
                    "found": circuit_found,
                    "witness_counts": circuit_counts,
                    "witness_stream_sha256": successor_stream_hash(&circuit_digests),
                    "analysis": circuit_analysis,
                    "rank_group_ops": circuit_rank_group_ops
                }
            }
        })
    )
    .unwrap();
    ok
}

fn run_successor_rank_control(out: &mut dyn Write) -> bool {
    let curve = public_curve();
    let q = curve.mul(&curve.g, 17);
    let base_size = 35;
    let base = FactorBase::build(&curve, base_size).points;
    curve.reset_ops();
    let (triples, triple_map) = build_triples(&curve, &base, SignMode::AllPositive);
    let triple_setup_ops = curve.ops();
    curve.reset_ops();
    let pair_map = build_pairs(&curve, &base, SignMode::AllPositive);
    let pair_setup_ops = curve.ops();
    let pairs = circuit_pair_inventory(&pair_map);
    let residuals = [
        (95, 1, curve.combine(&q, 95, 1)),
        (96, 2, curve.combine(&q, 96, 2)),
        (5, 3, curve.combine(&q, 5, 3)),
    ];
    let mut generic_analyzer = SuccessorAnalyzer::new(base_size, curve.n);
    let mut circuit_analyzer = SuccessorAnalyzer::new(base_size, curve.n);
    let mut generic_stats = LocateStats::default();
    let mut circuit_stats = LocateStats::default();
    let mut circuit_account = CircuitAccount::default();
    let mut ok = true;
    let mut max_output = 0;
    let mut final_accepted = false;

    for (prefix, &(alpha, beta, residual)) in residuals.iter().enumerate() {
        curve.reset_ops();
        let (generic, gs, _) = successor_query(
            false,
            &curve,
            &base,
            &residual,
            &triples,
            &triple_map,
            &pairs,
            SignMode::AllPositive,
        );
        curve.reset_ops();
        let (circuit, cs, ca) = successor_query(
            true,
            &curve,
            &base,
            &residual,
            &triples,
            &triple_map,
            &pairs,
            SignMode::AllPositive,
        );
        if generic != circuit {
            ok = false;
        }
        generic_analyzer.observe(alpha, beta, residual, &generic, curve.n);
        circuit_analyzer.observe(alpha, beta, residual, &circuit, curve.n);
        generic_stats.add(&gs);
        circuit_stats.add(&cs);
        circuit_account.add(&ca);
        max_output = max_output.max(circuit.len());
        let rank_basis_entries = (base_size + 1) * (base_size + 2) + 12;
        let (largest_object, object_gate) =
            successor_object_gate(base_size, &circuit_account, max_output, rank_basis_entries);
        curve.reset_ops();
        let generic_analysis = generic_analyzer.finish(&curve, &q);
        let generic_rank_group_ops = curve.ops();
        curve.reset_ops();
        let circuit_analysis = circuit_analyzer.finish(&curve, &q);
        let circuit_rank_group_ops = curve.ops();
        if prefix + 1 < 3
            && (!generic.is_empty() || !circuit.is_empty())
            && (generic_analysis["matrix"]["target_unique"] == true
                || circuit_analysis["matrix"]["target_unique"] == true)
        {
            ok = false;
        }
        if generic_analysis["accepted"] != circuit_analysis["accepted"]
            || generic_analysis["recovered"] != circuit_analysis["recovered"]
        {
            ok = false;
        }
        if prefix + 1 == 3 {
            final_accepted =
                generic_analysis["accepted"] == true && circuit_analysis["accepted"] == true;
        }
        for (arm, analysis, stats, rank_group_ops) in [
            (
                "generic_full",
                &generic_analysis,
                &generic_stats,
                generic_rank_group_ops,
            ),
            (
                "circuit_blocked",
                &circuit_analysis,
                &circuit_stats,
                circuit_rank_group_ops,
            ),
        ] {
            writeln!(
                out,
                "{}",
                json!({
                    "kind": "successor_affine_rank_prefix",
                    "arm": arm,
                    "prefix": prefix + 1,
                    "base_size": base_size,
                    "sign_mode": SignMode::AllPositive.label(),
                    "analysis": analysis,
                    "stats": stats,
                    "triple_setup_ops": if arm == "generic_full" { triple_setup_ops } else { 0 },
                    "pair_setup_ops": if arm == "circuit_blocked" { pair_setup_ops } else { 0 },
                    "rank_group_ops": rank_group_ops,
                    "circuit": if arm == "circuit_blocked" { json!(circuit_account) } else { Value::Null },
                    "largest_resident_entries_including_output_and_rank_bound": largest_object,
                    "resident_object_gate": if arm == "circuit_blocked" { json!(object_gate) } else { Value::Null },
                    "exact_miss_probe_gate": Value::Null,
                    "exact_miss_charged_work_gate": Value::Null
                })
            )
            .unwrap();
        }
    }
    ok && final_accepted
}

fn run_six_term(args: &[String]) {
    let lane = "research/prime_field_relation_next_20261211/six_term";
    let protocol = format!("{lane}/PROTOCOL.md");
    let inputs = format!("{lane}/INPUTS.json");
    let seeds = format!("{lane}/SEED_MANIFEST.json");
    let output_path = args
        .windows(2)
        .find(|pair| pair[0] == "--out")
        .map(|pair| pair[1].clone());
    let mut output: Box<dyn Write> = match output_path {
        Some(path) => Box::new(fs::File::create(path).expect("create successor raw output")),
        None => Box::new(std::io::stdout()),
    };
    writeln!(
        output,
        "{}",
        json!({
            "kind": "successor_run_header",
            "study_id": "prime-field-relation-lane-4-six-term-20261211",
            "parent_commit": SUCCESSOR_PARENT_COMMIT,
            "protocol_sha256": file_sha256(&protocol),
            "inputs_sha256": file_sha256(&inputs),
            "seed_manifest_sha256": file_sha256(&seeds),
            "rustc": "1.100.1",
            "wall_time_claim": false,
            "benchmark_record": false,
            "smallx_filter": false
        })
    )
    .unwrap();

    let mut ok = run_successor_exhaustive(&mut output, &public_curve(), 9, "fresh_f101_b9");
    let fresh = generate_instance(12, SUCCESSOR_FRESH_CURVE_SEED);
    ok &= run_successor_exhaustive(&mut output, &fresh.curve, 8, "fresh_generated_b8");
    ok &= run_successor_rank_control(&mut output);
    for &curve_seed in &SUCCESSOR_CURVE_SEEDS {
        let inst = generate_instance(12, curve_seed);
        for &base_size in &BASE_PANEL {
            ok &= run_successor_natural_cell(&mut output, &inst, curve_seed, base_size, 8, false);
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
    ok &= run_successor_natural_cell(&mut output, &collision_inst, 101, 12, 24, true);
    writeln!(
        output,
        "{}",
        json!({"kind":"successor_run_complete","controls_valid":ok})
    )
    .unwrap();
    if !ok {
        std::process::exit(2);
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|arg| arg == "--six-term") {
        run_six_term(&args);
        return;
    }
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

    #[test]
    fn circuit_cursor_emits_the_complete_ordered_triple_stream() {
        let curve = public_curve();
        for mode in [SignMode::AllPositive, SignMode::Signed] {
            let base = FactorBase::build(&curve, 9).points;
            let pair_map = build_pairs(&curve, &base, mode);
            let pairs = circuit_pair_inventory(&pair_map);
            let (triples, _) = build_triples(&curve, &base, mode);
            let mut expected: Vec<Witness> = triples
                .iter()
                .map(|triple| Witness::new(&triple.ids, &triple.signs))
                .collect();
            let mut actual: Vec<Witness> = CircuitCursor::new(&curve, &base, &pairs, mode)
                .map(|triple| Witness::new(&triple.ids, &triple.signs))
                .collect();
            expected.sort();
            actual.sort();
            assert_eq!(actual, expected);
            assert_eq!(actual.len(), circuit_triple_count(base.len(), &pairs, mode));
        }
    }

    #[test]
    fn blocked_circuit_matches_generic_on_a_coordinate_target() {
        let curve = public_curve();
        let base = FactorBase::build(&curve, 8).points;
        let residual = curve.mul(&curve.g, 17);
        let (triples, triple_map) = build_triples(&curve, &base, SignMode::Signed);
        let pair_map = build_pairs(&curve, &base, SignMode::Signed);
        let pairs = circuit_pair_inventory(&pair_map);
        let (generic, _) = generic_query(
            &curve,
            &base,
            &residual,
            &triples,
            &triple_map,
            SignMode::Signed,
        );
        let (blocked, _, account) = circuit_blocked_query(
            &curve,
            &base,
            &residual,
            xkey(&residual),
            &pairs,
            SignMode::Signed,
        );
        assert_eq!(blocked, generic);
        assert_eq!(account.block_count, ceil_sqrt(base.len()));
        assert!(account.max_block_entries < base.len().pow(3));
    }

    #[test]
    fn streaming_rref_preserves_dense_target_semantics() {
        let curve = public_curve();
        let q = curve.mul(&curve.g, 17);
        let rows = vec![vec![1, 0, 1, 4], vec![0, 1, 1, 7], vec![1, 1, 0, 9]];
        let dense = analyze_target(&curve, &q, 2, &rows);
        let mut streaming = StreamingRref::new(3, curve.n, true);
        for row in rows {
            streaming.insert(row);
        }
        let actual = streaming.target_analysis(&curve, &q, 2);
        assert_eq!(actual.matrix_rank, dense.matrix_rank);
        assert_eq!(actual.consistent, dense.consistent);
        assert_eq!(actual.target_unique, dense.target_unique);
        assert_eq!(actual.recovered, dense.recovered);
    }
}
