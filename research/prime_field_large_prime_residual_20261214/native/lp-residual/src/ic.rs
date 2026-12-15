//! Factor bases, the exact point-decomposition oracle, and the four arms.
//!
//! The decomposition oracle is an exact meet-in-the-middle index
//! (`PDP3direct` / a 2+2 split at `m = 4` in this repository's stage
//! vocabulary), not a Groebner solve. At toy scale it is the cheapest correct
//! oracle, and it makes the arm comparison a statement about the large-prime
//! accounting rather than about `F4` behaviour. Its cost scales with the search
//! window, which is the property prior art names as the reason the
//! double-large-prime gain of hyperelliptic index calculus does not transplant
//! to elliptic curves: a large leg must be located, there being no smoothness
//! test. The `oracle_scan_gops` column below isolates exactly that cost so a
//! reader can substitute another oracle's scaling.

use crate::curve::{Curve, Point};
use crate::field::Counters;
use crate::la::{Eliminator, Insert, Row};
use crate::prng::SplitMix64;
use std::time::Instant;

/// Wall-clock trace of one arm run, printed when `LP_TRACE` is set. Diagnostic
/// only: no reported number comes from a wall clock.
fn trace(label: &str, t: &Instant) {
    if std::env::var_os("LP_TRACE").is_some() {
        eprintln!("      [trace] {label}: {:.3} s", t.elapsed().as_secs_f64());
    }
}

/// Which relations an arm accepts, and over which window it searches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arm {
    /// Window `B`, every leg in the base. The full-relation baseline.
    Full,
    /// Window `kappa * B`, every leg in the base: the bigger-base control,
    /// which must pin `kappa` times as many unknowns.
    BigBase,
    /// Window `kappa * B`, base columns `x < B`, at most one leg outside.
    SingleLargePrime,
    /// Window `kappa * B`, base columns `x < B`, at most two legs outside.
    DoubleLargePrime,
}

impl Arm {
    /// Short name used in the receipts.
    pub fn name(&self) -> &'static str {
        match self {
            Arm::Full => "full",
            Arm::BigBase => "bigbase",
            Arm::SingleLargePrime => "slp",
            Arm::DoubleLargePrime => "dlp",
        }
    }

    /// Largest number of legs allowed outside the base block.
    pub fn max_large(&self) -> usize {
        match self {
            Arm::Full | Arm::BigBase => 0,
            Arm::SingleLargePrime => 1,
            Arm::DoubleLargePrime => 2,
        }
    }
}

/// The enumerated point set of a search window: one canonical representative
/// per abscissa that lifts.
pub struct PointSet {
    /// Canonical points, ordered by abscissa.
    pub points: Vec<(u64, u64)>,
    /// Number of leading entries whose abscissa is below the base bound.
    pub base_count: usize,
}

impl PointSet {
    /// Enumerate `{P : x(P) < window}`. Every square root is charged: the
    /// lead's protocol charges factor-base construction like any other stage.
    pub fn build(curve: &Curve, window: u64, base_bound: u64) -> Self {
        let mut points = Vec::new();
        let mut base_count = 0usize;
        for x in 0..window.min(curve.p) {
            if let Some((y, _)) = curve.lift_x_charged(x) {
                if y == 0 && curve.rhs_charged(x) == 0 {
                    continue; // 2-torsion: r is odd prime, so this cannot occur
                }
                if x < base_bound {
                    base_count += 1;
                }
                points.push((x, y));
            }
        }
        Self { points, base_count }
    }

    /// Enumerate `{P : lo <= x(P) < hi}` as a standalone set with no base
    /// block. Used for the large-prime set of the frozen L9 protocol, whose
    /// window is an interval disjoint from the base interval.
    pub fn build_window(curve: &Curve, lo: u64, hi: u64) -> Self {
        let mut points = Vec::new();
        for x in lo..hi.min(curve.p) {
            if let Some((y, _)) = curve.lift_x_charged(x) {
                if y == 0 && curve.rhs_charged(x) == 0 {
                    continue;
                }
                points.push((x, y));
            }
        }
        Self {
            points,
            base_count: 0,
        }
    }

    /// Is the point at `idx` a base (small) point?
    #[inline]
    pub fn is_base(&self, idx: usize) -> bool {
        idx < self.base_count
    }

    /// Total points.
    pub fn len(&self) -> usize {
        self.points.len()
    }

    /// Is the set empty?
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }
}

/// One signed pair `s_i P_i + s_j P_j`, stored by the abscissa of its value.
#[derive(Clone, Copy, Debug)]
pub struct PairEntry {
    /// Abscissa of the pair sum.
    pub x: u32,
    /// Ordinate of the pair sum as stored (its negative has the same `x`).
    pub y: u32,
    /// First index.
    pub i: u32,
    /// Second index.
    pub j: u32,
    /// `true` when the second sign is negative; the first sign is always `+`
    /// because `(-s_i, -s_j)` has the same abscissa and is recovered at lookup.
    pub j_neg: bool,
}

/// Abscissa-indexed table of all signed pair sums over a point set.
pub struct PairTable {
    /// Entries, in construction order.
    pub entries: Vec<PairEntry>,
    heads: Vec<u32>,
    next: Vec<u32>,
    /// Work charged while building the table.
    pub build_cost: Counters,
}

const NIL: u32 = u32::MAX;

impl PairTable {
    /// Build every signed pair sum; charged.
    pub fn build(curve: &Curve, set: &PointSet) -> Self {
        let before = Counters::read();
        let n = set.len();
        let mut entries: Vec<PairEntry> = Vec::new();
        let mut heads = vec![NIL; curve.p as usize];
        let mut next: Vec<u32> = Vec::new();
        for i in 0..n {
            let pi = Some(set.points[i]);
            for (j, &pj_raw) in set.points.iter().enumerate().skip(i) {
                let pj = Some(pj_raw);
                for j_neg in [false, true] {
                    if i == j && j_neg {
                        continue; // the identity
                    }
                    let q = if j_neg {
                        curve.sub(pi, pj)
                    } else {
                        curve.add(pi, pj)
                    };
                    let Some((x, y)) = q else { continue };
                    let idx = entries.len() as u32;
                    entries.push(PairEntry {
                        x: x as u32,
                        y: y as u32,
                        i: i as u32,
                        j: j as u32,
                        j_neg,
                    });
                    next.push(heads[x as usize]);
                    heads[x as usize] = idx;
                }
            }
        }
        let build_cost = Counters::read().since(&before);
        Self {
            entries,
            heads,
            next,
            build_cost,
        }
    }

    /// Iterate the entries whose pair sum has abscissa `x`.
    pub fn at_x(&self, x: u64) -> EntryIter<'_> {
        EntryIter {
            table: self,
            cur: self.heads[x as usize],
        }
    }
}

/// Iterator over the bucket of one abscissa.
pub struct EntryIter<'a> {
    table: &'a PairTable,
    cur: u32,
}

impl Iterator for EntryIter<'_> {
    type Item = PairEntry;
    fn next(&mut self) -> Option<PairEntry> {
        if self.cur == NIL {
            return None;
        }
        let e = self.table.entries[self.cur as usize];
        self.cur = self.table.next[self.cur as usize];
        Some(e)
    }
}

/// A decomposition found by the oracle: signed indices into the point set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decomposition {
    /// `(index, sign)` legs; the sign is `+1` or `-1`.
    pub legs: Vec<(usize, i64)>,
}

impl Decomposition {
    /// Number of legs outside the base block.
    pub fn large_legs(&self, set: &PointSet) -> usize {
        self.legs.iter().filter(|(i, _)| !set.is_base(*i)).count()
    }

    /// Recompute `sum eps_t P_t` and compare it with `target`. This is the
    /// per-relation witness check and is charged.
    pub fn verify(&self, curve: &Curve, set: &PointSet, target: Point) -> bool {
        let mut acc: Point = None;
        for &(i, s) in self.legs.iter() {
            let p = Some(set.points[i]);
            acc = if s > 0 {
                curve.add(acc, p)
            } else {
                curve.sub(acc, p)
            };
        }
        acc == target
    }
}

/// How an attempt ended.
#[derive(Clone, Debug)]
pub enum Attempt {
    /// A decomposition the arm accepts.
    Found(Decomposition),
    /// The window holds no decomposition the arm accepts (scan exhausted).
    Exhausted,
}

/// Exact `m = 3` oracle: one free leg against the pair table.
///
/// `scan_offset` rotates the scan so successive attempts do not all start at
/// the same abscissa; it comes from the cell's frozen stream.
pub fn decompose_m3(
    curve: &Curve,
    set: &PointSet,
    table: &PairTable,
    target: Point,
    max_large: usize,
    scan_offset: usize,
) -> Attempt {
    let n = set.len();
    for step in 0..n {
        let k = (scan_offset + step) % n;
        let pk = Some(set.points[k]);
        for sk in [1i64, -1] {
            let rest = if sk > 0 {
                curve.sub(target, pk)
            } else {
                curve.add(target, pk)
            };
            let Some((rx, ry)) = rest else {
                continue;
            };
            for e in table.at_x(rx) {
                let flip = if e.y as u64 == ry {
                    1i64
                } else {
                    -1i64 // the stored entry is the negative of `rest`
                };
                let si = flip;
                let sj = if e.j_neg { -flip } else { flip };
                let d = Decomposition {
                    legs: vec![(k, sk), (e.i as usize, si), (e.j as usize, sj)],
                };
                if d.large_legs(set) <= max_large {
                    return Attempt::Found(d);
                }
            }
        }
    }
    Attempt::Exhausted
}

/// Exact `m = 4` oracle: a 2 + 2 split against the same pair table.
pub fn decompose_m4(
    curve: &Curve,
    set: &PointSet,
    table: &PairTable,
    target: Point,
    max_large: usize,
    scan_offset: usize,
) -> Attempt {
    let m = table.entries.len();
    if m == 0 {
        return Attempt::Exhausted;
    }
    for step in 0..m {
        let idx = (scan_offset + step) % m;
        let a = table.entries[idx];
        let ap = Some((a.x as u64, a.y as u64));
        for sa in [1i64, -1] {
            let rest = if sa > 0 {
                curve.sub(target, ap)
            } else {
                curve.add(target, ap)
            };
            let Some((rx, ry)) = rest else { continue };
            for b in table.at_x(rx) {
                let flip = if b.y as u64 == ry { 1i64 } else { -1i64 };
                let ai = sa;
                let aj = if a.j_neg { -sa } else { sa };
                let bi = flip;
                let bj = if b.j_neg { -flip } else { flip };
                let d = Decomposition {
                    legs: vec![
                        (a.i as usize, ai),
                        (a.j as usize, aj),
                        (b.i as usize, bi),
                        (b.j as usize, bj),
                    ],
                };
                if d.large_legs(set) <= max_large {
                    return Attempt::Found(d);
                }
            }
        }
    }
    Attempt::Exhausted
}

/// Build the sparse row of a verified decomposition.
///
/// Base points occupy columns `aux_cols + (index - base_count)` and large
/// points occupy columns `index - base_count` offset into the auxiliary block,
/// so the auxiliary columns come first and the elimination pivots them out
/// first.
pub fn row_of(
    d: &Decomposition,
    set: &PointSet,
    aux_cols: u32,
    rhs: u64,
    r: u64,
    relation_id: u32,
) -> Row {
    let mut acc: Vec<(u32, i64)> = Vec::with_capacity(d.legs.len());
    for &(i, s) in d.legs.iter() {
        let col = if set.is_base(i) {
            aux_cols + i as u32
        } else {
            (i - set.base_count) as u32
        };
        match acc.iter_mut().find(|e| e.0 == col) {
            Some(e) => e.1 += s,
            None => acc.push((col, s)),
        }
    }
    let mut cols: Vec<(u32, u64)> = acc
        .into_iter()
        .filter(|&(_, v)| v != 0)
        .map(|(c, v)| {
            let vv = if v < 0 {
                r - ((-v) as u64 % r)
            } else {
                v as u64 % r
            };
            (c, vv % r)
        })
        .filter(|&(_, v)| v != 0)
        .collect();
    cols.sort_unstable_by_key(|e| e.0);
    Row {
        cols,
        rhs: rhs % r,
        prov: vec![(relation_id, 1)],
    }
}

/// Per-arm measured outcome.
#[derive(Clone, Debug, Default)]
pub struct ArmResult {
    /// Arm name.
    pub arm: String,
    /// `kappa`, the window multiplier.
    pub kappa: u64,
    /// Summand count.
    pub m: u32,
    /// Search window in abscissae.
    pub window: u64,
    /// Base bound in abscissae.
    pub base_bound: u64,
    /// Points enumerated in the window.
    pub points: usize,
    /// Base (small) columns.
    pub base_cols: usize,
    /// Auxiliary (large-prime) columns.
    pub aux_cols: usize,
    /// Pair-table entries.
    pub pair_entries: usize,
    /// Attempts consumed from the shared stream.
    pub attempts: u64,
    /// Attempts that produced an accepted, witness-verified decomposition.
    pub relations: u64,
    /// Accepted relations with no large leg.
    pub relations_full: u64,
    /// Accepted relations with exactly one large leg.
    pub relations_1lp: u64,
    /// Accepted relations with exactly two large legs.
    pub relations_2lp: u64,
    /// Attempts whose window held no acceptable decomposition.
    pub misses: u64,
    /// Relations whose witness check failed. Must be zero.
    pub witness_failures: u64,
    /// Rank reached in the base block.
    pub base_rank: usize,
    /// Base columns to pin.
    pub base_target_rank: usize,
    /// Partial relations still held as auxiliary pivots at the end.
    pub stored_partials: usize,
    /// Rows that reduced to zero.
    pub dependent_rows: u64,
    /// Rows that reduced to an inconsistency.
    pub inconsistent_rows: u64,
    /// Row-by-row reduction steps in the elimination.
    pub reduction_steps: u64,
    /// Peak nonzeros held in the pivot set: the fill measure.
    pub peak_fill: usize,
    /// Mean weight of a reduced row offered to the system.
    pub mean_reduced_weight: f64,
    /// Did the base block reach full rank?
    pub solved_base: bool,
    /// Was the single target recovered and verified?
    pub target_recovered: bool,
    /// Rerandomisations used by the target descent.
    pub descent_tries: u64,
    /// Charged work, by phase.
    pub cost_factor_base: Counters,
    /// Charged work: pair-table setup.
    pub cost_setup: Counters,
    /// Charged work: relation collection, including misses and witness checks.
    pub cost_collect: Counters,
    /// Of `cost_collect`, the group operations spent scanning the window.
    pub oracle_scan_gops: u64,
    /// Charged work: linear algebra.
    pub cost_la: Counters,
    /// Charged work: target descent.
    pub cost_descent: Counters,
    /// Charged work: final recovery check.
    pub cost_check: Counters,
    /// Sum of every phase.
    pub cost_total: Counters,
    /// Replay checks run on final base pivot rows.
    pub replay_checked: u64,
    /// Replay checks that verified as a group identity.
    pub replay_ok: u64,
    /// Of those, the ones on rows that are genuine merges (their provenance
    /// names more than one source relation). This is the only channel with any
    /// power against the permutation null: a base pivot that is a plain full
    /// relation replays trivially whatever the auxiliary labels say.
    pub replay_merged_checked: u64,
    /// Merged-row replays that verified.
    pub replay_merged_ok: u64,
    /// Base pivot rows whose provenance names more than one source relation.
    pub merged_base_rows: usize,
    /// Solved base logarithms checked against the curve (`[x_j] G == P_j`).
    /// This is the check with real power: a wrong merge produces a row that
    /// silently drops a nonzero large-prime term, so the solved logarithms come
    /// out wrong even though every source relation was individually verified.
    pub fb_logs_checked: u64,
    /// Of those, the ones that are correct.
    pub fb_logs_ok: u64,
    /// Was this cell censored by the attempt cap or the operation budget?
    pub censored: bool,
    /// Which limit stopped the collection: `solved`, `budget` or `attempts`.
    pub stop_reason: String,
}

impl ArmResult {
    /// Base rank gained per charged group operation over the whole cold run.
    pub fn rank_per_gop(&self) -> f64 {
        if self.cost_total.gops == 0 {
            0.0
        } else {
            self.base_rank as f64 / self.cost_total.gops as f64
        }
    }

    /// Base rank gained per charged field operation, inversions converted at
    /// `inv_cost` multiplications.
    pub fn rank_per_fop(&self, inv_cost: u64) -> f64 {
        let f = self.cost_total.field_ops(inv_cost);
        if f == 0 {
            0.0
        } else {
            self.base_rank as f64 / f as f64
        }
    }
}

/// Configuration of one arm run.
pub struct ArmConfig {
    /// Which arm.
    pub arm: Arm,
    /// Window multiplier.
    pub kappa: u64,
    /// Summand count, 3 or 4.
    pub m: u32,
    /// Base bound `B`.
    pub base_bound: u64,
    /// Attempt cap; exceeding it censors the cell.
    pub attempt_cap: u64,
    /// Charged group-operation budget for factor base + setup + collection +
    /// linear algebra. It is identical for every arm on one instance, so the
    /// denominator of "base rank per charged operation" is bounded the same
    /// way in every arm and a censored cell is still a comparable cell.
    pub gops_budget: u64,
    /// Seed of the shared relation stream.
    pub stream_seed: u64,
    /// Permutation null: relabel every large-leg *occurrence* to a uniformly
    /// random auxiliary column instead of the one its point determines. A
    /// single global permutation of the auxiliary block would be no null at
    /// all -- it is a column permutation, so exactly the same combinations
    /// annihilate the auxiliary block and every replay still verifies. Only
    /// breaking the correspondence per occurrence makes shared large primes,
    /// and hence the cycles, spurious.
    pub null_relabel: Option<u64>,
    /// Replay at most this many final base pivot rows.
    pub replay_rows: usize,
}

/// Run one arm end to end on one instance: factor base, setup, collection,
/// linear algebra, target descent, recovery check.
#[allow(clippy::too_many_lines)]
pub fn run_arm(
    curve: &Curve,
    q: Point,
    cfg: &ArmConfig,
    cached: Option<&(PointSet, PairTable)>,
) -> ArmResult {
    let mut res = ArmResult {
        arm: cfg.arm.name().to_string(),
        kappa: cfg.kappa,
        m: cfg.m,
        base_bound: cfg.base_bound,
        ..Default::default()
    };
    let window = match cfg.arm {
        Arm::Full => cfg.base_bound,
        _ => cfg.base_bound * cfg.kappa,
    };
    res.window = window;

    let owned;
    let (set, table) = match cached {
        Some(c) => (&c.0, &c.1),
        None => {
            let t0 = Counters::read();
            let s = PointSet::build(curve, window, cfg.base_bound);
            res.cost_factor_base = Counters::read().since(&t0);
            let t = PairTable::build(curve, &s);
            owned = (s, t);
            (&owned.0, &owned.1)
        }
    };
    res.cost_setup = table.build_cost;
    res.points = set.len();
    res.pair_entries = table.entries.len();

    // Column layout: for the large-prime arms the base block is `x < B` and the
    // auxiliary block is everything above it; the control arms have no
    // auxiliary block.
    let (aux_cols, base_cols) = match cfg.arm {
        Arm::Full | Arm::BigBase => (0u32, set.len()),
        _ => ((set.len() - set.base_count) as u32, set.base_count),
    };
    res.aux_cols = aux_cols as usize;
    res.base_cols = base_cols;
    res.base_target_rank = base_cols;

    // Optional permutation null (see `ArmConfig::null_relabel`).
    let mut null_rng = cfg.null_relabel.map(SplitMix64::new);

    let phase_clock = Instant::now();
    let mut elim = Eliminator::new(curve.r, aux_cols);
    let mut rng = SplitMix64::new(cfg.stream_seed);
    let mut sources: Vec<(Decomposition, u64)> = Vec::new();
    let mut collect_cost = Counters::default();
    let mut la_cost = Counters::default();
    let mut oracle_gops = 0u64;

    let fixed_gops = res.cost_factor_base.gops + res.cost_setup.gops;
    let mut stop_reason = "solved";
    while res.base_rank < res.base_target_rank {
        if res.attempts >= cfg.attempt_cap {
            stop_reason = "attempts";
            break;
        }
        if fixed_gops + collect_cost.gops + la_cost.gops >= cfg.gops_budget {
            stop_reason = "budget";
            break;
        }
        res.attempts += 1;
        let a = rng.in_range_nonzero(curve.r);
        let scan_offset = rng.next_u64() as usize;
        let t0 = Counters::read();
        let target = curve.mul(a, curve.gen());
        let found = if cfg.m == 3 {
            decompose_m3(
                curve,
                set,
                table,
                target,
                cfg.arm.max_large(),
                scan_offset % set.len().max(1),
            )
        } else {
            decompose_m4(
                curve,
                set,
                table,
                target,
                cfg.arm.max_large(),
                scan_offset % table.entries.len().max(1),
            )
        };
        let scan = Counters::read().since(&t0);
        oracle_gops += scan.gops;
        match found {
            Attempt::Exhausted => {
                res.misses += 1;
                collect_cost = collect_cost.plus(&scan);
            }
            Attempt::Found(d) => {
                let t1 = Counters::read();
                let ok = d.verify(curve, set, target);
                let witness = Counters::read().since(&t1);
                collect_cost = collect_cost.plus(&scan).plus(&witness);
                if !ok {
                    res.witness_failures += 1;
                    continue;
                }
                match d.large_legs(set) {
                    0 => res.relations_full += 1,
                    1 => res.relations_1lp += 1,
                    _ => res.relations_2lp += 1,
                }
                res.relations += 1;
                let id = sources.len() as u32;
                let mut row = row_of(&d, set, aux_cols, a, curve.r, id);
                if let (Some(rng), true) = (null_rng.as_mut(), aux_cols > 0) {
                    let mut relabelled: Vec<(u32, u64)> = Vec::with_capacity(row.cols.len());
                    for &(c, v) in row.cols.iter() {
                        let nc = if c < aux_cols {
                            rng.below(u64::from(aux_cols)) as u32
                        } else {
                            c
                        };
                        match relabelled.iter_mut().find(|e| e.0 == nc) {
                            Some(e) => e.1 = (e.1 + v) % curve.r,
                            None => relabelled.push((nc, v)),
                        }
                    }
                    relabelled.retain(|e| e.1 != 0);
                    relabelled.sort_unstable_by_key(|e| e.0);
                    row.cols = relabelled;
                }
                sources.push((d, a));
                let t2 = Counters::read();
                let what = elim.insert(row);
                la_cost = la_cost.plus(&Counters::read().since(&t2));
                if what == Insert::Inconsistent {
                    res.inconsistent_rows += 1;
                }
                res.base_rank = elim.base_rank();
            }
        }
    }
    trace("collection", &phase_clock);
    let phase_clock = Instant::now();
    res.stop_reason = stop_reason.to_string();
    res.censored = res.base_rank < res.base_target_rank;
    res.solved_base = !res.censored;
    res.stored_partials = elim.stored_partials();
    res.dependent_rows = elim.dependent;
    res.inconsistent_rows = elim.inconsistent;
    res.reduction_steps = elim.reduction_steps;
    res.peak_fill = elim.peak_fill;
    res.mean_reduced_weight = elim.mean_reduced_weight();
    res.cost_collect = collect_cost;
    res.oracle_scan_gops = oracle_gops;

    trace("stats", &phase_clock);
    let phase_clock = Instant::now();
    // Solve the base block.
    let t3 = Counters::read();
    let sol = elim.solve_base();
    la_cost = la_cost.plus(&Counters::read().since(&t3));
    res.cost_la = la_cost;

    trace("solve_base", &phase_clock);
    let phase_clock = Instant::now();
    // Bookkeeping replay: rebuild a sample of final base pivot rows from the
    // recorded sparse combination of source relation ids and check the
    // combination against the group. This checks the provenance arithmetic. It
    // is NOT a check of the column semantics: every source relation was already
    // witness-verified, so any integer combination of them is a group identity
    // whatever the columns say. Merged rows are sampled first all the same,
    // because an arithmetic slip in the merge path would show up there.
    let mut order: Vec<(usize, u32)> = elim
        .base_pivots
        .iter()
        .map(|&pc| (elim.provenance(pc).map_or(0, <[(u32, u64)]>::len), pc))
        .collect();
    res.merged_base_rows = order.iter().filter(|(n, _)| *n > 1).count();
    order.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for &(plen, pc) in order.iter().take(cfg.replay_rows) {
        let Some(prov) = elim.provenance(pc) else {
            continue;
        };
        res.replay_checked += 1;
        if plen > 1 {
            res.replay_merged_checked += 1;
        }
        let mut lhs: Point = None;
        let mut rhs_scalar = 0u64;
        for &(id, w) in prov.iter() {
            let (d, a) = &sources[id as usize];
            for &(i, s) in d.legs.iter() {
                let c = (w % curve.r) * ((s.unsigned_abs()) % curve.r) % curve.r;
                let term = curve.mul(c, Some(set.points[i]));
                lhs = if s > 0 {
                    curve.add(lhs, term)
                } else {
                    curve.sub(lhs, term)
                };
            }
            rhs_scalar = (rhs_scalar + (w as u128 * *a as u128 % curve.r as u128) as u64) % curve.r;
        }
        let rhs_point = curve.mul(rhs_scalar, curve.gen());
        if lhs == rhs_point {
            res.replay_ok += 1;
            if plen > 1 {
                res.replay_merged_ok += 1;
            }
        }
    }

    trace("replay", &phase_clock);
    let phase_clock = Instant::now();
    // The check with power: every solved base logarithm against the curve.
    // A merge that eliminated the wrong column drops a nonzero large-prime
    // term from the row, so the solution it feeds is wrong even though each
    // source relation verified on its own.
    for (&col, &x) in sol.iter() {
        let idx = (col - aux_cols) as usize;
        if idx >= set.len() {
            continue;
        }
        res.fb_logs_checked += 1;
        if curve.mul(x, curve.gen()) == Some(set.points[idx]) {
            res.fb_logs_ok += 1;
        }
    }

    trace("fb_log_check", &phase_clock);
    let phase_clock = Instant::now();
    // Target descent, identical in every arm: rerandomise `Q + [c] G` until it
    // decomposes entirely into base points whose logarithms the arm solved.
    if res.solved_base && sol.len() == base_cols {
        let t4 = Counters::read();
        let mut recovered: Option<u64> = None;
        let mut c_shift = 0u64;
        let mut acc = q;
        while res.descent_tries < cfg.attempt_cap {
            res.descent_tries += 1;
            let scan_offset = rng.next_u64() as usize;
            let found = if cfg.m == 3 {
                decompose_m3(curve, set, table, acc, 0, scan_offset % set.len().max(1))
            } else {
                decompose_m4(
                    curve,
                    set,
                    table,
                    acc,
                    0,
                    scan_offset % table.entries.len().max(1),
                )
            };
            if let Attempt::Found(d) = found {
                if d.verify(curve, set, acc) {
                    let mut total = 0i128;
                    let mut all_known = true;
                    for &(i, s) in d.legs.iter() {
                        let col = if set.is_base(i) {
                            aux_cols + i as u32
                        } else {
                            all_known = false;
                            break;
                        };
                        match sol.get(&col) {
                            Some(&x) => total += s as i128 * x as i128,
                            None => {
                                all_known = false;
                                break;
                            }
                        }
                    }
                    if all_known {
                        let rr = curve.r as i128;
                        let v = ((total - c_shift as i128) % rr + rr) % rr;
                        recovered = Some(v as u64);
                        break;
                    }
                }
            }
            c_shift = (c_shift + 1) % curve.r;
            acc = curve.add(acc, curve.gen());
        }
        res.cost_descent = Counters::read().since(&t4);
        if let Some(d) = recovered {
            let t5 = Counters::read();
            res.target_recovered = curve.mul(d, curve.gen()) == q;
            res.cost_check = Counters::read().since(&t5);
        }
    }

    trace("descent", &phase_clock);
    if std::env::var_os("LP_TRACE").is_some() {
        eprintln!(
            "      [trace] reduction_steps {} peak_fill {} offered {} descent_tries {} sol_complete {} replay_prov_total {}",
            elim.reduction_steps,
            elim.peak_fill,
            elim.offered,
            res.descent_tries,
            sol.len() == base_cols,
            elim.base_pivots
                .iter()
                .map(|&pc| elim.provenance(pc).map_or(0, <[(u32, u64)]>::len))
                .sum::<usize>()
        );
    }
    res.cost_total = res
        .cost_factor_base
        .plus(&res.cost_setup)
        .plus(&res.cost_collect)
        .plus(&res.cost_la)
        .plus(&res.cost_descent)
        .plus(&res.cost_check);
    res
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::derive_instance;

    fn small_instance() -> crate::fixtures::Instance {
        derive_instance(12, &[5u8; 32])
    }

    #[test]
    fn point_set_and_pair_table_are_exact() {
        let inst = small_instance();
        let c = &inst.curve;
        let set = PointSet::build(c, 40, 20);
        for (k, &(x, y)) in set.points.iter().enumerate() {
            assert!(c.on_curve(Some((x, y))), "point {k} is off the curve");
            assert!(x < 40);
            assert_eq!(set.is_base(k), x < 20);
        }
        let table = PairTable::build(c, &set);
        assert!(!table.entries.is_empty());
        for e in table.entries.iter() {
            let pi = Some(set.points[e.i as usize]);
            let pj = Some(set.points[e.j as usize]);
            let want = if e.j_neg { c.sub(pi, pj) } else { c.add(pi, pj) };
            assert_eq!(want, Some((e.x as u64, e.y as u64)));
            // The bucket must contain the entry.
            assert!(table.at_x(e.x as u64).any(|f| f.i == e.i
                && f.j == e.j
                && f.j_neg == e.j_neg
                && f.y == e.y));
        }
    }

    #[test]
    fn planted_decompositions_are_found_and_verified() {
        // Positive control: build a target that is by construction a 3-sum of
        // window points and require the oracle to return a verified
        // decomposition for it.
        let inst = small_instance();
        let c = &inst.curve;
        let set = PointSet::build(c, 64, 64);
        assert!(set.len() >= 6, "window too small for the control");
        let table = PairTable::build(c, &set);
        let mut planted = 0;
        for (i, j, k) in [(0usize, 1usize, 2usize), (1, 3, 4), (0, 2, 5), (2, 3, 4)] {
            for signs in [[1i64, 1, 1], [1, -1, 1], [-1, 1, -1], [1, 1, -1]] {
                let mut t: Point = None;
                for (idx, s) in [(i, signs[0]), (j, signs[1]), (k, signs[2])] {
                    let p = Some(set.points[idx]);
                    t = if s > 0 { c.add(t, p) } else { c.sub(t, p) };
                }
                if t.is_none() {
                    continue;
                }
                planted += 1;
                match decompose_m3(c, &set, &table, t, 3, 0) {
                    Attempt::Found(d) => {
                        assert!(d.verify(c, &set, t), "returned an unverifiable witness");
                    }
                    Attempt::Exhausted => panic!("planted 3-sum not found"),
                }
            }
        }
        assert!(planted >= 8, "control planted too few targets");
    }

    #[test]
    fn planted_four_sums_are_found_and_verified() {
        let inst = small_instance();
        let c = &inst.curve;
        let set = PointSet::build(c, 64, 64);
        let table = PairTable::build(c, &set);
        let mut planted = 0;
        for (i, j, k, l) in [(0usize, 1usize, 2usize, 3usize), (1, 2, 3, 4), (0, 2, 4, 5)] {
            for signs in [[1i64, 1, 1, 1], [1, -1, 1, -1], [-1, -1, 1, 1]] {
                let mut t: Point = None;
                for (idx, s) in [(i, signs[0]), (j, signs[1]), (k, signs[2]), (l, signs[3])] {
                    let p = Some(set.points[idx]);
                    t = if s > 0 { c.add(t, p) } else { c.sub(t, p) };
                }
                if t.is_none() {
                    continue;
                }
                planted += 1;
                match decompose_m4(c, &set, &table, t, 4, 0) {
                    Attempt::Found(d) => assert!(d.verify(c, &set, t)),
                    Attempt::Exhausted => panic!("planted 4-sum not found"),
                }
            }
        }
        assert!(planted >= 6);
    }

    #[test]
    fn the_oracle_never_returns_an_unverifiable_decomposition() {
        let inst = small_instance();
        let c = &inst.curve;
        let set = PointSet::build(c, 48, 24);
        let table = PairTable::build(c, &set);
        let mut rng = SplitMix64::new(99);
        let mut found = 0;
        for _ in 0..200 {
            let a = rng.in_range_nonzero(c.r);
            let t = c.mul(a, c.gen());
            if let Attempt::Found(d) = decompose_m3(c, &set, &table, t, 3, 0) {
                assert!(d.verify(c, &set, t));
                assert_eq!(d.legs.len(), 3);
                found += 1;
            }
        }
        assert!(found > 0, "no decomposition at all; window too small");
    }

    #[test]
    fn row_of_maps_legs_to_the_declared_column_layout() {
        let inst = small_instance();
        let c = &inst.curve;
        let set = PointSet::build(c, 40, 20);
        let aux = (set.len() - set.base_count) as u32;
        // A leg that is a base point lands above the auxiliary block.
        let d = Decomposition {
            legs: vec![(0, 1), (set.len() - 1, -1)],
        };
        let row = row_of(&d, &set, aux, 7, c.r, 0);
        assert_eq!(row.rhs, 7 % c.r);
        assert_eq!(row.at(aux), 1);
        assert_eq!(row.at((set.len() - 1 - set.base_count) as u32), c.r - 1);
        // Repeated legs collapse into one coefficient.
        let d2 = Decomposition {
            legs: vec![(0, 1), (0, 1)],
        };
        assert_eq!(row_of(&d2, &set, aux, 1, c.r, 0).at(aux), 2);
        // Cancelling legs drop out.
        let d3 = Decomposition {
            legs: vec![(0, 1), (0, -1)],
        };
        assert!(row_of(&d3, &set, aux, 1, c.r, 0).cols.is_empty());
    }

    #[test]
    fn an_end_to_end_arm_run_solves_and_recovers_the_target() {
        let inst = derive_instance(14, &[9u8; 32]);
        let cfg = ArmConfig {
            arm: Arm::Full,
            kappa: 1,
            m: 3,
            base_bound: 64,
            attempt_cap: 20_000,
            gops_budget: 50_000_000,
            stream_seed: 1234,
            null_relabel: None,
            replay_rows: 4,
        };
        let res = run_arm(&inst.curve, Some(inst.q), &cfg, None);
        assert!(res.solved_base, "base block not solved: {res:?}");
        assert_eq!(res.witness_failures, 0);
        assert_eq!(res.inconsistent_rows, 0);
        assert!(res.target_recovered, "target not recovered");
        assert!(res.cost_total.gops > 0);
        assert_eq!(res.replay_ok, res.replay_checked);
        assert!(res.replay_checked > 0);
    }

    #[test]
    fn the_permutation_null_destroys_the_merged_rows() {
        // Relabelling the auxiliary columns keeps the matrix shape and the
        // elimination identical but breaks the correspondence between a column
        // and the point it stands for, so the combinations the elimination
        // produces are no longer group identities.
        let inst = derive_instance(14, &[9u8; 32]);
        let base = ArmConfig {
            arm: Arm::DoubleLargePrime,
            kappa: 4,
            m: 3,
            base_bound: 24,
            attempt_cap: 20_000,
            gops_budget: 50_000_000,
            stream_seed: 777,
            null_relabel: None,
            replay_rows: 32,
        };
        let sound = run_arm(&inst.curve, Some(inst.q), &base, None);
        let nulled = run_arm(
            &inst.curve,
            Some(inst.q),
            &ArmConfig {
                null_relabel: Some(31337),
                ..base
            },
            None,
        );
        assert!(sound.replay_checked > 0);
        assert_eq!(sound.replay_ok, sound.replay_checked, "sound arm must replay");
        assert!(
            sound.replay_merged_checked > 0,
            "the sound arm produced no merged base row, so the null has no \
             channel to break; raise kappa or the budget"
        );
        assert_eq!(
            sound.replay_merged_ok, sound.replay_merged_checked,
            "a merged row of the sound arm failed replay"
        );
        assert!(
            sound.fb_logs_checked > 0 && sound.fb_logs_ok == sound.fb_logs_checked,
            "the sound arm solved a wrong factor-base logarithm: {} / {}",
            sound.fb_logs_ok,
            sound.fb_logs_checked
        );
        assert!(sound.target_recovered, "the sound arm must recover the target");
        assert!(
            nulled.merged_base_rows > 0,
            "the null arm produced no merged base row"
        );
        assert!(
            nulled.fb_logs_ok < nulled.fb_logs_checked.max(1),
            "the permutation null solved every factor-base logarithm correctly \
             ({} / {}): no detection power",
            nulled.fb_logs_ok,
            nulled.fb_logs_checked
        );
        assert!(
            !nulled.target_recovered,
            "the permutation null recovered the target"
        );
    }
}
