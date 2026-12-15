use super::{Polynomial, Term};
use crate::{Error, Result};

/// A sparse multivariate Horner program. Compiling groups terms by exponent
/// once, and evaluation pays for the gaps between adjacent powers.
pub struct HornerPolynomial {
    dimension: usize,
    root: Node,
}

enum Node {
    Constant(i128),
    Axis(Vec<(u32, Node)>),
}

impl HornerPolynomial {
    pub(super) fn new(polynomial: &Polynomial) -> Self {
        let root = if polynomial.terms.is_empty() {
            Node::Constant(0)
        } else {
            Node::compile(&polynomial.terms, 0, polynomial.dimension)
        };
        Self {
            dimension: polynomial.dimension,
            root,
        }
    }

    /// Evaluate exactly, with checked intermediate arithmetic.
    pub fn evaluate(&self, point: &[i128]) -> Result<i128> {
        if point.len() != self.dimension {
            return Err(Error::Dimension);
        }
        self.root.evaluate(point)
    }
}

impl Node {
    fn compile(terms: &[Term], axis: usize, dimension: usize) -> Self {
        if axis == dimension {
            return Self::Constant(terms[0].1);
        }
        let groups = terms.chunk_by(|a, b| a.0[axis] == b.0[axis]);
        Self::Axis(
            groups
                .rev()
                .map(|group| (group[0].0[axis], Self::compile(group, axis + 1, dimension)))
                .collect(),
        )
    }

    fn evaluate(&self, point: &[i128]) -> Result<i128> {
        let groups = match self {
            Self::Constant(value) => return Ok(*value),
            Self::Axis(groups) => groups,
        };
        let (&x, remaining) = point.split_first().ok_or(Error::Dimension)?;
        let ((exponent, leading), rest) = groups.split_first().expect("axis has a leading term");
        let mut previous = *exponent;
        let mut value = leading.evaluate(remaining)?;
        for (exponent, coefficient) in rest {
            value = scale(value, x, previous - exponent)?
                .checked_add(coefficient.evaluate(remaining)?)
                .ok_or(Error::Overflow)?;
            previous = *exponent;
        }
        scale(value, x, previous)
    }
}

fn scale(value: i128, x: i128, exponent: u32) -> Result<i128> {
    if exponent == 0 || value == 0 {
        return Ok(value);
    }
    let power = x.checked_pow(exponent).ok_or(Error::Overflow)?;
    value.checked_mul(power).ok_or(Error::Overflow)
}
