//! Section 6.3–6.4 scalar box reconstruction over an auxiliary prime:
//! multiplicative Fourier inversion recovering
//! `sum_{x in box} prod_rho A_rho^{Q_rho(x)} mod ell`.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{ToPrimitive, Zero};

use crate::cryptanalysis::ecc2k130_l12_pack::PackedTerm;
use crate::cryptanalysis::ecc2k130_l12_packphase::packed_term_to_phase;
use crate::cryptanalysis::ecc2k130_l12_evaluator::{evaluate_damped_phase, EvaluationConfig};
use crate::cryptanalysis::ecc2k130_l12_scalar::crt_centered;
use crate::cryptanalysis::ecc2k130_l12_phase::QuadraticPhase;
use crate::cryptanalysis::ecc2k130_l12_section7_bridge::{evaluate_phase_box_section7, Section7BoxConfig};

fn discrete_log_table(ell: u64, gen: u64) -> Vec<u64> {
    let mut out = vec![0u64; ell as usize];
    let mut cur = 1u64;
    for j in 0..(ell - 1) {
        out[cur as usize] = j;
        cur = ((cur as u128 * gen as u128) % ell as u128) as u64;
    }
    out
}

fn mod_pow(mut b: u64, mut e: i64, m: u64) -> u64 {
    let phi = (m - 1) as i128;
    let mut exp = (e as i128).rem_euclid(phi) as u64;
    let mut r = 1u64 % m;
    b %= m;
    while exp > 0 {
        if exp & 1 == 1 { r = ((r as u128 * b as u128) % m as u128) as u64; }
        b = ((b as u128 * b as u128) % m as u128) as u64;
        exp >>= 1;
    }
    r
}

fn rq_to_i64(form: &crate::cryptanalysis::ecc2k130_l12_exponents::RationalQuadratic, x: &[BigInt]) -> Result<i64, String> {
    let v = form.eval(x);
    if v.denom() != &BigInt::from(1u8) { return Err("nonintegral exponent".into()); }
    v.numer().to_i64().ok_or_else(|| "exponent overflow i64".into())
}

fn unit_forms(term: &PackedTerm) -> Vec<&crate::cryptanalysis::ecc2k130_l12_exponents::RationalQuadratic> {
    let mut v: Vec<&crate::cryptanalysis::ecc2k130_l12_exponents::RationalQuadratic> = Vec::new();
    v.push(&term.t_exp);
    v.push(&term.g_exp);
    for f in &term.u_exp { v.push(f); }
    for f in &term.theta_exp { v.push(f); }
    for i in 0..term.theta_pair_exp.len() { for j in 0..i { v.push(&term.theta_pair_exp[i][j]); } }
    v.push(&term.lambda_exp);
    v
}

fn direct_box_sum_mod_ell(term: &PackedTerm, bases: &[u64], ell: u64) -> Result<u64, String> {
    let forms = unit_forms(term);
    if forms.len() != bases.len() { return Err("base count mismatch".into()); }
    let mut acc = 0u64;
    let dim = term.axes.len();
    let mut x = vec![BigInt::zero(); dim];
    fn rec(
        term: &PackedTerm,
        forms: &[&crate::cryptanalysis::ecc2k130_l12_exponents::RationalQuadratic],
        bases: &[u64],
        ell: u64,
        axis: usize,
        x: &mut [BigInt],
        acc: &mut u64,
    ) -> Result<(), String> {
        if axis == term.axes.len() {
            let mut prod = 1u64;
            for rho in 0..forms.len() {
                let e = rq_to_i64(forms[rho], x)?;
                prod = ((prod as u128 * mod_pow(bases[rho], e, ell) as u128) % ell as u128) as u64;
            }
            *acc = (*acc + prod) % ell;
            return Ok(());
        }
        for v in 0..term.axes[axis].len {
            x[axis] = BigInt::from(term.axes[axis].low as i128 + v as i128);
            rec(term, forms, bases, ell, axis + 1, x, acc)?;
        }
        Ok(())
    }
    rec(term, &forms, bases, ell, 0, &mut x, &mut acc)?;
    Ok(acc)
}

/// Reconstruct `Z = sum_{x in box} prod_rho A_rho^{Q_rho(x)+1} mod ell` via
/// Section 6.4 Fourier inversion, then divide by `prod A_rho` to recover the
/// scalar box sum.  Uses the direct phase sum at each Fourier frequency;
/// production replaces this reference sum with the Gaussian/HKZ evaluator.
pub fn scalar_box_sum_mod_ell(
    term: &PackedTerm,
    ell: u64,
    generator: u64,
    bases: &[u64],
    max_volume: u128,
) -> Result<u64, String> {
    scalar_box_sum_mod_ell_inner(term, ell, generator, bases, max_volume, false)
}

/// Same scalar box reconstruction, but each Fourier frequency's phase sum is
/// evaluated through the adaptive Section 7.1 smoothed plan evaluator rather
/// than direct box enumeration.
pub fn scalar_box_sum_mod_ell_analytic(
    term: &PackedTerm,
    ell: u64,
    generator: u64,
    bases: &[u64],
    max_volume: u128,
) -> Result<u64, String> {
    scalar_box_sum_mod_ell_inner(term, ell, generator, bases, max_volume, true)
}

fn scalar_box_sum_mod_ell_inner(
    term: &PackedTerm,
    ell: u64,
    generator: u64,
    bases: &[u64],
    max_volume: u128,
    use_analytic: bool,
) -> Result<u64, String> {
    scalar_box_sum_mod_ell_with(term, ell, generator, bases, max_volume, |phase| {
        if use_analytic {
            let ev = evaluate_damped_phase(
                phase,
                &EvaluationConfig { precision_bits: 8, smoothing_level: Some(8) },
            );
            Ok((ev.re, ev.im))
        } else {
            Ok(phase.naive_sum())
        }
    })
}

/// Scalar box reconstruction with a caller-supplied complex phase-sum
/// evaluator for each Fourier frequency.
pub fn scalar_box_sum_mod_ell_with<F>(
    term: &PackedTerm,
    ell: u64,
    generator: u64,
    bases: &[u64],
    max_volume: u128,
    mut phase_eval: F,
) -> Result<u64, String>
where
    F: FnMut(&QuadraticPhase) -> Result<(f64, f64), String>,
{
    if ell < 3 || ell % 2 == 0 { return Err("ell must be odd prime".into()); }
    let forms = unit_forms(term);
    if forms.len() != bases.len() { return Err("base count mismatch".into()); }
    let mprime = ell - 1;
    let volume: u128 = term.axes.iter().map(|a| a.len as u128).product();
    if volume > max_volume { return Err(format!("box volume {volume} exceeds reference limit {max_volume}")); }
    let dlog = discrete_log_table(ell, generator);
    for &b in bases {
        if b == 0 || dlog[b as usize] == 0 && b != 1 % ell {
            if b == 0 { return Err("zero base".into()); }
        }
    }
    let mut w = Vec::with_capacity(mprime as usize);
    let mut cur = 1u64;
    for _ in 0..mprime {
        w.push(cur);
        cur = ((cur as u128 * generator as u128) % ell as u128) as u64;
    }
    let mut acc_re = 0.0f64;
    let mut acc_im = 0.0f64;
    let pi = std::f64::consts::PI;
    for u in 0..mprime {
        let mut wu_re = 0.0f64;
        let mut wu_im = 0.0f64;
        for (j, &wj) in w.iter().enumerate() {
            let ang = -2.0 * pi * (u as f64) * (j as f64) / (mprime as f64);
            wu_re += wj as f64 * ang.cos();
            wu_im += wj as f64 * ang.sin();
        }
        let phase = packed_term_to_phase(term, ell, generator, bases, u)?;
        let (su_re, su_im) = phase_eval(&phase)?;
        acc_re += wu_re * su_re - wu_im * su_im;
        acc_im += wu_re * su_im + wu_im * su_re;
    }
    let avg_re = acc_re / (mprime as f64);
    let _ = acc_im;
    let rounded = avg_re.round();
    if !rounded.is_finite() { return Err("non-finite Fourier reconstruction".into()); }
    let z_mod = (rounded as i128).rem_euclid(ell as i128) as u64;
    let mut prod_bases = 1u64;
    for &b in bases {
        prod_bases = ((prod_bases as u128 * b as u128) % ell as u128) as u64;
    }
    let inv_prod = mod_pow(prod_bases, -1, ell);
    Ok(((z_mod as u128 * inv_prod as u128) % ell as u128) as u64)
}

/// Scalar box reconstruction wired to the Section 7 all-plan evaluator.
/// Uses exact `u = 0` volume identity and conjugate symmetry `S_{m'-u} = conj(S_u)`
/// on `1 <= u < m' - u` so each conjugate frequency pair requires one Section 7 call.
pub fn scalar_box_sum_mod_ell_section7(
    term: &PackedTerm,
    ell: u64,
    generator: u64,
    bases: &[u64],
    max_volume: u128,
    cfg: &Section7BoxConfig,
) -> Result<u64, String> {
    if ell < 3 || ell % 2 == 0 {
        return Err("ell must be odd prime".into());
    }
    let forms = unit_forms(term);
    if forms.len() != bases.len() {
        return Err("base count mismatch".into());
    }
    let volume: u128 = term.axes.iter().map(|a| a.len as u128).product();
    if volume > max_volume {
        return Err(format!(
            "box volume {volume} exceeds reference limit {max_volume}"
        ));
    }
    for &b in bases {
        if b % ell == 0 {
            return Err("zero base".into());
        }
    }
    // Validate precision >= dim even at u = 0 so invalid configs fail fast.
    if term.axes.is_empty() {
        return Err("empty box".into());
    }
    if crate::cryptanalysis::ecc2k130_l12_section7_bridge::spacing(cfg.precision, term.axes.len()) == 0
    {
        return Err("positive spacing requires P >= r".into());
    }

    let mprime = ell - 1;
    let mut w = Vec::with_capacity(mprime as usize);
    let mut cur = 1u64;
    for _ in 0..mprime {
        w.push(cur);
        cur = ((cur as u128 * generator as u128) % ell as u128) as u64;
    }
    let fourier_weight = |u: u64| -> (f64, f64) {
        let pi = std::f64::consts::PI;
        let mut wu_re = 0.0f64;
        let mut wu_im = 0.0f64;
        for (j, &wj) in w.iter().enumerate() {
            let ang = -2.0 * pi * (u as f64) * (j as f64) / (mprime as f64);
            wu_re += (wj as f64) * ang.cos();
            wu_im += (wj as f64) * ang.sin();
        }
        (wu_re, wu_im)
    };

    // u = 0: phase is identically 0, so S_0 = volume exactly without enumeration.
    let (w0_re, _w0_im) = fourier_weight(0);
    let mut acc_re = w0_re * (volume as f64);

    let half = mprime / 2;
    for u in 1..=half {
        let phase = packed_term_to_phase(term, ell, generator, bases, u)?;
        let (v, _cells) = evaluate_phase_box_section7(&phase, cfg)?;
        let (wu_re, wu_im) = fourier_weight(u);
        let contrib = wu_re * v.re - wu_im * v.im;
        if u < mprime - u {
            // Since w_{m' - u} = conj(w_u) and S_{m' - u} = conj(S_u),
            // Re(w_{m' - u} * S_{m' - u}) == Re(w_u * S_u).
            acc_re += 2.0 * contrib;
        } else {
            acc_re += contrib;
        }
    }

    let avg_re = acc_re / (mprime as f64);
    let rounded = avg_re.round();
    if !rounded.is_finite() {
        return Err("non-finite Fourier reconstruction".into());
    }
    let z_mod = (rounded as i128).rem_euclid(ell as i128) as u64;
    let mut prod_bases = 1u64;
    for &b in bases {
        prod_bases = ((prod_bases as u128 * (b % ell) as u128) % ell as u128) as u64;
    }
    let inv_prod = mod_pow(prod_bases, -1, ell);
    Ok(((z_mod as u128 * inv_prod as u128) % ell as u128) as u64)
}

/// Non-enumerative packed-term auxiliary-prime CRT reconstruction in `F_{2^m}`
/// driven by a caller-supplied `QuadraticPhase` evaluator (zero box enumeration).
pub fn packed_box_power_sum_f2m_crt_fourier<F>(
    ctx: crate::cryptanalysis::ecc2k130_l12::F2Ctx<'_>,
    term: &PackedTerm,
    bases_in_field: &[crate::binary_ecc::f2m::F2mElement],
    primes: &[u64],
    generators: &[u64],
    max_volume: u128,
    mut phase_eval: F,
) -> Result<crate::binary_ecc::f2m::F2mElement, String>
where
    F: FnMut(&QuadraticPhase) -> Result<(f64, f64), String>,
{
    if primes.len() != generators.len() {
        return Err("prime/generator count mismatch".into());
    }
    let forms_owned: Vec<_> =
        crate::cryptanalysis::ecc2k130_l12_scalar_crt::packed_unit_forms(term)
            .into_iter()
            .cloned()
            .collect();
    crate::cryptanalysis::ecc2k130_l12_scalar_crt::box_power_sum_f2m_crt_signed_non_enumerative_with_node(
        ctx,
        bases_in_field,
        &forms_owned,
        &term.axes,
        primes,
        |digits, ell, shift| {
            let idx = primes
                .iter()
                .position(|&p| p == ell)
                .ok_or_else(|| "prime not in generator table".to_string())?;
            let generator = generators[idx];
            let orig = scalar_box_sum_mod_ell_with(term, ell, generator, digits, max_volume, |p| {
                phase_eval(p)
            })?;
            let mut val = orig;
            if shift > 0 {
                for &d in digits {
                    val = ((val as u128 * mod_pow(d % ell, shift, ell) as u128) % ell as u128)
                        as u64;
                }
            }
            Ok(val)
        },
    )
}

/// Non-enumerative Section 6 -> Section 7 packed-term `F_{2^m}` CRT lift
/// driven end-to-end by `scalar_box_sum_mod_ell_section7` (with Rayon
/// parallelism across unit-safe prime nodes).
pub fn packed_box_power_sum_f2m_crt_section7(
    ctx: crate::cryptanalysis::ecc2k130_l12::F2Ctx<'_>,
    term: &PackedTerm,
    bases_in_field: &[crate::binary_ecc::f2m::F2mElement],
    primes: &[u64],
    generators: &[u64],
    max_volume: u128,
    cfg: &Section7BoxConfig,
) -> Result<crate::binary_ecc::f2m::F2mElement, String> {
    use rayon::prelude::*;
    if primes.len() != generators.len() {
        return Err("prime/generator count mismatch".into());
    }
    let forms_owned: Vec<_> =
        crate::cryptanalysis::ecc2k130_l12_scalar_crt::packed_unit_forms(term)
            .into_iter()
            .cloned()
            .collect();
    let m = ctx.m as usize;
    let (_, min_lower) = crate::cryptanalysis::ecc2k130_l12_scalar_crt::algebraic_exponent_bounds(
        &forms_owned,
        &term.axes,
    );
    let shift = {
        use num_traits::{One, Signed, ToPrimitive, Zero};
        let q = min_lower.numer() / min_lower.denom();
        let r = min_lower.numer() % min_lower.denom();
        let fl = if min_lower.numer().is_negative() && !r.is_zero() {
            q - BigInt::one()
        } else {
            q
        };
        if fl.is_negative() {
            (-fl).to_i64().ok_or_else(|| "shift overflow".to_string())?
        } else {
            0i64
        }
    };
    let shifted_forms: Vec<_> = forms_owned
        .iter()
        .map(|f| {
            let mut g = f.clone();
            g.c0 += num_rational::BigRational::from_integer(BigInt::from(shift));
            g
        })
        .collect();
    let (shifted_upper, _) =
        crate::cryptanalysis::ecc2k130_l12_scalar_crt::algebraic_exponent_bounds(
            &shifted_forms,
            &term.axes,
        );
    let h_bound = {
        use num_traits::{One, ToPrimitive};
        ((shifted_upper.numer() + shifted_upper.denom() - BigInt::one()) / shifted_upper.denom())
            .to_usize()
            .ok_or_else(|| "height bound overflow".to_string())?
    };
    let needed_nodes = h_bound * m + 1;

    // Collect the first `needed_nodes` unit-safe `(ell, generator, x, digits)` per prime:
    let mut tasks: Vec<(u64, u64, u64, Vec<u64>)> = Vec::new();
    for (&ell, &gen) in primes.iter().zip(generators.iter()) {
        let mut count = 0usize;
        for x in 1..ell {
            let digits: Vec<u64> = bases_in_field
                .iter()
                .map(|b| crate::cryptanalysis::ecc2k130_l12_scalar_crt::digit_eval_mod(b, m, x, ell))
                .collect();
            if digits.iter().all(|&d| d % ell != 0) {
                tasks.push((ell, gen, x, digits));
                count += 1;
                if count == needed_nodes {
                    break;
                }
            }
        }
    }

    let results: Result<Vec<((u64, Vec<u64>), u64)>, String> = tasks
        .into_par_iter()
        .map(|(ell, gen, _x, digits)| {
            let orig =
                scalar_box_sum_mod_ell_section7(term, ell, gen, &digits, max_volume, cfg)?;
            Ok(((ell, digits), orig))
        })
        .collect();
    let map: std::collections::HashMap<(u64, Vec<u64>), u64> = results?.into_iter().collect();

    crate::cryptanalysis::ecc2k130_l12_scalar_crt::box_power_sum_f2m_crt_signed_non_enumerative_with_node(
        ctx,
        bases_in_field,
        &forms_owned,
        &term.axes,
        primes,
        |digits, ell, shift| {
            let orig = *map
                .get(&(ell, digits.to_vec()))
                .ok_or_else(|| "missing precomputed Section 7 node".to_string())?;
            let mut val = orig;
            if shift > 0 {
                for &d in digits {
                    val = ((val as u128 * mod_pow(d % ell, shift, ell) as u128) % ell as u128)
                        as u64;
                }
            }
            Ok(val)
        },
    )
}

/// Reconstruct a scalar box sum across several auxiliary primes via centered
/// CRT.  Each tuple supplies `(ell, generator, bases)` for that prime.
pub fn scalar_box_sum_crt(
    term: &PackedTerm,
    prime_data: &[(u64, u64, Vec<u64>)],
    max_volume: u128,
    analytic: bool,
) -> Result<num_bigint::BigInt, String> {
    if prime_data.is_empty() { return Err("no auxiliary primes".into()); }
    let mut primes = Vec::with_capacity(prime_data.len());
    let mut residues = Vec::with_capacity(prime_data.len());
    for (ell, gen, bases) in prime_data {
        let r = if analytic {
            scalar_box_sum_mod_ell_analytic(term, *ell, *gen, bases, max_volume)?
        } else {
            scalar_box_sum_mod_ell(term, *ell, *gen, bases, max_volume)?
        };
        primes.push(*ell);
        residues.push(r);
    }
    crt_centered(&primes, &residues)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::ecc2k130_l12_edges::AffineEdgeTerm;
    use crate::cryptanalysis::ecc2k130_l12_pack::{pack_edge_term, QuotientMode};
    use crate::cryptanalysis::ecc2k130_l12_qexpansion::{LtSign, LtSign::Plus};
    use crate::cryptanalysis::ecc2k130_l12_vectors::AffineVectorMap;

    #[test]
    fn scalar_box_reconstruction_matches_direct_for_small_packed_term() {
        let map = AffineVectorMap::new(
            vec![BigInt::from(0u8), BigInt::from(0u8)],
            vec![
                vec![BigInt::from(1u8), BigInt::from(0u8)],
                vec![BigInt::from(0u8), BigInt::from(1u8)],
            ],
        )
        .unwrap();
        let edge = AffineEdgeTerm {
            ordinary: vec![map.clone()],
            quotients: vec![], // keep box small for exact reference Fourier sum
        };
        let packed = pack_edge_term(2, &[2, 2], 1, 3, &edge, &[]).unwrap();
        let ell = 17u64;
        let gen = 3u64;
        let nforms = unit_forms(&packed).len();
        let bases: Vec<u64> = (0..nforms).map(|i| {
            let mut v = 1u64;
            let mut e = (i as u64 * 3 + 1) % (ell - 1);
            while e > 0 { v = ((v as u128 * gen as u128) % ell as u128) as u64; e -= 1; }
            v
        }).collect();
        let got = scalar_box_sum_mod_ell(&packed, ell, gen, &bases, 100_000).unwrap();
        let expected = direct_box_sum_mod_ell(&packed, &bases, ell).unwrap();
        assert_eq!(got, expected, "Fourier scalar reconstruction");
        let _ = LtSign::Plus;
    }
    #[test]
    fn analytic_smoothed_phase_sum_matches_direct_scalar_box() {
        let map = AffineVectorMap::new(
            vec![BigInt::from(0u8), BigInt::from(0u8)],
            vec![
                vec![BigInt::from(1u8), BigInt::from(0u8)],
                vec![BigInt::from(0u8), BigInt::from(1u8)],
            ],
        )
        .unwrap();
        let edge = AffineEdgeTerm { ordinary: vec![map.clone()], quotients: vec![] };
        let packed = pack_edge_term(2, &[2, 2], 1, 3, &edge, &[]).unwrap();
        let ell = 17u64;
        let gen = 3u64;
        let nforms = unit_forms(&packed).len();
        let bases: Vec<u64> = (0..nforms).map(|i| {
            let mut v = 1u64;
            let mut e = (i as u64 * 3 + 1) % (ell - 1);
            while e > 0 { v = ((v as u128 * gen as u128) % ell as u128) as u64; e -= 1; }
            v
        }).collect();
        let got = scalar_box_sum_mod_ell_analytic(&packed, ell, gen, &bases, 100_000).unwrap();
        let expected = direct_box_sum_mod_ell(&packed, &bases, ell).unwrap();
        assert_eq!(got, expected, "analytic scalar reconstruction");
    }

    #[test]
    fn scalar_box_generic_evaluator_callback_matches_direct() {
        let map = AffineVectorMap::new(
            vec![BigInt::from(0u8), BigInt::from(0u8)],
            vec![
                vec![BigInt::from(1u8), BigInt::from(0u8)],
                vec![BigInt::from(0u8), BigInt::from(1u8)],
            ],
        ).unwrap();
        let edge = AffineEdgeTerm { ordinary: vec![map], quotients: vec![] };
        let packed = pack_edge_term(2, &[2, 2], 1, 3, &edge, &[]).unwrap();
        let ell = 17u64;
        let gen = 3u64;
        let nforms = unit_forms(&packed).len();
        let bases: Vec<u64> = (0..nforms).map(|i| {
            let mut v = 1u64;
            let mut e = (i as u64 * 3 + 1) % (ell - 1);
            while e > 0 { v = ((v as u128 * gen as u128) % ell as u128) as u64; e -= 1; }
            v
        }).collect();
        let got = scalar_box_sum_mod_ell_with(&packed, ell, gen, &bases, 100_000, |phase| {
            Ok(phase.naive_sum())
        }).unwrap();
        let expected = direct_box_sum_mod_ell(&packed, &bases, ell).unwrap();
        assert_eq!(got, expected);
        let _ = std::marker::PhantomData::<fn(&Section7BoxConfig)>;
    }

}
