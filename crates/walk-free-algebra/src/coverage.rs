use crate::{Error, Result};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, PartialEq, Eq)]
pub struct Shell {
    pub arity: usize,
    pub vectors: u64,
    pub identity: u64,
    pub orbits: usize,
    pub energy: u128,
    pub max_multiplicity: u64,
    pub new_orbits: usize,
    pub union_orbits: usize,
}

fn enumerate(
    order: i128,
    weights: &[i64],
    remaining: usize,
    point: i128,
    counts: &mut BTreeMap<u64, u64>,
) -> Result<()> {
    if remaining == 0 {
        let count = counts.entry(point.rem_euclid(order) as u64).or_default();
        *count = count.checked_add(1).ok_or(Error::Overflow)?;
    } else {
        for index in 0..=weights.len() - remaining {
            let weight = i128::from(weights[index]);
            let rest = &weights[index + 1..];
            enumerate(
                order,
                rest,
                remaining - 1,
                (point + weight).rem_euclid(order),
                counts,
            )?;
            enumerate(
                order,
                rest,
                remaining - 1,
                (point - weight).rem_euclid(order),
                counts,
            )?;
        }
    }
    Ok(())
}

/// Exhaustive control on an abstract odd-order cyclic group.
/// The entries in `weights` are coefficient positions, including duplicates.
pub fn audit(order: u64, weights: &[i64], max_arity: usize) -> Result<Vec<Shell>> {
    if order <= 1 || order.is_multiple_of(2) {
        return Err(Error::InvalidModulus);
    }
    if max_arity > weights.len() {
        return Err(Error::Dimension);
    }
    let mut prior = BTreeSet::new();
    let mut summaries = Vec::with_capacity(max_arity);
    for arity in 1..=max_arity {
        let mut points = BTreeMap::new();
        enumerate(i128::from(order), weights, arity, 0, &mut points)?;
        let mut vectors = 0u64;
        let identity = points.get(&0).copied().unwrap_or_default();
        let mut orbits = BTreeMap::<u64, u64>::new();
        for (point, count) in points {
            vectors = vectors.checked_add(count).ok_or(Error::Overflow)?;
            if point != 0 {
                let multiplicity = orbits.entry(point.min(order - point)).or_default();
                *multiplicity = multiplicity.checked_add(count).ok_or(Error::Overflow)?;
            }
        }
        let before = prior.len();
        prior.extend(orbits.keys().copied());
        summaries.push(Shell {
            arity,
            vectors,
            identity,
            orbits: orbits.len(),
            energy: orbits.values().map(|&x| u128::from(x).pow(2)).sum(),
            max_multiplicity: orbits.values().copied().max().unwrap_or_default(),
            new_orbits: prior.len() - before,
            union_orbits: prior.len(),
        });
    }
    Ok(summaries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_can_collide_even_with_distinct_weights() {
        let consecutive = audit(101, &[1, 2, 3], 3).unwrap();
        let ternary = audit(101, &[1, 3, 9], 3).unwrap();
        assert_eq!(consecutive.last().unwrap().union_orbits, 6);
        assert_eq!(ternary.last().unwrap().union_orbits, 13);
        assert_eq!(consecutive.iter().map(|s| s.vectors).sum::<u64>(), 26);
        assert_eq!(consecutive.iter().map(|s| s.identity).sum::<u64>(), 2);
    }

    #[test]
    fn identity_only_shell_is_accounted_for() {
        let result = audit(101, &[101], 1).unwrap();
        assert_eq!(result[0].vectors, 2);
        assert_eq!(result[0].identity, 2);
        assert_eq!(result[0].orbits, 0);
        assert_eq!(result[0].energy, 0);
        assert_eq!(audit(100, &[1, 2], 1), Err(Error::InvalidModulus));
    }
}
