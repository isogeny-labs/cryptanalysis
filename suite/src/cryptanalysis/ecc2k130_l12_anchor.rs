//! Section 5.2 initial anchor row and branch parameters for the formal
//! ECCSolve series curves, in characteristic two.
//!
//! For a selected mark `zeta` the prescribed initial row is
//!
//! ```text
//!   E_j(0) = zeta^{j(j-1)/2} (1 + zeta^j) / (1 + zeta)^{j^2},  j = 2,3,4,
//!   (E_2,E_3,E_4) = (a, s a^2, a^4 (r0 s + a)),
//! ```
//!
//! where all minus signs become plus in characteristic two.  The operation
//! returns `(a(0), r0(0), s(0))` and the branch-normalized parameters `w_j`.

use crate::binary_ecc::f2m::F2mElement;
use crate::cryptanalysis::ecc2k130_l12::F2Ctx;
use crate::cryptanalysis::ecc2k130_l12_marks::{branch_parameter, Mark};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnchorRow {
    pub a0: F2mElement,
    pub r0: F2mElement,
    pub s0: F2mElement,
    pub e2: F2mElement,
    pub e3: F2mElement,
    pub e4: F2mElement,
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

fn initial_ej(ctx: F2Ctx<'_>, zeta: &F2mElement, j: u64) -> Result<F2mElement, String> {
    let one = ctx.one();
    let z_pow_j = pow_u64(ctx, zeta, j);
    let numerator = ctx.add(&one, &z_pow_j);
    let denom_base = ctx.add(&one, zeta);
    if denom_base.is_zero() {
        return Err("zeta = -1 excluded by mark scan".into());
    }
    let denom = pow_u64(ctx, &denom_base, j * j);
    if denom.is_zero() {
        return Err("zero denominator in anchor row".into());
    }
    let z_comb = pow_u64(ctx, zeta, j * (j - 1) / 2);
    let numer = ctx.mul(&z_comb, &numerator);
    let ej = ctx.mul(&numer, &ctx.inv(&denom));
    if ej.is_zero() {
        return Err(format!("initial E_{j} vanished (cube-root/zeta exclusion)"));
    }
    Ok(ej)
}

/// Compute `(a(0), r0(0), s(0))` from the anchor mark `zeta`.
pub fn initial_anchor_row(ctx: F2Ctx<'_>, zeta: &F2mElement) -> Result<AnchorRow, String> {
    let e2 = initial_ej(ctx, zeta, 2)?;
    let e3 = initial_ej(ctx, zeta, 3)?;
    let e4 = initial_ej(ctx, zeta, 4)?;

    let a0 = e2.clone();
    let a2 = ctx.square(&a0);
    let a4 = ctx.square(&a2);
    let s0 = ctx.mul(&e3, &ctx.inv(&a2));
    if s0.is_zero() {
        return Err("initial s(0) is zero".into());
    }
    // E4 / a^4 = r0*s + a  =>  r0 = (E4/a^4 + a) / s.
    let e4_scaled = ctx.mul(&e4, &ctx.inv(&a4));
    let r0 = ctx.mul(&ctx.add(&e4_scaled, &a0), &ctx.inv(&s0));
    Ok(AnchorRow {
        a0,
        r0,
        s0,
        e2,
        e3,
        e4,
    })
}

/// Branch parameters `w_j` with `w_0 = zeta_0` and
/// `w_j = zeta_j^{2*bit - 1}` for `j >= 1`, as in Section 5.2.
pub fn branch_parameters(
    ctx: F2Ctx<'_>,
    marks: &[Mark],
    branch_bits: &[bool],
) -> Result<Vec<F2mElement>, String> {
    if marks.is_empty() {
        return Err("need at least the anchor mark".into());
    }
    if branch_bits.len() + 1 != marks.len() {
        return Err("branch bit vector must have length marks.len()-1".into());
    }
    let mut w = Vec::with_capacity(marks.len());
    w.push(marks[0].zeta.clone());
    for (j, &bit) in branch_bits.iter().enumerate() {
        w.push(branch_parameter(ctx, &marks[j + 1], bit));
    }
    Ok(w)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binary_ecc::f2m::IrreduciblePoly;
    use crate::cryptanalysis::ecc2k130_l12_marks::choose_marks;

    #[test]
    fn anchor_row_satisfies_equations() {
        let irr = IrreduciblePoly::deg_8();
        let ctx = F2Ctx {
            irr: &irr,
            m: 8,
        };
        let marks = choose_marks(ctx, 4).unwrap();
        let row = initial_anchor_row(ctx, &marks[0].zeta).unwrap();
        // E2 = a
        assert_eq!(row.e2, row.a0);
        // E3 = s a^2
        let a2 = ctx.square(&row.a0);
        assert_eq!(row.e3, ctx.mul(&row.s0, &a2));
        // E4 = a^4 (r0 s + a)
        let a4 = ctx.square(&a2);
        let inside = ctx.add(&ctx.mul(&row.r0, &row.s0), &row.a0);
        assert_eq!(row.e4, ctx.mul(&a4, &inside));

        let bits = vec![false, true, false];
        let branch = branch_parameters(ctx, &marks, &bits).unwrap();
        assert_eq!(branch.len(), marks.len());
        assert_eq!(branch[0], marks[0].zeta);
        assert_eq!(branch[1], ctx.inv(&marks[1].zeta));
        assert_eq!(branch[2], marks[2].zeta);
    }
}
