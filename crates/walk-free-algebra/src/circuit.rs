use crate::{Error, Result};
use std::collections::HashMap;

fn multiply_mod(a: u64, b: u64, modulus: u64) -> u64 {
    (u128::from(a) * u128::from(b) % u128::from(modulus)) as u64
}

fn add_mod(a: u64, b: u64, modulus: u64) -> u64 {
    ((u128::from(a) + u128::from(b)) % u128::from(modulus)) as u64
}

fn subtract_mod(a: u64, b: u64, modulus: u64) -> u64 {
    if a >= b {
        a - b
    } else {
        modulus - (b - a)
    }
}

/// Reference expansion in increasing degree order.
pub fn dense_product(roots: &[u64], modulus: u64) -> Result<Vec<u64>> {
    if modulus <= 1 {
        return Err(Error::InvalidModulus);
    }
    let mut coefficients = vec![1];
    for root in roots {
        let root = root % modulus;
        let mut expanded = vec![0; coefficients.len() + 1];
        for (i, &coefficient) in coefficients.iter().enumerate() {
            let term = multiply_mod(coefficient, root, modulus);
            expanded[i] = subtract_mod(expanded[i], term, modulus);
            expanded[i + 1] = add_mod(expanded[i + 1], coefficient, modulus);
        }
        coefficients = expanded;
    }
    Ok(coefficients)
}

pub fn horner(coefficients: &[u64], x: u64, modulus: u64) -> Result<u64> {
    if modulus <= 1 {
        return Err(Error::InvalidModulus);
    }
    let Some((&leading, rest)) = coefficients.split_last() else {
        return Ok(0);
    };
    Ok(rest
        .iter()
        .rev()
        .fold(leading % modulus, |acc, coefficient| {
            add_mod(multiply_mod(acc, x, modulus), *coefficient, modulus)
        }))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Node {
    One,
    Linear(u64),
    Multiply(usize, usize),
}

pub struct ProductCircuit {
    modulus: u64,
    nodes: Vec<Node>,
    outputs: Vec<usize>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CircuitSize {
    pub factor_subtractions: usize,
    pub multiplications: usize,
    pub depth: usize,
    pub retained_values: usize,
    /// Bytes in a binary model with a byte tag and 64-bit values or indexes.
    pub model_bytes: usize,
}

impl ProductCircuit {
    pub fn new(factors: &[Vec<u64>], modulus: u64) -> Result<Self> {
        if modulus <= 1 {
            return Err(Error::InvalidModulus);
        }
        let mut nodes = Vec::new();
        let mut seen = HashMap::new();
        let outputs = factors
            .iter()
            .map(|roots| build(roots, modulus, &mut nodes, &mut seen))
            .collect();
        Ok(Self {
            modulus,
            nodes,
            outputs,
        })
    }

    pub fn evaluate(&self, x: u64) -> Vec<u64> {
        let x = x % self.modulus;
        let mut values = Vec::with_capacity(self.nodes.len());
        for &node in &self.nodes {
            let value = match node {
                Node::One => 1,
                Node::Linear(root) => subtract_mod(x, root, self.modulus),
                Node::Multiply(left, right) => {
                    multiply_mod(values[left], values[right], self.modulus)
                }
            };
            values.push(value);
        }
        self.outputs.iter().map(|&index| values[index]).collect()
    }

    pub fn size(&self) -> CircuitSize {
        let mut depths = Vec::with_capacity(self.nodes.len());
        let mut multiplications = 0;
        let mut factor_subtractions = 0;
        let mut model_bytes = 3 * 8 + 8 * self.outputs.len();
        for &node in &self.nodes {
            model_bytes += 1;
            let depth = match node {
                Node::One => 0,
                Node::Linear(_) => {
                    factor_subtractions += 1;
                    model_bytes += 8;
                    0
                }
                Node::Multiply(left, right) => {
                    multiplications += 1;
                    model_bytes += 16;
                    1 + usize::max(depths[left], depths[right])
                }
            };
            depths.push(depth);
        }
        let depth = self
            .outputs
            .iter()
            .map(|&index| depths[index])
            .max()
            .unwrap_or_default();
        CircuitSize {
            factor_subtractions,
            multiplications,
            depth,
            retained_values: self.nodes.len(),
            model_bytes,
        }
    }
}

fn build(
    roots: &[u64],
    modulus: u64,
    nodes: &mut Vec<Node>,
    seen: &mut HashMap<Node, usize>,
) -> usize {
    let node = match roots {
        [] => Node::One,
        [root] => Node::Linear(root % modulus),
        _ => {
            let (left, right) = roots.split_at(roots.len() / 2);
            let left = build(left, modulus, nodes, seen);
            let right = build(right, modulus, nodes, seen);
            Node::Multiply(left, right)
        }
    };
    *seen.entry(node).or_insert_with(|| {
        nodes.push(node);
        nodes.len() - 1
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_factor_and_empty_product_agree_with_horner() {
        let cases = vec![vec![], vec![2], vec![2; 4]];
        let circuit = ProductCircuit::new(&cases, 17).unwrap();
        let dense: Vec<_> = cases
            .iter()
            .map(|roots| dense_product(roots, 17).unwrap())
            .collect();
        for x in 0..17 {
            let reference: Vec<_> = dense.iter().map(|p| horner(p, x, 17).unwrap()).collect();
            assert_eq!(circuit.evaluate(x), reference);
        }
        assert_eq!(circuit.size().multiplications, 2);
        assert_eq!(circuit.size().depth, 2);
    }

    #[test]
    fn arithmetic_handles_full_width_modulus() {
        let modulus = u64::MAX - 58;
        let roots = vec![modulus - 1, modulus - 1];
        assert_eq!(dense_product(&roots, modulus).unwrap(), vec![1, 2, 1]);
        assert_eq!(
            ProductCircuit::new(&[roots], modulus)
                .unwrap()
                .evaluate(modulus - 2),
            vec![1]
        );
    }
}
