//! Convert a `PackedTerm` symbolic unit-exponent quadratic package into a
//! finite-field `QuadraticPhase` over an auxiliary prime modulus, using the
//! Section 6.4 multiplicative Fourier/phase construction.
//!
//! All unit exponent forms `Q_rho(y)` are evaluated in the binomial/second-
//! difference basis modulo `m' = ell-1`; the resulting phase numerator is
//! produced modulo `2m'` as in the paper's half-integral `D_ij` formula.

use num_bigint::{BigInt, BigUint};
use num_rational::BigRational;
use num_traits::{ToPrimitive, Zero};

use crate::cryptanalysis::ecc2k130_l12_exponents::RationalQuadratic;
use crate::cryptanalysis::ecc2k130_l12_pack::{PackedAxis, PackedTerm};
use crate::cryptanalysis::ecc2k130_l12_phase::{BoxAxis, QuadraticPhase};

fn unit_forms(term: &PackedTerm) -> Vec<&RationalQuadratic> {
    let mut v: Vec<&RationalQuadratic> = Vec::new();
    v.push(&term.t_exp);
    v.push(&term.g_exp);
    for f in &term.u_exp { v.push(f); }
    for f in &term.theta_exp { v.push(f); }
    for i in 0..term.theta_pair_exp.len() {
        for j in 0..i {
            v.push(&term.theta_pair_exp[i][j]);
        }
    }
    v.push(&term.lambda_exp);
    v
}

fn discrete_log_mod(value: u64, gen: u64, ell: u64) -> Option<u64> {
    let m = ell - 1;
    let mut cur = 1u64 % ell;
    for e in 0..m {
        if cur == value % ell { return Some(e); }
        cur = ((cur as u128 * gen as u128) % ell as u128) as u64;
    }
    None
}

fn rq_eval_integer(form: &RationalQuadratic, x: &[BigInt]) -> Result<BigInt, String> {
    let val = form.eval(x);
    if val.denom() != &BigInt::from(1u8) {
        return Err("unit exponent quadratic did not evaluate integrally".into());
    }
    Ok(val.numer().clone())
}

fn mod_i128(v: i128, m: i128) -> i128 { v.rem_euclid(m) }

/// Convert one packed term at auxiliary prime `ell`, generator `generator`,
/// nonzero unit base values `bases` (same order as `unit_forms`), and
/// Fourier frequency `u`, into a `QuadraticPhase` over variables
/// `y_k = x_k - axis.low` in `[0,axis.len)`.
pub fn packed_term_to_phase(
    term: &PackedTerm,
    ell: u64,
    generator: u64,
    bases: &[u64],
    u_freq: u64,
) -> Result<QuadraticPhase, String> {
    if ell < 3 || ell % 2 == 0 {
        return Err("ell must be an odd prime".into());
    }
    let forms = unit_forms(term);
    if forms.len() != bases.len() {
        return Err("base count does not match packed unit count".into());
    }
    let mprime = ell - 1;
    let modulus2 = 2 * mprime as i128;
    let mut logs: Vec<i128> = Vec::with_capacity(forms.len());
    for &base in bases {
        let log = discrete_log_mod(base, generator, ell)
            .ok_or_else(|| "base is zero or not in the generator subgroup".to_string())?;
        logs.push(log as i128);
    }
    let dim = term.axes.len();
    let lows: Vec<i128> = term.axes.iter().map(|a| a.low as i128).collect();

    // Evaluate Phi(x) = sum_rho v_rho*(Q_rho(x)+1) as an integer modulo m'.
    // (The +1 convention matches Section 6.4's w^{Q+1}.)
    let eval_phi = |y: &[i64], logs: &[i128], forms: &[&RationalQuadratic]| -> Result<i128, String> {
        let x: Vec<BigInt> = y.iter().enumerate().map(|(i, &v)| BigInt::from(lows[i] + v as i128)).collect();
        let mut acc: i128 = 0;
        for (rho, form) in forms.iter().enumerate() {
            let q = rq_eval_integer(form, &x)?;
            let qmod = q.to_i128().ok_or_else(|| "exponent too large".to_string())?;
            acc += logs[rho] * (qmod + 1);
        }
        Ok(mod_i128(acc, mprime as i128))
    };

    let zero_vec = vec![0i64; dim];
    let v0 = eval_phi(&zero_vec, &logs, &forms)?;
    let mut vei = vec![0i128; dim];
    let mut v2ei = vec![0i128; dim];
    let mut init: Vec<Vec<i128>> = vec![vec![0i128; dim]; dim];
    for i in 0..dim {
        let mut e = vec![0i64; dim];
        e[i] = 1;
        vei[i] = eval_phi(&e, &logs, &forms)?;
        e[i] = 2;
        v2ei[i] = eval_phi(&e, &logs, &forms)?;
        init[i][i] = mod_i128(v2ei[i] + v0 - 2 * vei[i], mprime as i128);
        for j in 0..i {
            let mut eij = vec![0i64; dim];
            eij[i] = 1; eij[j] = 1;
            let vij = eval_phi(&eij, &logs, &forms)?;
            init[i][j] = mod_i128(vij + v0 - vei[i] - vei[j], mprime as i128);
            init[j][i] = init[i][j];
        }
    }

    let u = u_freq as i128;
    let modulus_phase = modulus2 as u64;
    let c0 = mod_i128(u * 2 * v0, modulus2);
    let mut v_lin = vec![0i128; dim];
    for i in 0..dim {
        // 2(V(ei)-V0) - Dii
        v_lin[i] = mod_i128(
            u * (2 * (vei[i] - v0) - init[i][i]),
            modulus2,
        );
    }
    let mut f = vec![vec![0i128; dim]; dim];
    for i in 0..dim {
        for j in 0..dim {
            f[i][j] = mod_i128(u * init[i][j], modulus2);
        }
    }

    let convert = |x: i128| -> i64 { x as i64 };
    let f64_mat: Vec<Vec<i64>> = f
        .iter()
        .map(|row| row.iter().map(|&x| convert(x)).collect())
        .collect();
    let v64: Vec<i64> = v_lin.iter().map(|&x| convert(x)).collect();
    let axes: Vec<BoxAxis> = term
        .axes
        .iter()
        .map(|a: &PackedAxis| BoxAxis { low: 0, len: a.len })
        .collect();
    QuadraticPhase::new(
        dim,
        modulus_phase,
        f64_mat,
        v64,
        convert(c0),
        axes,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::ecc2k130_l12_edges::AffineEdgeTerm;
    use crate::cryptanalysis::ecc2k130_l12_pack::{pack_edge_term, QuotientMode};
    use crate::cryptanalysis::ecc2k130_l12_qexpansion::LtSign;
    use crate::cryptanalysis::ecc2k130_l12_vectors::AffineVectorMap;

    #[test]
    fn packed_term_converts_to_matching_quadratic_phase_mod_2m() {
        // Tiny packed term over 2 digit vars + 1 ordinary theta var + 3
        // quotient Lt vars; use prime ell=101, generator 2.
        let map = AffineVectorMap::new(
            vec![BigInt::from(1u8), BigInt::from(0u8)],
            vec![
                vec![BigInt::from(1u8), BigInt::from(0u8)],
                vec![BigInt::from(0u8), BigInt::from(1u8)],
            ],
        )
        .unwrap();
        let edge = AffineEdgeTerm {
            ordinary: vec![map.clone()],
            quotients: vec![(3, map)],
        };
        let packed = pack_edge_term(
            2,
            &[5, 2],
            2,
            5,
            &edge,
            &[QuotientMode::Lt { sign: LtSign::Plus }],
        )
        .unwrap();
        let ell = 101u64;
        let gen = 2u64;
        // Check generator order: 2^100 = 1 mod 101 (likely primitive).
        let nforms = unit_forms(&packed).len();
        let bases: Vec<u64> = (0..nforms).map(|i| {
            // pick nonzero powers of generator
            let mut v = 1u64;
            for _ in 0..(i % 90 + 1) {
                v = ((v as u128 * gen as u128) % ell as u128) as u64;
            }
            v
        }).collect();
        let u_freq = 7u64;
        let phase = packed_term_to_phase(&packed, ell, gen, &bases, u_freq).unwrap();
        let mprime = (ell - 1) as i128;
        let modulus2 = 2 * mprime;
        // Compare phase numerator mod 2m' against direct 2*u*Phi(x) for a
        // sample point y.
        let y: Vec<i64> = vec![1, 1, 0, -1, 1, 0];
        let x: Vec<BigInt> = y
            .iter()
            .enumerate()
            .map(|(i, &v)| BigInt::from(packed.axes[i].low as i128 + v as i128))
            .collect();
        let forms = unit_forms(&packed);
        let logs: Vec<i128> = bases
            .iter()
            .map(|&b| discrete_log_mod(b, gen, ell).unwrap() as i128)
            .collect();
        let mut phi = 0i128;
        for (rho, form) in forms.iter().enumerate() {
            let q = rq_eval_integer(form, &x).unwrap().to_i128().unwrap();
            phi += logs[rho] * (q + 1);
        }
        phi = phi.rem_euclid(mprime);
        let phase_num = phase.phase_numerator(&y) as i128;
        assert_eq!(phase_num.rem_euclid(modulus2), (2 * (u_freq as i128) * phi).rem_euclid(modulus2));
    }
}
