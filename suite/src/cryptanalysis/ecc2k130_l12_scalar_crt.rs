//! Section 6 scalar lift / coefficient extraction / auxiliary-prime CRT
//! reconstruction for field elements encoded in a power basis.
//!
//! Ports `ECSolve.Scalar.digitEval`, `ScalarSelector.residue`,
//! `ScalarCRT.reconstruct` and `ScalarLift.liftSum` for the concrete binary
//! power encoding of `F_{2^m}`: elements are bits in the basis
//! `1, alpha, ..., alpha^{m-1}` with `alpha` the polynomial root.

use num_bigint::{BigInt, BigUint, Sign};
use num_rational::BigRational;
use num_traits::{One, Signed, Zero};

use crate::binary_ecc::f2m::F2mElement;
use crate::cryptanalysis::ecc2k130_l12::F2Ctx;
use crate::cryptanalysis::ecc2k130_l12_exponents::RationalQuadratic;
use crate::cryptanalysis::ecc2k130_l12_pack::PackedAxis;
use crate::cryptanalysis::ecc2k130_l12_scalar::crt_centered;

fn mod_pow_u64(mut b: u64, mut e: u64, m: u64) -> u64 {
    let mut acc = 1u64 % m;
    b %= m;
    while e > 0 {
        if e & 1 == 1 {
            acc = ((acc as u128 * b as u128) % m as u128) as u64;
        }
        b = ((b as u128 * b as u128) % m as u128) as u64;
        e >>= 1;
    }
    acc
}

/// Digits of the binary power-basis encoding of an `F_{2^m}` element.
pub fn binary_encoding_digits(x: &F2mElement, m: usize) -> Vec<u8> {
    let v = x.to_biguint();
    (0..m).map(|i| if v.bit(i as u64) { 1 } else { 0 }).collect()
}

/// Lean `Scalar.digitEval E a x = sum_j digit_j(a) * x^j mod ell`.
pub fn digit_eval_mod(x: &F2mElement, m: usize, node_x: u64, ell: u64) -> u64 {
    let digits = binary_encoding_digits(x, m);
    let mut acc = 0u64;
    let mut pow = 1u64 % ell;
    let xm = node_x % ell;
    for bit in digits {
        if bit == 1 {
            acc = (acc + pow) % ell;
        }
        pow = ((pow as u128 * xm as u128) % ell as u128) as u64;
    }
    acc
}

fn rq_eval_integer_i64(form: &RationalQuadratic, x: &[BigInt]) -> Result<i64, String> {
    let v = form.eval(x);
    if v.denom() != &BigInt::one() {
        return Err("exponent form did not evaluate integrally".into());
    }
    let n = v.numer();
    if n.is_negative() {
        return Err("negative exponent is outside the lifted power-sum conventions".into());
    }
    use num_traits::ToPrimitive;
    n.to_i64().ok_or_else(|| "exponent exceeds i64".into())
}

fn enumerate_box_exponents(
    forms: &[RationalQuadratic],
    axes: &[PackedAxis],
) -> Result<Vec<Vec<i64>>, String> {
    let mut out = Vec::new();
    let dim = axes.len();
    let mut x = vec![BigInt::zero(); dim];
    fn rec(
        forms: &[RationalQuadratic],
        axes: &[PackedAxis],
        axis: usize,
        x: &mut [BigInt],
        acc: &mut Vec<Vec<i64>>,
    ) -> Result<(), String> {
        if axis == axes.len() {
            let mut row = Vec::with_capacity(forms.len());
            for f in forms {
                row.push(rq_eval_integer_i64(f, x)?);
            }
            acc.push(row);
            return Ok(());
        }
        for v in 0..axes[axis].len {
            x[axis] = BigInt::from(axes[axis].low as i128 + v as i128);
            rec(forms, axes, axis + 1, x, acc)?;
        }
        Ok(())
    }
    rec(forms, axes, 0, &mut x, &mut out)?;
    Ok(out)
}

fn eval_signed_form_rows(
    forms: &[RationalQuadratic],
    axes: &[PackedAxis],
) -> Result<Vec<Vec<i64>>, String> {
    let mut out = Vec::new();
    let dim = axes.len();
    let mut x = vec![BigInt::zero(); dim];
    fn rec(
        forms: &[RationalQuadratic],
        axes: &[PackedAxis],
        axis: usize,
        x: &mut [BigInt],
        acc: &mut Vec<Vec<i64>>,
    ) -> Result<(), String> {
        if axis == axes.len() {
            let mut row = Vec::with_capacity(forms.len());
            for f in forms {
                let v = f.eval(x);
                if v.denom() != &BigInt::one() {
                    return Err("exponent form did not evaluate integrally".into());
                }
                use num_traits::ToPrimitive;
                let n = v.numer().to_i64().ok_or("exponent exceeds i64")?;
                row.push(n);
            }
            acc.push(row);
            return Ok(());
        }
        for v in 0..axes[axis].len {
            x[axis] = BigInt::from(axes[axis].low as i128 + v as i128);
            rec(forms, axes, axis + 1, x, acc)?;
        }
        Ok(())
    }
    rec(forms, axes, 0, &mut x, &mut out)?;
    Ok(out)
}

fn add_constant_form(f: &RationalQuadratic, j: i64) -> RationalQuadratic {
    let mut g = f.clone();
    g.c0 += BigRational::from_integer(BigInt::from(j));
    g
}

/// Direct sum over the box allowing signed exponent forms.
pub fn box_power_sum_f2m_direct_signed(
    ctx: F2Ctx<'_>,
    bases: &[F2mElement],
    forms: &[RationalQuadratic],
    axes: &[PackedAxis],
) -> Result<F2mElement, String> {
    if bases.len() != forms.len() { return Err("base/form count mismatch".into()); }
    let rows = eval_signed_form_rows(forms, axes)?;
    let mut min_e = 0i64;
    for row in &rows { for &e in row { min_e = min_e.min(e); } }
    let j = if min_e < 0 { -min_e } else { 0 };
    let shifted: Vec<RationalQuadratic> = forms.iter().map(|f| add_constant_form(f, j)).collect();
    let shifted_rows = eval_signed_form_rows(&shifted, axes)?;
    let mut acc = ctx.zero();
    for row in shifted_rows {
        let mut prod = ctx.one();
        for (b, e) in bases.iter().zip(row.iter()) {
            let p = ctx.pow(b, &BigUint::from(*e as u64));
            prod = ctx.mul(&prod, &p);
        }
        acc = ctx.add(&acc, &prod);
    }
    if j > 0 {
        // Divide by prod_i base_i^j.
        for b in bases {
            let inv = ctx.inv(b);
            let inv_j = ctx.pow(&inv, &BigUint::from(j as u64));
            acc = ctx.mul(&acc, &inv_j);
        }
    }
    Ok(acc)
}

/// Auxiliary-prime CRT box sum allowing signed exponent forms via the
/// Lean `ScalarSolve.shift` reduction.
pub fn box_power_sum_f2m_crt_signed(
    ctx: F2Ctx<'_>,
    bases: &[F2mElement],
    forms: &[RationalQuadratic],
    axes: &[PackedAxis],
    primes: &[u64],
) -> Result<F2mElement, String> {
    for b in bases {
        if b.is_zero() { return Err("signed power sum requires nonzero bases".into()); }
    }
    let rows = eval_signed_form_rows(forms, axes)?;
    let mut min_e = 0i64;
    for row in &rows { for &e in row { min_e = min_e.min(e); } }
    let j = if min_e < 0 { -min_e } else { 0 };
    let shifted: Vec<RationalQuadratic> = forms.iter().map(|f| add_constant_form(f, j)).collect();
    let mut val = box_power_sum_f2m_crt(ctx, bases, &shifted, axes, primes)?;
    if j > 0 {
        for b in bases {
            let inv = ctx.inv(b);
            let inv_j = ctx.pow(&inv, &BigUint::from(j as u64));
            val = ctx.mul(&val, &inv_j);
        }
    }
    Ok(val)
}

/// Direct sum over the box of `prod_rho base_rho^{form_rho(z)}` modulo `ell`.
pub fn box_power_sum_mod_ell_from_exponents(
    base_digits: &[u64],
    exponent_rows: &[Vec<i64>],
    ell: u64,
) -> Result<u64, String> {
    let mut acc = 0u64;
    for row in exponent_rows {
        if row.len() != base_digits.len() {
            return Err("base/exponent count mismatch".into());
        }
        let mut prod = 1u64 % ell;
        for (&b, &e) in base_digits.iter().zip(row.iter()) {
            if b % ell == 0 {
                if e > 0 {
                    prod = 0;
                    break;
                } else if e == 0 {
                    prod = ((prod as u128 * 1u128) % ell as u128) as u64;
                } else {
                    return Err("negative exponent with zero base".into());
                }
            } else {
                prod = ((prod as u128 * mod_pow_u64(b % ell, e as u64, ell) as u128)
                    % ell as u128) as u64;
            }
        }
        acc = (acc + prod) % ell;
    }
    Ok(acc)
}

/// Direct sum over the box in `F_{2^m}` of `prod_rho base_rho^{form_rho(z)}`.
pub fn box_power_sum_f2m_direct(
    ctx: F2Ctx<'_>,
    bases: &[F2mElement],
    forms: &[RationalQuadratic],
    axes: &[PackedAxis],
) -> Result<F2mElement, String> {
    if bases.len() != forms.len() {
        return Err("base/form count mismatch".into());
    }
    let rows = enumerate_box_exponents(forms, axes)?;
    let mut acc = ctx.zero();
    for row in rows {
        let mut prod = ctx.one();
        for (base, e) in bases.iter().zip(row.iter()) {
            let exp = BigUint::from(*e as u64);
            let p = ctx.pow(base, &exp);
            prod = ctx.mul(&prod, &p);
        }
        acc = ctx.add(&acc, &prod);
    }
    Ok(acc)
}

/// Evaluate the lifted polynomial at a nonzero node `x` modulo `ell`:
/// `primeNode(digitEval(base, x)) mod ell`.
pub fn prime_node_mod_ell(
    ctx: F2Ctx<'_>,
    bases: &[F2mElement],
    forms: &[RationalQuadratic],
    axes: &[PackedAxis],
    ell: u64,
    node_x: u64,
) -> Result<u64, String> {
    let m = ctx.m as usize;
    let rows = enumerate_box_exponents(forms, axes)?;
    let dig: Vec<u64> = bases.iter().map(|b| digit_eval_mod(b, m, node_x, ell)).collect();
    box_power_sum_mod_ell_from_exponents(&dig, &rows, ell)
}

/// Recover coefficient `i` of the lifted integer polynomial modulo `ell`
/// via `ScalarSelector.residue`.
pub fn lifted_coefficient_mod_ell(
    ctx: F2Ctx<'_>,
    bases: &[F2mElement],
    forms: &[RationalQuadratic],
    axes: &[PackedAxis],
    ell: u64,
    coeff_index: usize,
    degree_bound: usize,
) -> Result<u64, String> {
    if ell < 3 || ell % 2 == 0 {
        return Err("ell must be an odd prime".into());
    }
    if degree_bound >= (ell - 1) as usize {
        return Err("degree bound must be < ell - 1".into());
    }
    if coeff_index > degree_bound {
        return Ok(0);
    }
    let exp = (ell - 1) as usize - coeff_index;
    let mut sum = 0u64;
    for j in 0..(ell - 1) {
        let x = j + 1;
        let node = prime_node_mod_ell(ctx, bases, forms, axes, ell, x)?;
        let xp = mod_pow_u64(x % ell, exp as u64, ell);
        sum = (sum + ((xp as u128 * node as u128) % ell as u128) as u64) % ell;
    }
    Ok(if sum == 0 { 0 } else { ell - sum })
}

/// Full Section 6 auxiliary-prime CRT reconstruction of the lifted box sum,
/// returned as an `F_{2^m}` element via the binary power encoding.
pub fn box_power_sum_f2m_crt(
    ctx: F2Ctx<'_>,
    bases: &[F2mElement],
    forms: &[RationalQuadratic],
    axes: &[PackedAxis],
    primes: &[u64],
) -> Result<F2mElement, String> {
    if primes.is_empty() {
        return Err("no auxiliary primes supplied".into());
    }
    let rows = enumerate_box_exponents(forms, axes)?;
    let h_bound: usize = rows
        .iter()
        .map(|r| r.iter().map(|&e| e.max(0) as usize).sum::<usize>())
        .max()
        .unwrap_or(0);
    let degree_bound = h_bound * ctx.m as usize;
    for &ell in primes {
        if ell < 3 || ell % 2 == 0 {
            return Err("auxiliary modulus must be odd".into());
        }
        if degree_bound >= (ell - 1) as usize {
            return Err(format!(
                "degree bound {degree_bound} is not below ell-1 for ell={ell}"
            ));
        }
    }
    let mut coeff_bits: Vec<u8> = Vec::with_capacity(degree_bound + 1);
    for i in 0..=degree_bound {
        let mut residues = Vec::with_capacity(primes.len());
        for &ell in primes {
            residues.push(lifted_coefficient_mod_ell(
                ctx, bases, forms, axes, ell, i, degree_bound,
            )?);
        }
        let value = crt_centered(primes, &residues)?;
        // Cast the reconstructed integer coefficient to F_2^{m}: parity bit.
        let bit = if value % BigInt::from(2u8) == BigInt::zero() { 0 } else { 1 };
        coeff_bits.push(bit);
    }
    // Evaluate at alpha = X (the field root) in F_{2^m}.
    let alpha = F2mElement::from_bit_positions(&[1], ctx.m);
    let mut acc = ctx.zero();
    for &bit in coeff_bits.iter().rev() {
        acc = ctx.mul(&acc, &alpha);
        if bit == 1 {
            acc = ctx.add(&acc, &ctx.one());
        }
    }
    Ok(acc)
}

/// Unit exponent forms of a packed Section 6.2 term, in the same order as
/// the scalar-box Fourier evaluator.
pub fn packed_unit_forms(term: &crate::cryptanalysis::ecc2k130_l12_pack::PackedTerm) -> Vec<&RationalQuadratic> {
    let mut v: Vec<&RationalQuadratic> = Vec::new();
    v.push(&term.t_exp);
    v.push(&term.g_exp);
    for f in &term.u_exp { v.push(f); }
    for f in &term.theta_exp { v.push(f); }
    for i in 0..term.theta_pair_exp.len() {
        for j in 0..i { v.push(&term.theta_pair_exp[i][j]); }
    }
    v.push(&term.lambda_exp);
    v
}

/// Packed-term F_{2^m} box sum reconstructed by these auxiliary-prime lifts.
pub fn packed_box_power_sum_f2m_crt(
    ctx: F2Ctx<'_>,
    term: &crate::cryptanalysis::ecc2k130_l12_pack::PackedTerm,
    bases: &[F2mElement],
    primes: &[u64],
) -> Result<F2mElement, String> {
    let forms_owned: Vec<RationalQuadratic> = packed_unit_forms(term).into_iter().cloned().collect();
    box_power_sum_f2m_crt_signed(ctx, bases, &forms_owned, &term.axes, primes)
}

/// Exact algebraic `(upper_height_sum, min_form_lower)` bounds on `forms` over
/// the integer box `axes`, computed in `O(|forms| * dim^2)` from interval/corner
/// bounds with zero box enumeration.
pub fn algebraic_exponent_bounds(
    forms: &[RationalQuadratic],
    axes: &[PackedAxis],
) -> (BigRational, BigRational) {
    fn span(upper: &mut BigRational, lower: &mut BigRational, a: BigRational, b: BigRational) {
        if a >= b {
            *upper += a;
            *lower += b;
        } else {
            *upper += b;
            *lower += a;
        }
    }
    let range: Vec<(i128, i128)> = axes
        .iter()
        .map(|ax| (ax.low as i128, ax.low as i128 + ax.len as i128 - 1))
        .collect();
    let monomial_range = |i: usize, j: usize| -> (i128, i128) {
        let mut lo = i128::MAX;
        let mut hi = i128::MIN;
        for &a in &[range[i].0, range[i].1] {
            for &b in &[range[j].0, range[j].1] {
                let p = a * b;
                lo = lo.min(p);
                hi = hi.max(p);
            }
        }
        if i == j && range[i].0 <= 0 && 0 <= range[i].1 {
            lo = lo.min(0);
        }
        if i == j {
            lo = lo.max(0);
        }
        (lo, hi)
    };

    let mut total_upper = BigRational::zero();
    let mut min_lower: Option<BigRational> = None;
    for f in forms {
        let mut upper = f.c0.clone();
        let mut lower = f.c0.clone();
        for (i, &(l, h)) in range.iter().enumerate() {
            span(
                &mut upper,
                &mut lower,
                &f.linear[i] * BigRational::from_integer(BigInt::from(l)),
                &f.linear[i] * BigRational::from_integer(BigInt::from(h)),
            );
            for j in 0..range.len() {
                let (plo, phi) = monomial_range(i, j);
                span(
                    &mut upper,
                    &mut lower,
                    &f.q[i][j] * BigRational::from_integer(BigInt::from(plo)),
                    &f.q[i][j] * BigRational::from_integer(BigInt::from(phi)),
                );
            }
        }
        total_upper += &upper;
        min_lower = Some(match min_lower {
            Some(prev) => prev.min(lower),
            None => lower,
        });
    }
    (total_upper, min_lower.unwrap_or_else(BigRational::zero))
}

fn mod_inv_prime(a: u64, p: u64) -> u64 {
    mod_pow_u64(a % p, p - 2, p)
}

/// Recover coefficients `0..=degree_bound` of a polynomial `P(X) mod ell` of
/// degree `<= degree_bound` from `(x_k, y_k)` evaluations via Newton
/// interpolation in `O(D^2)` field operations.
pub fn interpolate_poly_coeffs_mod_ell(
    xs: &[u64],
    ys: &[u64],
    ell: u64,
    degree_bound: usize,
) -> Result<Vec<u64>, String> {
    let n = degree_bound + 1;
    if xs.len() < n || ys.len() < n {
        return Err("insufficient unit-safe evaluation points for interpolation".into());
    }
    // Divided differences dd[k]
    let mut dd: Vec<u64> = ys[..n].iter().map(|&y| y % ell).collect();
    for step in 1..n {
        for k in (step..n).rev() {
            let num = (dd[k] + ell - dd[k - 1]) % ell;
            let den = (xs[k] + ell - (xs[k - step] % ell)) % ell;
            if den == 0 {
                return Err("duplicate evaluation nodes mod ell".into());
            }
            dd[k] = ((num as u128 * mod_inv_prime(den, ell) as u128) % ell as u128) as u64;
        }
    }
    // Convert Newton form to standard basis c[0] + c[1] X + ... + c[n-1] X^{n-1}
    let mut coeffs = vec![0u64; n];
    for k in (0..n).rev() {
        let xk = xs[k] % ell;
        for j in (1..=n - 1 - k).rev() {
            let sub = ((coeffs[j] as u128 * xk as u128) % ell as u128) as u64;
            coeffs[j - 1] = (coeffs[j - 1] + ell - sub) % ell;
        }
        // shift up and add dd[k]: P <- P * (X - x_k) + dd[k]
        // Wait: standard Horner-to-monomial step:
        // If cur(X) = sum_{j=0}^{deg} c[j] X^j, then cur(X)*(X - x_k) + dd[k]
        // has new_c[0] = dd[k] - x_k * c[0], new_c[j] = c[j-1] - x_k * c[j].
        let _ = xk;
    }
    // Clean exact Horner-to-monomial expansion:
    coeffs.fill(0);
    for k in (0..n).rev() {
        let xk = xs[k] % ell;
        let deg = n - 1 - k;
        for j in (1..=deg).rev() {
            let prod = ((coeffs[j - 1] as u128) + ell as u128
                - ((coeffs[j] as u128 * xk as u128) % ell as u128))
                % (ell as u128);
            coeffs[j] = prod as u64;
        }
        let c0_sub = ((coeffs[0] as u128 * xk as u128) % ell as u128) as u64;
        coeffs[0] = (dd[k] + ell - c0_sub) % ell;
    }
    Ok(coeffs)
}

/// Deterministically select unit-safe odd auxiliary primes `ell` and primitive
/// roots `g_ell` for a non-enumerative Section 6 CRT lift.
pub fn select_unit_safe_auxiliary_primes(
    m: usize,
    bases: &[F2mElement],
    forms: &[RationalQuadratic],
    axes: &[PackedAxis],
) -> Result<(Vec<u64>, Vec<u64>), String> {
    use num_traits::ToPrimitive;
    for b in bases {
        if b.is_zero() {
            return Err("zero field base in select_unit_safe_auxiliary_primes".into());
        }
    }
    let (_upper_sum, min_lower) = algebraic_exponent_bounds(forms, axes);
    let floor_low = {
        let q = min_lower.numer() / min_lower.denom();
        let r = min_lower.numer() % min_lower.denom();
        if min_lower.numer().is_negative() && !r.is_zero() {
            q - BigInt::one()
        } else {
            q
        }
    };
    let shift = if floor_low.is_negative() {
        (-floor_low)
            .to_i64()
            .ok_or_else(|| "exponent shift overflow".to_string())?
    } else {
        0i64
    };
    let shifted_forms: Vec<RationalQuadratic> =
        forms.iter().map(|f| add_constant_form(f, shift)).collect();
    let (shifted_upper, _) = algebraic_exponent_bounds(&shifted_forms, axes);
    let h_bound = ((shifted_upper.numer() + shifted_upper.denom() - BigInt::one())
        / shifted_upper.denom())
    .to_usize()
    .ok_or_else(|| "height bound overflow".to_string())?;
    let degree_bound = h_bound * m;

    let volume: BigUint = axes.iter().map(|a| BigUint::from(a.len)).product();
    let popcount_max = bases
        .iter()
        .map(|b| binary_encoding_digits(b, m).iter().map(|&d| d as u64).sum::<u64>())
        .max()
        .unwrap_or(1)
        .max(1);
    let coeff_bound = &volume * BigUint::from(popcount_max).pow(h_bound as u32);
    let target_modulus = BigUint::from(2u32) * coeff_bound + BigUint::one();

    let is_prime = |n: u64| -> bool {
        if n < 2 {
            return false;
        }
        if n % 2 == 0 {
            return n == 2;
        }
        let mut d = 3u64;
        while d * d <= n {
            if n % d == 0 {
                return false;
            }
            d += 2;
        }
        true
    };
    let primitive_root = |ell: u64| -> u64 {
        let phi = ell - 1;
        let mut factors = Vec::new();
        let mut rem = phi;
        let mut f = 2u64;
        while f * f <= rem {
            if rem % f == 0 {
                factors.push(f);
                while rem % f == 0 {
                    rem /= f;
                }
            }
            f += 1;
        }
        if rem > 1 {
            factors.push(rem);
        }
        for g in 2..ell {
            if factors.iter().all(|&q| mod_pow_u64(g, phi / q, ell) != 1) {
                return g;
            }
        }
        2
    };

    let mut primes = Vec::new();
    let mut gens = Vec::new();
    let mut prod = BigUint::one();
    let mut cand = (degree_bound as u64 + 3) | 1;
    while prod <= target_modulus {
        if is_prime(cand) && (cand - 1) as usize > degree_bound {
            let safe_nodes = (1..cand)
                .filter(|&x| bases.iter().all(|b| digit_eval_mod(b, m, x, cand) != 0))
                .count();
            if safe_nodes > degree_bound {
                primes.push(cand);
                gens.push(primitive_root(cand));
                prod *= BigUint::from(cand);
            }
        }
        cand += 2;
    }
    Ok((primes, gens))
}

/// Non-enumerative Section 6 signed box-sum CRT reconstruction with a pluggable
/// unit-base prime-node evaluator `node(digits, ell, shift)`.
///
/// Zero box enumeration occurs anywhere:
/// - `shift` and `degree_bound` are derived algebraically via `algebraic_exponent_bounds`,
/// - for each prime `ell`, if all `ell - 1` nonzero points are unit-safe (`digits[rho] != 0`),
///   each node is evaluated once and `ScalarSelector.residue` extracts all coefficients,
/// - if some `x in F_ell^*` hits a root of a digit polynomial, `degree_bound + 1` unit-safe
///   nodes `x_k in F_ell^*` are evaluated and interpolated via exact Newton divided differences.
pub fn box_power_sum_f2m_crt_signed_non_enumerative_with_node<F>(
    ctx: F2Ctx<'_>,
    bases: &[F2mElement],
    forms: &[RationalQuadratic],
    axes: &[PackedAxis],
    primes: &[u64],
    mut node: F,
) -> Result<F2mElement, String>
where
    F: FnMut(&[u64], u64, i64) -> Result<u64, String>,
{
    use num_traits::ToPrimitive;
    if primes.is_empty() {
        return Err("no auxiliary primes supplied".into());
    }
    if bases.len() != forms.len() {
        return Err("base/form count mismatch".into());
    }
    for b in bases {
        if b.is_zero() {
            return Err("signed power sum requires nonzero bases".into());
        }
    }
    let m = ctx.m as usize;
    let (_, min_lower) = algebraic_exponent_bounds(forms, axes);
    let floor_low = {
        let q = min_lower.numer() / min_lower.denom();
        let r = min_lower.numer() % min_lower.denom();
        if min_lower.numer().is_negative() && !r.is_zero() {
            q - BigInt::one()
        } else {
            q
        }
    };
    let shift = if floor_low.is_negative() {
        (-floor_low)
            .to_i64()
            .ok_or_else(|| "exponent shift overflow".to_string())?
    } else {
        0i64
    };
    let shifted_forms: Vec<RationalQuadratic> =
        forms.iter().map(|f| add_constant_form(f, shift)).collect();
    let (shifted_upper, _) = algebraic_exponent_bounds(&shifted_forms, axes);
    let h_bound = ((shifted_upper.numer() + shifted_upper.denom() - BigInt::one())
        / shifted_upper.denom())
    .to_usize()
    .ok_or_else(|| "height bound overflow".to_string())?;
    let degree_bound = h_bound * m;

    // Evaluate all coefficients mod ell for each prime once (caching node values across i=0..=D).
    let mut per_prime_coeffs: Vec<Vec<u64>> = Vec::with_capacity(primes.len());
    for &ell in primes {
        if ell < 3 || ell % 2 == 0 {
            return Err("auxiliary modulus must be odd".into());
        }
        if degree_bound >= (ell - 1) as usize {
            return Err(format!(
                "degree bound {degree_bound} is not below ell-1 for ell={ell}"
            ));
        }
        let mut safe_xs = Vec::with_capacity(degree_bound + 1);
        let mut safe_ys = Vec::with_capacity(degree_bound + 1);
        for x in 1..ell {
            let digits: Vec<u64> = bases.iter().map(|b| digit_eval_mod(b, m, x, ell)).collect();
            if digits.iter().any(|&d| d % ell == 0) {
                continue;
            }
            let y = node(&digits, ell, shift)?;
            safe_xs.push(x);
            safe_ys.push(y);
            if safe_xs.len() == degree_bound + 1 {
                break;
            }
        }
        if safe_xs.len() < degree_bound + 1 {
            return Err(format!(
                "prime ell={ell} has only {} unit-safe nodes, need {} (choose larger prime)",
                safe_xs.len(),
                degree_bound + 1
            ));
        }
        let coeffs_mod_ell =
            interpolate_poly_coeffs_mod_ell(&safe_xs, &safe_ys, ell, degree_bound)?;
        per_prime_coeffs.push(coeffs_mod_ell);
    }

    let mut coeff_bits = Vec::with_capacity(degree_bound + 1);
    for i in 0..=degree_bound {
        let residues: Vec<u64> = per_prime_coeffs.iter().map(|c| c[i]).collect();
        let value = crt_centered(primes, &residues)?;
        let bit = u8::from(value % BigInt::from(2u8) != BigInt::zero());
        coeff_bits.push(bit);
    }

    let alpha = F2mElement::from_bit_positions(&[1], ctx.m);
    let mut acc = ctx.zero();
    for &bit in coeff_bits.iter().rev() {
        acc = ctx.mul(&acc, &alpha);
        if bit == 1 {
            acc = ctx.add(&acc, &ctx.one());
        }
    }
    if shift > 0 {
        for b in bases {
            let inv = ctx.inv(b);
            let inv_j = ctx.pow(&inv, &BigUint::from(shift as u64));
            acc = ctx.mul(&acc, &inv_j);
        }
    }
    Ok(acc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::ecc2k130_l12_exponents::RationalQuadratic;
    use crate::cryptanalysis::ecc2k130_l12_pack::PackedAxis;
    use crate::binary_ecc::f2m::IrreduciblePoly;
    use num_bigint::BigInt;
    use num_rational::BigRational;

    #[test]
    fn digit_eval_matches_polynomial_evaluation_mod_prime() {
        let irr = IrreduciblePoly::deg_8();
        let x = F2mElement::from_bit_positions(&[0, 2, 5], 8);
        let ell = 101u64;
        let node = 17u64;
        let got = digit_eval_mod(&x, 8, node, ell);
        let expected = (1 + 17u64.pow(2) + 17u64.pow(5)) % ell;
        assert_eq!(got, expected);
    }

    #[test]
    fn crt_lift_recovers_f2m_box_sum_with_linear_exponent() {
        let irr = IrreduciblePoly::deg_8();
        let ctx = F2Ctx { irr: &irr, m: 8 };
        let bases = vec![
            F2mElement::from_bit_positions(&[0, 1, 3], 8), // 1 + z + z^3
            F2mElement::from_bit_positions(&[2, 4], 8),    // z^2 + z^4
        ];
        // Box variable z in {0,1}; exponents p0(z)=1+z, p1(z)=2.
        let mut f0 = RationalQuadratic::constant(1, BigRational::one());
        f0.linear[0] = BigRational::one();
        let f1 = RationalQuadratic::constant(1, BigRational::from_integer(BigInt::from(2u8)));
        let forms = vec![f0, f1];
        let axes = vec![PackedAxis { low: 0, len: 2 }];
        let direct = box_power_sum_f2m_direct(ctx, &bases, &forms, &axes).unwrap();
        let primes = vec![43u64, 47, 53, 59, 61, 67, 71, 73];
        let recovered = box_power_sum_f2m_crt(ctx, &bases, &forms, &axes, &primes).unwrap();
        assert_eq!(recovered, direct);
    }
    #[test]
    fn packed_term_f2m_box_sum_matches_crt_lift() {
        use crate::cryptanalysis::ecc2k130_l12_edges::AffineEdgeTerm;
        use crate::cryptanalysis::ecc2k130_l12_pack::pack_edge_term;
        use crate::cryptanalysis::ecc2k130_l12_vectors::AffineVectorMap;
        let irr = IrreduciblePoly::deg_8();
        let ctx = F2Ctx { irr: &irr, m: 8 };
        let map = AffineVectorMap::new(
            vec![BigInt::zero()],
            vec![vec![BigInt::one()]],
        ).unwrap();
        let edge = AffineEdgeTerm { ordinary: vec![map], quotients: vec![] };
        let packed = pack_edge_term(1, &[2], 0, 1, &edge, &[]).unwrap();
        let forms = packed_unit_forms(&packed);
        let bases: Vec<F2mElement> = (0..forms.len())
            .map(|i| F2mElement::from_bit_positions(&[0, (i as u32 % 5) + 1], 8))
            .collect();
        let forms_owned: Vec<RationalQuadratic> = forms.into_iter().cloned().collect();
        let direct = box_power_sum_f2m_direct_signed(ctx, &bases, &forms_owned, &packed.axes).unwrap();
        let primes = vec![101u64, 103, 107, 109, 113, 127, 131, 137, 139, 149, 151, 157, 163, 167];
        let recovered = packed_box_power_sum_f2m_crt(ctx, &packed, &bases, &primes).unwrap();
        assert_eq!(recovered, direct);
    }

}
