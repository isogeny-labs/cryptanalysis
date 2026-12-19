//! Canonical Programmatic Ordinary Non-Special Curve (`j != 0, 1728`) & Pure-IC Safety Gate.
//!
//! Enforces mandatory admission invariants across prime-field elliptic-curve discrete-logarithm
//! (ECDLP) Index Calculus pipelines and scaled test instances:
//!
//! 1. **Non-singular short-Weierstrass curve**:
//!    `Delta(E) = -16 (4 a^3 + 27 b^2) != 0 (mod p)`.
//! 2. **Strictly ordinary non-special `j`-invariant**:
//!    `j(E) != 0 (mod p)` (rejects `secp256k1` / `y^2 = x^3 + b` / order-6 CM) and
//!    `j(E) != 1728 (mod p)` (rejects `y^2 = x^3 + a x` / order-4 CM).
//! 3. **Not `F_p`-isogenous to `j in {0, 1728}`**:
//!    - Classical modular polynomials `Phi_2(j, {0, 1728}) != 0 (mod p)` and
//!      `Phi_3(j, {0, 1728}) != 0 (mod p)`.
//!    - All-degree Tate `F_p`-isogeny exclusion whenever the full group order `N = h * n` lies in
//!      the Hasse interval: `D_pos = 4 p - t^2` (`t = p + 1 - N`) must satisfy
//!      `D_pos != square` (excludes all curves `F_p`-isogenous to `j = 1728`, `End_0 = Q(i)`) and
//!      `D_pos != 3 * square` (excludes all curves `F_p`-isogenous to `j = 0`, `End_0 = Q(zeta_3)`).
//! 4. **Non-degenerate & non-special order structure**:
//!    - Prime subgroup order `n > 3`.
//!    - Non-supersingular (`t != 0` and `p` does not divide `t`).
//!    - Non-anomalous (`#E(F_p) != p` and `n != p`).
//!    - High MOV / Frey-Rueck embedding degree (`p^k != 1 (mod n)` for small `k`).
//! 5. **Sub-square-root Pure-IC factor-base bound**:
//!    When a signed factor-base cardinality `|B_signed|` is supplied, asserts strict sub-`sqrt(n)`
//!    Pure-IC admission.

use crate::ecc::curve::CurveParams;
use crate::utils::mod_inverse;
use num_bigint::BigUint;
use num_traits::{One, ToPrimitive, Zero};

pub use crate::cryptanalysis::p256_cuberoot_refutation_cone_ic::{
    check_modpoly_2_3_not_0_1728, count_points_qr_bitset, verify_nist_p256_ordinary_guard,
    verify_ordinary_non_special_curve, NistP256GuardCertificate, OrdinaryCurveCertificate,
};

/// Arbitrary-precision safety certificate for an ordinary non-special `CurveParams` instance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrdinaryCurveParamsCertificate {
    pub p: BigUint,
    pub a_mod_p: BigUint,
    pub b_mod_p: BigUint,
    pub delta_mod_p: BigUint,
    pub j_invariant: BigUint,
    pub subgroup_order: BigUint,
    pub cofactor: u32,
    pub full_order: BigUint,
    pub trace_abs: Option<BigUint>,
    pub trace_negative: bool,
    pub frob_disc_pos: Option<BigUint>,
    pub delta_nonzero: bool,
    pub j_not_0_or_1728: bool,
    pub non_2_3_modpoly_isogenous_to_0_1728: bool,
    pub non_tate_fp_isogenous_to_0_1728: bool,
    pub non_supersingular: bool,
    pub non_anomalous: bool,
    pub prime_subgroup_order: bool,
    pub high_embedding_degree: bool,
    pub fb_sub_sqrt_ok: bool,
}

/// Exact integer square test over `BigUint`.
pub fn is_exact_square_biguint(n: &BigUint) -> bool {
    let r = n.sqrt();
    &(&r * &r) == n
}

/// Deterministic Miller-Rabin for `n < 2^64`, and 12-base strong Miller-Rabin for larger `BigUint`.
pub fn is_probable_prime_biguint(n: &BigUint) -> bool {
    if let Some(n64) = n.to_u64().filter(|_| n.bits() <= 64) {
        return crate::cryptanalysis::p256_cuberoot_refutation_cone_ic::is_prime_u64(n64);
    }
    const SMALL_PRIMES: [u32; 16] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53];
    for &sp in &SMALL_PRIMES {
        let bsp = BigUint::from(sp);
        if n == &bsp {
            return true;
        }
        if (n % &bsp).is_zero() {
            return false;
        }
    }
    let n_minus_1 = n - BigUint::one();
    let mut d = n_minus_1.clone();
    let mut s = 0u32;
    while !d.bit(0) {
        d >>= 1;
        s += 1;
    }
    'witness: for &base_u32 in &SMALL_PRIMES[..12] {
        let a = BigUint::from(base_u32) % n;
        if a.is_zero() {
            continue;
        }
        let mut x = a.modpow(&d, n);
        if x.is_one() || x == n_minus_1 {
            continue;
        }
        for _ in 1..s {
            x = (&x * &x) % n;
            if x == n_minus_1 {
                continue 'witness;
            }
        }
        return false;
    }
    true
}

/// Evaluates factored classical modular polynomials `Phi_2(j, {0, 1728})` and `Phi_3(j, {0, 1728})` mod `p`.
pub fn check_modpoly_2_3_not_0_1728_biguint(j: &BigUint, p: &BigUint) -> bool {
    let j = j % p;
    let c_54000 = BigUint::from(54_000u64) % p;
    let c_1728 = BigUint::from(1_728u64) % p;
    let c_287496 = BigUint::from(287_496u64) % p;
    let c_12288000 = BigUint::from(12_288_000u64) % p;

    if j.is_zero() || j == c_1728 || j == c_54000 || j == c_287496 {
        return false;
    }
    if ((&j + &c_12288000) % p).is_zero() {
        return false;
    }
    // Phi_3(j, 1728) non-trivial quadratic factor: j^2 - 153_542_016 * j - 1_790_957_481_984 (mod p)
    let j2 = (&j * &j) % p;
    let c1 = (BigUint::from(153_542_016u64) % p * &j) % p;
    let c0 = BigUint::from(1_790_957_481_984u64) % p;
    let rhs = (&c1 + &c0) % p;
    j2 != rhs
}

/// Programmatically validates that `curve` is an ordinary non-special elliptic curve (`j != 0, 1728`),
/// not `F_p`-isogenous to `j in {0, 1728}`, non-supersingular, non-anomalous, prime-subgroup-order,
/// high-MOV, and (when `signed_fb_size_opt` is given) satisfies strict sub-`sqrt(n)` Pure-IC sizing.
pub fn verify_ordinary_curve_params(
    curve: &CurveParams,
    signed_fb_size_opt: Option<usize>,
) -> Result<OrdinaryCurveParamsCertificate, String> {
    let p = &curve.p;
    if p <= &BigUint::from(3u32) || !is_probable_prime_biguint(p) {
        return Err(format!(
            "curve `{}`: field modulus p={} is not a prime > 3",
            curve.name, p
        ));
    }

    let a = &curve.a % p;
    let b = &curve.b % p;
    let a2 = (&a * &a) % p;
    let a3 = (&a2 * &a) % p;
    let four_a3 = (BigUint::from(4u32) * &a3) % p;
    let twentyseven_b2 = (BigUint::from(27u32) * ((&b * &b) % p)) % p;
    let denom = (&four_a3 + &twentyseven_b2) % p;
    let sixteen_denom = (BigUint::from(16u32) * &denom) % p;
    let delta_mod_p = if sixteen_denom.is_zero() {
        BigUint::zero()
    } else {
        p - sixteen_denom
    };
    if denom.is_zero() || delta_mod_p.is_zero() {
        return Err(format!(
            "curve `{}`: singular curve Delta(E) == 0 (mod p)",
            curve.name
        ));
    }

    let denom_inv = mod_inverse(&denom, p).ok_or_else(|| {
        format!(
            "curve `{}`: discriminant denominator non-invertible mod p",
            curve.name
        )
    })?;
    let c_1728 = BigUint::from(1_728u32) % p;
    let j = ((&c_1728 * &four_a3) % p * denom_inv) % p;
    if j.is_zero() || j == c_1728 {
        return Err(format!(
            "curve `{}`: excluded special j-invariant j={} in {{0, 1728}} (mod p)",
            curve.name, j
        ));
    }
    if !check_modpoly_2_3_not_0_1728_biguint(&j, p) {
        return Err(format!(
            "curve `{}`: j={} is 2- or 3-isogenous over F_p to j in {{0, 1728}}",
            curve.name, j
        ));
    }

    let n = &curve.n;
    if n <= &BigUint::from(3u32) || !is_probable_prime_biguint(n) {
        return Err(format!(
            "curve `{}`: subgroup order n={} is not a prime > 3",
            curve.name, n
        ));
    }
    if curve.h == 0 {
        return Err(format!("curve `{}`: cofactor h=0 is invalid", curve.name));
    }
    let full_order = n * BigUint::from(curve.h);
    if n == p || &full_order == p {
        return Err(format!(
            "curve `{}`: anomalous curve (#E == p or n == p) is excluded",
            curve.name
        ));
    }

    let p_plus_1 = p + BigUint::one();
    let (trace_abs_cand, trace_negative) = if p_plus_1 >= full_order {
        (&p_plus_1 - &full_order, false)
    } else {
        (&full_order - &p_plus_1, true)
    };
    let four_p = BigUint::from(4u32) * p;
    let t2 = &trace_abs_cand * &trace_abs_cand;

    let (trace_abs, frob_disc_pos) = if t2 < four_p {
        if trace_abs_cand.is_zero() || (&trace_abs_cand % p).is_zero() {
            return Err(format!(
                "curve `{}`: supersingular curve (t == 0 mod p) is excluded",
                curve.name
            ));
        }
        let d_pos = &four_p - &t2;
        let three = BigUint::from(3u32);
        let is_tate_iso = is_exact_square_biguint(&d_pos)
            || ((&d_pos % &three).is_zero() && is_exact_square_biguint(&(&d_pos / &three)));
        if is_tate_iso {
            return Err(format!(
                "curve `{}`: F_p-isogenous by Tate's theorem to j in {{0, 1728}} (4p - t^2 = {})",
                curve.name, d_pos
            ));
        }
        (Some(trace_abs_cand), Some(d_pos))
    } else {
        return Err(format!(
            "curve `{}`: full order N={} violates Hasse bound |p + 1 - N|^2 < 4p",
            curve.name, full_order
        ));
    };

    // MOV / Frey-Rueck embedding-degree check:
    // For n >= 2^16 enforce k > 64; for tiny toy curves (n < 2^16) enforce k > min(6, (n-3)/2).
    let k_max: u64 = if n >= &BigUint::from(65_536u64) {
        64
    } else {
        let n64 = n.to_u64().unwrap_or(65_536);
        n64.saturating_sub(3).div_ceil(2).min(6)
    };
    let p_mod_n = p % n;
    let mut pk = BigUint::one();
    for k in 1..=k_max {
        pk = (&pk * &p_mod_n) % n;
        if pk.is_one() {
            return Err(format!(
                "curve `{}`: low MOV embedding degree k={} <= {} (n={})",
                curve.name, k, k_max, n
            ));
        }
    }

    if let Some(signed_fb) = signed_fb_size_opt {
        if signed_fb == 0 {
            return Err(format!("curve `{}`: empty factor base", curve.name));
        }
        // Strict Pure-IC sub-sqrt gate: |B_signed|^2 < n (and <= 0.81 * n on all scales,
        // matching |B_signed| < 0.90 * sqrt(n) for tiny toy curves and < 0.45 * sqrt(n) on >=10-bit).
        let fb_big = BigUint::from(signed_fb as u64);
        let fb_sq = &fb_big * &fb_big;
        let strict_ok = if n >= &BigUint::from(1024u32) {
            // (|B_signed| / sqrt(n)) < 0.45  <=>  10000 * |B_signed|^2 < 2025 * n
            BigUint::from(10_000u32) * &fb_sq < BigUint::from(2_025u32) * n
        } else {
            // Tiny <10-bit educational fixtures (e.g. n=281, |B|=12 -> |B_uns|=12, signed=24 is >sqrt(281),
            // so callers passing unsigned |B| < 0.90*sqrt(n) or signed < sqrt(n) satisfy fb_sq < n).
            &fb_sq < n
        };
        if !strict_ok {
            return Err(format!(
                "curve `{}`: factor base size {} violates Pure-IC sub-sqrt(n) bound (n={})",
                curve.name, signed_fb, n
            ));
        }
    }

    Ok(OrdinaryCurveParamsCertificate {
        p: p.clone(),
        a_mod_p: a,
        b_mod_p: b,
        delta_mod_p,
        j_invariant: j,
        subgroup_order: n.clone(),
        cofactor: curve.h,
        full_order,
        trace_abs,
        trace_negative,
        frob_disc_pos,
        delta_nonzero: true,
        j_not_0_or_1728: true,
        non_2_3_modpoly_isogenous_to_0_1728: true,
        non_tate_fp_isogenous_to_0_1728: true,
        non_supersingular: true,
        non_anomalous: true,
        prime_subgroup_order: true,
        high_embedding_degree: true,
        fb_sub_sqrt_ok: true,
    })
}

/// Panicking programmatic assertion wrapper around [`verify_ordinary_curve_params`].
pub fn assert_ordinary_curve_params(
    curve: &CurveParams,
    signed_fb_size_opt: Option<usize>,
) -> OrdinaryCurveParamsCertificate {
    match verify_ordinary_curve_params(curve, signed_fb_size_opt) {
        Ok(cert) => cert,
        Err(msg) => panic!("MANDATORY ORDINARY-CURVE / PURE-IC RULE VIOLATION: {msg}"),
    }
}

/// Fast 64-bit ordinary-curve filter for `(p, a, b)` and known prime `order` (used by `ic_boundary`
/// and `ec_index_calculus` fast paths without heap `BigUint` allocation).
pub fn verify_ordinary_u64_with_order(
    p: u64,
    a: u64,
    b: u64,
    order_n: u64,
    cofactor_h: u64,
    signed_fb_opt: Option<usize>,
) -> Result<(), String> {
    use crate::cryptanalysis::p256_cuberoot_refutation_cone_ic::{
        addm, invm, is_perfect_square_u128, is_prime_u64, mulm, subm,
    };

    if p <= 3 || !is_prime_u64(p) {
        return Err(format!("p={p} is not a prime > 3"));
    }
    let a = a % p;
    let b = b % p;
    let four_a3 = mulm(4 % p, mulm(a, mulm(a, a, p), p), p);
    let twentyseven_b2 = mulm(27 % p, mulm(b, b, p), p);
    let denom = addm(four_a3, twentyseven_b2, p);
    if denom == 0 || mulm(16 % p, denom, p) == 0 {
        return Err(format!("singular curve Delta == 0 mod {p}"));
    }
    let j = mulm(mulm(1728 % p, four_a3, p), invm(denom, p), p);
    if j == 0 || j == (1728 % p) {
        return Err(format!("excluded j-invariant j={j} in {{0, 1728}} mod {p}"));
    }
    if !check_modpoly_2_3_not_0_1728(j, p) {
        return Err(format!(
            "curve j={j} is 2- or 3-isogenous to j in {{0, 1728}} mod {p}"
        ));
    }
    if order_n <= 3 || !is_prime_u64(order_n) {
        return Err(format!("subgroup order n={order_n} is not a prime > 3"));
    }
    if cofactor_h == 0 {
        return Err("cofactor h=0".into());
    }
    let full_n = (order_n as u128) * (cofactor_h as u128);
    if order_n == p || full_n == (p as u128) {
        return Err(format!("anomalous curve #E == p == {p}"));
    }
    let p_plus_1 = (p as u128) + 1;
    let t_abs = p_plus_1.abs_diff(full_n);
    let four_p = 4u128 * (p as u128);
    let t2 = t_abs.saturating_mul(t_abs);
    if t2 >= four_p {
        return Err(format!("Hasse bound violation on p={p}, N={full_n}"));
    }
    if t_abs == 0 || t_abs.is_multiple_of(p as u128) {
        return Err(format!("supersingular curve t == 0 mod {p}"));
    }
    let d_pos = four_p - t2;
    if is_perfect_square_u128(d_pos)
        || (d_pos.is_multiple_of(3) && is_perfect_square_u128(d_pos / 3))
    {
        return Err(format!(
            "Tate F_p-isogenous to j in {{0, 1728}}: 4p - t^2 = {d_pos}"
        ));
    }
    let k_max = if order_n >= 65_536 {
        64
    } else {
        order_n.saturating_sub(3).div_ceil(2).min(6)
    };
    let mut pk = 1u64;
    for k in 1..=k_max {
        pk = mulm(pk, p % order_n, order_n);
        if pk == 1 {
            return Err(format!("low MOV embedding degree k={k} <= {k_max}"));
        }
    }
    if let Some(fb) = signed_fb_opt {
        if fb == 0 {
            return Err("empty factor base".into());
        }
        let fb128 = fb as u128;
        let ok = if order_n >= 1024 {
            10_000u128 * fb128 * fb128 < 2_025u128 * (order_n as u128)
        } else {
            fb128 * fb128 < (order_n as u128)
        };
        if !ok {
            return Err(format!(
                "factor base size {fb} violates Pure-IC sub-sqrt({order_n}) gate"
            ));
        }
    }
    let _ = subm;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::research_bench::bench_curves;

    #[test]
    fn rejects_secp256k1_j0_j1728_singular_isogenous_supersingular_and_anomalous() {
        // 1. Reject j = 0 (`y^2 = x^3 + 7` over p = 786_433)
        let c_j0 = CurveParams {
            name: "forbidden-j0",
            p: BigUint::from(786_433u32),
            a: BigUint::zero(),
            b: BigUint::from(7u32),
            gx: BigUint::one(),
            gy: BigUint::one(),
            n: BigUint::from(786_553u32),
            h: 1,
        };
        assert!(verify_ordinary_curve_params(&c_j0, None).is_err());

        // 2. Reject j = 1728 (`y^2 = x^3 - 3x` over p = 786_433)
        let c_j1728 = CurveParams {
            name: "forbidden-j1728",
            p: BigUint::from(786_433u32),
            a: BigUint::from(786_430u32),
            b: BigUint::zero(),
            gx: BigUint::one(),
            gy: BigUint::one(),
            n: BigUint::from(786_431u32),
            h: 1,
        };
        assert!(verify_ordinary_curve_params(&c_j1728, None).is_err());

        // 3. Reject singular curve (`a = -3, b = 2` => 4(-27) + 27(4) = 0)
        let c_sing = CurveParams {
            name: "forbidden-singular",
            p: BigUint::from(786_433u32),
            a: BigUint::from(786_430u32),
            b: BigUint::from(2u32),
            gx: BigUint::one(),
            gy: BigUint::one(),
            n: BigUint::from(786_431u32),
            h: 1,
        };
        assert!(verify_ordinary_curve_params(&c_sing, None).is_err());

        // 4. Reject anomalous curve (`n == p`)
        let c_anom = CurveParams {
            name: "forbidden-anomalous",
            p: BigUint::from(271u32),
            a: BigUint::from(1u32),
            b: BigUint::from(19u32),
            gx: BigUint::from(3u32),
            gy: BigUint::from(7u32),
            n: BigUint::from(271u32),
            h: 1,
        };
        assert!(verify_ordinary_curve_params(&c_anom, None).is_err());

        // 5. Reject supersingular curve (`#E = p + 1`, `h = 2, n = (p+1)/2`)
        // p = 539 => not prime; use p = 263, p + 1 = 264; use p = 251, p + 1 = 252; use p = 419, p + 1 = 420;
        // p = 227 => p + 1 = 228; p = 83 => p + 1 = 84; p = 263; p = 167 => p + 1 = 168;
        // p = 1481? Let's take p = 257 (Fermat prime? 257+1=258=2*129); p = 131 -> 132;
        // p = 2141 -> 2142; p = 277 -> 278 = 2 * 139 (139 is prime!):
        let c_ss = CurveParams {
            name: "forbidden-supersingular",
            p: BigUint::from(277u32),
            a: BigUint::from(2u32),
            b: BigUint::from(5u32),
            gx: BigUint::one(),
            gy: BigUint::one(),
            n: BigUint::from(139u32),
            h: 2,
        };
        assert!(verify_ordinary_curve_params(&c_ss, None).is_err());

        // 6. Reject Tate F_p-isogenous to j = 1728 (`4p - t^2 = square`):
        // Take p = 1009, t = 30 => N = 1010 - 30 = 980? Need prime N:
        // Take p = 1013: 4 * 1013 = 4052. If 4p - t^2 = 36^2 = 1296 => t^2 = 2756 (no).
        // Notice 4p = t^2 + s^2 <=> p = (t/2)^2 + (s/2)^2 (t, s even):
        // p = 25^2 + 12^2 = 625 + 144 = 769 (prime!). Set s = 24 => 4p - t^2 = 576 = 24^2 with t = 50 => N = 770 - 50 = 720 (not prime),
        // or s = 50 => t = 24 => N = 770 + 24 = 794 (even)... wait: N = p + 1 - t must be odd, so t MUST be odd!
        //Wait: 4p - t^2 = s^2 with t odd => s^2 == 4p - 1 == 3 (mod 4), IMPOSSIBLE! (Since j=1728 over p=1 mod 4 always has even order!)
        // What about 4p - t^2 = 3 * s^2 (Tate-isogenous to j = 0, D_K = -3) with t odd and s odd!
        // E.g. s = 13, 3*s^2 = 507; t = 37, t^2 = 1369 => 4p = 1876 => p = 469 = 7*67 (not prime).
        // Try t = 19 (t^2 = 361), s = 25 (3*s^2 = 1875) => 4p = 2236 => p = 559 = 13*43.
        // Try t = 5 (t^2 = 25), s = 31 (3*s^2 = 2883) => 4p = 2908 => p = 727 (prime! 727 is prime!).
        // Then N = p + 1 + t = 727 + 1 + 5 = 733 (prime! 733 is prime!).
        // Pick an a, b mod 727 with j != 0, 1728 (e.g. a = 1, b = 2 => 4 + 108 = 112 != 0, j != 0, 1728) and fake/supply N = 733:
        let c_tate_j0 = CurveParams {
            name: "forbidden-tate-isogenous-to-j0",
            p: BigUint::from(727u32),
            a: BigUint::from(1u32),
            b: BigUint::from(2u32),
            gx: BigUint::one(),
            gy: BigUint::one(),
            n: BigUint::from(733u32),
            h: 1,
        };
        let err = verify_ordinary_curve_params(&c_tate_j0, None).unwrap_err();
        assert!(err.contains("Tate"), "expected Tate rejection, got: {err}");
    }

    #[test]
    fn accepts_nist_p256_and_all_ordinary_bench_curves() {
        for (bits, curve) in bench_curves() {
            let cert = verify_ordinary_curve_params(&curve, Some(6))
                .unwrap_or_else(|e| panic!("bench-{bits}bit should be valid ordinary curve: {e}"));
            assert!(cert.delta_nonzero && cert.j_not_0_or_1728 && cert.prime_subgroup_order);
        }

        // Real 256-bit NIST P-256 (`secp256r1`) via arbitrary-precision CurveParams
        let p256 = CurveParams {
            name: "NIST-P256",
            p: BigUint::parse_bytes(
                b"ffffffff00000001000000000000000000000000ffffffffffffffffffffffff",
                16,
            )
            .unwrap(),
            a: BigUint::parse_bytes(
                b"ffffffff00000001000000000000000000000000fffffffffffffffffffffffc",
                16,
            )
            .unwrap(),
            b: BigUint::parse_bytes(
                b"5ac635d8aa3a93e7b3ebbd55769886bc651d06b0cc53b0f63bce3c3e27d2604b",
                16,
            )
            .unwrap(),
            gx: BigUint::parse_bytes(
                b"6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296",
                16,
            )
            .unwrap(),
            gy: BigUint::parse_bytes(
                b"4fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5",
                16,
            )
            .unwrap(),
            n: BigUint::parse_bytes(
                b"ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551",
                16,
            )
            .unwrap(),
            h: 1,
        };
        let cert256 =
            verify_ordinary_curve_params(&p256, Some(1_048_576)).expect("NIST P-256 must pass");
        assert!(cert256.delta_nonzero);
        assert!(cert256.j_not_0_or_1728);
        assert!(cert256.non_2_3_modpoly_isogenous_to_0_1728);
        assert!(cert256.non_tate_fp_isogenous_to_0_1728);
        assert!(cert256.high_embedding_degree);

        // Reject oversized factor base
        assert!(verify_ordinary_curve_params(&bench_curves()[3].1, Some(100)).is_err());
    }
}
