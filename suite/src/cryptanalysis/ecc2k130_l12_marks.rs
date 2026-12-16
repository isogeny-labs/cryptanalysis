//! Section 5.2 mark selection for the formal ECCSolve construction.
//!
//! Scans distinct field elements `zeta` with distinct values
//! `chi(zeta) = zeta / (1 - zeta)^2`, excluding `0`, `-1` and cube roots of
//! unity.  In characteristic two, `-1 = 1` and `-` is `+`.  The reciprocal
//! `1/zeta` has the same `chi` value, so distinctness automatically excludes
//! reciprocal collisions.

use num_bigint::BigUint;

use crate::binary_ecc::f2m::F2mElement;
use crate::cryptanalysis::ecc2k130_l12::F2Ctx;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    pub zeta: F2mElement,
    pub chi: F2mElement,
}

/// `chi(z) = z / (1+z)^2` in characteristic two.
pub fn chi_mark(ctx: F2Ctx<'_>, z: &F2mElement) -> Option<F2mElement> {
    let one = ctx.one();
    let denom_base = ctx.add(&one, z);
    if denom_base.is_zero() {
        return None;
    }
    let denom = ctx.mul(&denom_base, &denom_base);
    if denom.is_zero() {
        return None;
    }
    Some(ctx.mul(z, &ctx.inv(&denom)))
}

fn cannot_be_zero_value(ctx: F2Ctx<'_>, z: &F2mElement) -> bool {
    // Exclude 0 and 1 (0 and -1 are the same exclusions in characteristic 2).
    if z.is_zero() {
        return false;
    }
    let one = ctx.one();
    if z == &one {
        return false;
    }
    // Exclude cube roots of unity: z^2 + z + 1 != 0.
    let z2 = ctx.square(z);
    let poly_plus = ctx.add(&z2, z);
    let poly = ctx.add(&poly_plus, &one);
    if poly.is_zero() {
        return false;
    }
    true
}

/// Select `count` marks using the formal scan order over the polynomial
/// basis (nonnegative integers ascending).
pub fn choose_marks(ctx: F2Ctx<'_>, count: usize) -> Result<Vec<Mark>, String> {
    if count == 0 {
        return Ok(Vec::new());
    }
    if ctx.m == 0 {
        return Err("zero-degree field has no marks".into());
    }
    let max_elements: u128 = 1u128 << ctx.m.min(127);
    let mut out: Vec<Mark> = Vec::with_capacity(count);
    let mut trials = 0u128;
    let scan_limit = (max_elements).min(100_000u128 + (count as u128) * 64);
    while trials < scan_limit {
        let value = BigUint::from(trials);
        trials += 1;
        let z = F2mElement::from_biguint(&value, ctx.m);
        if !cannot_be_zero_value(ctx, &z) {
            continue;
        }
        let Some(chi) = chi_mark(ctx, &z) else {
            continue;
        };
        if out.iter().any(|m| m.chi == chi) {
            continue;
        }
        out.push(Mark { zeta: z, chi });
        if out.len() == count {
            return Ok(out);
        }
    }
    Err(format!(
        "insufficient marks after {trials} trials: found {} of {count}",
        out.len()
    ))
}

/// The branch parameter `w_j = zeta^{2*eps - 1}`: reciprocal for `eps=0`,
/// `zeta` itself for `eps=1`.
pub fn branch_parameter(ctx: F2Ctx<'_>, mark: &Mark, branch_bit: bool) -> F2mElement {
    if branch_bit {
        mark.zeta.clone()
    } else {
        ctx.inv(&mark.zeta)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binary_ecc::f2m::IrreduciblePoly;

    #[test]
    fn selects_distinct_marks_over_f256() {
        let irr = IrreduciblePoly::deg_8();
        let ctx = F2Ctx {
            irr: &irr,
            m: 8,
        };
        let marks = choose_marks(ctx, 10).unwrap();
        assert_eq!(marks.len(), 10);
        for i in 0..marks.len() {
            assert!(!marks[i].zeta.is_zero());
            assert_ne!(marks[i].zeta, ctx.one());
            for j in 0..i {
                assert_ne!(marks[i].chi, marks[j].chi);
            }
        }
        // Reciprocal has the same chi and is rejected separately by the
        // distinctness list if encountered.
        let inv_z = ctx.inv(&marks[0].zeta);
        assert_eq!(chi_mark(ctx, &inv_z).unwrap(), marks[0].chi);
    }
}
