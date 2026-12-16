//! Exact construction of the common shell weights in the original preprint.
//! It keeps a span of truncated theta products after every coordinate rather
//! than enumerating all tuples of residue labels.

use super::{inverse, BigUint, FieldElement};
use std::collections::BTreeMap;

struct Shells {
    radix: usize,
    shear: i64,
    cross: i64,
    precision: usize,
    zero: FieldElement,
    one: FieldElement,
}

impl Shells {
    fn parameters(a: u32, dimensions: usize, characteristic: u64) -> Option<Self> {
        if dimensions == 0 || a < 2 || characteristic < 2 {
            return None;
        }
        let a = i64::from(a);
        let (cross, shear, discriminant_factor) = if characteristic == 2 {
            (1, -a, 3)
        } else {
            (0, a, 4)
        };
        if (cross == 1 && a % 3 != 0) || (cross == 0 && a % 2 != 0) {
            return None;
        }
        let radix =
            usize::try_from(shear.checked_mul(shear)?.checked_sub(cross * shear)? + 1).ok()?;
        let level = radix.checked_mul(discriminant_factor)?;
        if u64::try_from(level).ok()?.is_multiple_of(characteristic) {
            return None;
        }
        let precision = dimensions.checked_mul(level.checked_mul(level)?)? / 12;
        let modulus = BigUint::from(characteristic);
        Some(Self {
            radix,
            shear,
            cross,
            precision,
            zero: FieldElement::zero(modulus.clone()),
            one: FieldElement::one(modulus),
        })
    }

    fn theta(&self) -> Vec<Vec<FieldElement>> {
        let mut rows = vec![vec![self.zero.clone(); self.precision + 1]; self.radix];
        let radius = (2 * self.precision).isqrt() as i64;
        for v in -radius..=radius {
            for w in -radius..=radius {
                let degree = (v * v + self.cross * v * w + w * w) as usize;
                if degree <= self.precision {
                    let label = (v + self.shear * w).rem_euclid(self.radix as i64) as usize;
                    rows[label][degree] = rows[label][degree].add(&self.one);
                }
            }
        }
        rows
    }

    fn multiply(&self, a: &[FieldElement], b: &[FieldElement]) -> Vec<FieldElement> {
        let mut product = vec![self.zero.clone(); self.precision + 1];
        for (i, x) in a.iter().enumerate().filter(|(_, x)| !x.is_zero()) {
            for (j, y) in b
                .iter()
                .take(product.len() - i)
                .enumerate()
                .filter(|(_, y)| !y.is_zero())
            {
                product[i + j] = product[i + j].add(&x.mul(y));
            }
        }
        product
    }

    /// Augmented echelon basis of linear equations on the unknown weights.
    /// The final coordinate is the value that the functional must return.
    fn insert(
        &self,
        basis: &mut [Option<Vec<FieldElement>>],
        mut candidate: Vec<FieldElement>,
    ) -> Option<()> {
        for pivot in 0..basis.len() {
            if candidate[pivot].is_zero() {
                continue;
            }
            if let Some(row) = &basis[pivot] {
                let multiplier = candidate[pivot].clone();
                for (value, coefficient) in candidate[pivot..].iter_mut().zip(&row[pivot..]) {
                    *value = value.sub(&multiplier.mul(coefficient));
                }
            } else {
                let scale = inverse(&candidate[pivot])?;
                for value in &mut candidate[pivot..] {
                    *value = value.mul(&scale);
                }
                basis[pivot] = Some(candidate);
                return Some(());
            }
        }
        candidate.last()?.is_zero().then_some(())
    }

    fn weights(&self, dimensions: usize, theta: &[Vec<FieldElement>]) -> Option<Vec<FieldElement>> {
        let slots = self.precision + 1;
        let mut basis = vec![None; slots];
        let mut unit = vec![self.zero.clone(); slots + 1];
        unit[0] = self.one.clone();
        unit[slots] = self.one.clone();
        basis[0] = Some(unit);
        for _ in 0..dimensions {
            let mut next = vec![None; slots];
            for equation in basis.into_iter().flatten() {
                for label in theta {
                    let mut product = self.multiply(&equation[..slots], label);
                    product.push(equation[slots].clone());
                    self.insert(&mut next, product)?;
                }
            }
            basis = next;
        }

        let mut result = vec![self.zero.clone(); slots];
        for (pivot, equation) in basis.into_iter().enumerate().rev() {
            if let Some(equation) = equation {
                result[pivot] = (pivot + 1..slots).fold(equation[slots].clone(), |rhs, j| {
                    rhs.sub(&equation[j].mul(&result[j]))
                });
            }
        }
        Some(result)
    }

    fn evaluate(&self, row: &[FieldElement], weights: &[FieldElement]) -> FieldElement {
        row.iter()
            .zip(weights)
            .fold(self.zero.clone(), |sum, (c, w)| sum.add(&c.mul(w)))
    }
}

/// Enumerate one redundant-digit level, collecting the next target after
/// subtraction and exact division by the odd radix. This is a small control
/// for the common-ball reduction, not used to build the theta span.
fn digit_level(
    shell: &Shells,
    weights: &[FieldElement],
    targets: &[i64],
) -> BTreeMap<Vec<i64>, FieldElement> {
    fn visit(
        shell: &Shells,
        weights: &[FieldElement],
        targets: &[i64],
        next: &mut Vec<i64>,
        used: usize,
        out: &mut BTreeMap<Vec<i64>, FieldElement>,
    ) {
        let Some(&target) = targets.get(next.len()) else {
            out.entry(next.clone())
                .and_modify(|value| *value = value.add(&weights[used]))
                .or_insert_with(|| weights[used].clone());
            return;
        };
        let radix = shell.radix as i64;
        let remainder = shell.precision - used;
        let radius = (2 * remainder).isqrt() as i64;
        for v in -radius..=radius {
            for w in -radius..=radius {
                let degree = (v * v + shell.cross * v * w + w * w) as usize;
                let difference = target - v - shell.shear * w;
                if degree > remainder || difference.rem_euclid(radix) != 0 {
                    continue;
                }
                next.push(difference / radix);
                visit(shell, weights, targets, next, used + degree, out);
                next.pop();
            }
        }
    }
    let mut result = BTreeMap::new();
    visit(shell, weights, targets, &mut Vec::new(), 0, &mut result);
    result
}

fn check_common_ball(shell: &Shells, weights: &[FieldElement]) -> Option<bool> {
    let single = Shells::parameters(2, 1, 13)?;
    let single_weights = single.weights(1, &single.theta())?;
    let targets = [18i64, -7];
    let first = digit_level(shell, weights, &targets);
    let mut total = shell.zero.clone();
    // Upper bound for both top digits, using the triangle inequality on
    // the signed low digits in the two truncated shell constraints.
    let bound = |target: i64, levels: u32| {
        let (base, max_digit) = (
            shell.radix as i64,
            (1 + shell.shear.abs()) * (2 * shell.precision).isqrt() as i64,
        );
        let scale = base.pow(levels);
        (target.abs() + max_digit * ((scale - 1) / (base - 1)) + scale - 1) / scale
    };
    let ball = bound(targets[0], 1).pow(2) + bound(targets[1], 2).pow(2);
    for (remaining, coefficient) in first {
        for (carry, next_coefficient) in digit_level(&single, &single_weights, &remaining[1..]) {
            if remaining[0].pow(2) + carry[0].pow(2) > ball {
                return Some(false);
            }
            total = total.add(&coefficient.mul(&next_coefficient));
        }
    }
    Some(total == shell.one)
}

pub(super) fn check_fixture() -> bool {
    let Some(odd) = Shells::parameters(2, 2, 13) else {
        return false;
    };
    let theta = odd.theta();
    let Some(weights) = odd.weights(2, &theta) else {
        return false;
    };
    let published = |z: usize, w: usize| {
        let row = odd.multiply(&theta[z], &theta[w]);
        let f = |value: u8| FieldElement::new(value.into(), odd.one.modulus.clone());
        // Published rational weights [1 at degree 0, -15 at 2, 1/3 at 66],
        // evaluated on every residue pair through the degree-66 bound.
        let published_total = row[0]
            .sub(&f(15).mul(&row[2]))
            .add(&inverse(&f(3)).unwrap().mul(&row[66]));
        published_total == odd.one && odd.evaluate(&row, &weights) == odd.one
    };
    if !(0..odd.radix).all(|z| (0..odd.radix).all(|w| published(z, w)))
        || check_common_ball(&odd, &weights) != Some(true)
    {
        return false;
    }
    let Some(binary) = Shells::parameters(3, 1, 2) else {
        return false;
    };
    let theta = binary.theta();
    let Some(weights) = binary.weights(1, &theta) else {
        return false;
    };
    theta
        .iter()
        .all(|row| binary.evaluate(row, &weights) == binary.one)
}

#[cfg(test)]
mod tests {
    #[test]
    fn common_shell_weights_work_for_every_label_in_both_characteristics() {
        assert!(super::check_fixture());
    }
}
