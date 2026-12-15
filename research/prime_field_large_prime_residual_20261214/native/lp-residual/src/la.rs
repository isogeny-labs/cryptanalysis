//! Structured Gaussian elimination over `Z/rZ` with the large-prime columns
//! pivoted out first, and with every multiplication, inversion and unit of
//! fill-in charged.
//!
//! This is the stage the lead is about. A partial relation is a row with a
//! nonzero in an auxiliary ("large prime") column; it is stored as the pivot of
//! that column, exactly as a single-large-prime accumulator stores it. A later
//! row touching the same auxiliary column is reduced against that pivot, which
//! is the subtraction that merges two partials; a cycle in the auxiliary graph
//! is the case where the reduction annihilates every auxiliary column at once
//! and the row drops into the small block. Nothing about the merge is special
//! cased: the ordering "auxiliary columns before base columns" is the whole
//! mechanism, and the cost of the resulting fill is charged where it falls.
//!
//! The solver is exact and dense-per-row sparse-overall elimination. It is NOT
//! the block Wiedemann a production pipeline would use on the filtered core;
//! the absolute linear-algebra share reported here is therefore an upper bound
//! relative to a sparse iterative solver. Every arm pays the identical solver,
//! so arm-to-arm ratios are unaffected by that choice.

use crate::field::{invmod, mulmod, submod};
use std::collections::HashMap;

/// One sparse row over `Z/rZ`: `(column, coefficient)` sorted by column, plus
/// the right-hand side.
#[derive(Clone, Debug, Default)]
pub struct Row {
    /// Sorted, nonzero entries.
    pub cols: Vec<(u32, u64)>,
    /// Right-hand side.
    pub rhs: u64,
    /// Sparse combination of source relation ids that produced this row.
    pub prov: Vec<(u32, u64)>,
}

impl Row {
    /// Number of nonzeros in the coefficient part.
    pub fn weight(&self) -> usize {
        self.cols.len()
    }

    /// Coefficient at `col`, or zero.
    pub fn at(&self, col: u32) -> u64 {
        match self.cols.binary_search_by_key(&col, |e| e.0) {
            Ok(i) => self.cols[i].1,
            Err(_) => 0,
        }
    }
}

/// What happened when a row was offered to the system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Insert {
    /// The row became the pivot of an auxiliary (large-prime) column: stored,
    /// no base rank yet.
    StoredAuxiliary,
    /// The row's auxiliary part was annihilated and it pivoted a base column:
    /// the base rank went up by one.
    BaseRank,
    /// The row reduced to zero: linearly dependent, charged and discarded.
    Dependent,
    /// The row reduced to `0 = nonzero`: inconsistent. Never expected from a
    /// sound pipeline; it is the detection channel of the permutation null.
    Inconsistent,
}

/// The elimination state.
pub struct Eliminator {
    /// Subgroup order; prime, so `Z/rZ` is a field.
    pub r: u64,
    /// Columns `< aux_cols` are auxiliary (large primes); the rest are base.
    pub aux_cols: u32,
    /// Pivot column -> index into `rows`.
    pivots: HashMap<u32, usize>,
    rows: Vec<Row>,
    /// Base columns that carry a pivot, in pivot order.
    pub base_pivots: Vec<u32>,
    /// Auxiliary columns that carry a pivot.
    pub aux_pivots: Vec<u32>,
    /// Total fill: nonzeros currently held in the pivot rows.
    pub fill: usize,
    /// Peak of `fill`.
    pub peak_fill: usize,
    /// Sum over insertions of the weight of the reduced row, a direct measure
    /// of how dense the merged rows became.
    pub reduced_weight_sum: u64,
    /// Number of row-by-row reduction steps performed.
    pub reduction_steps: u64,
    /// Rows offered.
    pub offered: u64,
    /// Rows that reduced to zero.
    pub dependent: u64,
    /// Rows that reduced to an inconsistency.
    pub inconsistent: u64,
}

impl Eliminator {
    /// Empty system with `aux_cols` auxiliary columns first.
    pub fn new(r: u64, aux_cols: u32) -> Self {
        Self {
            r,
            aux_cols,
            pivots: HashMap::new(),
            rows: Vec::new(),
            base_pivots: Vec::new(),
            aux_pivots: Vec::new(),
            fill: 0,
            peak_fill: 0,
            reduced_weight_sum: 0,
            reduction_steps: 0,
            offered: 0,
            dependent: 0,
            inconsistent: 0,
        }
    }

    /// Rank reached in the base block; the quantity the lead measures.
    pub fn base_rank(&self) -> usize {
        self.base_pivots.len()
    }

    /// Partial relations currently held (auxiliary pivots).
    pub fn stored_partials(&self) -> usize {
        self.aux_pivots.len()
    }

    /// Offer one row. Returns what happened; all arithmetic is charged.
    pub fn insert(&mut self, mut row: Row) -> Insert {
        self.offered += 1;
        let r = self.r;
        // Reduce against every pivot the row touches, auxiliary columns first
        // so that a merge happens as early as possible.
        loop {
            let mut hit: Option<(u32, u64)> = None;
            for &(c, v) in row.cols.iter() {
                if self.pivots.contains_key(&c) {
                    hit = Some((c, v));
                    if c < self.aux_cols {
                        break;
                    }
                }
            }
            let Some((c, v)) = hit else { break };
            let pi = self.pivots[&c];
            // The pivot row is normalised to 1 at column `c`, so the factor is
            // exactly `v`.
            let factor = v;
            let pivot = self.rows[pi].clone();
            row = self.combine(&row, &pivot, factor);
            self.reduction_steps += 1;
        }
        self.reduced_weight_sum += row.weight() as u64;

        if row.cols.is_empty() {
            if row.rhs == 0 {
                self.dependent += 1;
                return Insert::Dependent;
            }
            self.inconsistent += 1;
            return Insert::Inconsistent;
        }
        // Choose the pivot column: an auxiliary column when one is left,
        // otherwise a base column.
        let mut pivot_col = None;
        for &(c, _) in row.cols.iter() {
            if c < self.aux_cols {
                pivot_col = Some(c);
                break;
            }
        }
        let is_base = pivot_col.is_none();
        let pc = pivot_col.unwrap_or(row.cols[0].0);
        // Normalise so the pivot coefficient is 1.
        let inv = invmod(row.at(pc), r);
        for e in row.cols.iter_mut() {
            e.1 = mulmod(e.1, inv, r);
        }
        row.rhs = mulmod(row.rhs, inv, r);
        for e in row.prov.iter_mut() {
            e.1 = mulmod(e.1, inv, r);
        }
        self.fill += row.weight();
        self.peak_fill = self.peak_fill.max(self.fill);
        self.rows.push(row);
        self.pivots.insert(pc, self.rows.len() - 1);
        if is_base {
            self.base_pivots.push(pc);
            Insert::BaseRank
        } else {
            self.aux_pivots.push(pc);
            Insert::StoredAuxiliary
        }
    }

    /// `a - factor * b`, charged.
    fn combine(&self, a: &Row, b: &Row, factor: u64) -> Row {
        let r = self.r;
        let mut cols = Vec::with_capacity(a.cols.len() + b.cols.len());
        let (mut i, mut j) = (0usize, 0usize);
        while i < a.cols.len() || j < b.cols.len() {
            let take_a = j >= b.cols.len() || (i < a.cols.len() && a.cols[i].0 <= b.cols[j].0);
            let take_b = i >= a.cols.len() || (j < b.cols.len() && b.cols[j].0 <= a.cols[i].0);
            if take_a && take_b {
                let v = submod(a.cols[i].1, mulmod(factor, b.cols[j].1, r), r);
                if v != 0 {
                    cols.push((a.cols[i].0, v));
                }
                i += 1;
                j += 1;
            } else if take_a {
                cols.push(a.cols[i]);
                i += 1;
            } else {
                let v = submod(0, mulmod(factor, b.cols[j].1, r), r);
                if v != 0 {
                    cols.push((b.cols[j].0, v));
                }
                j += 1;
            }
        }
        let rhs = submod(a.rhs, mulmod(factor, b.rhs, r), r);
        let prov = merge_prov(&a.prov, &b.prov, factor, r);
        Row { cols, rhs, prov }
    }

    /// Back-substitute to the base-column solution. Returns `col -> value` for
    /// every base column that a pivot pins, with the auxiliary unknowns left
    /// free (they were eliminated and are never solved for). Charged.
    pub fn solve_base(&self) -> HashMap<u32, u64> {
        let r = self.r;
        let mut sol: HashMap<u32, u64> = HashMap::new();
        // Base pivots in reverse pivot order; each pivot row is 1 at its pivot
        // column, so a pivot's value is `rhs` minus the already-known tail.
        for &pc in self.base_pivots.iter().rev() {
            let row = &self.rows[self.pivots[&pc]];
            let mut acc = row.rhs;
            let mut resolved = true;
            for &(c, v) in row.cols.iter() {
                if c == pc {
                    continue;
                }
                match sol.get(&c) {
                    Some(&x) => acc = submod(acc, mulmod(v, x, r), r),
                    None => {
                        resolved = false;
                        break;
                    }
                }
            }
            if resolved {
                sol.insert(pc, acc);
            }
        }
        sol
    }

    /// The provenance of the row pivoting `col`, for independent replay.
    pub fn provenance(&self, col: u32) -> Option<&[(u32, u64)]> {
        self.pivots.get(&col).map(|&i| self.rows[i].prov.as_slice())
    }

    /// The pivot row at `col`. Used by the module's own identity tests.
    #[cfg(test)]
    pub fn pivot_row(&self, col: u32) -> Option<&Row> {
        self.pivots.get(&col).map(|&i| &self.rows[i])
    }

    /// Mean weight of the reduced rows actually offered.
    pub fn mean_reduced_weight(&self) -> f64 {
        if self.offered == 0 {
            0.0
        } else {
            self.reduced_weight_sum as f64 / self.offered as f64
        }
    }
}

/// `pa - factor * pb` on provenance vectors.
fn merge_prov(pa: &[(u32, u64)], pb: &[(u32, u64)], factor: u64, r: u64) -> Vec<(u32, u64)> {
    let mut out = Vec::with_capacity(pa.len() + pb.len());
    let (mut i, mut j) = (0usize, 0usize);
    while i < pa.len() || j < pb.len() {
        let take_a = j >= pb.len() || (i < pa.len() && pa[i].0 <= pb[j].0);
        let take_b = i >= pa.len() || (j < pb.len() && pb[j].0 <= pa[i].0);
        if take_a && take_b {
            let v = submod(pa[i].1, mulmod(factor, pb[j].1, r), r);
            if v != 0 {
                out.push((pa[i].0, v));
            }
            i += 1;
            j += 1;
        } else if take_a {
            out.push(pa[i]);
            i += 1;
        } else {
            let v = submod(0, mulmod(factor, pb[j].1, r), r);
            if v != 0 {
                out.push((pb[j].0, v));
            }
            j += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::addmod;

    fn row(cols: &[(u32, u64)], rhs: u64, id: u32) -> Row {
        Row {
            cols: cols.to_vec(),
            rhs,
            prov: vec![(id, 1)],
        }
    }

    #[test]
    fn a_single_shared_large_prime_merges_into_a_base_row() {
        // r = 101, one auxiliary column (0) and three base columns (1, 2, 3).
        let r = 101u64;
        let mut e = Eliminator::new(r, 1);
        // 3*l + x1 = 10 and 5*l + x2 = 20.
        assert_eq!(e.insert(row(&[(0, 3), (1, 1)], 10, 0)), Insert::StoredAuxiliary);
        assert_eq!(e.base_rank(), 0);
        assert_eq!(e.stored_partials(), 1);
        assert_eq!(e.insert(row(&[(0, 5), (2, 1)], 20, 1)), Insert::BaseRank);
        assert_eq!(e.base_rank(), 1);
        // The merged row must be 5*x1 - 3*x2 = 5*10 - 3*20 (up to the pivot
        // normalisation), with the auxiliary column gone.
        let pc = e.base_pivots[0];
        let pr = e.pivot_row(pc).unwrap();
        assert_eq!(pr.at(0), 0, "auxiliary column survived the merge");
        // Check the identity by scaling the normalised row back.
        let s = pr.at(1);
        let t = pr.at(2);
        let rhs = pr.rhs;
        // s*x1 + t*x2 = rhs is proportional to 5*x1 - 3*x2 = -10.
        // Cross-multiply: s * (-3) == t * 5 and s * (-10) == rhs * 5 (mod r).
        assert_eq!(mulmod(s, 101 - 3, r), mulmod(t, 5, r));
        assert_eq!(mulmod(s, 101 - 10, r), mulmod(rhs, 5, r));
    }

    #[test]
    fn full_rank_system_solves_and_counts_rank_correctly() {
        let r = 1_000_003u64;
        let mut e = Eliminator::new(r, 0);
        // x0 = 5, x1 = 7, x2 = 11 via three independent rows.
        e.insert(row(&[(0, 1), (1, 1)], 12, 0));
        e.insert(row(&[(1, 1), (2, 1)], 18, 1));
        e.insert(row(&[(0, 1), (2, 1)], 16, 2));
        assert_eq!(e.base_rank(), 3);
        let sol = e.solve_base();
        assert_eq!(sol.get(&0), Some(&5));
        assert_eq!(sol.get(&1), Some(&7));
        assert_eq!(sol.get(&2), Some(&11));
    }

    #[test]
    fn dependent_and_inconsistent_rows_are_classified() {
        let r = 1_000_003u64;
        let mut e = Eliminator::new(r, 0);
        assert_eq!(e.insert(row(&[(0, 1), (1, 1)], 12, 0)), Insert::BaseRank);
        assert_eq!(e.insert(row(&[(0, 2), (1, 2)], 24, 1)), Insert::Dependent);
        assert_eq!(e.insert(row(&[(0, 2), (1, 2)], 25, 2)), Insert::Inconsistent);
        assert_eq!(e.dependent, 1);
        assert_eq!(e.inconsistent, 1);
        assert_eq!(e.base_rank(), 1);
    }

    #[test]
    fn a_three_cycle_of_double_large_prime_rows_reaches_the_base() {
        // Two auxiliary columns (0, 1); three rows each with two auxiliary
        // entries forming a cycle. Only the third closes the cycle and lands a
        // base pivot.
        let r = 1_000_003u64;
        let mut e = Eliminator::new(r, 2);
        assert_eq!(
            e.insert(row(&[(0, 1), (1, 1), (2, 1)], 3, 0)),
            Insert::StoredAuxiliary
        );
        assert_eq!(
            e.insert(row(&[(0, 1), (1, 2), (3, 1)], 4, 1)),
            Insert::StoredAuxiliary
        );
        assert_eq!(e.base_rank(), 0);
        assert_eq!(
            e.insert(row(&[(0, 2), (1, 3), (4, 1)], 7, 2)),
            Insert::BaseRank
        );
        assert_eq!(e.base_rank(), 1);
        let pr = e.pivot_row(e.base_pivots[0]).unwrap();
        assert_eq!(pr.at(0), 0);
        assert_eq!(pr.at(1), 0);
        // Provenance must mention all three source rows.
        let prov = e.provenance(e.base_pivots[0]).unwrap();
        let ids: Vec<u32> = prov.iter().map(|e| e.0).collect();
        assert_eq!(ids, vec![0, 1, 2]);
    }

    #[test]
    fn fill_and_reduction_counters_move() {
        let r = 1_000_003u64;
        let mut e = Eliminator::new(r, 1);
        e.insert(row(&[(0, 1), (1, 1)], 2, 0));
        let before = e.reduction_steps;
        e.insert(row(&[(0, 1), (2, 1)], 3, 1));
        assert!(e.reduction_steps > before);
        assert!(e.peak_fill >= e.fill);
        assert!(e.mean_reduced_weight() > 0.0);
    }

    #[test]
    fn provenance_combination_is_exact() {
        // 2*l + x1 = 9, 3*l + x2 = 13 -> 3*(row0) - 2*(row1) kills l.
        let r = 1_000_003u64;
        let mut e = Eliminator::new(r, 1);
        e.insert(row(&[(0, 2), (1, 1)], 9, 0));
        e.insert(row(&[(0, 3), (2, 1)], 13, 1));
        let prov = e.provenance(e.base_pivots[0]).unwrap().to_vec();
        // Reconstruct the row from its provenance and the source rows.
        let sources = [
            row(&[(0, 2), (1, 1)], 9, 0),
            row(&[(0, 3), (2, 1)], 13, 1),
        ];
        let mut acc: Vec<(u32, u64)> = Vec::new();
        let mut rhs = 0u64;
        for &(id, w) in prov.iter() {
            let s = &sources[id as usize];
            for &(c, v) in s.cols.iter() {
                let t = mulmod(w, v, r);
                match acc.iter_mut().find(|e| e.0 == c) {
                    Some(e) => e.1 = addmod(e.1, t, r),
                    None => acc.push((c, t)),
                }
            }
            rhs = addmod(rhs, mulmod(w, s.rhs, r), r);
        }
        acc.retain(|e| e.1 != 0);
        acc.sort_unstable();
        let pr = e.pivot_row(e.base_pivots[0]).unwrap();
        assert_eq!(acc, pr.cols);
        assert_eq!(rhs, pr.rhs);
    }
}
