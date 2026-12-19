//! Constructive Nullstellensatz Learn-Once Minimal Active Refutation-Cone Compiler & Replay
//! (`MinimalConeSLP`), degree-`(D-1)` early-abort CDF auditor, and paired Pure-IC ECDLP solver.

#![allow(unused_imports)]
use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::{BuildHasherDefault, Hash, Hasher};
use std::time::{Duration, Instant};

use super::dickson_towers::reconstruct_abm_numerical;
use super::weighted_f4::{eval_wf4poly, gm_update_w, CritPairW, TraceBasisPoly, WInterner};
use super::*;

// ── Constructive Nullstellensatz Learn-Once Refutation-Cone Compiler & Replay (`MinimalConeSLP`) ──

const CONE_NONE: u32 = u32::MAX;
const TAG_FREE_BIT: u32 = 0x8000_0000;
const TAG_GUARD_ZERO: u32 = 0x4000_0000;

struct RawInitGen<E: Copy + PartialEq> {
    basis_id: usize,
    lead_is_const_one: bool,
    lead_param: ParamPoly<E>,
    tail_params: Vec<ParamPoly<E>>,
}

struct RawReducerRow {
    b_idx: usize,
    cols: Vec<u32>,
}

struct RawPairRow {
    b_idx: usize,
    cols: Vec<u32>,
    triggered_reducers: Vec<u32>,
    triggered_fwd_pivots: Vec<u32>,
    produced_piv: Option<u32>,
}

struct RawFwdPivot {
    pair_row_idx: usize,
    lead_fc: u32,
    rref_children: Vec<u32>,
    produced_basis_id: Option<usize>,
    produced_basis_fcs: Vec<u32>,
}

struct RawStepTrace {
    w_deg: u32,
    u_deg: u32,
    n_cols: usize,
    n_free: usize,
    free_idx_of_col: Vec<u32>,
    orig_col_of_free: Vec<u32>,
    red_at_col: Vec<u32>,
    reducers: Vec<RawReducerRow>,
    pair_rows: Vec<RawPairRow>,
    fwd_pivots: Vec<RawFwdPivot>,
    unit_pidx: Option<u32>,
}

/// Recorded Stage-0 raw F4 refutation trace prior to backward-reachability cone pruning.
pub struct RawF4Trace<F: ConeField> {
    pub fld: F,
    pub alpha_inv: F::Elem,
    pub beta: F::Elem,
    pub max_z_deg: usize,
    init_gens: Vec<RawInitGen<F::Elem>>,
    basis_lens: Vec<usize>,
    steps: Vec<RawStepTrace>,
    pub refutation_w_deg: u32,
    pub refutation_u_deg: u32,
    pub total_macaulay_rows: usize,
    pub total_pair_rows: usize,
    pub total_syzygy_rows: usize,
    pub total_red_rows: usize,
    pub learn_field_ops: u64,
    pub learn_inv_count: u64,
    pub learn_ms: f64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LearnFailure {
    TargetWasSatOrNoUnit,
    NonGenericTrainingTarget,
    TimedOut,
    Capped(String),
}

#[derive(Clone, Debug)]
pub enum ParamEvalKind<E: Copy + PartialEq> {
    Const(E),
    Dynamic(ParamPoly<E>),
}

#[derive(Clone, Debug)]
pub struct CompiledInitGen<E: Copy + PartialEq> {
    pub compiled_basis_id: u32,
    pub val_offset: u32,
    pub len: u32,
    pub lead_eval: Option<ParamPoly<E>>,
    pub tail_evals: Vec<ParamEvalKind<E>>,
}

#[derive(Clone, Debug)]
pub struct CompiledPairOp {
    pub compiled_basis_id: u32,
    pub col_start: u32,
    pub col_len: u32,
    pub expected_lead_fc: u32,
    pub produced_piv_id: u32,
    pub is_terminal_unit: bool,
}

#[derive(Clone, Debug)]
pub struct CompiledBasisExtract {
    pub piv_id: u32,
    pub compiled_basis_id: u32,
    pub val_offset: u32,
    pub len: u32,
    pub fc_to_slot: Vec<(u32, u32)>,
}

#[derive(Clone, Debug)]
pub struct CompiledStep {
    pub w_deg: u32,
    pub u_deg: u32,
    pub n_cols: usize,
    pub n_free: usize,
    pub col_dispatch: Vec<u32>,
    pub reducers: Vec<(u32, u32, u32)>,
    pub red_tail_cols: Vec<u32>,
    pub pairs: Vec<CompiledPairOp>,
    pub pair_cols: Vec<u32>,
    pub n_active_pivots: usize,
    pub rref_schedule: Vec<u32>,
    pub basis_extracts: Vec<CompiledBasisExtract>,
}

#[derive(Clone, Debug)]
pub struct ConeCompileStats {
    pub is_minimal_cone: bool,
    pub refutation_w_deg: u32,
    pub refutation_u_deg: u32,
    pub total_steps: usize,
    pub active_steps: usize,
    pub total_macaulay_rows: usize,
    pub active_cone_rows: usize,
    pub cone_row_prune_pct: f64,
    pub pruned_syzygy_rows: usize,
    pub learn_field_ops: u64,
    pub learn_ms: f64,
}

/// Constructively guarded flat-CSR Straight-Line Program for active-cone Nullstellensatz refutation.
#[derive(Clone, Debug)]
pub struct MinimalConeSLP<F: ConeField> {
    pub fld: F,
    pub alpha_inv: F::Elem,
    pub beta: F::Elem,
    pub max_z_deg: usize,
    pub total_basis_val_slots: usize,
    pub basis_offsets: Vec<(u32, u32)>,
    pub init_gens: Vec<CompiledInitGen<F::Elem>>,
    pub steps: Vec<CompiledStep>,
    pub max_step_cols: usize,
    pub max_step_free: usize,
    pub max_step_pivots: usize,
    pub stats: ConeCompileStats,
}

pub type CompiledRefutationSLP<F> = MinimalConeSLP<F>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FallbackReason {
    ZeroInitLead,
    PrunedReducerNonzero,
    UnexpectedLeftNonzero,
    ZeroPivot,
    SyzygyRowNonzero,
    TrailingNonzeroAfterUnit,
    UnexpectedRrefSupport,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplayVerdict<E: Copy + PartialEq> {
    CertifiedUnsat { unit_val: E },
    NeedsFallback(FallbackReason),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ReplayCost {
    pub input_eval_ops: u64,
    pub elim_muladds: u64,
    pub inv_count: u64,
}

impl ReplayCost {
    #[inline]
    pub fn total_ops(&self) -> u64 {
        self.input_eval_ops + self.elim_muladds
    }
}

/// Reusable zero-allocation scratch workspace for [`replay_compiled_slp`].
pub struct ConeReplayWorkspace<F: ConeField> {
    z_pows: Vec<F::Elem>,
    basis_vals: Vec<F::Elem>,
    col_acc: SparseFieldAcc<F>,
    free_acc: SparseFieldAcc<F>,
    rref_acc: SparseFieldAcc<F>,
    pivot_at_free: Vec<u32>,
    piv_ranges: Vec<(u32, u32)>,
    piv_entries: Vec<(u32, F::Elem)>,
    rref_rows: Vec<Vec<(u32, F::Elem)>>,
    rref_done: Vec<bool>,
    rref_stack: Vec<usize>,
    fc_slot_lookup: Vec<u32>,
}

impl<F: ConeField> ConeReplayWorkspace<F> {
    pub fn for_slp(slp: &MinimalConeSLP<F>) -> Self {
        let z = slp.fld.zero();
        let mut col_acc = SparseFieldAcc::new();
        let mut free_acc = SparseFieldAcc::new();
        let mut rref_acc = SparseFieldAcc::new();
        col_acc.prepare(slp.max_step_cols.max(16), &slp.fld);
        free_acc.prepare(slp.max_step_free.max(16), &slp.fld);
        rref_acc.prepare(slp.max_step_free.max(16), &slp.fld);
        Self {
            z_pows: vec![z; slp.max_z_deg + 1],
            basis_vals: vec![z; slp.total_basis_val_slots.max(1)],
            col_acc,
            free_acc,
            rref_acc,
            pivot_at_free: vec![CONE_NONE; slp.max_step_free.max(1)],
            piv_ranges: vec![(0, 0); slp.max_step_pivots.max(1)],
            piv_entries: Vec::with_capacity(slp.max_step_pivots * 8 + 64),
            rref_rows: (0..slp.max_step_pivots.max(1))
                .map(|_| Vec::new())
                .collect(),
            rref_done: vec![false; slp.max_step_pivots.max(1)],
            rref_stack: Vec::with_capacity(64),
            fc_slot_lookup: vec![CONE_NONE; slp.max_step_free.max(1)],
        }
    }
}

pub fn learn_raw_f4_trace<F: ConeField>(
    param: &ParametricSystem<F>,
    r0_x: F::Elem,
    r0_y: F::Elem,
    cfg: &WF4Config,
) -> Result<RawF4Trace<F>, LearnFailure> {
    learn_raw_f4_trace_with_ops(param, r0_x, r0_y, cfg).map_err(|(e, _)| e)
}

pub fn learn_raw_f4_trace_with_ops<F: ConeField>(
    param: &ParametricSystem<F>,
    r0_x: F::Elem,
    r0_y: F::Elem,
    cfg: &WF4Config,
) -> Result<RawF4Trace<F>, (LearnFailure, u64)> {
    let t0 = Instant::now();
    let deadline = cfg.budget.map(|b| t0 + b);
    let fld = &param.fld;

    if !param.is_generic_training_target(r0_x, r0_y) {
        return Err((
            LearnFailure::NonGenericTrainingTarget,
            (param.max_z_deg as u64) + 1,
        ));
    }

    let n_vars = param.n_vars;
    let aw = n_vars.div_ceil(4).max(1);
    let mut weights_padded = [[0u32; 4]; PUBLIC_WORDS];
    for (i, &w) in param.weights.iter().enumerate() {
        weights_padded[i >> 2][i & 3] = w;
    }

    let mut ops = 1u64;
    let mut inv_count = 0u64;
    let zr = fld.mul(fld.sub(r0_x, param.beta), param.alpha_inv);
    let mut z_pows = Vec::with_capacity(param.max_z_deg + 1);
    z_pows.push(fld.one());
    for d in 1..=param.max_z_deg {
        ops += 1;
        z_pows.push(fld.mul(z_pows[d - 1], zr));
    }

    let mut sorted_param_eqs: Vec<Vec<(Mono72W, ParamPoly<F::Elem>)>> = param
        .eqs
        .iter()
        .filter_map(|f| {
            let mut terms: Vec<(Mono72W, ParamPoly<F::Elem>)> = f
                .terms
                .iter()
                .filter(|(_, pp)| !pp.is_zero())
                .map(|(e, pp)| (Mono72W::from_exps(e, &param.weights), pp.clone()))
                .collect();
            if terms.is_empty() {
                None
            } else {
                terms.sort_by(|a, b| b.0.cmp_wgrevlex(&a.0, aw));
                Some(terms)
            }
        })
        .collect();
    sorted_param_eqs.sort_by(|a, b| a[0].0.cmp_wgrevlex(&b[0].0, aw));

    let mut basis_polys: Vec<TraceBasisPoly> = Vec::new();
    let mut basis_coeffs: Vec<Vec<F::Elem>> = Vec::new();
    let mut basis_lens: Vec<usize> = Vec::new();
    let mut lms: Vec<Mono72W> = Vec::new();
    let mut lm_supps: Vec<u128> = Vec::new();
    let mut alive: Vec<bool> = Vec::new();
    let mut pair_refcnt: Vec<u32> = Vec::new();
    let mut pairs: Vec<CritPairW> = Vec::new();
    let mut next_seq = 0u64;
    let mut pairs_dirty = false;
    let mut init_gens: Vec<RawInitGen<F::Elem>> = Vec::with_capacity(sorted_param_eqs.len());

    let insert_basis = |monos: &[Mono72W],
                        coeffs: Vec<F::Elem>,
                        basis_polys: &mut Vec<TraceBasisPoly>,
                        basis_coeffs: &mut Vec<Vec<F::Elem>>,
                        basis_lens: &mut Vec<usize>,
                        lms: &mut Vec<Mono72W>,
                        lm_supps: &mut Vec<u128>,
                        alive: &mut Vec<bool>,
                        pair_refcnt: &mut Vec<u32>,
                        pairs: &mut Vec<CritPairW>,
                        next_seq: &mut u64,
                        pairs_dirty: &mut bool|
     -> Result<usize, LearnFailure> {
        let k = basis_polys.len();
        let h = monos[0];
        let new_p = gm_update_w(
            h,
            lms,
            lm_supps,
            pairs,
            pair_refcnt,
            alive,
            k,
            &weights_padded,
            aw,
        );
        pair_refcnt.push(0);
        for (i, s, l) in new_p {
            if l.wdeg > cfg.max_wdegree {
                return Err(LearnFailure::Capped("max_wdegree exceeded".into()));
            }
            pair_refcnt[i] += 1;
            pair_refcnt[k] += 1;
            let seq = *next_seq;
            *next_seq += 1;
            pairs.push(CritPairW {
                seq,
                i,
                j: k,
                supp: s,
                lcm: l,
            });
            *pairs_dirty = true;
        }
        lms.push(h);
        lm_supps.push(h.supp_mask(aw));
        basis_lens.push(monos.len());
        basis_polys.push(TraceBasisPoly::from_monos(monos, aw));
        basis_coeffs.push(coeffs);
        alive.push(true);
        Ok(k)
    };

    for terms in sorted_param_eqs {
        if terms[0].0.udeg == 0 {
            return Err((LearnFailure::NonGenericTrainingTarget, ops));
        }
        let monos: Vec<Mono72W> = terms.iter().map(|(m, _)| *m).collect();
        let lead_pp = terms[0].1.clone();
        let lead_is_const_one = lead_pp.as_const(fld).is_some_and(|c| fld.is_one(c));
        let lead_val = lead_pp.eval_with_zpows(&z_pows, r0_y, fld, &mut ops);
        if !fld.is_invertible(lead_val) {
            return Err((LearnFailure::NonGenericTrainingTarget, ops));
        }
        let inv_lead = if fld.is_one(lead_val) {
            fld.one()
        } else {
            inv_count += 1;
            fld.inv(lead_val)
        };

        let mut coeffs = Vec::with_capacity(terms.len());
        coeffs.push(fld.one());
        let mut tail_params = Vec::with_capacity(terms.len() - 1);
        for (_, pp) in terms.into_iter().skip(1) {
            let mut tv = pp.eval_with_zpows(&z_pows, r0_y, fld, &mut ops);
            if !fld.is_one(inv_lead) {
                ops += 1;
                tv = fld.mul(tv, inv_lead);
            }
            coeffs.push(tv);
            tail_params.push(pp);
        }

        let b_id = insert_basis(
            &monos,
            coeffs,
            &mut basis_polys,
            &mut basis_coeffs,
            &mut basis_lens,
            &mut lms,
            &mut lm_supps,
            &mut alive,
            &mut pair_refcnt,
            &mut pairs,
            &mut next_seq,
            &mut pairs_dirty,
        )
        .map_err(|e| (e, ops))?;
        init_gens.push(RawInitGen {
            basis_id: b_id,
            lead_is_const_one,
            lead_param: lead_pp,
            tail_params,
        });
    }

    let mut interner = WInterner::with_capacity(4096);
    let mut monos: Vec<Mono72W> = Vec::with_capacity(4096);
    let mut done: Vec<bool> = Vec::with_capacity(4096);
    let mut queue: Vec<u32> = Vec::with_capacity(4096);
    let mut selected: Vec<CritPairW> = Vec::new();
    let mut seed_rows: Vec<(usize, Mono72W)> = Vec::new();
    let mut seen_mult: FastSet<(usize, Mono72W)> = FastSet::default();
    let mut col_acc: SparseFieldAcc<F> = SparseFieldAcc::new();
    let mut free_acc: SparseFieldAcc<F> = SparseFieldAcc::new();
    let mut rref_acc: SparseFieldAcc<F> = SparseFieldAcc::new();

    let mut raw_steps: Vec<RawStepTrace> = Vec::new();
    let mut max_w_deg_reached = 0u32;
    let mut max_u_deg_reached = 0u32;
    let mut total_macaulay_rows = 0usize;
    let mut total_pair_rows = 0usize;
    let mut total_syzygy_rows = 0usize;
    let mut total_red_rows = 0usize;

    while !pairs.is_empty() {
        if deadline.is_some_and(|dl| Instant::now() >= dl) {
            return Err((LearnFailure::TimedOut, ops));
        }
        if pairs_dirty {
            pairs.sort_by(|a, b| b.lcm.wdeg.cmp(&a.lcm.wdeg).then_with(|| b.seq.cmp(&a.seq)));
            pairs_dirty = false;
        }
        let d = pairs.last().unwrap().lcm.wdeg;
        max_w_deg_reached = max_w_deg_reached.max(d);
        selected.clear();
        while pairs.last().is_some_and(|pr| pr.lcm.wdeg == d) {
            selected.push(pairs.pop().unwrap());
        }

        seed_rows.clear();
        seen_mult.clear();
        for pr in &selected {
            for idx in [pr.i, pr.j] {
                let m = pr.lcm.div_exact(lms[idx], aw);
                if seen_mult.insert((idx, m)) {
                    seed_rows.push((idx, m));
                }
            }
        }

        let alive_lms: Vec<(usize, u128, u32, u32)> = (0..basis_polys.len())
            .filter(|&i| alive[i])
            .map(|i| (i, lm_supps[i], lms[i].wdeg, lms[i].udeg))
            .collect();

        interner.begin_round();
        monos.clear();
        done.clear();
        queue.clear();

        let mut raw_row_meta: Vec<(usize, usize, usize)> = Vec::new();
        let mut raw_col_ids: Vec<u32> = Vec::new();
        let n_pair_rows = seed_rows.len();
        for &(idx, mult) in &seed_rows {
            let start = raw_col_ids.len();
            basis_polys[idx].push_multiplied_ids(
                mult,
                aw,
                &mut interner,
                &mut monos,
                &mut done,
                &mut queue,
                &mut raw_col_ids,
            );
            done[raw_col_ids[start] as usize] = true;
            raw_row_meta.push((idx, start, basis_lens[idx]));
        }

        let mut q_head = 0usize;
        while q_head < queue.len() {
            if (q_head & 1023) == 0
                && (monos.len() > cfg.max_cols_cap || raw_col_ids.len() > cfg.max_nnz_cap)
            {
                return Err((LearnFailure::Capped("trace symbolic cap".into()), ops));
            }
            let id = queue[q_head];
            q_head += 1;
            if done[id as usize] {
                continue;
            }
            done[id as usize] = true;
            let mono = monos[id as usize];
            let m_supp = mono.supp_mask(aw);
            let found = alive_lms
                .iter()
                .find(|&&(i, s, wd, ud)| {
                    (s & !m_supp) == 0
                        && wd <= mono.wdeg
                        && ud <= mono.udeg
                        && lms[i].divides(&mono, aw)
                })
                .map(|x| x.0);
            if let Some(b_idx) = found {
                let mult = mono.div_exact(lms[b_idx], aw);
                let start = raw_col_ids.len();
                basis_polys[b_idx].push_multiplied_ids(
                    mult,
                    aw,
                    &mut interner,
                    &mut monos,
                    &mut done,
                    &mut queue,
                    &mut raw_col_ids,
                );
                raw_row_meta.push((b_idx, start, basis_lens[b_idx]));
            }
        }

        let n_cols = monos.len();
        let n_rows = raw_row_meta.len();
        let n_red_rows = n_rows - n_pair_rows;

        let mut step_max_udeg = 0u32;
        let mut col_order: Vec<(u32, u32)> = Vec::with_capacity(n_cols);
        for (id, m) in monos.iter().enumerate() {
            step_max_udeg = step_max_udeg.max(m.udeg);
            col_order.push((u32::MAX - m.wdeg, id as u32));
        }
        max_u_deg_reached = max_u_deg_reached.max(step_max_udeg);
        col_order.sort_unstable_by(|a, b| match a.0.cmp(&b.0) {
            Ordering::Equal => monos[b.1 as usize].cmp_wgrevlex(&monos[a.1 as usize], aw),
            ord => ord,
        });

        let mut col_of_id = vec![0u32; n_cols];
        for (col, &(_, id)) in col_order.iter().enumerate() {
            col_of_id[id as usize] = col as u32;
        }
        for id in &mut raw_col_ids {
            *id = col_of_id[*id as usize];
        }

        let (pair_meta, red_meta) = raw_row_meta.split_at(n_pair_rows);
        let mut red_at_col = vec![CONE_NONE; n_cols];
        let mut reducers = Vec::with_capacity(n_red_rows);
        for (r_idx, &(b_idx, start, len)) in red_meta.iter().enumerate() {
            let cols = raw_col_ids[start..(start + len)].to_vec();
            red_at_col[cols[0] as usize] = r_idx as u32;
            reducers.push(RawReducerRow { b_idx, cols });
        }

        let mut input_lm = vec![false; n_cols];
        for &(_, start, _) in &raw_row_meta {
            input_lm[raw_col_ids[start] as usize] = true;
        }

        let mut orig_col_of_free = Vec::new();
        let mut free_idx_of_col = vec![CONE_NONE; n_cols];
        for c in 0..n_cols {
            if red_at_col[c] == CONE_NONE {
                let fc = orig_col_of_free.len() as u32;
                free_idx_of_col[c] = fc;
                orig_col_of_free.push(c as u32);
            }
        }
        let n_free = orig_col_of_free.len();

        total_macaulay_rows += n_rows;
        total_pair_rows += n_pair_rows;
        total_red_rows += n_red_rows;

        let mut pivot_at_free = vec![CONE_NONE; n_free];
        let mut piv_rows_sparse: Vec<Vec<(u32, F::Elem)>> = Vec::new();
        let mut raw_pair_rows: Vec<RawPairRow> = Vec::with_capacity(n_pair_rows);
        let mut fwd_pivots: Vec<RawFwdPivot> = Vec::new();
        let mut unit_pidx: Option<u32> = None;

        for (p_row_idx, &(b_idx, start, len)) in pair_meta.iter().enumerate() {
            let r_cols = raw_col_ids[start..(start + len)].to_vec();
            let r_coeffs = &basis_coeffs[b_idx];
            col_acc.prepare(n_cols, fld);
            free_acc.prepare(n_free, fld);
            for (&c, &v) in r_cols.iter().zip(r_coeffs) {
                col_acc.set_nonzero(c as usize, v, fld);
            }

            let mut triggered_reducers = Vec::new();
            let mut cur_idx1 = (r_cols[0] as usize) >> 12;
            while let Some((c, f)) = col_acc.next_and_clear(&mut cur_idx1, fld) {
                if fld.is_zero(f) {
                    continue;
                }
                let r_idx = red_at_col[c];
                if r_idx == CONE_NONE {
                    free_acc.set_nonzero(free_idx_of_col[c] as usize, f, fld);
                } else {
                    triggered_reducers.push(r_idx);
                    let red = &reducers[r_idx as usize];
                    let red_tail_cols = &red.cols[1..];
                    let red_tail_coeffs = &basis_coeffs[red.b_idx][1..];
                    col_acc.add_mul_zip(fld.neg(f), red_tail_cols, red_tail_coeffs, fld);
                    ops += red_tail_cols.len() as u64;
                }
            }

            let mut triggered_fwd_pivots = Vec::new();
            let mut out_row: Vec<(u32, F::Elem)> = Vec::new();
            let mut f_idx1 = 0usize;
            while let Some((fc, f)) = free_acc.next_and_clear(&mut f_idx1, fld) {
                if fld.is_zero(f) {
                    continue;
                }
                let pidx = pivot_at_free[fc];
                if pidx != CONE_NONE {
                    triggered_fwd_pivots.push(pidx);
                    let piv_tail = &piv_rows_sparse[pidx as usize][1..];
                    free_acc.add_mul_slice(fld.neg(f), piv_tail, fld);
                    ops += piv_tail.len() as u64;
                } else {
                    out_row.push((fc as u32, f));
                }
            }

            if out_row.is_empty() {
                total_syzygy_rows += 1;
                raw_pair_rows.push(RawPairRow {
                    b_idx,
                    cols: r_cols,
                    triggered_reducers,
                    triggered_fwd_pivots,
                    produced_piv: None,
                });
                continue;
            }

            let lead_fc = out_row[0].0;
            let lead_val = out_row[0].1;
            if !fld.is_invertible(lead_val) {
                return Err((LearnFailure::NonGenericTrainingTarget, ops));
            }
            if !fld.is_one(lead_val) {
                inv_count += 1;
                let inv = fld.inv(lead_val);
                out_row[0].1 = fld.one();
                for (_, coeff) in &mut out_row[1..] {
                    *coeff = fld.mul(*coeff, inv);
                }
                ops += (out_row.len() - 1) as u64;
            }

            let new_pidx = fwd_pivots.len() as u32;
            pivot_at_free[lead_fc as usize] = new_pidx;
            piv_rows_sparse.push(out_row);

            let orig_col = orig_col_of_free[lead_fc as usize] as usize;
            let is_prod = !input_lm[orig_col];
            let is_unit = is_prod && monos[col_order[orig_col].1 as usize].udeg == 0;
            if is_unit && unit_pidx.is_none() {
                unit_pidx = Some(new_pidx);
            }

            fwd_pivots.push(RawFwdPivot {
                pair_row_idx: p_row_idx,
                lead_fc,
                rref_children: Vec::new(),
                produced_basis_id: None,
                produced_basis_fcs: Vec::new(),
            });
            raw_pair_rows.push(RawPairRow {
                b_idx,
                cols: r_cols,
                triggered_reducers,
                triggered_fwd_pivots,
                produced_piv: Some(new_pidx),
            });

            if fwd_pivots.len() == n_free {
                break;
            }
        }

        for pr in &selected {
            pair_refcnt[pr.i] -= 1;
            pair_refcnt[pr.j] -= 1;
        }

        if unit_pidx.is_some() {
            raw_steps.push(RawStepTrace {
                w_deg: d,
                u_deg: step_max_udeg,
                n_cols,
                n_free,
                free_idx_of_col,
                orig_col_of_free,
                red_at_col,
                reducers,
                pair_rows: raw_pair_rows,
                fwd_pivots,
                unit_pidx,
            });
            return Ok(RawF4Trace {
                fld: param.fld,
                alpha_inv: param.alpha_inv,
                beta: param.beta,
                max_z_deg: param.max_z_deg,
                init_gens,
                basis_lens,
                steps: raw_steps,
                refutation_w_deg: max_w_deg_reached,
                refutation_u_deg: max_u_deg_reached,
                total_macaulay_rows,
                total_pair_rows,
                total_syzygy_rows,
                total_red_rows,
                learn_field_ops: ops,
                learn_inv_count: inv_count,
                learn_ms: t0.elapsed().as_secs_f64() * 1e3,
            });
        }

        let n_piv = fwd_pivots.len();
        let mut order: Vec<u32> = (0..n_piv as u32).collect();
        order.sort_unstable_by_key(|&pidx| fwd_pivots[pidx as usize].lead_fc);

        let mut is_prod_vec = vec![false; n_piv];
        let mut any_prod = false;
        for pidx in 0..n_piv {
            let oc = orig_col_of_free[fwd_pivots[pidx].lead_fc as usize] as usize;
            if !input_lm[oc] {
                is_prod_vec[pidx] = true;
                any_prod = true;
            }
        }

        if any_prod {
            let mut needed = is_prod_vec.clone();
            for &pidx_u32 in &order {
                let pidx = pidx_u32 as usize;
                if !needed[pidx] {
                    continue;
                }
                for &(fc, _) in &piv_rows_sparse[pidx][1..] {
                    let p2 = pivot_at_free[fc as usize];
                    if p2 != CONE_NONE {
                        needed[p2 as usize] = true;
                    }
                }
            }

            let mut rref_rows: Vec<Vec<(u32, F::Elem)>> = vec![Vec::new(); n_piv];
            for &pidx_u32 in order.iter().rev() {
                let pidx = pidx_u32 as usize;
                if !needed[pidx] {
                    continue;
                }
                rref_acc.prepare(n_free, fld);
                let mut rref_children = Vec::new();
                for &(fc, v) in &piv_rows_sparse[pidx][1..] {
                    let p2 = pivot_at_free[fc as usize];
                    if p2 == CONE_NONE {
                        rref_acc.add_single(fc as usize, v, fld);
                    } else {
                        rref_children.push(p2);
                        let r2_tail = &rref_rows[p2 as usize][1..];
                        rref_acc.add_mul_slice(fld.neg(v), r2_tail, fld);
                        ops += r2_tail.len() as u64;
                    }
                }
                let lead_fc = fwd_pivots[pidx].lead_fc;
                let mut out = vec![(lead_fc, fld.one())];
                let mut idx1 = ((lead_fc as usize) + 1) >> 12;
                while let Some((fc, f)) = rref_acc.next_and_clear(&mut idx1, fld) {
                    if !fld.is_zero(f) {
                        out.push((fc as u32, f));
                    }
                }
                fwd_pivots[pidx].rref_children = rref_children;
                rref_rows[pidx] = out;
            }

            for &pidx_u32 in &order {
                let pidx = pidx_u32 as usize;
                if !is_prod_vec[pidx] {
                    continue;
                }
                let rrow = &rref_rows[pidx];
                let poly_monos: Vec<Mono72W> = rrow
                    .iter()
                    .map(|&(fc, _)| {
                        let oc = orig_col_of_free[fc as usize] as usize;
                        monos[col_order[oc].1 as usize]
                    })
                    .collect();
                let poly_coeffs: Vec<F::Elem> = rrow.iter().map(|&(_, v)| v).collect();
                let fcs: Vec<u32> = rrow.iter().map(|&(fc, _)| fc).collect();
                let b_new = insert_basis(
                    &poly_monos,
                    poly_coeffs,
                    &mut basis_polys,
                    &mut basis_coeffs,
                    &mut basis_lens,
                    &mut lms,
                    &mut lm_supps,
                    &mut alive,
                    &mut pair_refcnt,
                    &mut pairs,
                    &mut next_seq,
                    &mut pairs_dirty,
                )
                .map_err(|e| (e, ops))?;
                fwd_pivots[pidx].produced_basis_id = Some(b_new);
                fwd_pivots[pidx].produced_basis_fcs = fcs;
            }
        }

        raw_steps.push(RawStepTrace {
            w_deg: d,
            u_deg: step_max_udeg,
            n_cols,
            n_free,
            free_idx_of_col,
            orig_col_of_free,
            red_at_col,
            reducers,
            pair_rows: raw_pair_rows,
            fwd_pivots,
            unit_pidx: None,
        });
    }

    Err((LearnFailure::TargetWasSatOrNoUnit, ops))
}

#[derive(Clone, Copy)]
struct DualConeField<F: ConeField> {
    inner: F,
}

impl<F: ConeField> ConeField for DualConeField<F> {
    type Elem = (F::Elem, F::Elem);

    #[inline(always)]
    fn zero(&self) -> Self::Elem {
        (self.inner.zero(), self.inner.zero())
    }
    #[inline(always)]
    fn one(&self) -> Self::Elem {
        (self.inner.one(), self.inner.one())
    }
    #[inline(always)]
    fn from_u64(&self, v: u64) -> Self::Elem {
        let e = self.inner.from_u64(v);
        (e, e)
    }
    #[inline(always)]
    fn is_zero(&self, a: Self::Elem) -> bool {
        self.inner.is_zero(a.0) && self.inner.is_zero(a.1)
    }
    #[inline(always)]
    fn is_one(&self, a: Self::Elem) -> bool {
        self.inner.is_one(a.0) && self.inner.is_one(a.1)
    }
    #[inline(always)]
    fn is_invertible(&self, a: Self::Elem) -> bool {
        self.inner.is_invertible(a.0) && self.inner.is_invertible(a.1)
    }
    #[inline(always)]
    fn add(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem {
        (self.inner.add(a.0, b.0), self.inner.add(a.1, b.1))
    }
    #[inline(always)]
    fn sub(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem {
        (self.inner.sub(a.0, b.0), self.inner.sub(a.1, b.1))
    }
    #[inline(always)]
    fn neg(&self, a: Self::Elem) -> Self::Elem {
        (self.inner.neg(a.0), self.inner.neg(a.1))
    }
    #[inline(always)]
    fn mul(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem {
        (self.inner.mul(a.0, b.0), self.inner.mul(a.1, b.1))
    }
    #[inline(always)]
    fn inv(&self, a: Self::Elem) -> Self::Elem {
        (self.inner.inv(a.0), self.inner.inv(a.1))
    }
}

/// Two-point Stage-0 trace learner over `F x F`, bounding accidental small-prime RREF zeroing by `O(1/p^2)`.
pub fn learn_raw_f4_trace_2pt_with_ops<F: ConeField>(
    param: &ParametricSystem<F>,
    r0_x: F::Elem,
    r0_y: F::Elem,
    r1_x: F::Elem,
    r1_y: F::Elem,
    cfg: &WF4Config,
) -> Result<RawF4Trace<F>, (LearnFailure, u64)> {
    let diag = |c: F::Elem| -> (F::Elem, F::Elem) { (c, c) };
    let dual_param: ParametricSystem<DualConeField<F>> = ParametricSystem {
        fld: DualConeField { inner: param.fld },
        curve_a: diag(param.curve_a),
        curve_b: diag(param.curve_b),
        alpha: diag(param.alpha),
        alpha_inv: diag(param.alpha_inv),
        beta: diag(param.beta),
        c_top: diag(param.c_top),
        w_cubic: [
            diag(param.w_cubic[0]),
            diag(param.w_cubic[1]),
            diag(param.w_cubic[2]),
            diag(param.w_cubic[3]),
        ],
        m: param.m,
        t: param.t,
        formulation: param.formulation,
        n_vars: param.n_vars,
        var_names: param.var_names.clone(),
        var_roles: param.var_roles.clone(),
        weights: param.weights.clone(),
        c_var_indices: param.c_var_indices.clone(),
        bal_z0_indices: param.bal_z0_indices.clone(),
        eqs: param.eqs.iter().map(|f| f.map_coeffs(diag)).collect(),
        max_z_deg: param.max_z_deg,
    };

    let raw_dual = learn_raw_f4_trace_with_ops(&dual_param, (r0_x, r1_x), (r0_y, r1_y), cfg)
        .map_err(|(e, ops)| (e, 2 * ops))?;

    let proj0 = |c: (F::Elem, F::Elem)| -> F::Elem { c.0 };
    let init_gens = raw_dual
        .init_gens
        .into_iter()
        .map(|ig| RawInitGen {
            basis_id: ig.basis_id,
            lead_is_const_one: ig.lead_is_const_one,
            lead_param: ig.lead_param.map_coeffs(proj0),
            tail_params: ig
                .tail_params
                .into_iter()
                .map(|pp| pp.map_coeffs(proj0))
                .collect(),
        })
        .collect();

    Ok(RawF4Trace {
        fld: param.fld,
        alpha_inv: param.alpha_inv,
        beta: param.beta,
        max_z_deg: param.max_z_deg,
        init_gens,
        basis_lens: raw_dual.basis_lens,
        steps: raw_dual.steps,
        refutation_w_deg: raw_dual.refutation_w_deg,
        refutation_u_deg: raw_dual.refutation_u_deg,
        total_macaulay_rows: raw_dual.total_macaulay_rows,
        total_pair_rows: raw_dual.total_pair_rows,
        total_syzygy_rows: raw_dual.total_syzygy_rows,
        total_red_rows: raw_dual.total_red_rows,
        learn_field_ops: 2 * raw_dual.learn_field_ops,
        learn_inv_count: 2 * raw_dual.learn_inv_count,
        learn_ms: raw_dual.learn_ms,
    })
}

pub fn learn_raw_f4_trace_2pt<F: ConeField>(
    param: &ParametricSystem<F>,
    r0_x: F::Elem,
    r0_y: F::Elem,
    r1_x: F::Elem,
    r1_y: F::Elem,
    cfg: &WF4Config,
) -> Result<RawF4Trace<F>, LearnFailure> {
    learn_raw_f4_trace_2pt_with_ops(param, r0_x, r0_y, r1_x, r1_y, cfg).map_err(|(e, _)| e)
}

/// Compiles a recorded [`RawF4Trace`] into either a backward-pruned [`MinimalConeSLP`]
/// (`minimal_cone == true`) or full-trace replay bytecode (`minimal_cone == false`).
pub fn compile_slp_from_raw<F: ConeField>(
    raw: &RawF4Trace<F>,
    minimal_cone: bool,
) -> MinimalConeSLP<F> {
    let n_steps = raw.steps.len();
    assert!(n_steps >= 1);
    let n_total_basis = raw.basis_lens.len();

    let mut active_basis = vec![!minimal_cone; n_total_basis];
    let mut step_active = vec![false; n_steps];
    let mut step_active_pairs: Vec<Vec<bool>> = raw
        .steps
        .iter()
        .map(|st| vec![false; st.pair_rows.len()])
        .collect();
    let mut step_active_pivs: Vec<Vec<bool>> = raw
        .steps
        .iter()
        .map(|st| vec![false; st.fwd_pivots.len()])
        .collect();
    let mut step_rref_pivs: Vec<Vec<bool>> = raw
        .steps
        .iter()
        .map(|st| vec![false; st.fwd_pivots.len()])
        .collect();
    let mut step_active_reds: Vec<Vec<bool>> = raw
        .steps
        .iter()
        .map(|st| vec![false; st.reducers.len()])
        .collect();

    if minimal_cone {
        for s in (0..n_steps).rev() {
            let st = &raw.steps[s];
            let n_piv = st.fwd_pivots.len();
            if s == n_steps - 1 {
                let u_piv = st.unit_pidx.expect("terminal step must have unit_pidx") as usize;
                step_active_pivs[s][u_piv] = true;
                step_active[s] = true;
            } else {
                let mut any_needed_basis = false;
                for (pidx, fpiv) in st.fwd_pivots.iter().enumerate() {
                    if let Some(b_id) = fpiv.produced_basis_id {
                        if active_basis[b_id] {
                            step_rref_pivs[s][pidx] = true;
                            any_needed_basis = true;
                        }
                    }
                }
                if !any_needed_basis {
                    continue;
                }
                step_active[s] = true;

                let mut order: Vec<usize> = (0..n_piv).collect();
                order.sort_unstable_by_key(|&pidx| st.fwd_pivots[pidx].lead_fc);
                for &pidx in &order {
                    if step_rref_pivs[s][pidx] {
                        for &child in &st.fwd_pivots[pidx].rref_children {
                            step_rref_pivs[s][child as usize] = true;
                        }
                    }
                }
                for pidx in 0..n_piv {
                    if step_rref_pivs[s][pidx] {
                        step_active_pivs[s][pidx] = true;
                    }
                }
            }

            for pidx in (0..n_piv).rev() {
                if step_active_pivs[s][pidx] {
                    let pr_idx = st.fwd_pivots[pidx].pair_row_idx;
                    step_active_pairs[s][pr_idx] = true;
                    for &dep_piv in &st.pair_rows[pr_idx].triggered_fwd_pivots {
                        step_active_pivs[s][dep_piv as usize] = true;
                    }
                }
            }

            for (pr_idx, pr) in st.pair_rows.iter().enumerate() {
                if step_active_pairs[s][pr_idx] {
                    active_basis[pr.b_idx] = true;
                    for &r_idx in &pr.triggered_reducers {
                        step_active_reds[s][r_idx as usize] = true;
                    }
                }
            }
            for (r_idx, red) in st.reducers.iter().enumerate() {
                if step_active_reds[s][r_idx] {
                    active_basis[red.b_idx] = true;
                }
            }
        }
    } else {
        for s in 0..n_steps {
            let st = &raw.steps[s];
            step_active[s] = true;
            step_active_reds[s].fill(true);
            if s == n_steps - 1 {
                let u_piv = st.unit_pidx.unwrap() as usize;
                let max_pr = st.fwd_pivots[u_piv].pair_row_idx;
                for pr_idx in 0..=max_pr {
                    step_active_pairs[s][pr_idx] = true;
                    if let Some(pidx) = st.pair_rows[pr_idx].produced_piv {
                        if (pidx as usize) <= u_piv {
                            step_active_pivs[s][pidx as usize] = true;
                        }
                    }
                }
            } else {
                step_active_pairs[s].fill(true);
                step_active_pivs[s].fill(true);
                let mut order: Vec<usize> = (0..st.fwd_pivots.len()).collect();
                order.sort_unstable_by_key(|&pidx| st.fwd_pivots[pidx].lead_fc);
                for (pidx, fpiv) in st.fwd_pivots.iter().enumerate() {
                    if fpiv.produced_basis_id.is_some() {
                        step_rref_pivs[s][pidx] = true;
                    }
                }
                for &pidx in &order {
                    if step_rref_pivs[s][pidx] {
                        for &child in &st.fwd_pivots[pidx].rref_children {
                            step_rref_pivs[s][child as usize] = true;
                        }
                    }
                }
            }
        }
    }

    let mut compiled_basis_of_raw = vec![CONE_NONE; n_total_basis];
    let mut basis_offsets: Vec<(u32, u32)> = Vec::new();
    let mut total_basis_val_slots = 0usize;
    for (b_id, &is_act) in active_basis.iter().enumerate() {
        if is_act {
            let cb = basis_offsets.len() as u32;
            compiled_basis_of_raw[b_id] = cb;
            let len = raw.basis_lens[b_id];
            basis_offsets.push((total_basis_val_slots as u32, len as u32));
            total_basis_val_slots += len;
        }
    }

    let mut compiled_init_gens = Vec::new();
    for ig in &raw.init_gens {
        let cb = compiled_basis_of_raw[ig.basis_id];
        if cb == CONE_NONE {
            continue;
        }
        let (val_offset, len) = basis_offsets[cb as usize];
        let lead_eval = if ig.lead_is_const_one {
            None
        } else {
            Some(ig.lead_param.clone())
        };
        let tail_evals: Vec<ParamEvalKind<F::Elem>> = ig
            .tail_params
            .iter()
            .map(|pp| match pp.as_const(&raw.fld) {
                Some(c) => ParamEvalKind::Const(c),
                None => ParamEvalKind::Dynamic(pp.clone()),
            })
            .collect();
        compiled_init_gens.push(CompiledInitGen {
            compiled_basis_id: cb,
            val_offset,
            len,
            lead_eval,
            tail_evals,
        });
    }

    let mut compiled_steps = Vec::new();
    let mut active_pair_rows_total = 0usize;
    let mut active_red_rows_total = 0usize;
    let mut max_step_cols_active = 0usize;
    let mut max_step_free = 0usize;
    let mut max_step_pivots = 0usize;

    for s in 0..n_steps {
        if !step_active[s] {
            continue;
        }
        let st = &raw.steps[s];
        let mut col_touched = vec![false; st.n_cols];
        for (pr_idx, pr) in st.pair_rows.iter().enumerate() {
            if step_active_pairs[s][pr_idx] {
                for &c in &pr.cols {
                    col_touched[c as usize] = true;
                }
            }
        }
        for (r_idx, red) in st.reducers.iter().enumerate() {
            if step_active_reds[s][r_idx] {
                for &c in &red.cols {
                    col_touched[c as usize] = true;
                }
            }
        }
        for (pidx, fpiv) in st.fwd_pivots.iter().enumerate() {
            if step_active_pivs[s][pidx] {
                col_touched[st.orig_col_of_free[fpiv.lead_fc as usize] as usize] = true;
                if let Some(b_id) = fpiv.produced_basis_id {
                    if active_basis[b_id] {
                        for &fc in &fpiv.produced_basis_fcs {
                            col_touched[st.orig_col_of_free[fc as usize] as usize] = true;
                        }
                    }
                }
            }
        }
        if s == n_steps - 1 {
            let u_piv = st.unit_pidx.unwrap() as usize;
            let u_fc = st.fwd_pivots[u_piv].lead_fc as usize;
            col_touched[st.orig_col_of_free[u_fc] as usize] = true;
        }

        let mut new_col_of_orig = vec![CONE_NONE; st.n_cols];
        let mut active_orig_cols = Vec::new();
        for (orig_c, &touched) in col_touched.iter().enumerate() {
            if touched {
                new_col_of_orig[orig_c] = active_orig_cols.len() as u32;
                active_orig_cols.push(orig_c as u32);
            }
        }
        let new_n_cols = active_orig_cols.len();

        let mut new_red_of_orig = vec![CONE_NONE; st.reducers.len()];
        let mut compiled_reducers = Vec::new();
        let mut red_tail_cols = Vec::new();
        for (r_idx, red) in st.reducers.iter().enumerate() {
            if step_active_reds[s][r_idx] {
                let nr = compiled_reducers.len() as u32;
                new_red_of_orig[r_idx] = nr;
                let cb = compiled_basis_of_raw[red.b_idx];
                let t_start = red_tail_cols.len() as u32;
                for &oc in &red.cols[1..] {
                    red_tail_cols.push(new_col_of_orig[oc as usize]);
                }
                let t_len = (red.cols.len() - 1) as u32;
                compiled_reducers.push((cb, t_start, t_len));
            }
        }

        let mut col_dispatch = vec![0u32; new_n_cols];
        let mut new_fc_of_orig_fc = vec![CONE_NONE; st.n_free];
        let mut new_n_free = 0usize;
        for (new_c, &orig_c_u32) in active_orig_cols.iter().enumerate() {
            let orig_c = orig_c_u32 as usize;
            let orig_r = st.red_at_col[orig_c];
            if orig_r == CONE_NONE {
                let orig_fc = st.free_idx_of_col[orig_c] as usize;
                let nfc = new_n_free as u32;
                new_n_free += 1;
                new_fc_of_orig_fc[orig_fc] = nfc;
                col_dispatch[new_c] = TAG_FREE_BIT | nfc;
            } else {
                let nr = new_red_of_orig[orig_r as usize];
                col_dispatch[new_c] = if nr != CONE_NONE { nr } else { TAG_GUARD_ZERO };
            }
        }

        let mut new_piv_of_orig = vec![CONE_NONE; st.fwd_pivots.len()];
        let mut n_active_pivots = 0usize;
        for pidx in 0..st.fwd_pivots.len() {
            if step_active_pivs[s][pidx] {
                new_piv_of_orig[pidx] = n_active_pivots as u32;
                n_active_pivots += 1;
            }
        }

        let mut compiled_pairs = Vec::new();
        let mut pair_cols = Vec::new();
        for (pr_idx, pr) in st.pair_rows.iter().enumerate() {
            if !step_active_pairs[s][pr_idx] {
                continue;
            }
            let cb = compiled_basis_of_raw[pr.b_idx];
            let c_start = pair_cols.len() as u32;
            for &oc in &pr.cols {
                pair_cols.push(new_col_of_orig[oc as usize]);
            }
            let c_len = pr.cols.len() as u32;

            let (expected_lead_fc, produced_piv_id, is_terminal_unit) =
                if let Some(orig_piv_u32) = pr.produced_piv {
                    let orig_piv = orig_piv_u32 as usize;
                    let npiv = new_piv_of_orig[orig_piv];
                    let fpiv = &st.fwd_pivots[orig_piv];
                    let nfc = new_fc_of_orig_fc[fpiv.lead_fc as usize];
                    let is_term = s == n_steps - 1 && st.unit_pidx == Some(orig_piv_u32);
                    (nfc, npiv, is_term)
                } else {
                    (CONE_NONE, CONE_NONE, false)
                };

            compiled_pairs.push(CompiledPairOp {
                compiled_basis_id: cb,
                col_start: c_start,
                col_len: c_len,
                expected_lead_fc,
                produced_piv_id,
                is_terminal_unit,
            });
            if is_terminal_unit {
                break;
            }
        }

        let mut rref_list: Vec<(u32, u32)> = Vec::new();
        for (pidx, fpiv) in st.fwd_pivots.iter().enumerate() {
            if step_rref_pivs[s][pidx] {
                rref_list.push((
                    new_fc_of_orig_fc[fpiv.lead_fc as usize],
                    new_piv_of_orig[pidx],
                ));
            }
        }
        rref_list.sort_unstable_by_key(|a| std::cmp::Reverse(a.0));
        let rref_schedule: Vec<u32> = rref_list.into_iter().map(|(_, npiv)| npiv).collect();

        let mut basis_extracts = Vec::new();
        for (pidx, fpiv) in st.fwd_pivots.iter().enumerate() {
            if let Some(b_id) = fpiv.produced_basis_id {
                let cb = compiled_basis_of_raw[b_id];
                if cb != CONE_NONE {
                    let npiv = new_piv_of_orig[pidx];
                    let (val_offset, len) = basis_offsets[cb as usize];
                    let mut fc_to_slot = Vec::with_capacity(fpiv.produced_basis_fcs.len() - 1);
                    for (slot_idx, &orig_fc) in fpiv.produced_basis_fcs.iter().enumerate().skip(1) {
                        fc_to_slot.push((new_fc_of_orig_fc[orig_fc as usize], slot_idx as u32));
                    }
                    basis_extracts.push(CompiledBasisExtract {
                        piv_id: npiv,
                        compiled_basis_id: cb,
                        val_offset,
                        len,
                        fc_to_slot,
                    });
                }
            }
        }

        active_pair_rows_total += compiled_pairs.len();
        active_red_rows_total += compiled_reducers.len();
        max_step_cols_active = max_step_cols_active.max(new_n_cols);
        max_step_free = max_step_free.max(new_n_free);
        max_step_pivots = max_step_pivots.max(n_active_pivots);

        compiled_steps.push(CompiledStep {
            w_deg: st.w_deg,
            u_deg: st.u_deg,
            n_cols: new_n_cols,
            n_free: new_n_free,
            col_dispatch,
            reducers: compiled_reducers,
            red_tail_cols,
            pairs: compiled_pairs,
            pair_cols,
            n_active_pivots,
            rref_schedule,
            basis_extracts,
        });
    }

    let active_cone_rows = active_pair_rows_total + active_red_rows_total;
    let cone_row_prune_pct = if raw.total_macaulay_rows > 0 {
        ((1.0 - (active_cone_rows as f64) / (raw.total_macaulay_rows as f64)) * 10_000.0).round()
            / 100.0
    } else {
        0.0
    };

    let stats = ConeCompileStats {
        is_minimal_cone: minimal_cone,
        refutation_w_deg: raw.refutation_w_deg,
        refutation_u_deg: raw.refutation_u_deg,
        total_steps: n_steps,
        active_steps: compiled_steps.len(),
        total_macaulay_rows: raw.total_macaulay_rows,
        active_cone_rows,
        cone_row_prune_pct,
        pruned_syzygy_rows: if minimal_cone {
            raw.total_syzygy_rows
        } else {
            0
        },
        learn_field_ops: raw.learn_field_ops,
        learn_ms: raw.learn_ms,
    };

    MinimalConeSLP {
        fld: raw.fld,
        alpha_inv: raw.alpha_inv,
        beta: raw.beta,
        max_z_deg: raw.max_z_deg,
        total_basis_val_slots,
        basis_offsets,
        init_gens: compiled_init_gens,
        steps: compiled_steps,
        max_step_cols: max_step_cols_active,
        max_step_free,
        max_step_pivots,
        stats,
    }
}

pub fn compile_minimal_refutation_cone<F: ConeField>(raw: &RawF4Trace<F>) -> MinimalConeSLP<F> {
    compile_slp_from_raw(raw, true)
}

pub fn compile_full_trace_slp<F: ConeField>(raw: &RawF4Trace<F>) -> MinimalConeSLP<F> {
    compile_slp_from_raw(raw, false)
}

/// Evaluates [`MinimalConeSLP`] at target `(x_r, y_r)` with runtime guards on pruned reducers
/// (`TAG_GUARD_ZERO`), left free columns, pivot denominators, and RREF staircase slots (`0` false negatives).
pub fn replay_compiled_slp<F: ConeField>(
    slp: &MinimalConeSLP<F>,
    ws: &mut ConeReplayWorkspace<F>,
    x_r: F::Elem,
    y_r: F::Elem,
) -> (ReplayVerdict<F::Elem>, ReplayCost) {
    let fld = &slp.fld;
    let mut cost = ReplayCost::default();

    cost.input_eval_ops += 1;
    let zr = fld.mul(fld.sub(x_r, slp.beta), slp.alpha_inv);
    ws.z_pows[0] = fld.one();
    for d in 1..=slp.max_z_deg {
        cost.input_eval_ops += 1;
        ws.z_pows[d] = fld.mul(ws.z_pows[d - 1], zr);
    }

    for ig in &slp.init_gens {
        let base = ig.val_offset as usize;
        let inv_lead = if let Some(ref lpp) = ig.lead_eval {
            let lv = lpp.eval_with_zpows(&ws.z_pows, y_r, fld, &mut cost.input_eval_ops);
            if fld.is_zero(lv) {
                return (
                    ReplayVerdict::NeedsFallback(FallbackReason::ZeroInitLead),
                    cost,
                );
            }
            if fld.is_one(lv) {
                None
            } else {
                cost.inv_count += 1;
                Some(fld.inv(lv))
            }
        } else {
            None
        };

        ws.basis_vals[base] = fld.one();
        for (i, kind) in ig.tail_evals.iter().enumerate() {
            let mut tv = match kind {
                ParamEvalKind::Const(c) => *c,
                ParamEvalKind::Dynamic(pp) => {
                    pp.eval_with_zpows(&ws.z_pows, y_r, fld, &mut cost.input_eval_ops)
                }
            };
            if let Some(inv) = inv_lead {
                if !fld.is_zero(tv) {
                    cost.elim_muladds += 1;
                    tv = fld.mul(tv, inv);
                }
            }
            ws.basis_vals[base + 1 + i] = tv;
        }
    }

    for st in &slp.steps {
        ws.pivot_at_free[..st.n_free].fill(CONE_NONE);
        ws.piv_entries.clear();

        for p_op in &st.pairs {
            let (b_off, b_len) = slp.basis_offsets[p_op.compiled_basis_id as usize];
            let r_cols = &st.pair_cols
                [(p_op.col_start as usize)..(p_op.col_start as usize + p_op.col_len as usize)];
            let r_coeffs = &ws.basis_vals[(b_off as usize)..(b_off as usize + b_len as usize)];

            ws.col_acc.prepare(st.n_cols, fld);
            ws.free_acc.prepare(st.n_free, fld);
            for (&c, &v) in r_cols.iter().zip(r_coeffs) {
                ws.col_acc.set_nonzero(c as usize, v, fld);
            }

            let mut cur_idx1 = (r_cols[0] as usize) >> 12;
            while let Some((c, f)) = ws.col_acc.next_and_clear(&mut cur_idx1, fld) {
                if fld.is_zero(f) {
                    continue;
                }
                let tag = st.col_dispatch[c];
                if (tag & TAG_FREE_BIT) != 0 {
                    ws.free_acc
                        .set_nonzero((tag & !TAG_FREE_BIT) as usize, f, fld);
                } else if tag == TAG_GUARD_ZERO {
                    ws.col_acc.clear_all(fld);
                    ws.free_acc.clear_all(fld);
                    return (
                        ReplayVerdict::NeedsFallback(FallbackReason::PrunedReducerNonzero),
                        cost,
                    );
                } else {
                    let (rb_cb, t_start, t_len) = st.reducers[tag as usize];
                    let (rb_off, _) = slp.basis_offsets[rb_cb as usize];
                    let red_cols =
                        &st.red_tail_cols[(t_start as usize)..(t_start as usize + t_len as usize)];
                    let red_coeffs = &ws.basis_vals
                        [(rb_off as usize + 1)..(rb_off as usize + 1 + t_len as usize)];
                    ws.col_acc
                        .add_mul_zip(fld.neg(f), red_cols, red_coeffs, fld);
                    cost.elim_muladds += t_len as u64;
                }
            }

            if p_op.expected_lead_fc == CONE_NONE {
                let mut f_idx1 = 0usize;
                while let Some((fc, f)) = ws.free_acc.next_and_clear(&mut f_idx1, fld) {
                    if fld.is_zero(f) {
                        continue;
                    }
                    let pidx = ws.pivot_at_free[fc];
                    if pidx != CONE_NONE {
                        let (ps, pe) = ws.piv_ranges[pidx as usize];
                        let piv_tail = &ws.piv_entries[(ps as usize + 1)..(pe as usize)];
                        ws.free_acc.add_mul_slice(fld.neg(f), piv_tail, fld);
                        cost.elim_muladds += piv_tail.len() as u64;
                    } else {
                        ws.free_acc.clear_all(fld);
                        return (
                            ReplayVerdict::NeedsFallback(FallbackReason::SyzygyRowNonzero),
                            cost,
                        );
                    }
                }
                continue;
            }

            let exp_fc = p_op.expected_lead_fc as usize;
            let mut f_idx1 = 0usize;
            let mut lead_val_opt: Option<F::Elem> = None;
            while let Some((fc, f)) = ws.free_acc.next_and_clear(&mut f_idx1, fld) {
                if fld.is_zero(f) {
                    continue;
                }
                if fc < exp_fc {
                    let pidx = ws.pivot_at_free[fc];
                    if pidx == CONE_NONE {
                        ws.free_acc.clear_all(fld);
                        return (
                            ReplayVerdict::NeedsFallback(FallbackReason::UnexpectedLeftNonzero),
                            cost,
                        );
                    }
                    let (ps, pe) = ws.piv_ranges[pidx as usize];
                    let piv_tail = &ws.piv_entries[(ps as usize + 1)..(pe as usize)];
                    ws.free_acc.add_mul_slice(fld.neg(f), piv_tail, fld);
                    cost.elim_muladds += piv_tail.len() as u64;
                } else if fc == exp_fc {
                    lead_val_opt = Some(f);
                    break;
                } else {
                    ws.free_acc.clear_all(fld);
                    return (
                        ReplayVerdict::NeedsFallback(FallbackReason::ZeroPivot),
                        cost,
                    );
                }
            }

            let Some(lead_val) = lead_val_opt else {
                return (
                    ReplayVerdict::NeedsFallback(FallbackReason::ZeroPivot),
                    cost,
                );
            };

            if p_op.is_terminal_unit {
                while let Some((_, f_after)) = ws.free_acc.next_and_clear(&mut f_idx1, fld) {
                    if !fld.is_zero(f_after) {
                        ws.free_acc.clear_all(fld);
                        return (
                            ReplayVerdict::NeedsFallback(FallbackReason::TrailingNonzeroAfterUnit),
                            cost,
                        );
                    }
                }
                return (ReplayVerdict::CertifiedUnsat { unit_val: lead_val }, cost);
            }

            let ps = ws.piv_entries.len() as u32;
            ws.piv_entries.push((exp_fc as u32, fld.one()));
            if fld.is_one(lead_val) {
                while let Some((fc_t, f_t)) = ws.free_acc.next_and_clear(&mut f_idx1, fld) {
                    if !fld.is_zero(f_t) {
                        ws.piv_entries.push((fc_t as u32, f_t));
                    }
                }
            } else {
                cost.inv_count += 1;
                let inv = fld.inv(lead_val);
                while let Some((fc_t, f_t)) = ws.free_acc.next_and_clear(&mut f_idx1, fld) {
                    if !fld.is_zero(f_t) {
                        cost.elim_muladds += 1;
                        ws.piv_entries.push((fc_t as u32, fld.mul(f_t, inv)));
                    }
                }
            }
            let pe = ws.piv_entries.len() as u32;
            let pidx = p_op.produced_piv_id as usize;
            ws.piv_ranges[pidx] = (ps, pe);
            ws.pivot_at_free[exp_fc] = p_op.produced_piv_id;
        }

        if !st.basis_extracts.is_empty() {
            ws.rref_done[..st.n_active_pivots].fill(false);
            for &root_pidx_u32 in &st.rref_schedule {
                let root_pidx = root_pidx_u32 as usize;
                if ws.rref_done[root_pidx] {
                    continue;
                }
                ws.rref_stack.clear();
                ws.rref_stack.push(root_pidx);
                while let Some(&pidx) = ws.rref_stack.last() {
                    if ws.rref_done[pidx] {
                        ws.rref_stack.pop();
                        continue;
                    }
                    let (ps, pe) = ws.piv_ranges[pidx];
                    let mut pushed_child = false;
                    for i in (ps as usize + 1)..(pe as usize) {
                        let fc = ws.piv_entries[i].0 as usize;
                        let p2 = ws.pivot_at_free[fc];
                        if p2 != CONE_NONE && !ws.rref_done[p2 as usize] {
                            ws.rref_stack.push(p2 as usize);
                            pushed_child = true;
                        }
                    }
                    if pushed_child {
                        continue;
                    }
                    let lead_fc = ws.piv_entries[ps as usize].0;
                    ws.rref_acc.prepare(st.n_free, fld);
                    for i in (ps as usize + 1)..(pe as usize) {
                        let (fc, v) = ws.piv_entries[i];
                        let p2 = ws.pivot_at_free[fc as usize];
                        if p2 == CONE_NONE {
                            ws.rref_acc.add_single(fc as usize, v, fld);
                        } else {
                            let r2_tail = &ws.rref_rows[p2 as usize][1..];
                            ws.rref_acc.add_mul_slice(fld.neg(v), r2_tail, fld);
                            cost.elim_muladds += r2_tail.len() as u64;
                        }
                    }
                    let out = &mut ws.rref_rows[pidx];
                    out.clear();
                    out.push((lead_fc, fld.one()));
                    let mut idx1 = ((lead_fc as usize) + 1) >> 12;
                    while let Some((fc, f)) = ws.rref_acc.next_and_clear(&mut idx1, fld) {
                        if !fld.is_zero(f) {
                            out.push((fc as u32, f));
                        }
                    }
                    ws.rref_done[pidx] = true;
                    ws.rref_stack.pop();
                }
            }

            for ext in &st.basis_extracts {
                let base = ext.val_offset as usize;
                let len = ext.len as usize;
                ws.basis_vals[base..(base + len)].fill(fld.zero());
                ws.basis_vals[base] = fld.one();
                for &(nfc, slot) in &ext.fc_to_slot {
                    ws.fc_slot_lookup[nfc as usize] = slot;
                }
                let rrow = &ws.rref_rows[ext.piv_id as usize];
                let mut unexpected = false;
                for &(fc, val) in &rrow[1..] {
                    let slot = ws.fc_slot_lookup[fc as usize];
                    if slot == CONE_NONE {
                        unexpected = true;
                        break;
                    }
                    ws.basis_vals[base + (slot as usize)] = val;
                }
                for &(nfc, _) in &ext.fc_to_slot {
                    ws.fc_slot_lookup[nfc as usize] = CONE_NONE;
                }
                if unexpected {
                    return (
                        ReplayVerdict::NeedsFallback(FallbackReason::UnexpectedRrefSupport),
                        cost,
                    );
                }
            }
        }
    }

    (
        ReplayVerdict::NeedsFallback(FallbackReason::ZeroPivot),
        cost,
    )
}

// ── Degree-(D-1) Early-Abort Degree-CDF Auditor (`Contrarian Note E.4`) ──

/// Empirical degree-CDF report auditing whether stopping F4 at degree `<= D_max - 1` can refute UNSAT targets.
#[derive(Clone, Debug)]
pub struct EarlyAbortAuditReport {
    pub formulation: FormulationKind,
    pub m: usize,
    pub t: usize,
    pub unsat_confirmed: usize,
    pub sat_confirmed: usize,
    pub d_max_weighted: u32,
    pub d_max_unweighted: u32,
    pub unsat_wdeg_hist: BTreeMap<u32, usize>,
    pub unsat_udeg_hist: BTreeMap<u32, usize>,
    pub sat_completion_wdeg_hist: BTreeMap<u32, usize>,
    pub early_abort_frac_d_minus_1: f64,
    pub early_abort_frac_u_d_minus_1: f64,
}

/// Audits the UNSAT refutation degree CDF vs planted SAT Gröbner completion degree CDF.
pub fn audit_early_abort_degree_cdf(
    curve: &CurveFp,
    gen_g: AffinePt,
    tower: &DicksonT2Tower,
    m: usize,
    formulation: FormulationKind,
    n_unsat_target: usize,
    n_sat_target: usize,
    seed: u64,
) -> Result<EarlyAbortAuditReport, String> {
    let param = build_parametric_for_tower_fp64(curve, tower, m, formulation)?;
    let tmpl = PrecompiledWF4Template::from_param(&param);
    let mut wf4_ws = WF4Workspace::new();
    let mut z_pows = Vec::with_capacity(param.max_z_deg + 1);
    let mut inst_polys = Vec::with_capacity(param.eqs.len());
    let cfg = WF4Config::default();
    let (planted_pts, random_pts) = sample_planted_and_random_targets(
        curve,
        gen_g,
        tower,
        m,
        n_sat_target,
        n_unsat_target * 3 + 16,
        seed,
    );

    let mut sat_completion_wdeg_hist = BTreeMap::new();
    let mut sat_confirmed = 0usize;
    for pt in planted_pts {
        if pt.infinity || !curve.is_on_curve(pt) {
            return Err("target must be finite point on curve".into());
        }
        let _ = tmpl.instantiate_into(
            &param,
            pt.x % curve.p,
            pt.y % curve.p,
            &mut z_pows,
            &mut inst_polys,
        );
        let res = wf4_core_with_workspace(&inst_polys, &param.weights, curve.p, &cfg, &mut wf4_ws);
        assert!(
            !res.metrics.inconsistent && !res.metrics.timed_out && !res.metrics.capped,
            "planted SAT target unexpectedly refuted"
        );
        *sat_completion_wdeg_hist
            .entry(res.metrics.degree_reached_weighted)
            .or_insert(0) += 1;
        sat_confirmed += 1;
    }

    let mut unsat_wdeg_hist = BTreeMap::new();
    let mut unsat_udeg_hist = BTreeMap::new();
    let mut unsat_confirmed = 0usize;
    for pt in random_pts {
        if unsat_confirmed >= n_unsat_target {
            break;
        }
        if pt.infinity || !curve.is_on_curve(pt) {
            return Err("target must be finite point on curve".into());
        }
        let _ = tmpl.instantiate_into(
            &param,
            pt.x % curve.p,
            pt.y % curve.p,
            &mut z_pows,
            &mut inst_polys,
        );
        let res = wf4_core_with_workspace(&inst_polys, &param.weights, curve.p, &cfg, &mut wf4_ws);
        if res.metrics.inconsistent {
            let wd = res.metrics.refutation_step_w_deg.unwrap_or(0);
            let ud = res.metrics.refutation_step_u_deg.unwrap_or(0);
            *unsat_wdeg_hist.entry(wd).or_insert(0) += 1;
            *unsat_udeg_hist.entry(ud).or_insert(0) += 1;
            unsat_confirmed += 1;
        }
    }

    let d_max_weighted = unsat_wdeg_hist.keys().next_back().copied().unwrap_or(0);
    let d_max_unweighted = unsat_udeg_hist.keys().next_back().copied().unwrap_or(0);
    let below_w: usize = unsat_wdeg_hist
        .iter()
        .filter(|(&d, _)| d < d_max_weighted)
        .map(|(_, &c)| c)
        .sum();
    let below_u: usize = unsat_udeg_hist
        .iter()
        .filter(|(&d, _)| d < d_max_unweighted)
        .map(|(_, &c)| c)
        .sum();

    Ok(EarlyAbortAuditReport {
        formulation,
        m,
        t: tower.t,
        unsat_confirmed,
        sat_confirmed,
        d_max_weighted,
        d_max_unweighted,
        unsat_wdeg_hist,
        unsat_udeg_hist,
        sat_completion_wdeg_hist,
        early_abort_frac_d_minus_1: if unsat_confirmed > 0 {
            (below_w as f64) / (unsat_confirmed as f64)
        } else {
            0.0
        },
        early_abort_frac_u_d_minus_1: if unsat_confirmed > 0 {
            (below_u as f64) / (unsat_confirmed as f64)
        } else {
            0.0
        },
    })
}

// ── Paired Cold F4 vs Learn-Once Cone End-to-End Pure-IC Solver (`[x]G = Q`) ──

#[derive(Clone, Debug)]
pub struct PureIcPairedReceipt {
    pub solver_mode: &'static str,
    pub formulation: &'static str,
    pub p: u64,
    pub j_invariant: u64,
    pub order_n: u64,
    pub m: usize,
    pub t: usize,
    pub fb_canon_size: usize,
    pub fb_signed_size: usize,
    pub recovered_x: u64,
    pub verified_xg_eq_q: bool,
    pub stage0_learn_ops: u64,
    pub total_cone_rows: usize,
    pub active_cone_rows: usize,
    pub rel_queries: usize,
    pub rel_hits: usize,
    pub rel_cone_certified_unsat: usize,
    pub rel_fallbacks: usize,
    pub descent_queries: usize,
    pub descent_cone_certified_unsat: usize,
    pub descent_fallbacks: usize,
    pub wiedemann_ops: u64,
    pub total_cold_ops: u64,
    pub total_cold_ms: f64,
}

/// Pre-interned, `wdegrevlex`-pre-sorted [`WF4Poly`] template compiled once from [`ParametricSystem`],
/// avoiding per-query `BTreeMap` / `Vec<u16>` allocations while preserving exact field-op counts.
struct PrecompiledWF4Template {
    eqs: Vec<Vec<(Mono72W, ParamEvalKind<u64>)>>,
}

impl PrecompiledWF4Template {
    fn from_param(param: &ParametricSystem<Fp64Field>) -> Self {
        let aw = param.n_vars.div_ceil(4).max(1);
        let eqs = param
            .eqs
            .iter()
            .filter_map(|f| {
                let mut terms: Vec<(Mono72W, ParamEvalKind<u64>)> = f
                    .terms
                    .iter()
                    .filter(|(_, pp)| !pp.is_zero())
                    .map(|(e, pp)| {
                        let mono = Mono72W::from_exps(e, &param.weights);
                        let kind = if let Some(c) = pp.as_const(&param.fld) {
                            ParamEvalKind::Const(c)
                        } else {
                            ParamEvalKind::Dynamic(pp.clone())
                        };
                        (mono, kind)
                    })
                    .collect();
                if terms.is_empty() {
                    None
                } else {
                    terms.sort_unstable_by(|a, b| b.0.cmp_wgrevlex(&a.0, aw));
                    Some(terms)
                }
            })
            .collect();
        Self { eqs }
    }

    #[inline]
    fn instantiate_into(
        &self,
        param: &ParametricSystem<Fp64Field>,
        x_r: u64,
        y_r: u64,
        z_pows: &mut Vec<u64>,
        out_polys: &mut Vec<WF4Poly>,
    ) -> (u64, u64) {
        let fld = &param.fld;
        let fp = fld.barrett;
        let p = fp.p;
        let mut build_ops = 1u64;
        let zr = fld.mul(fld.sub(x_r, param.beta), param.alpha_inv);
        z_pows.clear();
        z_pows.reserve(param.max_z_deg + 1);
        z_pows.push(1);
        for d in 1..=param.max_z_deg {
            build_ops += 1;
            let nxt = fld.mul(z_pows[d - 1], zr);
            z_pows.push(nxt);
        }

        out_polys.clear();
        let mut init_ops = 0u64;
        let mut init_invs = 0u64;
        for eq_terms in &self.eqs {
            let mut out: WF4Poly = Vec::with_capacity(eq_terms.len());
            for (mono, kind) in eq_terms {
                let val = match kind {
                    ParamEvalKind::Const(c) => *c,
                    ParamEvalKind::Dynamic(pp) => {
                        pp.eval_with_zpows(z_pows, y_r, fld, &mut build_ops)
                    }
                };
                let v = (val % p) as u32;
                if v != 0 {
                    out.push((*mono, v));
                }
            }
            if !out.is_empty() {
                if out[0].1 != 1 {
                    init_invs += 1;
                    let inv = fp.inv(out[0].1 as u64);
                    out[0].1 = 1;
                    for (_, c) in &mut out[1..] {
                        *c = fp.mul(*c as u64, inv) as u32;
                        init_ops += 1;
                    }
                }
                out_polys.push(out);
            }
        }
        (build_ops + init_ops, init_invs)
    }
}

fn verify_and_extract_points_direct(
    param: &ParametricSystem<Fp64Field>,
    curve: &CurveFp,
    tower: &DicksonT2Tower,
    target: AffinePt,
    inst_polys: &[WF4Poly],
    sol: &[u64],
) -> Result<Vec<AffinePt>, &'static str> {
    if sol.len() != param.n_vars {
        return Err("solution length mismatch");
    }
    let p = curve.p;
    for f in inst_polys {
        if eval_wf4poly(f, sol, p) != 0 {
            return Err("generator non-zero at witness");
        }
    }

    if param.formulation == FormulationKind::DicksonT2BALRootSlopeQuad {
        let mut base_pts = Vec::with_capacity(param.m);
        for &z0_i in &param.bal_z0_indices {
            let zi = sol[z0_i] % p;
            if eval_dickson_2pow(zi, param.t, p) != tower.c_top {
                return Err("BAL root fails Dickson check");
            }
            let xi = addm(mulm(tower.alpha, zi, p), tower.beta, p);
            if tower.x_set.binary_search(&xi).is_err() {
                return Err("BAL abscissa not in x_set");
            }
            let pt = curve.lift_x(xi).ok_or("abscissa does not lift")?;
            base_pts.push(pt);
        }
        for mask in 0..(1u64 << param.m) {
            let mut acc = AffinePt::INFINITY;
            let mut signed = Vec::with_capacity(param.m);
            for (j, &bp) in base_pts.iter().enumerate() {
                let pt = if ((mask >> j) & 1) == 1 {
                    curve.neg(bp)
                } else {
                    bp
                };
                signed.push(pt);
                acc = curve.add(acc, pt);
            }
            if acc == target {
                signed.sort();
                return Ok(signed);
            }
        }
        return Err("BAL witness did not sum to target");
    }

    let c_vals: Vec<u64> = param.c_var_indices.iter().map(|&i| sol[i] % p).collect();
    let (a_poly, b_poly, m_poly) =
        reconstruct_abm_numerical(curve, tower.alpha, tower.beta, target, param.m, &c_vals);
    let mut dummy = 0u64;
    let distinct_z = m_poly.roots_fp_counted(&mut dummy);
    if distinct_z.len() != param.m {
        return Err("M_c(Z) did not split into m distinct F_p roots");
    }

    let mut pts = Vec::with_capacity(param.m);
    for &zi in &distinct_z {
        if eval_dickson_2pow(zi, param.t, p) != tower.c_top {
            return Err("root fails Dickson check");
        }
        let xi = addm(mulm(tower.alpha, zi, p), tower.beta, p);
        if tower.x_set.binary_search(&xi).is_err() {
            return Err("abscissa not in x_set");
        }
        let av = a_poly.eval(zi);
        let bv = b_poly.eval(zi);
        let yi = if bv != 0 {
            mulm(negm(av, p), invm(bv, p), p)
        } else if xi == target.x % p {
            target.y % p
        } else {
            return Err("degenerate pole cancellation");
        };
        let pt = AffinePt::new(xi, yi);
        if !curve.is_on_curve(pt) {
            return Err("extracted point not on curve");
        }
        pts.push(pt);
    }
    let mut acc = AffinePt::INFINITY;
    for &pt in &pts {
        acc = curve.add(acc, pt);
    }
    if acc != target {
        return Err("extracted points did not sum to target R");
    }
    pts.sort();
    Ok(pts)
}

#[allow(clippy::too_many_arguments)]
fn decompose_cold_precompiled(
    tmpl: &PrecompiledWF4Template,
    param: &ParametricSystem<Fp64Field>,
    curve: &CurveFp,
    tower: &DicksonT2Tower,
    pt: AffinePt,
    fb_sorted_by_x: &[(u64, usize, AffinePt)],
    cfg: &WF4Config,
    wf4_ws: &mut WF4Workspace,
    z_pows: &mut Vec<u64>,
    inst_polys: &mut Vec<WF4Poly>,
) -> (Option<Vec<(usize, u64)>>, u64) {
    if pt.infinity || !curve.is_on_curve(pt) {
        return (None, 0);
    }
    let (prep_ops, _) =
        tmpl.instantiate_into(param, pt.x % curve.p, pt.y % curve.p, z_pows, inst_polys);
    let res = wf4_core_with_workspace(inst_polys, &param.weights, curve.p, cfg, wf4_ws);
    let f4_ops = prep_ops + res.metrics.field_ops;
    if res.metrics.inconsistent || res.metrics.timed_out || res.metrics.capped {
        return (None, f4_ops);
    }
    let (_qd, sols) = extract_fp_solutions_from_wf4_polys_with_workspace(
        &res.basis,
        &param.weights,
        curve.p,
        wf4_ws,
    );
    let n = curve.order_n;
    for s in &sols {
        if let Ok(pts) = verify_and_extract_points_direct(param, curve, tower, pt, inst_polys, s) {
            let mut raw_row: Vec<(usize, u64)> = Vec::with_capacity(param.m);
            let mut valid = true;
            for wpt in pts {
                let Ok(pos) = fb_sorted_by_x.binary_search_by_key(&wpt.x, |&(x, _, _)| x) else {
                    valid = false;
                    break;
                };
                let (_, fb_idx, canon_pt) = fb_sorted_by_x[pos];
                let coeff = if wpt.y == canon_pt.y {
                    1u64
                } else if wpt.y == negm(canon_pt.y, curve.p) {
                    n - 1
                } else {
                    valid = false;
                    break;
                };
                raw_row.push((fb_idx, coeff));
            }
            if !valid {
                continue;
            }
            raw_row.sort_unstable_by_key(|&(idx, _)| idx);
            let mut sparse_row: Vec<(usize, u64)> = Vec::with_capacity(raw_row.len());
            for (idx, coeff) in raw_row {
                if let Some(last) = sparse_row.last_mut() {
                    if last.0 == idx {
                        last.1 = addm(last.1, coeff, n);
                        continue;
                    }
                }
                sparse_row.push((idx, coeff));
            }
            sparse_row.retain(|&(_, v)| v != 0);
            if !sparse_row.is_empty() {
                return (Some(sparse_row), f4_ops);
            }
        }
    }
    (None, f4_ops)
}

struct IncrementalRankTracker {
    pivots: Vec<Option<Vec<(usize, u64)>>>,
    rank: usize,
    n: u64,
    work: Vec<(usize, u64)>,
    nxt_buf: Vec<(usize, u64)>,
}

impl IncrementalRankTracker {
    fn new(n_cols: usize, n: u64) -> Self {
        Self {
            pivots: vec![None; n_cols],
            rank: 0,
            n,
            work: Vec::with_capacity(16),
            nxt_buf: Vec::with_capacity(16),
        }
    }
    #[inline]
    fn rank(&self) -> usize {
        self.rank
    }
    fn try_insert(&mut self, row: &[(usize, u64)]) -> bool {
        let n = self.n;
        self.work.clear();
        for &(c, v) in row {
            let vm = v % n;
            if vm != 0 {
                self.work.push((c, vm));
            }
        }
        self.work.sort_unstable_by_key(|&(c, _)| c);

        while !self.work.is_empty() {
            let (lead_col, lead_val) = self.work[0];
            if let Some(ref piv) = self.pivots[lead_col] {
                self.nxt_buf.clear();
                let w_tail = &self.work[1..];
                let p_tail = &piv[1..];
                let mut i = 0usize;
                let mut j = 0usize;
                while i < w_tail.len() && j < p_tail.len() {
                    let (cw, vw) = w_tail[i];
                    let (cp, vp) = p_tail[j];
                    match cw.cmp(&cp) {
                        Ordering::Less => {
                            self.nxt_buf.push((cw, vw));
                            i += 1;
                        }
                        Ordering::Greater => {
                            let nv = negm(mulm(lead_val, vp, n), n);
                            if nv != 0 {
                                self.nxt_buf.push((cp, nv));
                            }
                            j += 1;
                        }
                        Ordering::Equal => {
                            let nv = subm(vw, mulm(lead_val, vp, n), n);
                            if nv != 0 {
                                self.nxt_buf.push((cw, nv));
                            }
                            i += 1;
                            j += 1;
                        }
                    }
                }
                if i < w_tail.len() {
                    self.nxt_buf.extend_from_slice(&w_tail[i..]);
                }
                while j < p_tail.len() {
                    let (cp, vp) = p_tail[j];
                    let nv = negm(mulm(lead_val, vp, n), n);
                    if nv != 0 {
                        self.nxt_buf.push((cp, nv));
                    }
                    j += 1;
                }
                std::mem::swap(&mut self.work, &mut self.nxt_buf);
            } else {
                let mut norm_row = Vec::with_capacity(self.work.len());
                norm_row.push((lead_col, 1));
                if lead_val == 1 {
                    norm_row.extend_from_slice(&self.work[1..]);
                } else {
                    let inv = invm(lead_val, n);
                    for &(c, v) in &self.work[1..] {
                        norm_row.push((c, mulm(v, inv, n)));
                    }
                }
                self.pivots[lead_col] = Some(norm_row);
                self.rank += 1;
                return true;
            }
        }
        false
    }
}

/// Runs a complete Cold Pure-IC ECDLP solve (`use_minimal_cone = false` for `Cold_F4_PureIC`,
/// `use_minimal_cone = true` for `LearnOnce_MinimalCone_PureIC` charging 100% of Stage-0 compilation).
pub fn solve_ecdlp_pure_ic_dickson_mode(
    use_minimal_cone: bool,
    curve: &CurveFp,
    gen_g: AffinePt,
    target_q: AffinePt,
    tower: &DicksonT2Tower,
    m: usize,
    formulation: FormulationKind,
    seed: u64,
) -> Result<PureIcPairedReceipt, String> {
    let t_total = Instant::now();
    curve.assert_rules();
    if gen_g.infinity
        || !curve.is_on_curve(gen_g)
        || target_q.infinity
        || !curve.is_on_curve(target_q)
    {
        return Err("G and Q must be finite on curve".into());
    }
    let n = curve.order_n;
    let b_plus = tower.factor_base_lifts(curve);
    let b_len = b_plus.len();
    let signed_fb_len = 2 * b_len;
    let gate_limit = 0.45 * (n as f64).sqrt();
    if (signed_fb_len as f64) >= gate_limit || (tower.x_set.len() as f64) >= gate_limit {
        return Err("factor-base sub-sqrt gate violated".into());
    }
    if b_len < m {
        return Err("factor-base lifts smaller than arity m".into());
    }

    let mut fb_sorted_by_x: Vec<(u64, usize, AffinePt)> = b_plus
        .iter()
        .enumerate()
        .map(|(idx, &pt)| (pt.x, idx, pt))
        .collect();
    fb_sorted_by_x.sort_unstable_by_key(|&(x, _, _)| x);
    let fb_has_x = |x: u64| -> bool {
        fb_sorted_by_x
            .binary_search_by_key(&x, |&(fx, _, _)| fx)
            .is_ok()
    };

    let cfg = WF4Config::default();
    let param = build_parametric_for_tower_fp64(curve, tower, m, formulation)?;
    let tmpl = PrecompiledWF4Template::from_param(&param);
    let mut wf4_ws = WF4Workspace::new();
    let mut z_pows = Vec::with_capacity(param.max_z_deg + 1);
    let mut inst_polys = Vec::with_capacity(param.eqs.len());

    let mut cone_state: Option<(MinimalConeSLP<Fp64Field>, ConeReplayWorkspace<Fp64Field>)> = None;
    let mut stage0_learn_ops = 0u64;
    let mut total_cone_rows = 0usize;
    let mut active_cone_rows = 0usize;

    if use_minimal_cone {
        let mut s0_rng = SplitMix64::new(seed ^ 0x57A6_E000_2026);
        let mut learned = None;
        for _ in 0..64 {
            let u0 = s0_rng.range(1, n);
            let u1 = s0_rng.range(1, n);
            let p0 = curve.mul(gen_g, u0);
            let p1 = curve.mul(gen_g, u1);
            if p0.infinity
                || p1.infinity
                || p0.y == 0
                || p1.y == 0
                || p0.x == p1.x
                || fb_has_x(p0.x)
                || fb_has_x(p1.x)
            {
                continue;
            }
            match learn_raw_f4_trace_2pt_with_ops(
                &param,
                p0.x % curve.p,
                p0.y % curve.p,
                p1.x % curve.p,
                p1.y % curve.p,
                &cfg,
            ) {
                Ok(rt) => {
                    stage0_learn_ops += rt.learn_field_ops;
                    learned = Some(rt);
                    break;
                }
                Err((_, spent)) => {
                    stage0_learn_ops += spent;
                }
            }
        }
        let raw_tr = learned.ok_or("Stage-0 trace learning failed")?;
        let cone_slp = compile_minimal_refutation_cone(&raw_tr);
        let ws = ConeReplayWorkspace::for_slp(&cone_slp);
        total_cone_rows = cone_slp.stats.total_macaulay_rows;
        active_cone_rows = cone_slp.stats.active_cone_rows;
        cone_state = Some((cone_slp, ws));
    }

    let mut query_oracle = |pt: AffinePt,
                            cone_cert_cnt: &mut usize,
                            fb_cnt: &mut usize|
     -> (Option<Vec<(usize, u64)>>, u64) {
        if pt.infinity || pt.y == 0 || fb_has_x(pt.x) {
            return (None, 0);
        }
        if !use_minimal_cone {
            return decompose_cold_precompiled(
                &tmpl,
                &param,
                curve,
                tower,
                pt,
                &fb_sorted_by_x,
                &cfg,
                &mut wf4_ws,
                &mut z_pows,
                &mut inst_polys,
            );
        }

        let (ref cone_slp, ref mut ws) = *cone_state.as_mut().unwrap();
        let (verdict, rcost) = replay_compiled_slp(cone_slp, ws, pt.x % curve.p, pt.y % curve.p);
        let cone_ops = rcost.total_ops();
        match verdict {
            ReplayVerdict::CertifiedUnsat { .. } => {
                *cone_cert_cnt += 1;
                (None, cone_ops)
            }
            ReplayVerdict::NeedsFallback(_) => {
                *fb_cnt += 1;
                let (decomp, cold_ops) = decompose_cold_precompiled(
                    &tmpl,
                    &param,
                    curve,
                    tower,
                    pt,
                    &fb_sorted_by_x,
                    &cfg,
                    &mut wf4_ws,
                    &mut z_pows,
                    &mut inst_polys,
                );
                (decomp, cone_ops + cold_ops)
            }
        }
    };

    let mut rng = SplitMix64::new(seed ^ 0x1C50_2026_D1C5);
    let target_rels = b_len + 4;
    let mut rows: Vec<Vec<(usize, u64)>> = Vec::with_capacity(target_rels);
    let mut rhs_u: Vec<u64> = Vec::with_capacity(target_rels);
    let mut rank_tracker = IncrementalRankTracker::new(b_len, n);

    let mut rel_queries = 0usize;
    let mut rel_hits = 0usize;
    let mut rel_cone_cert = 0usize;
    let mut rel_fallbacks = 0usize;
    let mut rel_oracle_ops = 0u64;

    while rank_tracker.rank() < b_len || rows.len() < target_rels {
        if rel_queries > 250_000 {
            return Err("relation collection exceeded 250k queries".into());
        }
        let u_k = rng.range(1, n);
        let r_pt = curve.mul(gen_g, u_k);
        rel_queries += 1;
        let (decomp_opt, ops) = query_oracle(r_pt, &mut rel_cone_cert, &mut rel_fallbacks);
        rel_oracle_ops += ops;
        if let Some(s_row) = decomp_opt {
            rel_hits += 1;
            let indep = rank_tracker.try_insert(&s_row);
            if indep || rows.len() < target_rels {
                rows.push(s_row);
                rhs_u.push(u_k);
            }
        }
    }

    let (fb_logs, _krylov_iters, _restarts, wiedemann_ops) =
        sparse_wiedemann_solve_mod_n(&rows, &rhs_u, b_len, n, seed ^ 0xB1AC_CB0C)?;
    for (j, &y_j) in fb_logs.iter().enumerate() {
        if curve.mul(gen_g, y_j) != b_plus[j] {
            return Err("Wiedemann factor-base log check failed".into());
        }
    }

    let mut descent_queries = 0usize;
    let mut descent_cone_cert = 0usize;
    let mut descent_fallbacks = 0usize;
    let mut descent_oracle_ops = 0u64;

    let recovered_x = loop {
        if descent_queries > 150_000 {
            return Err("algebraic target descent exceeded 150k queries".into());
        }
        let w = rng.range(0, n);
        let blinded = curve.add(target_q, curve.mul(gen_g, w));
        descent_queries += 1;
        let (decomp_opt, ops) =
            query_oracle(blinded, &mut descent_cone_cert, &mut descent_fallbacks);
        descent_oracle_ops += ops;
        if let Some(s_row) = decomp_opt {
            let mut sum_log = 0u64;
            for &(idx, coeff) in &s_row {
                sum_log = addm(sum_log, mulm(coeff, fb_logs[idx], n), n);
            }
            break subm(sum_log, w, n);
        }
    };

    let verified_xg_eq_q = curve.mul(gen_g, recovered_x) == target_q;
    if !verified_xg_eq_q {
        return Err("end-to-end `[x]G == Q` verification failed".into());
    }

    let total_cold_ops = stage0_learn_ops + rel_oracle_ops + wiedemann_ops + descent_oracle_ops;
    Ok(PureIcPairedReceipt {
        solver_mode: if use_minimal_cone {
            "LearnOnce_MinimalCone_PureIC"
        } else {
            "Cold_F4_PureIC"
        },
        formulation: formulation.name(),
        p: curve.p,
        j_invariant: curve.j_invariant,
        order_n: n,
        m,
        t: tower.t,
        fb_canon_size: b_len,
        fb_signed_size: signed_fb_len,
        recovered_x,
        verified_xg_eq_q,
        stage0_learn_ops,
        total_cone_rows,
        active_cone_rows,
        rel_queries,
        rel_hits,
        rel_cone_certified_unsat: rel_cone_cert,
        rel_fallbacks,
        descent_queries,
        descent_cone_certified_unsat: descent_cone_cert,
        descent_fallbacks,
        wiedemann_ops,
        total_cold_ops,
        total_cold_ms: t_total.elapsed().as_secs_f64() * 1e3,
    })
}

/// Executes a paired Cold F4 vs Learn-Once Cone Pure-IC solve on the identical problem instance.
pub fn solve_paired_cold_vs_cone_pure_ic(
    curve: &CurveFp,
    gen_g: AffinePt,
    target_q: AffinePt,
    tower: &DicksonT2Tower,
    m: usize,
    formulation: FormulationKind,
    seed: u64,
) -> Result<(PureIcPairedReceipt, PureIcPairedReceipt), String> {
    let cold = solve_ecdlp_pure_ic_dickson_mode(
        false,
        curve,
        gen_g,
        target_q,
        tower,
        m,
        formulation,
        seed,
    )?;
    let cone = solve_ecdlp_pure_ic_dickson_mode(
        true,
        curve,
        gen_g,
        target_q,
        tower,
        m,
        formulation,
        seed,
    )?;
    Ok((cold, cone))
}
