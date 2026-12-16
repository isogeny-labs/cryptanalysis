//! Section 5.3-5.4 prefix-sum assembly and modular linear reconstruction
//! over the branch series ring.
//!
//! `assemble_branch_prefix` forms
//!
//! ```text
//!   F(T) = sum_terms coeff * prod_i W(alpha_i) * prod_j C_{b_j}(beta_j)
//!          (mod T^L).
//! ```
//!
//! `solve_denominator_jet` solves the homogeneous Section 5.4 system
//! `D(T) F(T) - N(T) == 0 (mod T^{2k+1})` for `deg D, deg N <= k`, using
//! exact Gaussian elimination over the binary field.

use crate::binary_ecc::f2m::F2mElement;
use crate::cryptanalysis::ecc2k130_l12::F2Ctx;
use crate::cryptanalysis::ecc2k130_l12_branch::BranchNet;
use crate::cryptanalysis::ecc2k130_l12_quotient::regular_quotient;
use crate::cryptanalysis::ecc2k130_l12_series::F2Series;

#[derive(Clone, Debug)]
pub struct EdgeTerm {
    pub ordinary_indices: Vec<Vec<i64>>,
    pub quotients: Vec<(u64, Vec<i64>)>,
    pub coefficient: F2mElement,
}

/// Assemble one branch prefix jet `F_eps(T)` through `T^(len-1)`.
pub fn assemble_branch_prefix<'a>(
    net: &BranchNet<'a>,
    terms: &[EdgeTerm],
    len: usize,
) -> Result<F2Series<'a>, String> {
    let ctx = net.ctx;
    let mut out = F2Series::zero(ctx, len);
    for term in terms {
        if term.coefficient.is_zero() {
            continue;
        }
        let mut prod = F2Series::constant(ctx, len, &term.coefficient);
        for idx in &term.ordinary_indices {
            let w = net.w(idx)?;
            prod = prod.mul(&w);
        }
        for &(b, ref idx) in &term.quotients {
            let c = regular_quotient(net, b, idx)?;
            prod = prod.mul(&c);
        }
        out = out.add(&prod);
    }
    Ok(out)
}

fn solve_linear_nullvector(
    ctx: F2Ctx<'_>,
    mut a: Vec<Vec<F2mElement>>,
    cols: usize,
) -> Result<Vec<F2mElement>, String> {
    let rows = a.len();
    let mut pivot_cols: Vec<usize> = Vec::new();
    let mut r = 0usize;
    for c in 0..cols {
        if r >= rows {
            break;
        }
        let mut piv = r;
        while piv < rows && a[piv][c].is_zero() {
            piv += 1;
        }
        if piv == rows {
            continue;
        }
        a.swap(r, piv);
        let inv = ctx.inv(&a[r][c]);
        for j in c..cols {
            a[r][j] = ctx.mul(&a[r][j], &inv);
        }
        for i in 0..rows {
            if i == r || a[i][c].is_zero() {
                continue;
            }
            let factor = a[i][c].clone();
            for j in c..cols {
                let term = ctx.mul(&factor, &a[r][j]);
                a[i][j] = ctx.add(&a[i][j], &term);
            }
        }
        pivot_cols.push(c);
        r += 1;
    }

    // Pick the last free column as 1; back-substitute.
    let mut is_pivot = vec![false; cols];
    for &c in &pivot_cols {
        is_pivot[c] = true;
    }
    let Some(free_col) = (0..cols).rev().find(|&c| !is_pivot[c]) else {
        return Err("homogeneous system has only the zero solution".into());
    };
    let mut x = vec![ctx.zero(); cols];
    x[free_col] = ctx.one();
    for (row, &pc) in pivot_cols.iter().enumerate().rev() {
        let mut sum = ctx.zero();
        for c in 0..cols {
            if !is_pivot[c] {
                let term = ctx.mul(&a[row][c], &x[c]);
                sum = ctx.add(&sum, &term);
            }
        }
        // pivot is 1, equation x_pc + sum = 0 in characteristic two.
        x[pc] = sum;
    }
    Ok(x)
}

/// Solve `D(T) F(T) - N(T) == 0 mod T^{2k+1}` for polynomials
/// `D = sum_{i=0}^k d_i T^i`, `N = sum_{i=0}^k n_i T^i`, returning a
/// nonzero solution `(D, N)` as series of length `2k+1`.
pub fn solve_denominator_jet<'a>(
    ctx: F2Ctx<'a>,
    f: &F2Series<'a>,
    k: usize,
) -> Result<(F2Series<'a>, F2Series<'a>), String> {
    let m = 2 * k + 1;
    if f.len() < m {
        return Err(format!("need at least {m} series coefficients"));
    }
    let cols = 2 * (k + 1);
    let mut rows: Vec<Vec<F2mElement>> = Vec::with_capacity(m);
    for r in 0..m {
        let mut row = vec![ctx.zero(); cols];
        // Coefficient of T^r in D(T) F(T): sum_{i=0}^{min(k,r)} d_i f_{r-i}.
        for i in 0..=k.min(r) {
            row[i] = f.coeff[r - i].clone();
        }
        // Minus N(T) = plus in characteristic two.
        if r <= k {
            row[(k + 1) + r] = ctx.one();
        }
        rows.push(row);
    }
    let sol = solve_linear_nullvector(ctx, rows, cols)?;
    let mut d = F2Series::zero(ctx, f.len());
    let mut n = F2Series::zero(ctx, f.len());
    for i in 0..=k {
        d.coeff[i] = sol[i].clone();
        n.coeff[i] = sol[(k + 1) + i].clone();
    }
    Ok((d, n))
}

/// Form a truncated rational jet `N(T)/D(T)` through `T^(len-1)`.
pub fn rational_jet<'a>(
    ctx: F2Ctx<'a>,
    n: &F2Series<'a>,
    d: &F2Series<'a>,
    len: usize,
) -> Result<F2Series<'a>, String> {
    if d.coeff.first().is_none_or(F2mElement::is_zero) {
        return Err("rational jet denominator constant term is zero".into());
    }
    let inv = d.inv_unit();
    Ok(n.mul(&inv).truncate(len, ctx))
}

impl<'a> F2Series<'a> {
    pub fn truncate(&self, len: usize, ctx: F2Ctx<'a>) -> F2Series<'a> {
        let mut out = F2Series::zero(ctx, len);
        for i in 0..len.min(self.len()) {
            out.coeff[i] = self.coeff[i].clone();
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binary_ecc::f2m::IrreduciblePoly;
    use crate::cryptanalysis::ecc2k130_l12_marks::choose_marks;
    use crate::cryptanalysis::ecc2k130_l12_quotient::regular_quotient;
    use crate::cryptanalysis::ecc2k130_l12_solve::{
        solve_anchor_series, solve_branch_u_series, AnchorTarget,
    };

    #[test]
    fn assembles_prefix_terms_and_recovers_denominator() {
        let irr = IrreduciblePoly::deg_8();
        let ctx = F2Ctx { irr: &irr, m: 8 };
        let marks = choose_marks(ctx, 2).unwrap();
        let zeta = marks[0].zeta.clone();
        let target = AnchorTarget {
            a: ctx.add(&zeta, &ctx.one()),
            r0: ctx.square(&zeta),
            s: ctx.add(&ctx.square(&zeta), &ctx.one()),
        };
        let len = 5;
        let anchor = solve_anchor_series(ctx, &marks[0], &target, len).unwrap();
        let x1 = ctx.add(&ctx.square(&zeta), &ctx.one());
        let u1 = solve_branch_u_series(
            ctx, &marks[1], false, &zeta, &anchor.u, &anchor.g, &anchor.t, &x1, len,
        )
        .unwrap();
        let net = BranchNet::new(
            ctx,
            anchor.t.clone(),
            anchor.g.clone(),
            vec![anchor.u, u1],
        )
        .unwrap();

        let terms = vec![
            EdgeTerm {
                ordinary_indices: vec![vec![1, 0]],
                quotients: vec![(2, vec![1, 0])],
                coefficient: ctx.one(),
            },
            EdgeTerm {
                ordinary_indices: vec![vec![2, 0]],
                quotients: vec![],
                coefficient: ctx.add(&zeta, &ctx.one()),
            },
        ];
        let f = assemble_branch_prefix(&net, &terms, len).unwrap();
        let expected = net
            .w(&[1, 0])
            .unwrap()
            .mul(&regular_quotient(&net, 2, &[1, 0]).unwrap())
            .add(&net.w(&[2, 0]).unwrap().scale(&ctx.add(&zeta, &ctx.one())));
        for i in 0..len {
            assert_eq!(f.coeff[i], expected.coeff[i], "assembly order {i}");
        }

        // Section 5.4 rational-jet reconstruction: choose D=1+d1 T and N
        // degree <= k, form F=N/D through 2k, and recover a nonzero pair.
        let k = 2usize;
        let n = 2 * k + 1;
        let mut d_true = F2Series::zero(ctx, n);
        d_true.coeff[0] = ctx.one();
        d_true.coeff[1] = ctx.mul(&zeta, &zeta);
        let mut num_true = F2Series::zero(ctx, n);
        num_true.coeff[0] = ctx.add(&ctx.square(&zeta), &ctx.one());
        num_true.coeff[1] = ctx.square(&zeta);
        let f_rat = rational_jet(ctx, &num_true, &d_true, n).unwrap();
        let (d_hat, n_hat) = solve_denominator_jet(ctx, &f_rat, k).unwrap();
        // Verify D_hat * F - N_hat == 0 mod T^{2k+1}.
        let check = d_hat.mul(&f_rat).add(&n_hat);
        for i in 0..n {
            assert!(check.coeff[i].is_zero(), "reconstruction order {i}");
        }
        assert!(!d_hat.is_zero());
        assert!(!n_hat.is_zero());
    }
}
