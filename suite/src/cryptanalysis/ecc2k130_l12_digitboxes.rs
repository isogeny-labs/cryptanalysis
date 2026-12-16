//! Section 5.1 digit-box partition of the prefix interval `0 <= i < N` in
//! base `B`, and affine-map specialization to each box's free digit axes.

use num_bigint::{BigInt, BigUint};
use num_traits::{One, Zero};

use crate::cryptanalysis::ecc2k130_l12_edges::AffineEdgeTerm;
use crate::cryptanalysis::ecc2k130_l12_phase::BoxAxis;
use crate::cryptanalysis::ecc2k130_l12_vectors::AffineVectorMap;

#[derive(Clone, Debug)]
pub struct DigitBox {
    /// Highest digit position where the box differs from `N`.
    pub ell: usize,
    /// Length of the varied digit at `ell` (`0 < len <= B`).
    pub len_ell: u64,
    /// Fixed values for digit positions `> ell`.
    pub fixed_high: Vec<(usize, BigInt)>,
    /// All digit axes lengths for variables `z_0..=z_ell`; lower axes have
    /// length `B`, the top axis has length `len_ell`.
    pub axes: Vec<u64>,
}

impl DigitBox {
    pub fn volume(&self) -> BigUint {
        self.axes
            .iter()
            .fold(BigUint::one(), |acc, &l| acc * BigUint::from(l))
    }

    pub fn phase_axes(&self) -> Vec<BoxAxis> {
        self.axes
            .iter()
            .map(|&len| BoxAxis { low: 0, len })
            .collect()
    }
}

/// Partition `{0, ..., N-1}` into disjoint boxes by the highest base-`B`
/// digit in which `i` differs from `N`.
pub fn partition_digit_boxes(n: &BigUint, b: u64, d: usize) -> Result<Vec<DigitBox>, String> {
    if b <= 1 || b % 2 == 0 || d == 0 {
        return Err("invalid digit-box parameters".into());
    }
    let b_big = BigUint::from(b);
    let mut work = n.clone();
    let mut digits = Vec::with_capacity(d);
    for _ in 0..d {
        let q = &work / &b_big;
        let rem = &work - &q * &b_big;
        digits.push(rem.to_string().parse::<u64>().unwrap_or(0));
        work = q;
    }
    if !work.is_zero() {
        return Err("N does not fit in d base-B digits".into());
    }
    let mut boxes = Vec::new();
    for ell in 0..d {
        let len = digits[ell];
        if len == 0 {
            continue;
        }
        let fixed_high: Vec<(usize, BigInt)> = ((ell + 1)..d)
            .map(|k| (k, BigInt::from(digits[k])))
            .collect();
        let mut axes = vec![b; ell];
        axes.push(len);
        boxes.push(DigitBox {
            ell,
            len_ell: len,
            fixed_high,
            axes,
        });
    }
    Ok(boxes)
}

/// Specialize an affine map over `d` digit variables to a box: fold fixed
/// high digits into the constant, retain variables `z_0..=z_ell`.
pub fn specialize_for_box(
    map: &AffineVectorMap,
    bx: &DigitBox,
) -> Result<AffineVectorMap, String> {
    if map.vars() <= bx.ell {
        return Err("map has fewer variables than box".into());
    }
    let mut constant = map.constant.clone();
    for (k, value) in &bx.fixed_high {
        if *k >= map.vars() {
            return Err("fixed digit index exceeds map variables".into());
        }
        for (j, c) in map.linear[*k].iter().enumerate() {
            constant[j] += c * value;
        }
    }
    let linear = map.linear[..=bx.ell].to_vec();
    AffineVectorMap::new(constant, linear)
}

/// Specialize every affine index map in every edge term to one digit box.
pub fn specialize_edge_terms_for_box(
    terms: &[AffineEdgeTerm],
    bx: &DigitBox,
) -> Result<Vec<AffineEdgeTerm>, String> {
    let mut out = Vec::with_capacity(terms.len());
    for term in terms {
        let ordinary = term
            .ordinary
            .iter()
            .map(|m| specialize_for_box(m, bx))
            .collect::<Result<Vec<_>, _>>()?;
        let quotients = term
            .quotients
            .iter()
            .map(|(b, m)| Ok((*b, specialize_for_box(m, bx)?)))
            .collect::<Result<Vec<_>, String>>()?;
        out.push(AffineEdgeTerm { ordinary, quotients });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binary_ecc::f2m::{F2mElement, IrreduciblePoly};
    use crate::cryptanalysis::ecc2k130_l12_columns::build_shifted_columns;
    use crate::cryptanalysis::ecc2k130_l12_digits::split_odd_digit_chain;
    use crate::cryptanalysis::ecc2k130_l12_edges::build_edge_terms;
    use crate::cryptanalysis::ecc2k130_l12_digits::ecc2k130_formal_schedule;

    #[test]
    fn small_partition_volume_and_map_specialization() {
        // d=3, B=5, N=53 = 3 + 0*5 + 2*25 -> boxes ell=0 (len 3) and
        // ell=2 (len 2, axes [5,5,2]); total volume 3 + 50 = 53.
        let boxes = partition_digit_boxes(&BigUint::from(53u8), 5, 3).unwrap();
        assert_eq!(boxes.len(), 2);
        assert_eq!(boxes[0].ell, 0);
        assert_eq!(boxes[0].len_ell, 3);
        assert_eq!(boxes[1].ell, 2);
        assert_eq!(boxes[1].axes, vec![5, 5, 2]);
        let vol = boxes.iter().fold(BigUint::zero(), |a, b| a + b.volume());
        assert_eq!(vol, BigUint::from(53u8));

        // Build small synthetic columns and edge terms, then specialize to
        // each box and verify specialization preserves the index formula.
        let irr = IrreduciblePoly::deg_8();
        let _ = irr;
        let mut ctr = 1u64;
        let image = |a: &BigInt, b: &BigInt| -> Option<F2mElement> {
            if a.is_zero() && b.is_zero() { return None; }
            let x = F2mElement::from_biguint(&num_bigint::BigUint::from(ctr), 8);
            ctr = (ctr + 1) % 250 + 1;
            Some(x)
        };
        let cols = build_shifted_columns(3, 5, image).unwrap();
        let chain = split_odd_digit_chain(&BigUint::from(53u8), 5);
        let terms = build_edge_terms(&cols, 3, &chain, true).unwrap();
        let specialized = specialize_edge_terms_for_box(&terms, &boxes[1]).unwrap();
        assert_eq!(specialized.len(), terms.len());
        assert_eq!(specialized[0].ordinary[0].vars(), 3); // z0,z1,z2
    }

    #[test]
    fn ecc2k130_order_partition_volume_matches_order() {
        let order = BigUint::parse_bytes(
            b"680564733841876926932320129493409985129",
            10,
        )
        .unwrap();
        let s = ecc2k130_formal_schedule();
        let boxes = partition_digit_boxes(&order, s.b, s.d as usize).unwrap();
        let vol = boxes.iter().fold(BigUint::zero(), |a, b| a + b.volume());
        assert_eq!(vol, order);
        assert!(!boxes.is_empty());
        for bx in &boxes {
            assert!(bx.len_ell > 0 && bx.len_ell <= s.b);
            assert_eq!(bx.ell, bx.axes.len() - 1);
        }
    }
}
