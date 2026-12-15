use super::Polynomial;
use crate::{Error, Result};

/// An advisory choice for a batch, before either plan has been built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvaluationMethod {
    Horner,
    Taylor,
}

impl Polynomial {
    /// Select a method using the frozen integer-polynomial experiment thresholds.
    ///
    /// Intended for coefficients of magnitude 1–3 and factored Taylor bases
    /// (2, 3, 5). The decision does not check arithmetic or plan budgets.
    /// Callers must still handle errors from construction and evaluation.
    pub fn suggest_method(&self, radii: &[i128], queries: usize) -> Result<EvaluationMethod> {
        if radii.len() != self.dimension {
            return Err(Error::Dimension);
        }
        if radii.iter().any(|&r| r < 0) {
            return Err(Error::InvalidBound);
        }
        Ok(choose(radii, self.terms.len(), queries))
    }
}

fn choose(radii: &[i128], terms: usize, queries: usize) -> EvaluationMethod {
    use EvaluationMethod::*;

    let threshold = match (radii.len(), queries) {
        (1 | 2, 512..) => 40,
        (3, 512..) => 128,
        (4, 512..) => 400,
        (2, 112..) => 128,
        (3, 112..) => 200,
        (4, 112..) => 1024,
        _ => return Horner,
    };
    if terms >= threshold && radii.iter().all(|&r| r == 1) {
        Taylor
    } else {
        Horner
    }
}

#[cfg(test)]
mod tests {
    use super::{choose, EvaluationMethod::*, Polynomial};
    use crate::Error;

    #[test]
    fn thresholds_and_box_restrictions() {
        for (dimension, queries, minimum) in [
            (1, 512, 40),
            (2, 512, 40),
            (3, 512, 128),
            (4, 512, 400),
            (2, 112, 128),
            (3, 112, 200),
            (4, 112, 1024),
        ] {
            let mut radii = vec![1; dimension];
            assert_eq!(choose(&radii, minimum, queries), Taylor);
            assert_eq!(choose(&radii, minimum - 1, queries), Horner);
            assert_eq!(choose(&radii, minimum, queries - 1), Horner);
            radii[dimension - 1] = 2;
            assert_eq!(choose(&radii, minimum, queries), Horner);
        }
        assert_eq!(choose(&[], 1024, 8192), Horner);
        assert_eq!(choose(&[1; 5], 1024, 8192), Horner);
    }

    #[test]
    fn count_after_normalization_and_reject_bad_boxes() {
        let mut terms: Vec<_> = (0..40).map(|e| (vec![e], 1)).collect();
        let full = Polynomial::new(1, terms.clone()).unwrap();
        assert_eq!(full.suggest_method(&[1], 512), Ok(Taylor));
        terms.push((vec![12], -1));
        let reduced = Polynomial::new(1, terms).unwrap();
        assert_eq!(reduced.suggest_method(&[1], 512), Ok(Horner));
        assert_eq!(full.suggest_method(&[], 512), Err(Error::Dimension));
        assert_eq!(full.suggest_method(&[-1], 512), Err(Error::InvalidBound));
    }
}
