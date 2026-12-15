//! The lead's frozen L9 protocol: large-prime residual relations as a
//! representation.
//!
//! A failed decomposition test leaves a residual `R - P_1 - ... - P_{m-1}`.
//! Treating that residual as one large prime turns a refusal into a *partial*
//! relation. The question is whether that conversion buys independent rank per
//! charged operation once the cycle-finding graph and the final linear algebra
//! are charged too.
//!
//! Three arms, all over the **same** frozen target list, all charged in the
//! same unit (adds + muls + invs, with table lookups counted separately):
//!
//! * `full-m3` — the baseline. A meet-in-the-middle pair table over the base;
//!   for every base point `P3` and both signs, probe `R -+ P3` against it.
//!   Every hit is a full weight-3 relation.
//! * `1lp-m3` — for every signed base **pair** `S` from the same table, probe
//!   whether `x(R -+ S)` lies in the large-prime set. A hit is a weight-3 row
//!   with one large prime.
//! * `2lp-m4` — for every signed base pair `S`, probe `R -+ S` against a
//!   **large-prime** pair table. A hit is a weight-4 row with two large primes.
//! * `2lp-m3` — the literal reading of the lead's lookup sentence ("`R - P1`
//!   looked up in a large-prime pair table"): for every signed base *point*,
//!   probe `R -+ P1` against the large-prime pair table, giving a weight-3 row
//!   with two large primes. The lead's arm name (`2LP-m4`) and its stated row
//!   weight (4) describe the base-pair version above, so both readings are run
//!   and both are reported rather than choosing one silently.
//!
//! Every arm performs its complete scan for every target and keeps every hit;
//! no arm stops at its first acceptable decomposition. That is what makes the
//! per-target cost a property of the arm rather than of its luck, and it is
//! what the lead's "query `R - s P3` for every base point" prescribes.

use crate::curve::{Curve, Point};
use crate::field::{charge_lookup, Counters};
use crate::ic::{PairTable, PointSet};
use crate::la::{Eliminator, Insert, Row};
use crate::markowitz::{self, SgeStats, SpRow};
use crate::prng::SplitMix64;
use crate::unionfind::{two_core, CoreStats, Incidence, UnionFind};
use std::collections::BTreeMap;

/// The arms of the frozen protocol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum L9Arm {
    /// Full weight-3 relations over the base only.
    FullM3,
    /// Weight-3 rows with one large prime.
    OneLpM3,
    /// Weight-4 rows with two large primes (base pair + large-prime pair).
    TwoLpM4,
    /// Weight-3 rows with two large primes (base point + large-prime pair).
    TwoLpM3,
}

impl L9Arm {
    /// Name used in the receipts.
    pub fn name(&self) -> &'static str {
        match self {
            L9Arm::FullM3 => "full-m3",
            L9Arm::OneLpM3 => "1lp-m3",
            L9Arm::TwoLpM4 => "2lp-m4",
            L9Arm::TwoLpM3 => "2lp-m3",
        }
    }

    /// Does the arm need a large-prime pair table?
    pub fn needs_lp_pairs(&self) -> bool {
        matches!(self, L9Arm::TwoLpM4 | L9Arm::TwoLpM3)
    }
}

/// Tables shared by every arm at one `(instance, L)` cell.
pub struct L9Tables {
    /// Base points, one canonical representative per lifting abscissa.
    pub base: PointSet,
    /// Large-prime points.
    pub lp: PointSet,
    /// Signed pair sums over the base.
    pub base_pairs: PairTable,
    /// Signed pair sums over the large-prime set, when the cell builds one.
    pub lp_pairs: Option<PairTable>,
    /// Abscissa -> large-prime index, for the membership test.
    lp_index: Vec<i32>,
    /// Charged work spent enumerating the base points and building the base
    /// pair table: every arm pays this.
    pub base_setup_cost: Counters,
    /// Charged work spent enumerating the large-prime points and indexing
    /// them: only the arms that use the large-prime set pay this.
    pub lp_set_cost: Counters,
    /// Charged work spent building the large-prime pair table: only the arms
    /// that use it pay this.
    pub lp_pairs_cost: Counters,
}

impl L9Tables {
    /// Build the tables for one cell. `with_lp_pairs` follows the lead's cap:
    /// the large-prime pair table is built only where the protocol allows it.
    pub fn build(curve: &Curve, base_width: u64, l_mult: u64, with_lp_pairs: bool) -> Self {
        let t0 = Counters::read();
        let base = PointSet::build(curve, base_width, base_width);
        let base_pairs = PairTable::build(curve, &base);
        let base_setup_cost = Counters::read().since(&t0);

        let t1 = Counters::read();
        let lp = PointSet::build_window(curve, base_width, base_width * l_mult);
        let mut lp_index = vec![-1i32; curve.p as usize];
        for (i, &(x, _)) in lp.points.iter().enumerate() {
            lp_index[x as usize] = i as i32;
        }
        let lp_set_cost = Counters::read().since(&t1);

        let t2 = Counters::read();
        let lp_pairs = if with_lp_pairs {
            Some(PairTable::build(curve, &lp))
        } else {
            None
        };
        let lp_pairs_cost = Counters::read().since(&t2);

        Self {
            base,
            lp,
            base_pairs,
            lp_pairs,
            lp_index,
            base_setup_cost,
            lp_set_cost,
            lp_pairs_cost,
        }
    }

    /// The setup an arm actually uses, which is all it is charged.
    ///
    /// Cold accounting charges each arm the tables it needs with empty caches.
    /// Charging `full-m3` for a large-prime pair table it never touches would
    /// inflate the baseline and flatter every large-prime arm, so it is not
    /// done.
    pub fn setup_for(&self, arm: L9Arm) -> Counters {
        let mut c = self.base_setup_cost;
        match arm {
            L9Arm::FullM3 => {}
            L9Arm::OneLpM3 => c = c.plus(&self.lp_set_cost),
            L9Arm::TwoLpM4 | L9Arm::TwoLpM3 => {
                c = c.plus(&self.lp_set_cost).plus(&self.lp_pairs_cost);
            }
        }
        c
    }

    /// Is `x` a large-prime abscissa? One charged lookup.
    #[inline]
    fn lp_lookup(&self, x: u64) -> Option<usize> {
        charge_lookup();
        let v = self.lp_index[x as usize];
        if v < 0 {
            None
        } else {
            Some(v as usize)
        }
    }
}

/// One harvested row before it enters the linear algebra.
#[derive(Clone, Debug)]
pub struct Harvested {
    /// `(point index, sign)` legs in the base set.
    pub base_legs: Vec<(usize, i64)>,
    /// `(point index, sign)` legs in the large-prime set.
    pub lp_legs: Vec<(usize, i64)>,
    /// The multiplier `k` of the target `R = [k] G`.
    pub rhs: u64,
}

impl Harvested {
    /// Row weight in the formal sum: base legs plus large-prime legs, after
    /// collapsing repeats.
    pub fn weight(&self, r: u64) -> usize {
        self.to_row(usize::MAX, r, 0).cols.len()
    }

    /// Verify the row on the curve: recompute the signed sum and compare it
    /// with the target. Charged.
    pub fn verify(&self, curve: &Curve, t: &L9Tables, target: Point) -> bool {
        let mut acc: Point = None;
        for &(i, s) in &self.base_legs {
            let p = Some(t.base.points[i]);
            acc = if s > 0 { curve.add(acc, p) } else { curve.sub(acc, p) };
        }
        for &(i, s) in &self.lp_legs {
            let p = Some(t.lp.points[i]);
            acc = if s > 0 { curve.add(acc, p) } else { curve.sub(acc, p) };
        }
        acc == target
    }

    /// Sparse row over the column layout "auxiliary block first".
    pub fn to_row(&self, aux_cols: usize, r: u64, id: u32) -> Row {
        let aux = if aux_cols == usize::MAX { 0 } else { aux_cols };
        let mut acc: Vec<(u32, i64)> = Vec::with_capacity(4);
        for &(i, s) in &self.lp_legs {
            let col = i as u32;
            match acc.iter_mut().find(|e| e.0 == col) {
                Some(e) => e.1 += s,
                None => acc.push((col, s)),
            }
        }
        for &(i, s) in &self.base_legs {
            let col = aux as u32 + i as u32;
            match acc.iter_mut().find(|e| e.0 == col) {
                Some(e) => e.1 += s,
                None => acc.push((col, s)),
            }
        }
        let mut cols: Vec<(u32, u64)> = acc
            .into_iter()
            .filter_map(|(c, v)| {
                let vv = if v < 0 {
                    r - ((-v) as u64 % r)
                } else {
                    v as u64 % r
                };
                if vv % r == 0 {
                    None
                } else {
                    Some((c, vv % r))
                }
            })
            .collect();
        cols.sort_unstable_by_key(|e| e.0);
        Row {
            cols,
            rhs: self.rhs % r,
            prov: vec![(id, 1)],
        }
    }

    /// The row's large-prime incidence as an edge of the large-prime graph,
    /// with vertex 0 the virtual `ROOT` that stands for "no large prime".
    pub fn edge(&self) -> (u32, u32) {
        match self.lp_legs.len() {
            0 => (0, 0),
            1 => (0, self.lp_legs[0].0 as u32 + 1),
            _ => (
                self.lp_legs[0].0 as u32 + 1,
                self.lp_legs[1].0 as u32 + 1,
            ),
        }
    }
}

/// Where a scan puts what it finds.
///
/// A scan against a large-prime **pair** table hits thousands of times per
/// target, far more rows than the base block has columns, so keeping every one
/// is pointless for rank and impossible for memory. The sink therefore counts
/// every hit, keeps the first `keep_cap` of them for the rank and the linear
/// algebra, and witness-checks a deterministic sample of the rest so the
/// uncounted hits are not taken on trust. `keep_cap` exceeds the base column
/// count at every rung, so capping cannot lower any arm's reachable rank.
pub struct ScanSink {
    /// Hits the scan found, uncapped. This is the yield numerator.
    pub hits: u64,
    /// Hits kept for the rank and the linear algebra.
    pub kept: Vec<Harvested>,
    /// How many to keep from one target.
    pub keep_cap: usize,
    /// Witness-check one discarded hit in every `sample_every`.
    pub sample_every: u64,
    /// Discarded hits selected for the witness sample.
    pub sampled: Vec<Harvested>,
}

impl ScanSink {
    /// A sink with the given bounds.
    pub fn new(keep_cap: usize, sample_every: u64) -> Self {
        Self {
            hits: 0,
            kept: Vec::new(),
            keep_cap,
            sample_every,
            sampled: Vec::new(),
        }
    }

    /// Reset the per-target buffers, keeping the cumulative hit count.
    fn begin_target(&mut self) {
        self.kept.clear();
        self.sampled.clear();
    }

    #[inline]
    fn offer(&mut self, h: Harvested) {
        self.hits += 1;
        if self.kept.len() < self.keep_cap {
            self.kept.push(h);
        } else if self.sample_every > 0 && self.hits.is_multiple_of(self.sample_every) {
            self.sampled.push(h);
        }
    }
}

/// Everything one arm measured at one cell.
#[derive(Clone, Debug, Default)]
pub struct L9Result {
    /// Arm name.
    pub arm: String,
    /// Large-prime window multiplier `L`.
    pub l_mult: u64,
    /// Instance label.
    pub instance: String,
    /// Prime field modulus.
    pub p: u64,
    /// Subgroup order.
    pub r: u64,
    /// Frozen base width in abscissae.
    pub base_width: u64,
    /// Base columns: lifting abscissae below `base_width`.
    pub base_cols: usize,
    /// Signed base points, the `fb` count of the naming convention.
    pub fb_points: usize,
    /// Large-prime columns available.
    pub lp_cols: usize,
    /// Entries of the base pair table.
    pub base_pair_entries: usize,
    /// Entries of the large-prime pair table, when one was built.
    pub lp_pair_entries: usize,
    /// Targets queried.
    pub targets: u64,
    /// Hits the scans found, uncapped. The yield numerator.
    pub hits: u64,
    /// Verified relations kept for the rank and the linear algebra.
    pub relations: u64,
    /// Targets at which the keep cap bound.
    pub capped_targets: u64,
    /// Discarded hits selected for the witness sample.
    pub sampled_checked: u64,
    /// Of those, the ones that verified. Must equal `sampled_checked`.
    pub sampled_verified: u64,
    /// Relations that failed the on-curve witness check. Must be zero.
    pub witness_failures: u64,
    /// Row weight distribution: weight -> count.
    pub weight_hist: BTreeMap<usize, u64>,
    /// Base rank reached by incremental elimination.
    pub base_rank: usize,
    /// Rows offered to the incremental elimination.
    pub rows_offered: u64,
    /// Rows that reduced to zero there.
    pub rows_dependent: u64,
    /// Rows that reduced to an inconsistency there. Must be zero.
    pub rows_inconsistent: u64,
    /// Partial relations held as auxiliary pivots at the end.
    pub stored_partials: usize,
    /// Large-prime graph: forest edges.
    pub tree_edges: u64,
    /// Large-prime graph: cycle-closing edges.
    pub cycle_edges: u64,
    /// Large-prime graph: components at the end.
    pub components: usize,
    /// 2-core after recursive degree-one peeling.
    pub core: CoreStats,
    /// Charged work for table setup, attributed to this arm (cold accounting).
    pub cost_setup: Counters,
    /// Charged work for the harvest: queries, probes, witness checks.
    pub cost_harvest: Counters,
    /// Charged work for the incremental rank elimination.
    pub cost_rank: Counters,
    /// Sum of setup, harvest and incremental rank.
    pub cost_total: Counters,
    /// Markowitz sparse Gaussian elimination of this arm's matrix, truncated
    /// to the common rank; filled in by `equal_rank_la`.
    pub sge: Option<SgeStats>,
    /// Rows the common-rank truncation kept.
    pub sge_rows: usize,
    /// Did the arm reach full base rank within the target list?
    pub solved_base: bool,
    /// Why the harvest ended.
    pub stop_reason: String,
    /// The seed of the frozen target list this arm consumed.
    pub target_seed: u64,
}

impl L9Result {
    /// Hits per 10^6 charged operations, the lead's yield unit. Uses the
    /// uncapped hit count, so the keep cap cannot deflate an arm's yield.
    pub fn relations_per_1e6(&self) -> f64 {
        let ops = self.charged_ops_with_la();
        if ops == 0 {
            0.0
        } else {
            self.hits as f64 * 1.0e6 / ops as f64
        }
    }

    /// Independent base rank gained per 10^6 charged operations, including the
    /// final linear algebra where it has been measured. This is the quantity
    /// the lead's close and advance conditions are stated in.
    pub fn rank_per_1e6(&self) -> f64 {
        let ops = self.charged_ops_with_la();
        if ops == 0 {
            0.0
        } else {
            self.base_rank as f64 * 1.0e6 / ops as f64
        }
    }

    /// Charged operations excluding the final linear algebra.
    pub fn charged_ops(&self) -> u64 {
        self.cost_total.charged_ops()
    }

    /// Charged operations including the equal-rank linear algebra.
    pub fn charged_ops_with_la(&self) -> u64 {
        self.cost_total.charged_ops()
            + self
                .sge
                .as_ref()
                .map_or(0, |s| s.cost.charged_ops())
    }

    /// Table lookups, reported separately and never folded into the charged
    /// unit.
    pub fn lookups(&self) -> u64 {
        self.cost_total.lookups
    }
}

/// Configuration of one arm run.
pub struct L9Config {
    /// Which arm.
    pub arm: L9Arm,
    /// Large-prime window multiplier.
    pub l_mult: u64,
    /// Number of frozen targets.
    pub targets: u64,
    /// Charged-operation ceiling. Equal for every arm at one cell; a cell it
    /// stops is reported as censored, never dropped.
    pub op_ceiling: u64,
    /// Seed of the frozen shared target list. Recorded on the result so a
    /// replay can rebuild the exact target list from `SEEDS.json` alone.
    pub target_seed: u64,
    /// Hits kept per target (see `ScanSink`).
    pub keep_cap: usize,
    /// Witness-check one discarded hit in every this many.
    pub sample_every: u64,
}

/// The frozen shared target list: `T` multipliers `k_i`, the same for every arm.
pub fn target_scalars(seed: u64, t: u64, r: u64) -> Vec<u64> {
    let mut rng = SplitMix64::new(seed);
    (0..t).map(|_| rng.in_range_nonzero(r)).collect()
}

/// Harvest one arm over the frozen target list.
#[allow(clippy::too_many_lines)]
pub fn run_arm(
    curve: &Curve,
    tables: &L9Tables,
    base_width: u64,
    scalars: &[u64],
    cfg: &L9Config,
    instance: &str,
) -> (L9Result, Vec<Harvested>) {
    let r = curve.r;
    let aux_cols = tables.lp.len();
    let mut res = L9Result {
        arm: cfg.arm.name().to_string(),
        l_mult: cfg.l_mult,
        instance: instance.to_string(),
        p: curve.p,
        r,
        base_width,
        base_cols: tables.base.len(),
        fb_points: 2 * tables.base.len(),
        lp_cols: aux_cols,
        base_pair_entries: tables.base_pairs.entries.len(),
        lp_pair_entries: tables.lp_pairs.as_ref().map_or(0, |t| t.entries.len()),
        cost_setup: tables.setup_for(cfg.arm),
        target_seed: cfg.target_seed,
        ..Default::default()
    };

    assert!(
        scalars.len() as u64 <= cfg.targets,
        "the frozen target list is longer than the configured count"
    );
    let mut elim = Eliminator::new(r, aux_cols as u32);
    // Vertex 0 is the virtual ROOT ("no large prime"); the rest are the
    // large-prime abscissae.
    let mut uf = UnionFind::new(aux_cols + 1);
    assert_eq!(uf.len(), aux_cols + 1);
    assert!(!uf.is_empty());
    let mut harvested: Vec<Harvested> = Vec::new();
    let mut incidences: Vec<Incidence> = Vec::new();
    let mut harvest_cost = Counters::default();
    let mut rank_cost = Counters::default();
    let mut stop_reason = "targets-exhausted";
    let mut sink = ScanSink::new(cfg.keep_cap, cfg.sample_every);

    for (ti, &k) in scalars.iter().enumerate() {
        if harvest_cost.charged_ops() + rank_cost.charged_ops() >= cfg.op_ceiling {
            stop_reason = "op-ceiling";
            break;
        }
        res.targets = ti as u64 + 1;
        let t0 = Counters::read();
        let target = curve.mul(k, curve.gen());
        sink.begin_target();
        scan_into(curve, tables, cfg.arm, target, k, &mut sink);
        harvest_cost = harvest_cost.plus(&Counters::read().since(&t0));
        if sink.kept.len() >= sink.keep_cap {
            res.capped_targets += 1;
        }

        // Witness-check the deterministic sample of discarded hits. Charged,
        // and reported separately: it is a control, not a relation source.
        let sampled = std::mem::take(&mut sink.sampled);
        for h in sampled {
            let t1 = Counters::read();
            let ok = h.verify(curve, tables, target);
            harvest_cost = harvest_cost.plus(&Counters::read().since(&t1));
            res.sampled_checked += 1;
            if ok {
                res.sampled_verified += 1;
            } else {
                res.witness_failures += 1;
            }
        }

        let kept = std::mem::take(&mut sink.kept);
        for h in kept {
            let t1 = Counters::read();
            let ok = h.verify(curve, tables, target);
            harvest_cost = harvest_cost.plus(&Counters::read().since(&t1));
            if !ok {
                res.witness_failures += 1;
                continue;
            }
            res.relations += 1;
            *res.weight_hist.entry(h.weight(r)).or_insert(0) += 1;
            let (a, b) = h.edge();
            uf.add_edge(a, b);
            incidences.push(Incidence {
                aux: h.lp_legs.iter().map(|&(i, _)| i as u32).collect(),
            });
            // Incremental rank stops once the base block is full; the yield
            // counters keep running over the whole target list.
            if res.base_rank < res.base_cols {
                let id = harvested.len() as u32;
                let row = h.to_row(aux_cols, r, id);
                let t2 = Counters::read();
                let what = elim.insert(row);
                rank_cost = rank_cost.plus(&Counters::read().since(&t2));
                if what == Insert::Inconsistent {
                    res.rows_inconsistent += 1;
                }
                res.base_rank = elim.base_rank();
            }
            harvested.push(h);
        }
    }
    res.hits = sink.hits;

    res.rows_offered = elim.offered;
    res.rows_dependent = elim.dependent;
    res.stored_partials = elim.stored_partials();
    res.tree_edges = uf.tree_edges;
    res.cycle_edges = uf.cycle_edges;
    res.components = uf.components;
    res.core = two_core(&incidences, aux_cols);
    res.cost_harvest = harvest_cost;
    res.cost_rank = rank_cost;
    res.cost_total = res.cost_setup.plus(&harvest_cost).plus(&rank_cost);
    res.solved_base = res.base_rank >= res.base_cols && res.base_cols > 0;
    res.stop_reason = stop_reason.to_string();
    (res, harvested)
}

/// One target's complete scan for one arm, offering every hit to `sink`.
fn scan_into(
    curve: &Curve,
    t: &L9Tables,
    arm: L9Arm,
    target: Point,
    rhs: u64,
    sink: &mut ScanSink,
) {
    match arm {
        L9Arm::FullM3 => {
            // Probe R -+ P3 against the base pair table.
            for (k, &pk_raw) in t.base.points.iter().enumerate() {
                let pk = Some(pk_raw);
                for sk in [1i64, -1] {
                    let rest = if sk > 0 {
                        curve.sub(target, pk)
                    } else {
                        curve.add(target, pk)
                    };
                    let Some((rx, ry)) = rest else { continue };
                    charge_lookup();
                    for e in t.base_pairs.at_x(rx) {
                        let flip = if e.y as u64 == ry { 1i64 } else { -1i64 };
                        sink.offer(Harvested {
                            base_legs: vec![
                                (k, sk),
                                (e.i as usize, flip),
                                (e.j as usize, if e.j_neg { -flip } else { flip }),
                            ],
                            lp_legs: Vec::new(),
                            rhs,
                        });
                    }
                }
            }
        }
        L9Arm::OneLpM3 => {
            // Probe whether x(R -+ S) lies in the large-prime set, for every
            // signed base pair S.
            for &s in t.base_pairs.entries.iter() {
                let sp = Some((s.x as u64, s.y as u64));
                for ss in [1i64, -1] {
                    let rest = if ss > 0 {
                        curve.sub(target, sp)
                    } else {
                        curve.add(target, sp)
                    };
                    let Some((rx, ry)) = rest else { continue };
                    if let Some(li) = t.lp_lookup(rx) {
                        // The stored representative may be the negative.
                        let sign = if t.lp.points[li].1 == ry { 1i64 } else { -1i64 };
                        sink.offer(Harvested {
                            base_legs: vec![
                                (s.i as usize, ss),
                                (s.j as usize, if s.j_neg { -ss } else { ss }),
                            ],
                            lp_legs: vec![(li, sign)],
                            rhs,
                        });
                    }
                }
            }
        }
        L9Arm::TwoLpM4 => {
            let Some(lpp) = t.lp_pairs.as_ref() else {
                return;
            };
            for &s in t.base_pairs.entries.iter() {
                let sp = Some((s.x as u64, s.y as u64));
                for ss in [1i64, -1] {
                    let rest = if ss > 0 {
                        curve.sub(target, sp)
                    } else {
                        curve.add(target, sp)
                    };
                    let Some((rx, ry)) = rest else { continue };
                    charge_lookup();
                    for e in lpp.at_x(rx) {
                        let flip = if e.y as u64 == ry { 1i64 } else { -1i64 };
                        sink.offer(Harvested {
                            base_legs: vec![
                                (s.i as usize, ss),
                                (s.j as usize, if s.j_neg { -ss } else { ss }),
                            ],
                            lp_legs: vec![
                                (e.i as usize, flip),
                                (e.j as usize, if e.j_neg { -flip } else { flip }),
                            ],
                            rhs,
                        });
                    }
                }
            }
        }
        L9Arm::TwoLpM3 => {
            let Some(lpp) = t.lp_pairs.as_ref() else {
                return;
            };
            for (k, &pk_raw) in t.base.points.iter().enumerate() {
                let pk = Some(pk_raw);
                for sk in [1i64, -1] {
                    let rest = if sk > 0 {
                        curve.sub(target, pk)
                    } else {
                        curve.add(target, pk)
                    };
                    let Some((rx, ry)) = rest else { continue };
                    charge_lookup();
                    for e in lpp.at_x(rx) {
                        let flip = if e.y as u64 == ry { 1i64 } else { -1i64 };
                        sink.offer(Harvested {
                            base_legs: vec![(k, sk)],
                            lp_legs: vec![
                                (e.i as usize, flip),
                                (e.j as usize, if e.j_neg { -flip } else { flip }),
                            ],
                            rhs,
                        });
                    }
                }
            }
        }
    }
}

/// Collect every hit of one scan. Test support only: the measured path uses
/// `scan_into` with a bounded sink.
#[cfg(test)]
fn scan(curve: &Curve, t: &L9Tables, arm: L9Arm, target: Point, rhs: u64) -> Vec<Harvested> {
    let mut sink = ScanSink::new(usize::MAX, 0);
    scan_into(curve, t, arm, target, rhs, &mut sink);
    sink.kept
}

/// Charge every arm's final linear algebra at the **same** base rank.
///
/// `common_rank` is the smallest base rank any arm of the cell reached. Each
/// arm's harvested rows are truncated to the shortest prefix that reaches that
/// rank, and the truncated matrix is eliminated by Markowitz-pivoted sparse
/// Gaussian elimination over `F_r`. Reporting the arms at equal rank is what
/// makes the comparison a statement about fill.
pub fn equal_rank_la(
    curve: &Curve,
    tables: &L9Tables,
    arms: &mut [(L9Result, Vec<Harvested>)],
) -> usize {
    let r = curve.r;
    let aux_cols = tables.lp.len();
    let common_rank = arms
        .iter()
        .map(|(res, _)| res.base_rank)
        .min()
        .unwrap_or(0);
    for (res, rows) in arms.iter_mut() {
        // Shortest prefix reaching `common_rank` in the base block.
        let mut probe = Eliminator::new(r, aux_cols as u32);
        let mut keep = 0usize;
        if common_rank > 0 {
            for (i, h) in rows.iter().enumerate() {
                probe.insert(h.to_row(aux_cols, r, i as u32));
                if probe.base_rank() >= common_rank {
                    keep = i + 1;
                    break;
                }
            }
        }
        let matrix: Vec<SpRow> = rows[..keep]
            .iter()
            .map(|h| {
                let row = h.to_row(aux_cols, r, 0);
                SpRow {
                    cols: row.cols,
                    rhs: row.rhs,
                }
            })
            .collect();
        res.sge_rows = matrix.len();
        res.sge = Some(markowitz::eliminate(
            &matrix,
            aux_cols + tables.base.len(),
            aux_cols,
            r,
        ));
    }
    common_rank
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{derive_l9_instance, l9_base_width};

    fn cell(bits: u32, l: u64, with_pairs: bool) -> (crate::fixtures::Instance, L9Tables, u64) {
        let inst = derive_l9_instance(bits, &[1u8; 32]);
        let bw = l9_base_width(inst.curve.r);
        let t = L9Tables::build(&inst.curve, bw, l, with_pairs);
        (inst, t, bw)
    }

    #[test]
    fn every_arm_only_returns_witness_verified_rows() {
        let (inst, t, bw) = cell(16, 20, true);
        let scalars = target_scalars(1234, 60, inst.curve.r);
        for arm in [
            L9Arm::FullM3,
            L9Arm::OneLpM3,
            L9Arm::TwoLpM4,
            L9Arm::TwoLpM3,
        ] {
            let cfg = L9Config {
                arm,
                l_mult: 20,
                targets: scalars.len() as u64,
                op_ceiling: u64::MAX,
                target_seed: 1234,
                keep_cap: 64,
                sample_every: 101,
            };
            let (res, rows) = run_arm(&inst.curve, &t, bw, &scalars, &cfg, &inst.label);
            assert_eq!(res.witness_failures, 0, "{}: unverifiable row", arm.name());
            assert_eq!(res.rows_inconsistent, 0, "{}: inconsistent row", arm.name());
            assert_eq!(
                res.sampled_verified, res.sampled_checked,
                "{}: a sampled discarded hit failed its witness check",
                arm.name()
            );
            for h in &rows {
                let target = inst.curve.mul(h.rhs, inst.curve.gen());
                assert!(h.verify(&inst.curve, &t, target), "{}", arm.name());
            }
        }
    }

    #[test]
    fn row_weights_match_the_frozen_arm_definitions() {
        let (inst, t, bw) = cell(16, 20, true);
        let scalars = target_scalars(99, 80, inst.curve.r);
        for (arm, lp_legs, max_weight) in [
            (L9Arm::FullM3, 0usize, 3usize),
            (L9Arm::OneLpM3, 1, 3),
            (L9Arm::TwoLpM4, 2, 4),
            (L9Arm::TwoLpM3, 2, 3),
        ] {
            let cfg = L9Config {
                arm,
                l_mult: 20,
                targets: scalars.len() as u64,
                op_ceiling: u64::MAX,
                target_seed: 99,
                keep_cap: 64,
                sample_every: 101,
            };
            let (res, rows) = run_arm(&inst.curve, &t, bw, &scalars, &cfg, &inst.label);
            for h in &rows {
                assert_eq!(h.lp_legs.len(), lp_legs, "{}", arm.name());
                assert!(
                    h.weight(inst.curve.r) <= max_weight,
                    "{}: weight {} exceeds {max_weight}",
                    arm.name(),
                    h.weight(inst.curve.r)
                );
            }
            for &w in res.weight_hist.keys() {
                assert!(w <= max_weight, "{}: histogram weight {w}", arm.name());
            }
        }
    }

    #[test]
    fn an_a_a_copy_of_full_is_identical() {
        // A/A control: the same arm on the same frozen targets must give
        // byte-identical counters.
        let (inst, t, bw) = cell(16, 20, false);
        let scalars = target_scalars(555, 50, inst.curve.r);
        let mk = || L9Config {
            arm: L9Arm::FullM3,
            l_mult: 20,
            targets: scalars.len() as u64,
            op_ceiling: u64::MAX,
            target_seed: 555,
            keep_cap: 64,
            sample_every: 101,
        };
        let (a, ra) = run_arm(&inst.curve, &t, bw, &scalars, &mk(), &inst.label);
        let (b, rb) = run_arm(&inst.curve, &t, bw, &scalars, &mk(), &inst.label);
        assert_eq!(a.relations, b.relations);
        assert_eq!(a.base_rank, b.base_rank);
        assert_eq!(a.cost_harvest, b.cost_harvest);
        assert_eq!(a.cost_rank, b.cost_rank);
        assert_eq!(ra.len(), rb.len());
    }

    #[test]
    fn planted_relations_are_recovered_by_the_full_arm() {
        // Positive control: a target built as a signed sum of three base points
        // must be harvested by full-m3.
        let (inst, t, bw) = cell(16, 20, false);
        let c = &inst.curve;
        assert!(t.base.len() >= 4);
        let mut planted = 0;
        for (i, j, k) in [(0usize, 1usize, 2usize), (1, 2, 3), (0, 2, 3)] {
            for signs in [[1i64, 1, 1], [1, -1, 1], [-1, 1, -1]] {
                let mut tg: Point = None;
                for (idx, s) in [(i, signs[0]), (j, signs[1]), (k, signs[2])] {
                    let p = Some(t.base.points[idx]);
                    tg = if s > 0 { c.add(tg, p) } else { c.sub(tg, p) };
                }
                if tg.is_none() {
                    continue;
                }
                planted += 1;
                let hits = scan(c, &t, L9Arm::FullM3, tg, 0);
                assert!(!hits.is_empty(), "planted 3-sum not harvested");
                assert!(hits.iter().all(|h| h.verify(c, &t, tg)));
            }
        }
        assert!(planted >= 6);
        let _ = bw;
    }

    #[test]
    fn large_prime_arms_find_more_rows_than_the_full_arm() {
        // The mechanism's premise: admitting a residual as a large prime turns
        // refusals into rows. If this ever failed the yield comparison would be
        // meaningless.
        let (inst, t, bw) = cell(16, 20, true);
        let scalars = target_scalars(31337, 120, inst.curve.r);
        let mut counts = Vec::new();
        for arm in [L9Arm::FullM3, L9Arm::OneLpM3, L9Arm::TwoLpM4] {
            let cfg = L9Config {
                arm,
                l_mult: 20,
                targets: scalars.len() as u64,
                op_ceiling: u64::MAX,
                target_seed: 31337,
                keep_cap: 64,
                sample_every: 101,
            };
            let (res, _) = run_arm(&inst.curve, &t, bw, &scalars, &cfg, &inst.label);
            counts.push((arm.name(), res.hits));
        }
        assert!(
            counts[1].1 > counts[0].1,
            "1lp found {} hits, full found {}",
            counts[1].1,
            counts[0].1
        );
    }

    #[test]
    fn equal_rank_la_truncates_every_arm_to_the_same_rank() {
        let (inst, t, bw) = cell(16, 20, true);
        let scalars = target_scalars(2026, 400, inst.curve.r);
        let mut arms: Vec<(L9Result, Vec<Harvested>)> = [L9Arm::FullM3, L9Arm::OneLpM3]
            .into_iter()
            .map(|arm| {
                let cfg = L9Config {
                    arm,
                    l_mult: 20,
                    targets: scalars.len() as u64,
                    op_ceiling: u64::MAX,
                    target_seed: 2026,
                    keep_cap: 64,
                    sample_every: 101,
                };
                run_arm(&inst.curve, &t, bw, &scalars, &cfg, &inst.label)
            })
            .collect();
        let common = equal_rank_la(&inst.curve, &t, &mut arms);
        assert!(common > 0, "no arm reached any rank");
        for (res, _) in &arms {
            let sge = res.sge.as_ref().expect("sge measured");
            assert_eq!(
                sge.base_pivots, common,
                "{} eliminated to rank {} not {common}",
                res.arm, sge.base_pivots
            );
            assert_eq!(sge.inconsistent, 0);
            assert!(sge.elim_muls > 0);
        }
    }
}
