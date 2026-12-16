//! Section 5.2 coefficientwise formal solve for the anchor series
//! `(U_o(T), g(T), t(T))` over a binary field.
//!
//! Equations (with `C_j = j(j-1)/2`, `p_j = j^2-1`):
//!
//! ```text
//!   g^{p_j} U_o^{C_j} Theta_t(U_o^j) = E_j(T) Theta_t(U_o)^{j^2},  j=2,3,4.
//! ```
//!
//! At each order we form the residual with the new coefficient set to zero
//! and solve against the constant Jacobian at `(zeta, 1, 0)`.  In
//! characteristic two the signs disappear and the constant Jacobian is the
//! derivative of the three equations at the anchor.

use crate::binary_ecc::f2m::F2mElement;
use crate::cryptanalysis::ecc2k130_l12::F2Ctx;
use crate::cryptanalysis::ecc2k130_l12_anchor::{initial_anchor_row, AnchorRow};
use crate::cryptanalysis::ecc2k130_l12_marks::{branch_parameter, chi_mark, Mark};
use crate::cryptanalysis::ecc2k130_l12_series::{chi_t, lambda_t, theta_t, F2Series};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnchorTarget {
    pub a: F2mElement,
    pub r0: F2mElement,
    pub s: F2mElement,
}

#[derive(Clone, Debug)]
pub struct AnchorSeries<'a> {
    pub u: F2Series<'a>,
    pub g: F2Series<'a>,
    pub t: F2Series<'a>,
    pub a: F2Series<'a>,
    pub r0: F2Series<'a>,
    pub s: F2Series<'a>,
    pub e: [F2Series<'a>; 3],
}

fn scalar_linear_series<'a>(
    ctx: F2Ctx<'a>,
    start: &F2mElement,
    target: &F2mElement,
    len: usize,
) -> F2Series<'a> {
    let mut s = F2Series::zero(ctx, len);
    if len > 0 {
        s.coeff[0] = start.clone();
    }
    if len > 1 {
        // char 2: target - start = target + start.
        s.coeff[1] = ctx.add(target, start);
    }
    s
}

fn pow_u64(ctx: F2Ctx<'_>, base: &F2mElement, exp: u64) -> F2mElement {
    let mut acc = ctx.one();
    let mut b = base.clone();
    let mut e = exp;
    while e > 0 {
        if e & 1 == 1 {
            acc = ctx.mul(&acc, &b);
        }
        b = ctx.square(&b);
        e >>= 1;
    }
    acc
}

fn build_anchor_linear_series<'a>(
    ctx: F2Ctx<'a>,
    initial: &AnchorRow,
    target: &AnchorTarget,
    len: usize,
) -> (F2Series<'a>, F2Series<'a>, F2Series<'a>) {
    let a = scalar_linear_series(ctx, &initial.a0, &target.a, len);
    let r0 = scalar_linear_series(ctx, &initial.r0, &target.r0, len);
    let s = scalar_linear_series(ctx, &initial.s0, &target.s, len);
    (a, r0, s)
}

fn build_e_series<'a>(
    _ctx: F2Ctx<'a>,
    a: &F2Series<'a>,
    r0: &F2Series<'a>,
    s: &F2Series<'a>,
) -> [F2Series<'a>; 3] {
    let e2 = a.clone();
    let a2 = a.mul(a);
    let e3 = s.mul(&a2);
    let a4 = a2.mul(&a2);
    let rs = r0.mul(s);
    // r0*s - a = r0*s + a in characteristic two.
    let inside = rs.add(a);
    let e4 = a4.mul(&inside);
    [e2, e3, e4]
}

fn equation_j<'a>(
    _ctx: F2Ctx<'a>,
    u: &F2Series<'a>,
    g: &F2Series<'a>,
    t: &F2Series<'a>,
    ej: &F2Series<'a>,
    j: u64,
) -> F2Series<'a> {
    let _len = u.len();
    let c_j = j * (j - 1) / 2;
    let p_j = j * j - 1;
    let uj = u.pow_u64(j);
    let theta_uj = theta_t(t, &uj);
    let theta_u = theta_t(t, u);
    let pref = g.pow_u64(p_j).mul(&u.pow_u64(c_j));
    let lhs = pref.mul(&theta_uj);
    let rhs = ej.mul(&theta_u.pow_u64(j * j));
    lhs.add(&rhs)
}

fn constant_jacobian(ctx: F2Ctx<'_>, zeta: &F2mElement, e0: &AnchorRow) -> [[F2mElement; 3]; 3] {
    let one = ctx.one();
    let z_inv = ctx.inv(zeta);
    // Theta_0(Z) = 1 + Z, dTheta/dZ = 1,
    // dTheta/dt at t=0 = Z^{-1} + Z^2.
    let dtheta_dt_u = ctx.add(&z_inv, &ctx.square(zeta));

    let mut mat: Vec<Vec<F2mElement>> = vec![vec![ctx.zero(); 3]; 3];
    let e_const = [&e0.e2, &e0.e3, &e0.e4];
    for row in 0..3 {
        let j = (row as u64) + 2;
        let ej0 = e_const[row].clone();
        let c_j = j * (j - 1) / 2;
        let p_j = j * j - 1;
        let theta_j = ctx.add(&one, &pow_u64(ctx, zeta, j));
        let theta_1 = ctx.add(&one, zeta);

        // dF/dU, F = L + R.
        let term_power = if c_j % 2 == 1 {
            ctx.mul(
                &pow_u64(ctx, zeta, c_j.saturating_sub(1)),
                &theta_j,
            )
        } else {
            ctx.zero()
        };
        // dTheta_t(U^j)/dU at t=0: j * U^{j-1} * 1 (mod 2).
        let d_uj_theta = if j % 2 == 1 {
            pow_u64(ctx, zeta, j.saturating_sub(1))
        } else {
            ctx.zero()
        };
        let term_inner = ctx.mul(&pow_u64(ctx, zeta, c_j), &d_uj_theta);
        let lhs_du = ctx.add(&term_power, &term_inner);
        let rhs_du = if j % 2 == 1 {
            ctx.mul(&ej0, &pow_u64(ctx, &theta_1, j * j - 1))
        } else {
            ctx.zero()
        };
        mat[row][0] = ctx.add(&lhs_du, &rhs_du);

        // dF/dg: only L has g^{p_j}; p_j parity.
        mat[row][1] = if p_j % 2 == 1 {
            ctx.mul(
                &pow_u64(ctx, zeta, c_j),
                &theta_j,
            )
        } else {
            ctx.zero()
        };

        // dF/dt = L factor * dTheta_t(U^j)/dt + E_j * Theta(U)^{j^2-1} * dTheta_t(U)/dt.
        let dtheta_j_dt = {
            let zj = pow_u64(ctx, zeta, j);
            let zj_inv = ctx.inv(&zj);
            ctx.add(&zj_inv, &ctx.square(&zj))
        };
        let lhs_dt = ctx.mul(
            &ctx.mul(&pow_u64(ctx, zeta, c_j), &dtheta_j_dt),
            &one,
        );
        let rhs_dt = if j % 2 == 1 {
            ctx.mul(
                &ctx.mul(&ej0, &pow_u64(ctx, &theta_1, j * j - 1)),
                &dtheta_dt_u,
            )
        } else {
            ctx.zero()
        };
        mat[row][2] = ctx.add(&lhs_dt, &rhs_dt);
    }

    let mut out: [[F2mElement; 3]; 3] =
        std::array::from_fn(|_| std::array::from_fn(|_| ctx.zero()));
    for r in 0..3 {
        for c in 0..3 {
            out[r][c] = mat[r][c].clone();
        }
    }
    out
}

fn solve_3x3(
    ctx: F2Ctx<'_>,
    mut a: [[F2mElement; 3]; 3],
    mut b: [F2mElement; 3],
) -> Result<[F2mElement; 3], String> {
    for col in 0..3 {
        let mut pivot = col;
        while pivot < 3 && a[pivot][col].is_zero() {
            pivot += 1;
        }
        if pivot == 3 {
            return Err("singular anchor-series Jacobian".into());
        }
        if pivot != col {
            a.swap(pivot, col);
            b.swap(pivot, col);
        }
        let inv = ctx.inv(&a[col][col]);
        for j in col..3 {
            a[col][j] = ctx.mul(&a[col][j], &inv);
        }
        b[col] = ctx.mul(&b[col], &inv);
        for r in 0..3 {
            if r == col || a[r][col].is_zero() {
                continue;
            }
            let factor = a[r][col].clone();
            for j in col..3 {
                let term = ctx.mul(&factor, &a[col][j]);
                a[r][j] = ctx.add(&a[r][j], &term);
            }
            let term = ctx.mul(&factor, &b[col]);
            b[r] = ctx.add(&b[r], &term);
        }
    }
    Ok(b)
}

/// Solve the three Section 5.2 anchor equations coefficientwise through
/// `T^(len-1)` for a given target anchor triple.
pub fn solve_anchor_series<'a>(
    ctx: F2Ctx<'a>,
    mark: &Mark,
    target: &AnchorTarget,
    len: usize,
) -> Result<AnchorSeries<'a>, String> {
    if len == 0 {
        return Err("series length must be positive".into());
    }
    let initial = initial_anchor_row(ctx, &mark.zeta)?;
    let (a_series, r0_series, s_series) =
        build_anchor_linear_series(ctx, &initial, target, len);
    let e = build_e_series(ctx, &a_series, &r0_series, &s_series);
    let jac = constant_jacobian(ctx, &mark.zeta, &initial);

    let mut u = F2Series::constant(ctx, len, &mark.zeta);
    let mut g = F2Series::one(ctx, len);
    let mut t = F2Series::zero(ctx, len);

    for order in 1..len {
        let f2 = equation_j(ctx, &u, &g, &t, &e[0], 2);
        let f3 = equation_j(ctx, &u, &g, &t, &e[1], 3);
        let f4 = equation_j(ctx, &u, &g, &t, &e[2], 4);
        if f2.coeff[order].is_zero() && f3.coeff[order].is_zero() && f4.coeff[order].is_zero()
        {
            continue;
        }
        let residual = [
            f2.coeff[order].clone(),
            f3.coeff[order].clone(),
            f4.coeff[order].clone(),
        ];
        let delta = solve_3x3(ctx, jac.clone(), residual)?;
        u.coeff[order] = delta[0].clone();
        g.coeff[order] = delta[1].clone();
        t.coeff[order] = delta[2].clone();
    }

    Ok(AnchorSeries {
        u,
        g,
        t,
        a: a_series,
        r0: r0_series,
        s: s_series,
        e,
    })
}


fn build_xi_series<'a>(
    ctx: F2Ctx<'a>,
    mark: &Mark,
    branch_bit: bool,
    anchor_zeta: &F2mElement,
    target_x: &F2mElement,
    len: usize,
) -> Result<F2Series<'a>, String> {
    let w = branch_parameter(ctx, mark, branch_bit);
    let chi_w = chi_mark(ctx, &w).ok_or_else(|| "chi(w_j) undefined".to_string())?;
    let chi_anchor = chi_mark(ctx, anchor_zeta)
        .ok_or_else(|| "chi(anchor zeta) undefined".to_string())?;
    let xi0 = ctx.add(&chi_w, &chi_anchor);
    let mut xi = F2Series::zero(ctx, len);
    xi.coeff[0] = xi0.clone();
    if len > 1 {
        xi.coeff[1] = ctx.add(target_x, &xi0);
    }
    Ok(xi)
}

/// Solve one branch's ordinate series `Y_j(T)` from
///
/// ```text
///   Y_j^2 + L_j Y_j = R_j,
///   L_j = r0(T) xi_j(T) + a(T),
///   R_j = xi_j(T)^3 + s(T) xi_j(T)^2,
/// ```
///
/// with the initial value read from the marked net entry
/// `W(e_j+2e_o)` in Section 5.2.
pub fn solve_branch_y_series<'a>(
    ctx: F2Ctx<'a>,
    mark: &Mark,
    branch_bit: bool,
    anchor_mark_zeta: &F2mElement,
    anchor_series: &AnchorSeries<'a>,
    target_x: &F2mElement,
    len: usize,
) -> Result<F2Series<'a>, String> {
    if len == 0 {
        return Err("series length must be positive".into());
    }
    let w = branch_parameter(ctx, mark, branch_bit);
    let xi = build_xi_series(ctx, mark, branch_bit, anchor_mark_zeta, target_x, len)?;
    let u_j = solve_branch_u_series(
        ctx,
        mark,
        branch_bit,
        anchor_mark_zeta,
        &anchor_series.u,
        &anchor_series.g,
        &anchor_series.t,
        target_x,
        len,
    )?;
    let _ = u_j;

    let l_series = anchor_series.r0.mul(&xi).add(&anchor_series.a);
    let xi2 = xi.mul(&xi);
    let xi3 = xi2.mul(&xi);
    let r_series = xi3.add(&anchor_series.s.mul(&xi2));

    // Initial ordinate from the Section 5.2 marked net entry:
    // y0 = zeta (1+w)(1+w zeta^2) xi(0)^2 /
    //      [a(0) (1+zeta)^2 (1+w zeta)^2]   in characteristic two.
    let one = ctx.one();
    let zeta = anchor_mark_zeta;
    let xi0 = xi.coeff[0].clone();
    let xi0_sq = ctx.square(&xi0);
    let one_plus_w = ctx.add(&one, &w);
    let zeta2 = ctx.square(zeta);
    let one_plus_wz2 = ctx.add(&one, &ctx.mul(&w, &zeta2));
    let num = ctx.mul(
        &ctx.mul(zeta, &one_plus_w),
        &ctx.mul(&one_plus_wz2, &xi0_sq),
    );
    let one_plus_z = ctx.add(&one, zeta);
    let one_plus_wz = ctx.add(&one, &ctx.mul(&w, zeta));
    let denom = ctx.mul(
        &ctx.mul(&anchor_series.a.coeff[0], &ctx.square(&one_plus_z)),
        &ctx.square(&one_plus_wz),
    );
    if denom.is_zero() {
        return Err("zero ordinate initial denominator".into());
    }
    let y0 = ctx.mul(&num, &ctx.inv(&denom));

    // Verify the initial root; if it is the other root, leave a diagnostic.
    let l0 = l_series.coeff[0].clone();
    let r0_check = ctx.add(
        &ctx.add(&ctx.square(&y0), &ctx.mul(&l0, &y0)),
        &r_series.coeff[0],
    );
    if !r0_check.is_zero() {
        // Some target triples need the conjugate initial root y0 + L0.
        let y0_alt = ctx.add(&y0, &l0);
        let check_alt = ctx.add(
            &ctx.add(&ctx.square(&y0_alt), &ctx.mul(&l0, &y0_alt)),
            &r_series.coeff[0],
        );
        if check_alt.is_zero() {
            return solve_y_with_initial(ctx, &l_series, &r_series, &y0_alt, len);
        }
        return Err("initial marked ordinate does not satisfy Y^2+L Y=R".into());
    }
    solve_y_with_initial(ctx, &l_series, &r_series, &y0, len)
}

fn solve_y_with_initial<'a>(
    ctx: F2Ctx<'a>,
    l_series: &F2Series<'a>,
    r_series: &F2Series<'a>,
    y0: &F2mElement,
    len: usize,
) -> Result<F2Series<'a>, String> {
    let l0 = l_series.coeff[0].clone();
    if l0.is_zero() {
        return Err("L_j(0)=0; coefficientwise ordinate solve is singular".into());
    }
    let l0_inv = ctx.inv(&l0);
    let mut y = F2Series::zero(ctx, len);
    y.coeff[0] = y0.clone();
    for order in 1..len {
        // (Y^2)_order is y_{order/2}^2 when order is even.
        let mut rhs = r_series.coeff[order].clone();
        if order % 2 == 0 {
            let half = order / 2;
            let sq = ctx.square(&y.coeff[half]);
            rhs = ctx.add(&rhs, &sq);
        }
        // Add sum_{i=1}^{order} L_i y_{order-i}.
        for i in 1..=order {
            let term = ctx.mul(&l_series.coeff[i], &y.coeff[order - i]);
            rhs = ctx.add(&rhs, &term);
        }
        y.coeff[order] = ctx.mul(&rhs, &l0_inv);
    }
    Ok(y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binary_ecc::f2m::IrreduciblePoly;
    use crate::cryptanalysis::ecc2k130_l12_marks::choose_marks;

    #[test]
    fn solves_branch_u_series_over_f256() {
        let irr = IrreduciblePoly::deg_8();
        let ctx = F2Ctx { irr: &irr, m: 8 };
        let marks = choose_marks(ctx, 3).unwrap();
        let zeta = marks[0].zeta.clone();
        let target = AnchorTarget {
            a: ctx.add(&zeta, &ctx.one()),
            r0: ctx.square(&zeta),
            s: ctx.add(&ctx.square(&zeta), &ctx.one()),
        };
        let len = 4;
        let anchor = solve_anchor_series(ctx, &marks[0], &target, len).unwrap();
        let x_target = ctx.add(&ctx.square(&zeta), &ctx.one());
        let uj = solve_branch_u_series(
            ctx,
            &marks[1],
            false,
            &zeta,
            &anchor.u,
            &anchor.g,
            &anchor.t,
            &x_target,
            len,
        )
        .unwrap();

        let w = branch_parameter(ctx, &marks[1], false);
        assert_eq!(uj.coeff[0], w);
        // Verify chi_t(U_j) + chi_t(U_o) + gamma^{-2} xi_j = 0.
        let chi_uj = chi_t(&anchor.t, &uj);
        let chi_uo = chi_t(&anchor.t, &anchor.u);
        let lam = lambda_t(&anchor.t);
        let gamma_inv = lam.mul(&anchor.g.inv_unit());
        let gamma_inv_sq = gamma_inv.mul(&gamma_inv);
        let chi_w = chi_mark(ctx, &w).unwrap();
        let chi_z = chi_mark(ctx, &zeta).unwrap();
        let xi0 = ctx.add(&chi_w, &chi_z);
        let mut xi = F2Series::zero(ctx, len);
        xi.coeff[0] = xi0.clone();
        xi.coeff[1] = ctx.add(&x_target, &xi0);
        let check = chi_uj.add(&chi_uo).add(&gamma_inv_sq.mul(&xi));
        for order in 0..len {
            assert!(check.coeff[order].is_zero(), "branch U_j order {order}");
        }
    }


    #[test]
    fn solves_branch_y_series_over_f256() {
        let irr = IrreduciblePoly::deg_8();
        let ctx = F2Ctx { irr: &irr, m: 8 };
        let marks = choose_marks(ctx, 3).unwrap();
        let zeta = marks[0].zeta.clone();
        let target = AnchorTarget {
            a: ctx.add(&zeta, &ctx.one()),
            r0: ctx.square(&zeta),
            s: ctx.add(&ctx.square(&zeta), &ctx.one()),
        };
        let len = 4;
        let anchor = solve_anchor_series(ctx, &marks[0], &target, len).unwrap();
        let x_target = ctx.add(&ctx.square(&zeta), &ctx.one());
        let branch_bit = false;
        let y = solve_branch_y_series(
            ctx,
            &marks[1],
            branch_bit,
            &zeta,
            &anchor,
            &x_target,
            len,
        )
        .unwrap();
        let xi = build_xi_series(ctx, &marks[1], branch_bit, &zeta, &x_target, len).unwrap();
        let l = anchor.r0.mul(&xi).add(&anchor.a);
        let xi2 = xi.mul(&xi);
        let r = xi2.mul(&xi).add(&anchor.s.mul(&xi2));
        let y2 = y.mul(&y);
        let check = y2.add(&l.mul(&y)).add(&r);
        for order in 0..len {
            assert!(check.coeff[order].is_zero(), "ordinate equation order {order}");
        }
    }

    #[test]
    fn solves_anchor_series_coefficientwise_over_f256() {
        let irr = IrreduciblePoly::deg_8();
        let ctx = F2Ctx {
            irr: &irr,
            m: 8,
        };
        let marks = choose_marks(ctx, 2).unwrap();
        let zeta = marks[0].zeta.clone();
        let target = AnchorTarget {
            a: ctx.add(&zeta, &ctx.one()),
            r0: ctx.square(&zeta),
            s: ctx.add(&ctx.square(&zeta), &ctx.one()),
        };
        let len = 4;
        let sol = solve_anchor_series(ctx, &marks[0], &target, len).unwrap();
        assert_eq!(sol.u.coeff[0], zeta);
        assert_eq!(sol.g.coeff[0], ctx.one());
        assert!(sol.t.coeff[0].is_zero());

        // Check all three equations through the requested order.
        for order in 0..len {
            let f2 = equation_j(ctx, &sol.u, &sol.g, &sol.t, &sol.e[0], 2);
            let f3 = equation_j(ctx, &sol.u, &sol.g, &sol.t, &sol.e[1], 3);
            let f4 = equation_j(ctx, &sol.u, &sol.g, &sol.t, &sol.e[2], 4);
            assert!(f2.coeff[order].is_zero(), "F2 order {order}");
            assert!(f3.coeff[order].is_zero(), "F3 order {order}");
            assert!(f4.coeff[order].is_zero(), "F4 order {order}");
        }
    }
}


/// Solve one branch's vertical coordinate series `U_j(T)` from the Section
/// 5.2 equation
///
/// ```text
///   chi_t(U_j) = chi_t(U_o) + gamma^{-2} xi_j(T),   U_j(0) = w_j,
/// ```
///
/// where `gamma = g / lambda_t`, and `xi_j(T)` runs linearly from
/// `chi(w_j) - chi(zeta)` to the target abscissa `x_j`.
pub fn solve_branch_u_series<'a>(
    ctx: F2Ctx<'a>,
    mark: &Mark,
    branch_bit: bool,
    anchor_zeta: &F2mElement,
    anchor_u: &F2Series<'a>,
    g: &F2Series<'a>,
    t: &F2Series<'a>,
    target_x: &F2mElement,
    len: usize,
) -> Result<F2Series<'a>, String> {
    if len == 0 {
        return Err("series length must be positive".into());
    }
    let w = branch_parameter(ctx, mark, branch_bit);
    let chi_w = chi_mark(ctx, &w).ok_or_else(|| "chi(w_j) undefined".to_string())?;

    // xi_j(T) line: constant chi(w_j)-chi(zeta), target at T=1.
    let raw_anchor_chi = chi_mark(ctx, anchor_zeta)
        .ok_or_else(|| "chi(anchor zeta) undefined".to_string())?;
    let xi0 = ctx.add(&chi_w, &raw_anchor_chi);
    let mut xi = F2Series::zero(ctx, len);
    xi.coeff[0] = xi0.clone();
    if len > 1 {
        xi.coeff[1] = ctx.add(target_x, &xi0);
    }

    let lam = lambda_t(t);
    let inv_g = g.inv_unit();
    let gamma_inv = lam.mul(&inv_g);
    let gamma_inv_sq = gamma_inv.mul(&gamma_inv);
    let anchor_chi_t = chi_t(t, anchor_u);
    let rhs_extra = gamma_inv_sq.mul(&xi);

    let mut uj = F2Series::constant(ctx, len, &w);
    // Derivative of chi_0(U)=U/(1+U)^2 is (1+U)^{-2}; its inverse is
    // (1+w)^2.
    let one = ctx.one();
    let one_plus_w = ctx.add(&one, &w);
    let inverse_derivative = ctx.square(&one_plus_w);

    for order in 1..len {
        let chi_uj = chi_t(t, &uj);
        let residual = chi_uj
            .add(&anchor_chi_t)
            .add(&rhs_extra)
            .coeff[order]
            .clone();
        if residual.is_zero() {
            continue;
        }
        uj.coeff[order] = ctx.mul(&residual, &inverse_derivative);
    }

    Ok(uj)
}
