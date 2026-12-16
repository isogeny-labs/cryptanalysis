//! Exact scalar-node reconstruction over Z/mZ. Nodes must remain distinct
//! modulo every prime dividing m so that all Newton denominators are units.
use num_bigint::{BigInt, BigUint};

fn subtract_mod(a: &BigUint, b: &BigUint, modulus: &BigUint) -> BigUint {
    (a + modulus - b) % modulus
}

/// Reconstruct ascending monomial coefficients from (node, value) pairs.
pub(super) fn interpolate(
    nodes: &[(BigUint, BigUint)],
    modulus: &BigUint,
) -> Result<Vec<BigUint>, &'static str> {
    if *modulus < BigUint::from(2u8) || nodes.is_empty() {
        return Err("interpolation needs a nontrivial ring and at least one node");
    }
    let x: Vec<_> = nodes.iter().map(|(node, _)| node % modulus).collect();
    let mut values: Vec<_> = nodes.iter().map(|(_, value)| value % modulus).collect();
    for width in 1..nodes.len() {
        for j in (width..nodes.len()).rev() {
            let difference = subtract_mod(&x[j], &x[j - width], modulus);
            let inverse = difference
                .modinv(modulus)
                .ok_or("nonunit node difference")?;
            values[j] = subtract_mod(&values[j], &values[j - 1], modulus) * inverse % modulus;
        }
    }

    let last = nodes.len() - 1;
    let mut polynomial = vec![values[last].clone()];
    for j in (0..last).rev() {
        // Convert the Newton polynomial by Horner evaluation at (X-x[j]).
        let mut next = vec![BigUint::from(0u8); polynomial.len() + 1];
        next[0] = values[j].clone();
        for (k, coefficient) in polynomial.iter().enumerate() {
            let constant = coefficient * &x[j] % modulus;
            next[k] = subtract_mod(&next[k], &constant, modulus);
            next[k + 1] = coefficient.clone();
        }
        polynomial = next;
    }
    Ok(polynomial)
}

/// Reconstruct a signed integer when a proven magnitude bound makes the
/// centered representative unique. The same auxiliary moduli can be reused
/// across polynomial coefficients.
pub(super) fn reconstruct_signed(
    residues: &[(BigUint, BigUint)],
    magnitude_bound: &BigUint,
) -> Result<BigInt, &'static str> {
    let one = BigUint::from(1u8);
    let mut modulus = one.clone();
    let mut value = BigUint::from(0u8);
    for (residue, next_modulus) in residues {
        if next_modulus <= &one {
            return Err("invalid auxiliary modulus");
        }
        let inverse = modulus
            .modinv(next_modulus)
            .ok_or("auxiliary moduli must be coprime")?;
        let difference = subtract_mod(
            &(residue % next_modulus),
            &(&value % next_modulus),
            next_modulus,
        );
        let digit = difference * inverse % next_modulus;
        value += &modulus * digit;
        modulus *= next_modulus;
    }
    if modulus <= (magnitude_bound << 1) {
        return Err("auxiliary modulus product does not certify the bound");
    }
    let signed = if (&value << 1usize) > modulus {
        BigInt::from(value) - BigInt::from(modulus)
    } else {
        BigInt::from(value)
    };
    if signed.magnitude() > magnitude_bound {
        return Err("residues are inconsistent with the magnitude bound");
    }
    Ok(signed)
}

pub(super) fn check_fixture() -> bool {
    // An auxiliary ring of characteristic 13² with non-field elements.
    let modulus = BigUint::from(169u16);
    let polynomial = [166u16, 39, 157, 13, 95].map(BigUint::from);
    let nodes: Vec<_> = [0u8, 1, 2, 3, 7]
        .into_iter()
        .map(|node| {
            let node = BigUint::from(node);
            let value = polynomial
                .iter()
                .rev()
                .fold(BigUint::from(0u8), |sum, c| (sum * &node + c) % &modulus);
            (node, value)
        })
        .collect();
    if !interpolate(&nodes, &modulus).is_ok_and(|actual| actual == polynomial) {
        return false;
    }

    // Interpolate the same integer polynomial modulo independently chosen
    // auxiliary primes, then reconstruct each signed coefficient.
    let exact = [-92i16, 39, -157, 13, 95].map(BigInt::from);
    let moduli = [17u8, 19, 23].map(BigUint::from);
    let mut samples = vec![vec![]; exact.len()];
    for modulus in moduli {
        let signed_modulus = BigInt::from(modulus.clone());
        let node_values: Vec<_> = [1u8, 2, 3, 4, 5]
            .into_iter()
            .map(|x| {
                let node = BigInt::from(x);
                let value = exact
                    .iter()
                    .rev()
                    .fold(BigInt::from(0), |sum, c| sum * &node + c);
                let residue = ((value % &signed_modulus + &signed_modulus) % &signed_modulus)
                    .to_biguint()
                    .unwrap();
                (BigUint::from(x), residue)
            })
            .collect();
        let Ok(reconstructed) = interpolate(&node_values, &modulus) else {
            return false;
        };
        for (coefficient, residue) in samples.iter_mut().zip(reconstructed) {
            coefficient.push((residue, modulus.clone()));
        }
    }
    samples.iter().zip(exact).all(|(samples, expected)| {
        reconstruct_signed(samples, &157u8.into()).is_ok_and(|n| n == expected)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconstructs_over_prime_power_ring() {
        assert!(check_fixture());
        let nodes = [(0u8.into(), 1u8.into()), (13u8.into(), 4u8.into())];
        assert_eq!(
            interpolate(&nodes, &169u16.into()),
            Err("nonunit node difference")
        );
    }
}
