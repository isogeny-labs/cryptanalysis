use super::{EvaluationMethod, Polynomial};
use crate::Result;

/// Opt-in alternatives to the original integer-polynomial batch selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LongBatchPolicy {
    /// Lower the minimum term count for long batches in the unit box.
    LowerThreshold,
    /// Apply the same relaxation only when wide Horner gaps are frequent.
    CheckGaps,
}

impl Polynomial {
    /// Count Horner scale exponents greater than one, including each node's
    /// final shift from its minimum exponent down to zero. No plan is built.
    ///
    /// In lexicographic order, a term starts new nodes below the first
    /// differing axis. Earlier axes have already contributed their gaps.
    pub fn wide_gap_count(&self) -> usize {
        let mut previous: &[u32] = &[];
        let mut count = 0;
        for (current, _) in &self.terms {
            let common = previous
                .iter()
                .zip(current)
                .take_while(|(a, b)| a == b)
                .count();
            let mut start = common;
            if let Some(&low) = previous.get(common) {
                // Canonical terms are sorted and distinct.
                count += usize::from(current[common] - low > 1);
                start += 1;
            }
            count += current[start..].iter().filter(|&&e| e > 1).count();
            previous = current;
        }
        count
    }

    /// Experimental decision for large batches of small-coefficient integer
    /// polynomials. The original selector remains the default outside the
    /// candidate bands. Construction and arithmetic can still fail.
    pub fn suggest_long_batch_method(
        &self,
        radii: &[i128],
        queries: usize,
        policy: LongBatchPolicy,
    ) -> Result<EvaluationMethod> {
        let baseline = self.suggest_method(radii, queries)?;
        let terms = self.terms.len();
        let candidate = matches!(
            (self.dimension, terms, queries),
            (3, 64..128, 1024..) | (4, 200..400, 2048..)
        );
        if baseline == EvaluationMethod::Horner
            && candidate
            && radii.iter().all(|&radius| radius == 1)
            && (policy == LongBatchPolicy::LowerThreshold
                || self.wide_gap_count() >= terms.div_ceil(3))
        {
            return Ok(EvaluationMethod::Taylor);
        }
        Ok(baseline)
    }
}

#[cfg(test)]
mod tests {
    use super::{EvaluationMethod::*, LongBatchPolicy::*, Polynomial};
    use crate::Error;
    use std::collections::{BTreeMap, BTreeSet};

    // Direct definition, independent of the one-pass scan.
    fn reference(polynomial: &Polynomial) -> usize {
        let mut groups = BTreeMap::new();
        for (powers, _) in &polynomial.terms {
            for axis in 0..powers.len() {
                groups
                    .entry(&powers[..axis])
                    .or_insert_with(|| BTreeSet::from([0]))
                    .insert(powers[axis]);
            }
        }
        groups
            .values()
            .map(|exponents| {
                exponents
                    .iter()
                    .zip(exponents.iter().skip(1))
                    .filter(|&(a, b)| b - a > 1)
                    .count()
            })
            .sum()
    }

    #[test]
    fn all_small_bivariate_supports_match_prefix_sets() {
        for mask in 0..512 {
            let terms = (0..9)
                .filter(|i| (1 << i) & mask != 0)
                .map(|i| (vec![i / 3, i % 3], 1))
                .collect();
            let p = Polynomial::new(2, terms).unwrap();
            assert_eq!(p.wide_gap_count(), reference(&p), "mask {mask}");
        }
        let p = Polynomial::new(0, vec![(vec![], 2)]).unwrap();
        assert_eq!(p.wide_gap_count(), 0);
        let p = Polynomial::new(1, vec![(vec![u32::MAX], 3), (vec![1], 2), (vec![1], -2)]).unwrap();
        assert_eq!(p.wide_gap_count(), 1);
    }

    #[test]
    fn spacing_changes_only_the_opt_in_decision() {
        for (dim, terms, start) in [(3, 72, 1024), (4, 240, 2048)] {
            for (step, expected) in [(1, Horner), (3, Taylor)] {
                let p = Polynomial::new(
                    dim,
                    (0..terms)
                        .map(|i| {
                            let mut powers = vec![0; dim];
                            powers[dim - 2] = i / 3;
                            powers[dim - 1] = i % 3 * step;
                            (powers, -1)
                        })
                        .collect(),
                )
                .unwrap();
                let decide = |r: &[i128], n, policy| p.suggest_long_batch_method(r, n, policy);
                let radii = vec![1; dim];
                assert_eq!(p.wide_gap_count(), reference(&p));
                assert_eq!(p.suggest_method(&radii, start), Ok(Horner));
                assert_eq!(decide(&radii, start, CheckGaps), Ok(expected));
                assert_eq!(decide(&radii, start, LowerThreshold), Ok(Taylor));
                assert_eq!(decide(&radii, start - 1, CheckGaps), Ok(Horner));
                assert_eq!(decide(&vec![2; dim], start, CheckGaps), Ok(Horner));
                assert_eq!(decide(&[], start, CheckGaps), Err(Error::Dimension));
                assert_eq!(
                    decide(&vec![-1; dim], start, CheckGaps),
                    Err(Error::InvalidBound)
                );
            }
        }
    }
}
