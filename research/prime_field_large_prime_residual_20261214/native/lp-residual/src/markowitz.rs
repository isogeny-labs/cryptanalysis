//! Exact Markowitz-pivoted sparse Gaussian elimination over `F_r`.
//!
//! This is the linear-algebra cost the lead asks to be charged: each arm's
//! matrix is truncated to the **same base rank**, then eliminated here, and the
//! two reported numbers are the elimination multiplications and the peak number
//! of stored nonzeros. Pairing the arms at equal rank is what makes the
//! comparison about fill rather than about how much rank each arm reached.
//!
//! The pivot rule is the standard Markowitz count: among the eligible nonzero
//! entries, choose one minimising `(row_nnz - 1) * (col_nnz - 1)`, the exact
//! upper bound on the fill that eliminating it can create. Auxiliary
//! (large-prime) columns are eliminated first and unconditionally, because the
//! pipeline must remove them whatever they cost: that is the whole point of a
//! partial relation. Base columns follow under the same rule.
//!
//! It is an exact solver, not a heuristic filter: every operation is modular
//! arithmetic over the prime `r`, and the resulting rank is checked against a
//! dense Gaussian elimination in the unit tests.

use crate::field::{invmod, mulmod, submod, Counters};

/// A sparse matrix row: sorted `(column, coefficient)` entries and a
/// right-hand side.
#[derive(Clone, Debug, Default)]
pub struct SpRow {
    /// Sorted, nonzero entries.
    pub cols: Vec<(u32, u64)>,
    /// Right-hand side.
    pub rhs: u64,
}

impl SpRow {
    /// Nonzero count.
    pub fn nnz(&self) -> usize {
        self.cols.len()
    }
}

/// What the elimination measured.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SgeStats {
    /// Rows eliminated.
    pub rows: usize,
    /// Columns present.
    pub cols: usize,
    /// Auxiliary columns present.
    pub aux_cols: usize,
    /// Nonzeros in the input matrix.
    pub nnz_in: usize,
    /// Peak nonzeros held at any point of the elimination.
    pub peak_nnz: usize,
    /// Modular multiplications spent eliminating (the headline LA cost).
    pub elim_muls: u64,
    /// Modular inversions spent.
    pub elim_invs: u64,
    /// Pivots taken on auxiliary columns.
    pub aux_pivots: usize,
    /// Pivots taken on base columns: the rank reached in the base block.
    pub base_pivots: usize,
    /// Rows that reduced to zero.
    pub dependent: usize,
    /// Rows that reduced to `0 = nonzero`. Must be zero on a sound matrix.
    pub inconsistent: usize,
    /// Charged counters over the elimination.
    pub cost: Counters,
}

/// Eliminate `rows` over `cols` columns, the first `aux_cols` of which are
/// auxiliary. Returns the measured statistics.
pub fn eliminate(rows: &[SpRow], cols: usize, aux_cols: usize, r: u64) -> SgeStats {
    let before = Counters::read();
    let mut st = SgeStats {
        rows: rows.len(),
        cols,
        aux_cols,
        nnz_in: rows.iter().map(SpRow::nnz).sum(),
        ..Default::default()
    };
    let mut live: Vec<SpRow> = rows.to_vec();
    let mut active: Vec<bool> = vec![true; live.len()];
    let mut col_done: Vec<bool> = vec![false; cols];
    let mut nnz_now: usize = st.nnz_in;
    st.peak_nnz = nnz_now;

    loop {
        // Column occupancy over the live rows.
        let mut col_nnz = vec![0usize; cols];
        for (i, row) in live.iter().enumerate() {
            if !active[i] {
                continue;
            }
            for &(c, _) in &row.cols {
                if !col_done[c as usize] {
                    col_nnz[c as usize] += 1;
                }
            }
        }
        // Pick the Markowitz-minimal pivot, auxiliary columns first.
        let mut best: Option<(usize, u32, usize)> = None;
        let mut best_is_aux = false;
        for (i, row) in live.iter().enumerate() {
            if !active[i] {
                continue;
            }
            let rn = row
                .cols
                .iter()
                .filter(|&&(c, _)| !col_done[c as usize])
                .count();
            if rn == 0 {
                continue;
            }
            for &(c, _) in &row.cols {
                if col_done[c as usize] {
                    continue;
                }
                let is_aux = (c as usize) < aux_cols;
                let cost = (rn - 1) * (col_nnz[c as usize] - 1);
                let better = match (&best, best_is_aux, is_aux) {
                    (None, _, _) => true,
                    (Some(_), false, true) => true,
                    (Some(_), true, false) => false,
                    (Some((_, _, bc)), _, _) => cost < *bc,
                };
                if better {
                    best = Some((i, c, cost));
                    best_is_aux = is_aux;
                }
            }
        }
        let Some((pi, pc, _)) = best else { break };

        // Normalise the pivot row.
        let pv = live[pi]
            .cols
            .iter()
            .find(|&&(c, _)| c == pc)
            .map(|&(_, v)| v)
            .expect("pivot entry present");
        let inv = invmod(pv, r);
        st.elim_invs += 1;
        for e in live[pi].cols.iter_mut() {
            e.1 = mulmod(e.1, inv, r);
            st.elim_muls += 1;
        }
        live[pi].rhs = mulmod(live[pi].rhs, inv, r);
        st.elim_muls += 1;
        let pivot = live[pi].clone();
        active[pi] = false;
        col_done[pc as usize] = true;
        if (pc as usize) < aux_cols {
            st.aux_pivots += 1;
        } else {
            st.base_pivots += 1;
        }

        // Eliminate the column from every other live row.
        for i in 0..live.len() {
            if !active[i] {
                continue;
            }
            let Some(f) = live[i]
                .cols
                .iter()
                .find(|&&(c, _)| c == pc)
                .map(|&(_, v)| v)
            else {
                continue;
            };
            nnz_now -= live[i].nnz();
            let mut out: Vec<(u32, u64)> = Vec::with_capacity(live[i].nnz() + pivot.nnz());
            let (mut x, mut y) = (0usize, 0usize);
            while x < live[i].cols.len() || y < pivot.cols.len() {
                let take_a = y >= pivot.cols.len()
                    || (x < live[i].cols.len() && live[i].cols[x].0 <= pivot.cols[y].0);
                let take_b = x >= live[i].cols.len()
                    || (y < pivot.cols.len() && pivot.cols[y].0 <= live[i].cols[x].0);
                if take_a && take_b {
                    let t = mulmod(f, pivot.cols[y].1, r);
                    st.elim_muls += 1;
                    let v = submod(live[i].cols[x].1, t, r);
                    if v != 0 {
                        out.push((live[i].cols[x].0, v));
                    }
                    x += 1;
                    y += 1;
                } else if take_a {
                    out.push(live[i].cols[x]);
                    x += 1;
                } else {
                    let t = mulmod(f, pivot.cols[y].1, r);
                    st.elim_muls += 1;
                    let v = submod(0, t, r);
                    if v != 0 {
                        out.push((pivot.cols[y].0, v));
                    }
                    y += 1;
                }
            }
            let t = mulmod(f, pivot.rhs, r);
            st.elim_muls += 1;
            live[i].rhs = submod(live[i].rhs, t, r);
            live[i].cols = out;
            nnz_now += live[i].nnz();
            st.peak_nnz = st.peak_nnz.max(nnz_now);
            if live[i].cols.is_empty() {
                if live[i].rhs == 0 {
                    st.dependent += 1;
                } else {
                    st.inconsistent += 1;
                }
                active[i] = false;
            }
        }
    }
    // Rows still active with only eliminated columns left.
    for (i, row) in live.iter().enumerate() {
        if active[i] && row.cols.is_empty() {
            if row.rhs == 0 {
                st.dependent += 1;
            } else {
                st.inconsistent += 1;
            }
        }
    }
    st.cost = Counters::read().since(&before);
    st
}

/// Dense Gaussian elimination rank over `F_r`, for the unit tests only.
#[cfg(test)]
pub fn dense_rank(rows: &[SpRow], cols: usize, r: u64) -> usize {
    let mut m: Vec<Vec<u64>> = rows
        .iter()
        .map(|row| {
            let mut v = vec![0u64; cols];
            for &(c, x) in &row.cols {
                v[c as usize] = x;
            }
            v
        })
        .collect();
    let mut rank = 0usize;
    for c in 0..cols {
        let Some(p) = (rank..m.len()).find(|&i| m[i][c] != 0) else {
            continue;
        };
        m.swap(rank, p);
        let inv = invmod(m[rank][c], r);
        for e in m[rank].iter_mut() {
            *e = mulmod(*e, inv, r);
        }
        let pivot_row = m[rank].clone();
        for (i, rowi) in m.iter_mut().enumerate() {
            if i != rank && rowi[c] != 0 {
                let f = rowi[c];
                for (e, pv) in rowi.iter_mut().zip(pivot_row.iter()) {
                    let t = mulmod(f, *pv, r);
                    *e = submod(*e, t, r);
                }
            }
        }
        rank += 1;
    }
    rank
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prng::SplitMix64;

    fn row(cols: &[(u32, u64)], rhs: u64) -> SpRow {
        let mut c = cols.to_vec();
        c.sort_unstable_by_key(|e| e.0);
        SpRow { cols: c, rhs }
    }

    #[test]
    fn rank_agrees_with_dense_gauss_on_random_sparse_matrices() {
        let r = 1_000_003u64;
        let mut rng = SplitMix64::new(7);
        for trial in 0..24 {
            let cols = 12usize;
            let nrows = 6 + (trial % 11);
            let rows: Vec<SpRow> = (0..nrows)
                .map(|_| {
                    let mut cs: Vec<(u32, u64)> = Vec::new();
                    for _ in 0..3 {
                        let c = rng.below(cols as u64) as u32;
                        let v = rng.in_range_nonzero(r);
                        match cs.iter_mut().find(|e| e.0 == c) {
                            Some(e) => e.1 = (e.1 + v) % r,
                            None => cs.push((c, v)),
                        }
                    }
                    cs.retain(|e| e.1 != 0);
                    row(&cs, rng.below(r))
                })
                .collect();
            let st = eliminate(&rows, cols, 0, r);
            let dense = dense_rank(&rows, cols, r);
            assert_eq!(
                st.base_pivots, dense,
                "trial {trial}: Markowitz rank {} != dense rank {dense}",
                st.base_pivots
            );
        }
    }

    #[test]
    fn auxiliary_columns_are_eliminated_before_base_columns() {
        let r = 1_000_003u64;
        // Two auxiliary columns (0, 1), three base columns (2, 3, 4).
        let rows = vec![
            row(&[(0, 1), (2, 1)], 10),
            row(&[(0, 1), (3, 1)], 20),
            row(&[(1, 1), (2, 1), (4, 1)], 30),
            row(&[(1, 1), (3, 1)], 40),
        ];
        let st = eliminate(&rows, 5, 2, r);
        assert_eq!(st.aux_pivots, 2, "both auxiliary columns must be pivoted");
        assert!(st.base_pivots >= 1);
        assert_eq!(st.inconsistent, 0);
        assert!(st.elim_muls > 0);
        assert!(st.peak_nnz >= st.nnz_in.min(1));
        assert!(st.cost.fmul >= st.elim_muls);
    }

    #[test]
    fn markowitz_avoids_fill_when_it_can() {
        // A dense row next to sparse ones: the Markowitz rule must pivot on the
        // sparse entries and leave the dense row alone, so no fill appears.
        // This is the behaviour that makes the rule worth charging.
        let r = 1_000_003u64;
        let wide: Vec<(u32, u64)> = (0..10u32).map(|c| (c, 1)).collect();
        let mut rows = vec![row(&wide, 1)];
        for c in 1..10u32 {
            rows.push(row(&[(0, 1), (c, 2)], 3));
        }
        let st = eliminate(&rows, 10, 0, r);
        assert_eq!(st.peak_nnz, st.nnz_in, "Markowitz created avoidable fill");
        assert_eq!(st.base_pivots, dense_rank(&rows, 10, r));
    }

    #[test]
    fn eliminating_a_shared_auxiliary_column_forces_fill() {
        // Auxiliary columns are eliminated unconditionally -- a partial
        // relation's large prime must go, whatever it costs. Ten rows sharing
        // auxiliary column 0, each with two private base columns, cannot avoid
        // densifying: every row loses one entry and gains the pivot's two.
        let r = 1_000_003u64;
        let mut rows = Vec::new();
        for k in 0..10u32 {
            rows.push(row(&[(0, 1), (1 + 2 * k, 1), (2 + 2 * k, 1)], 7 + u64::from(k)));
        }
        let st = eliminate(&rows, 21, 1, r);
        assert_eq!(st.aux_pivots, 1);
        assert!(
            st.peak_nnz > st.nnz_in,
            "no fill recorded: peak {} vs input {}",
            st.peak_nnz,
            st.nnz_in
        );
        assert_eq!(st.inconsistent, 0);
    }

    #[test]
    fn an_inconsistent_system_is_detected() {
        let r = 1_000_003u64;
        let rows = vec![row(&[(0, 1)], 5), row(&[(0, 2)], 11)];
        let st = eliminate(&rows, 1, 0, r);
        assert_eq!(st.inconsistent, 1);
    }

    #[test]
    fn an_empty_matrix_is_handled() {
        let st = eliminate(&[], 4, 2, 1_000_003);
        assert_eq!(st.base_pivots, 0);
        assert_eq!(st.elim_muls, 0);
        assert_eq!(st.peak_nnz, 0);
    }
}
