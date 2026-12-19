//! Berlekamp-Massey and singleton-filtered flat-CSR preconditioned black-box sparse scalar
//! Wiedemann over `F_n` (`n` prime).

use super::*;

/// Exact Berlekamp-Massey minimal connection polynomial over `F_n` (`n` prime).
/// Uses unreduced `u128` discrepancy accumulation when `n < 2^32` (or 16-term blocks for `n < 2^60`),
/// replacing `O(L^2)` 128-bit software/hardware divisions with `O(L)` reductions while recording
/// the exact operation count in `ops`.
pub fn berlekamp_massey_mod_n(seq: &[u64], n: u64, ops: &mut u64) -> Vec<u64> {
    let mut c = vec![1u64];
    let mut b = vec![1u64];
    let mut l = 0usize;
    let mut m_step = 1usize;
    let mut b_disc = 1u64;
    let barrett_opt = (3..(1u64 << 32)).contains(&n).then(|| Barrett::new(n));
    let n128 = n as u128;

    for idx in 0..seq.len() {
        let d = if n < (1u64 << 32) {
            let mut acc: u128 = (seq[idx] % n) as u128;
            for i in 1..=l {
                let ci = c[i];
                let si = seq[idx - i];
                if ci != 0 && si != 0 {
                    *ops += 1;
                    acc += (ci as u128) * (si as u128);
                }
            }
            (acc % n128) as u64
        } else {
            let mut acc = seq[idx] % n;
            for i in 1..=l {
                let ci = c[i];
                let si = seq[idx - i];
                if ci != 0 && si != 0 {
                    *ops += 1;
                    acc = addm(acc, mulm(ci, si, n), n);
                }
            }
            acc
        };

        if d == 0 {
            m_step += 1;
        } else if 2 * l <= idx {
            let t_prev = c.clone();
            let need_len = c.len().max(b.len() + m_step);
            c.resize(need_len, 0);
            *ops += 32;
            let coef = mulm(d, invm(b_disc, n), n);
            if let Some(fp) = barrett_opt {
                for (bi_idx, &bv) in b.iter().enumerate() {
                    if bv != 0 {
                        *ops += 1;
                        let sub = fp.mul(coef, bv);
                        c[bi_idx + m_step] = subm(c[bi_idx + m_step], sub, n);
                    }
                }
            } else {
                for (bi_idx, &bv) in b.iter().enumerate() {
                    if bv != 0 {
                        *ops += 1;
                        c[bi_idx + m_step] = subm(c[bi_idx + m_step], mulm(coef, bv, n), n);
                    }
                }
            }
            l = idx + 1 - l;
            b = t_prev;
            b_disc = d;
            m_step = 1;
        } else {
            let need_len = c.len().max(b.len() + m_step);
            c.resize(need_len, 0);
            *ops += 32;
            let coef = mulm(d, invm(b_disc, n), n);
            if let Some(fp) = barrett_opt {
                for (bi_idx, &bv) in b.iter().enumerate() {
                    if bv != 0 {
                        *ops += 1;
                        let sub = fp.mul(coef, bv);
                        c[bi_idx + m_step] = subm(c[bi_idx + m_step], sub, n);
                    }
                }
            } else {
                for (bi_idx, &bv) in b.iter().enumerate() {
                    if bv != 0 {
                        *ops += 1;
                        c[bi_idx + m_step] = subm(c[bi_idx + m_step], mulm(coef, bv, n), n);
                    }
                }
            }
            m_step += 1;
        }
    }
    while c.len() > 1 && *c.last().unwrap() == 0 {
        c.pop();
    }
    c
}

/// Preconditioned Black-Box Sparse Scalar Wiedemann + Berlekamp-Massey solver for `A * y == rhs (mod n)`.
///
/// Enhancements:
/// 1. **Cascading singleton row (1-core) structured filtering**: iteratively pins weight-1 equations
///    and substitutes them out of remaining rows before Krylov iteration, shrinking active dimension.
/// 2. **Contiguous flat CSR layout** (`row_offs`, `col_idx`, `vals`) eliminating per-row heap pointer
///    indirection across all Krylov steps.
/// 3. **Double-buffered Krylov workspace & unreduced `u128` dot-product / Barrett reductions**.
pub fn sparse_wiedemann_solve_mod_n(
    rows: &[Vec<(usize, u64)>],
    rhs: &[u64],
    b_cols: usize,
    n: u64,
    seed: u64,
) -> Result<(Vec<u64>, usize, usize, u64), String> {
    assert_eq!(rows.len(), rhs.len());
    assert!(b_cols >= 1 && rows.len() >= b_cols);

    let mut ops = 0u64;
    let barrett_opt = (3..(1u64 << 32)).contains(&n).then(|| Barrett::new(n));
    let n128 = n as u128;

    // Canonicalise duplicate columns per row modulo n
    let mut work_rows: Vec<Vec<(usize, u64)>> = Vec::with_capacity(rows.len());
    let mut work_rhs: Vec<u64> = rhs.iter().map(|&v| v % n).collect();
    for r_entries in rows {
        let mut clean: Vec<(usize, u64)> = Vec::with_capacity(r_entries.len());
        for &(col, val) in r_entries {
            let v = val % n;
            if v == 0 {
                continue;
            }
            if let Some(pos) = clean.iter().position(|&(c, _)| c == col) {
                clean[pos].1 = addm(clean[pos].1, v, n);
            } else {
                clean.push((col, v));
            }
        }
        clean.retain(|&(_, v)| v != 0);
        work_rows.push(clean);
    }

    // Phase 1: Cascading singleton row (weight-1) structured pre-elimination
    let mut pinned: Vec<Option<u64>> = vec![None; b_cols];
    let mut pinned_count = 0usize;
    loop {
        let mut newly_pinned = false;
        for (r_idx, row) in work_rows.iter_mut().enumerate() {
            if row.is_empty() {
                continue;
            }
            if row.len() > 1 {
                let mut i = 0usize;
                while i < row.len() {
                    let (col, val) = row[i];
                    if let Some(pval) = pinned[col] {
                        ops += 1;
                        let prod = if let Some(fp) = barrett_opt {
                            fp.mul(val, pval)
                        } else {
                            mulm(val, pval, n)
                        };
                        work_rhs[r_idx] = subm(work_rhs[r_idx], prod, n);
                        row.swap_remove(i);
                    } else {
                        i += 1;
                    }
                }
            } else if let Some(pval) = pinned[row[0].0] {
                let (_, val) = row[0];
                ops += 1;
                let prod = if let Some(fp) = barrett_opt {
                    fp.mul(val, pval)
                } else {
                    mulm(val, pval, n)
                };
                work_rhs[r_idx] = subm(work_rhs[r_idx], prod, n);
                row.clear();
            }

            if row.len() == 1 {
                let (col, val) = row[0];
                if pinned[col].is_none() {
                    ops += 32;
                    let sol_c = mulm(work_rhs[r_idx], invm(val, n), n);
                    pinned[col] = Some(sol_c);
                    pinned_count += 1;
                    newly_pinned = true;
                }
                row.clear();
                work_rhs[r_idx] = 0;
            }
        }
        if !newly_pinned {
            break;
        }
    }

    let verify_full = |y: &[u64]| -> bool {
        rows.iter().zip(rhs).all(|(r_entries, &target_u)| {
            let mut sum = 0u64;
            for &(col, val) in r_entries {
                sum = addm(sum, mulm(val % n, y[col], n), n);
            }
            sum == (target_u % n)
        })
    };

    if pinned_count == b_cols {
        let y: Vec<u64> = pinned.into_iter().map(|v| v.unwrap_or(0)).collect();
        if verify_full(&y) {
            return Ok((y, 0, 0, ops));
        }
        return Err("inconsistent singleton-reduced linear system".into());
    }

    // Remap unpinned columns to dense active indices 0..active_cols
    let mut old_to_active = vec![u32::MAX; b_cols];
    let mut active_to_old = Vec::with_capacity(b_cols - pinned_count);
    for (c, slot) in pinned.iter().enumerate() {
        if slot.is_none() {
            old_to_active[c] = active_to_old.len() as u32;
            active_to_old.push(c);
        }
    }
    let active_cols = active_to_old.len();

    // Build contiguous flat CSR over non-empty reduced rows
    let mut row_offs: Vec<u32> = Vec::with_capacity(work_rows.len() + 1);
    let mut csr_cols: Vec<u32> = Vec::new();
    let mut csr_vals: Vec<u64> = Vec::new();
    let mut active_rhs: Vec<u64> = Vec::new();
    row_offs.push(0);

    for (r_idx, row) in work_rows.iter().enumerate() {
        let mut pushed_any = false;
        let mut r_val = work_rhs[r_idx];
        for &(col, val) in row {
            if let Some(pval) = pinned[col] {
                ops += 1;
                r_val = subm(r_val, mulm(val, pval, n), n);
            } else {
                csr_cols.push(old_to_active[col]);
                csr_vals.push(val);
                pushed_any = true;
            }
        }
        if pushed_any {
            row_offs.push(csr_cols.len() as u32);
            active_rhs.push(r_val);
        }
    }
    let active_rows = active_rhs.len();
    if active_rows < active_cols {
        return Err("underdetermined active submatrix after singleton reduction".into());
    }

    let mut rng = SplitMix64::new(seed ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let mut total_krylov = 0usize;

    let apply_w_into = |v: &[u64], out: &mut [u64], d1: &[u64], d2: &[u64], ops_cnt: &mut u64| {
        out.fill(0);
        if let Some(fp) = barrett_opt {
            for r_idx in 0..active_rows {
                let s = row_offs[r_idx] as usize;
                let e = row_offs[r_idx + 1] as usize;
                let mut dot128: u128 = 0;
                for k in s..e {
                    let vc = v[csr_cols[k] as usize];
                    if vc != 0 {
                        *ops_cnt += 1;
                        dot128 += (csr_vals[k] as u128) * (vc as u128);
                    }
                }
                let dot = (dot128 % n128) as u64;
                if dot != 0 {
                    *ops_cnt += 1;
                    let scaled = fp.mul(d1[r_idx], dot);
                    for k in s..e {
                        let col = csr_cols[k] as usize;
                        *ops_cnt += 1;
                        out[col] = fp.reduce(out[col] + csr_vals[k] * scaled);
                    }
                }
            }
            for c in 0..active_cols {
                if out[c] != 0 {
                    *ops_cnt += 1;
                    out[c] = fp.mul(d2[c], out[c]);
                }
            }
        } else {
            for r_idx in 0..active_rows {
                let s = row_offs[r_idx] as usize;
                let e = row_offs[r_idx + 1] as usize;
                let mut dot = 0u64;
                for k in s..e {
                    let vc = v[csr_cols[k] as usize];
                    if vc != 0 {
                        *ops_cnt += 1;
                        dot = addm(dot, mulm(csr_vals[k], vc, n), n);
                    }
                }
                if dot != 0 {
                    *ops_cnt += 1;
                    let scaled = mulm(d1[r_idx], dot, n);
                    for k in s..e {
                        let col = csr_cols[k] as usize;
                        *ops_cnt += 1;
                        out[col] = addm(out[col], mulm(csr_vals[k], scaled, n), n);
                    }
                }
            }
            for c in 0..active_cols {
                if out[c] != 0 {
                    *ops_cnt += 1;
                    out[c] = mulm(d2[c], out[c], n);
                }
            }
        }
    };

    let mut cur = vec![0u64; active_cols];
    let mut nxt = vec![0u64; active_cols];

    for restart in 0..24usize {
        let d1: Vec<u64> = (0..active_rows).map(|_| rng.range(1, n)).collect();
        let d2: Vec<u64> = (0..active_cols).map(|_| rng.range(1, n)).collect();
        let u_proj: Vec<u64> = (0..active_cols).map(|_| rng.range(1, n)).collect();

        let mut b_vec = vec![0u64; active_cols];
        for r_idx in 0..active_rows {
            if active_rhs[r_idx] == 0 {
                continue;
            }
            ops += 1;
            let dr = mulm(d1[r_idx], active_rhs[r_idx], n);
            let s = row_offs[r_idx] as usize;
            let e = row_offs[r_idx + 1] as usize;
            for k in s..e {
                let col = csr_cols[k] as usize;
                ops += 1;
                b_vec[col] = addm(b_vec[col], mulm(csr_vals[k], dr, n), n);
            }
        }
        for c in 0..active_cols {
            ops += 1;
            b_vec[c] = mulm(d2[c], b_vec[c], n);
        }

        let k_len = 2 * active_cols + 2;
        let mut seq = Vec::with_capacity(k_len);
        cur.copy_from_slice(&b_vec);

        for step in 0..k_len {
            let proj = if n < (1u64 << 32) {
                let mut p128: u128 = 0;
                for c in 0..active_cols {
                    p128 += (u_proj[c] as u128) * (cur[c] as u128);
                }
                ops += active_cols as u64;
                (p128 % n128) as u64
            } else {
                let mut p64 = 0u64;
                for c in 0..active_cols {
                    ops += 1;
                    p64 = addm(p64, mulm(u_proj[c], cur[c], n), n);
                }
                p64
            };
            seq.push(proj);
            if step + 1 < k_len {
                apply_w_into(&cur, &mut nxt, &d1, &d2, &mut ops);
                std::mem::swap(&mut cur, &mut nxt);
                total_krylov += 1;
            }
        }

        let c_poly = berlekamp_massey_mod_n(&seq, n, &mut ops);
        let deg_l = c_poly.len() - 1;
        if deg_l == 0 || c_poly[deg_l] == 0 {
            continue;
        }

        ops += 32;
        let neg_inv_cl = negm(invm(c_poly[deg_l], n), n);
        let mut y_act = vec![0u64; active_cols];
        cur.copy_from_slice(&b_vec);

        for j in 0..deg_l {
            let coeff = c_poly[deg_l - 1 - j];
            if coeff != 0 {
                if let Some(fp) = barrett_opt {
                    for c in 0..active_cols {
                        ops += 1;
                        y_act[c] = fp.reduce(y_act[c] + coeff * cur[c]);
                    }
                } else {
                    for c in 0..active_cols {
                        ops += 1;
                        y_act[c] = addm(y_act[c], mulm(coeff, cur[c], n), n);
                    }
                }
            }
            if j + 1 < deg_l {
                apply_w_into(&cur, &mut nxt, &d1, &d2, &mut ops);
                std::mem::swap(&mut cur, &mut nxt);
                total_krylov += 1;
            }
        }
        for c in 0..active_cols {
            ops += 1;
            y_act[c] = mulm(y_act[c], neg_inv_cl, n);
        }

        let mut full_y = vec![0u64; b_cols];
        for (c, slot) in pinned.iter().enumerate() {
            if let Some(pval) = *slot {
                full_y[c] = pval;
            }
        }
        for (act_c, &old_c) in active_to_old.iter().enumerate() {
            full_y[old_c] = y_act[act_c];
        }

        if verify_full(&full_y) {
            return Ok((full_y, total_krylov, restart, ops));
        }
    }
    Err("Sparse Wiedemann failed to converge after 24 random preconditioners".into())
}
