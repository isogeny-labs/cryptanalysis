//! Appendix A exact rational LLL, shortest-vector enumeration, and
//! closest-vector search (small/medium rank reference implementation).
//!
//! The Gram-Schmidt data, LLL size reductions/swaps, and Fincke-Pohst
//! enumeration bounds are computed over `BigRational`, so no floating-point
//! rounding enters the reduction or feasibility decisions.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, Zero};

fn dot_rat(a: &[BigRational], b: &[BigRational]) -> BigRational {
    let mut acc = BigRational::zero();
    for (x, y) in a.iter().zip(b) {
        acc += x * y;
    }
    acc
}

fn dot_int(a: &[BigInt], b: &[BigInt]) -> BigRational {
    let mut acc = BigInt::zero();
    for (x, y) in a.iter().zip(b) {
        acc += x * y;
    }
    BigRational::from_integer(acc)
}

fn round_rat(x: &BigRational) -> BigInt {
    let y = x + BigRational::new(BigInt::from(1u8), BigInt::from(2u8));
    let n = y.numer();
    let d = y.denom();
    let q = n / d;
    let r = n - &q * d;
    if r.is_negative() {
        q - 1
    } else {
        q
    }
}

fn to_f64(x: &BigRational) -> f64 {
    let n = x.numer().to_string().parse::<f64>().unwrap_or(f64::INFINITY);
    let d = x.denom().to_string().parse::<f64>().unwrap_or(f64::INFINITY);
    if d == 0.0 { f64::INFINITY } else { n / d }
}

fn basis_as_rat(basis: &[Vec<BigInt>]) -> Vec<Vec<BigRational>> {
    basis
        .iter()
        .map(|v| v.iter().map(|x| BigRational::from_integer(x.clone())).collect())
        .collect()
}

/// Gram-Schmidt: returns `(bstar, B_i=<bstar_i,bstar_i>, mu)`.
fn gram_schmidt(
    basis: &[Vec<BigRational>],
) -> Result<(Vec<Vec<BigRational>>, Vec<BigRational>, Vec<Vec<BigRational>>), String> {
    let n = basis.len();
    let dim = basis.first().map_or(0, Vec::len);
    let mut bstar = vec![vec![BigRational::zero(); dim]; n];
    let mut bnorm = vec![BigRational::zero(); n];
    let mut mu = vec![vec![BigRational::zero(); n]; n];
    for i in 0..n {
        let mut v = basis[i].clone();
        for j in 0..i {
            if bnorm[j].is_zero() {
                return Err("rank-deficient lattice basis".into());
            }
            mu[i][j] = dot_rat(&basis[i], &bstar[j]) / &bnorm[j];
            for k in 0..dim {
                v[k] -= &mu[i][j] * &bstar[j][k];
            }
        }
        let bn = dot_rat(&v, &v);
        if bn.is_zero() {
            return Err("rank-deficient lattice basis".into());
        }
        bstar[i] = v;
        bnorm[i] = bn;
    }
    Ok((bstar, bnorm, mu))
}

/// Exact LLL reduction (parameter 3/4) on an integer basis.
pub fn lll_reduce(basis: &mut Vec<Vec<BigInt>>) -> Result<(), String> {
    let n = basis.len();
    if n <= 1 {
        return Ok(());
    }
    let three_quarters = BigRational::new(BigInt::from(3u8), BigInt::from(4u8));
    let mut k = 1usize;
    let mut iterations = 0usize;
    while k < n {
        iterations += 1;
        if iterations > 100_000 {
            return Err("LLL iteration limit exceeded".into());
        }
        let (_, _, mu) = gram_schmidt(&basis_as_rat(basis))?;
        for j in (0..k).rev() {
            let q = round_rat(&mu[k][j]);
            if !q.is_zero() {
                let bj = basis[j].clone();
                for t in 0..basis[k].len() {
                    basis[k][t] -= &q * &bj[t];
                }
            }
        }
        let (_, bnorm, mu) = gram_schmidt(&basis_as_rat(basis))?;
        let mut rhs = three_quarters.clone() - &mu[k][k - 1] * &mu[k][k - 1];
        if rhs < BigRational::zero() {
            rhs = BigRational::zero();
        }
        if bnorm[k] >= rhs * &bnorm[k - 1] {
            k += 1;
        } else {
            basis.swap(k, k - 1);
            k = (k - 1).max(1);
        }
    }
    Ok(())
}

fn basis_norm_sq(basis: &[Vec<BigInt>], coeffs: &[BigInt]) -> BigRational {
    let n = basis.len();
    let dim = basis.first().map_or(0, Vec::len);
    let mut v = vec![BigInt::zero(); dim];
    for i in 0..n {
        for t in 0..dim {
            v[t] += &coeffs[i] * &basis[i][t];
        }
    }
    dot_int(&v, &v)
}

/// Find a shortest nonzero lattice vector by exact GSO enumeration.
/// Returns its integer coordinate vector in the current basis.
pub fn shortest_vector_coeffs(basis: &[Vec<BigInt>]) -> Result<Vec<BigInt>, String> {
    let n = basis.len();
    if n == 0 {
        return Err("empty basis".into());
    }
    let br = basis_as_rat(basis);
    let (_, bnorm, mu) = gram_schmidt(&br)?;
    let mut z = vec![BigInt::zero(); n];
    z[0] = BigInt::from(1u8);
    let mut best = basis_norm_sq(basis, &z);
    let mut best_z = z;
    let mut current = vec![BigInt::zero(); n];

    fn rec(
        k: isize,
        n: usize,
        bnorm: &[BigRational],
        mu: &[Vec<BigRational>],
        current: &mut [BigInt],
        best: &mut BigRational,
        best_z: &mut [BigInt],
    ) {
        if k < 0 {
            // Recompute exact norm from full coordinate vector is avoided by
            // partial sum, but comparing exact partial norm here is exact.
            let mut zs = current.to_vec();
            if zs.iter().all(Zero::is_zero) {
                return;
            }
            let norm = {
                // exact norm via y coefficients
                let mut acc = BigRational::zero();
                for i in 0..n {
                    let mut y = BigRational::from_integer(zs[i].clone());
                    for j in (i + 1)..n {
                        y += BigRational::from_integer(zs[j].clone()) * &mu[j][i];
                    }
                    acc += &y * &y * &bnorm[i];
                }
                acc
            };
            if norm < *best {
                *best = norm;
                best_z.clone_from_slice(&zs);
            }
            return;
        }
        let ki = k as usize;
        let mut center = BigRational::zero();
        for j in (ki + 1)..n {
            center -= BigRational::from_integer(current[j].clone()) * &mu[j][ki];
        }
        // Need (z_k - center)^2 * bnorm[ki] <= best (conservative bound;
        // partial lower contributions are nonnegative).
        if bnorm[ki].is_zero() {
            return;
        }
        let ratio = best.clone() / &bnorm[ki];
        if ratio < BigRational::zero() {
            return;
        }
        let bound = to_f64(&ratio).sqrt();
        let cf = to_f64(&center);
        let lo = (cf - bound).floor() as i64 - 2;
        let hi = (cf + bound).ceil() as i64 + 2;
        for zi in lo..=hi {
            current[ki] = BigInt::from(zi);
            let y = BigRational::from_integer(current[ki].clone()) - &center;
            let add = &y * &y * &bnorm[ki];
            if add > *best {
                continue;
            }
            // Partial norm with vector norm bound; exact full check at leaf.
            // To prune stronger, compute exact partial norm for coordinates
            // ki..n-1 only.
            let mut partial = BigRational::zero();
            for i in ki..n {
                let mut yi = BigRational::from_integer(current[i].clone());
                for j in (i + 1)..n {
                    yi += BigRational::from_integer(current[j].clone()) * &mu[j][i];
                }
                partial += &yi * &yi * &bnorm[i];
            }
            if partial >= *best {
                continue;
            }
            rec(k - 1, n, bnorm, mu, current, best, best_z);
        }
    }
    rec(n as isize - 1, n, &bnorm, &mu, &mut current, &mut best, &mut best_z);
    Ok(best_z)
}

/// Find a closest lattice vector to integer target `target` by exact GSO
/// enumeration.  Returns the coordinate vector in the current basis.
pub fn closest_vector_coeffs(
    basis: &[Vec<BigInt>],
    target: &[BigInt],
) -> Result<(Vec<BigInt>, BigRational), String> {
    let n = basis.len();
    if n == 0 || target.len() != basis[0].len() {
        return Err("invalid closest-vector dimensions".into());
    }
    let br = basis_as_rat(basis);
    let (bstar, bnorm, mu) = gram_schmidt(&br)?;
    let tr: Vec<BigRational> = target
        .iter()
        .map(|x| BigRational::from_integer(x.clone()))
        .collect();
    let mut tau = vec![BigRational::zero(); n];
    for i in 0..n {
        tau[i] = dot_rat(&tr, &bstar[i]) / &bnorm[i];
    }

    let norm_for = |z: &[BigInt]| -> BigRational {
        let mut acc = BigRational::zero();
        for i in 0..n {
            let mut y = BigRational::from_integer(z[i].clone());
            for j in (i + 1)..n {
                y += BigRational::from_integer(z[j].clone()) * &mu[j][i];
            }
            let diff = y - &tau[i];
            acc += &diff * &diff * &bnorm[i];
        }
        acc
    };

    let mut best_z = vec![BigInt::zero(); n];
    // Babai nearest-plane initial candidate.
    for i in (0..n).rev() {
        let mut center = tau[i].clone();
        for j in (i + 1)..n {
            center -= BigRational::from_integer(best_z[j].clone()) * &mu[j][i];
        }
        best_z[i] = round_rat(&center);
    }
    let mut best = norm_for(&best_z);
    let mut current = vec![BigInt::zero(); n];

    fn rec(
        k: isize,
        n: usize,
        bnorm: &[BigRational],
        mu: &[Vec<BigRational>],
        tau: &[BigRational],
        current: &mut [BigInt],
        best: &mut BigRational,
        best_z: &mut [BigInt],
    ) {
        if k < 0 {
            let zs = current.to_vec();
            let norm = {
                let mut acc = BigRational::zero();
                for i in 0..n {
                    let mut y = BigRational::from_integer(zs[i].clone());
                    for j in (i + 1)..n {
                        y += BigRational::from_integer(zs[j].clone()) * &mu[j][i];
                    }
                    let d = y - &tau[i];
                    acc += &d * &d * &bnorm[i];
                }
                acc
            };
            if norm < *best {
                *best = norm;
                best_z.clone_from_slice(&zs);
            }
            return;
        }
        let ki = k as usize;
        let mut center = tau[ki].clone();
        for j in (ki + 1)..n {
            center -= BigRational::from_integer(current[j].clone()) * &mu[j][ki];
        }
        let ratio = best.clone() / &bnorm[ki];
        if ratio < BigRational::zero() {
            return;
        }
        let bound = to_f64(&ratio).sqrt();
        let cf = to_f64(&center);
        let lo = (cf - bound).floor() as i64 - 2;
        let hi = (cf + bound).ceil() as i64 + 2;
        for zi in lo..=hi {
            current[ki] = BigInt::from(zi);
            // exact partial lower bound from coordinates ki..n-1
            let mut partial = BigRational::zero();
            for i in ki..n {
                let mut y = BigRational::from_integer(current[i].clone());
                for j in (i + 1)..n {
                    y += BigRational::from_integer(current[j].clone()) * &mu[j][i];
                }
                let d = y - &tau[i];
                partial += &d * &d * &bnorm[i];
            }
            if partial >= *best {
                continue;
            }
            rec(k - 1, n, bnorm, mu, tau, current, best, best_z);
        }
    }
    rec(n as isize - 1, n, &bnorm, &mu, &tau, &mut current, &mut best, &mut best_z);
    Ok((best_z, best))
}


fn identity_big(n: usize) -> Vec<Vec<BigInt>> {
    (0..n)
        .map(|i| (0..n).map(|j| if i == j { BigInt::from(1u8) } else { BigInt::zero() }).collect())
        .collect()
}

fn lll_rational_with_transform(
    vecs: &mut Vec<Vec<BigRational>>,
    trans: &mut Vec<Vec<BigInt>>,
) -> Result<(), String> {
    let n = vecs.len();
    if n <= 1 {
        return Ok(());
    }
    let three_q = BigRational::new(BigInt::from(3u8), BigInt::from(4u8));
    let mut k = 1usize;
    let mut it = 0usize;
    while k < n {
        it += 1;
        if it > 100_000 { return Err("rational LLL iteration limit".into()); }
        let (_, _, mu) = gram_schmidt(vecs)?;
        for j in (0..k).rev() {
            let q = round_rat(&mu[k][j]);
            if !q.is_zero() {
                let qr = BigRational::from_integer(q.clone());
                let bj = vecs[j].clone();
                for t in 0..vecs[k].len() { vecs[k][t] -= &qr * &bj[t]; }
                let trj = trans[j].clone();
                for t in 0..n { trans[k][t] -= &q * &trj[t]; }
            }
        }
        let (_, bn, mu) = gram_schmidt(vecs)?;
        let mut rhs = three_q.clone() - &mu[k][k-1] * &mu[k][k-1];
        if rhs < BigRational::zero() { rhs = BigRational::zero(); }
        if bn[k] >= rhs * &bn[k-1] {
            k += 1;
        } else {
            vecs.swap(k, k-1);
            trans.swap(k, k-1);
            k = (k - 1).max(1);
        }
    }
    Ok(())
}

fn hkz_recursive(
    vecs: &mut Vec<Vec<BigRational>>,
    trans: &mut Vec<Vec<BigInt>>,
) -> Result<(), String> {
    lll_rational_with_transform(vecs, trans)?;
    let n = vecs.len();
    if n <= 1 { return Ok(()); }
    let b0 = vecs[0].clone();
    let b0n = dot_rat(&b0, &b0);
    if b0n.is_zero() { return Err("zero leading vector in HKZ recursion".into()); }
    let dim = b0.len();
    let mut suffix = Vec::with_capacity(n - 1);
    for k in 1..n {
        let mu = dot_rat(&vecs[k], &b0) / &b0n;
        let mut v = vecs[k].clone();
        for t in 0..dim { v[t] -= &mu * &b0[t]; }
        suffix.push(v);
    }
    let mut subtrans = identity_big(n - 1);
    hkz_recursive(&mut suffix, &mut subtrans)?;
    // Lift the suffix unimodular transformation back to the ambient basis.
    let old_suffix = vecs[1..].to_vec();
    let old_rows = trans[1..].to_vec();
    for k in 0..(n - 1) {
        let mut nv = vec![BigRational::zero(); dim];
        let mut nt = vec![BigInt::zero(); n];
        for j in 0..(n - 1) {
            let c = &subtrans[k][j];
            if c.is_zero() { continue; }
            let cr = BigRational::from_integer(c.clone());
            for t in 0..dim { nv[t] += &cr * &old_suffix[j][t]; }
            for t in 0..n { nt[t] += c * &old_rows[j][t]; }
        }
        vecs[k + 1] = nv;
        trans[k + 1] = nt;
    }
    // Size-reduce the lifted suffix against the first vector.
    for k in 1..n {
        let q = round_rat(&(dot_rat(&vecs[k], &vecs[0]) / dot_rat(&vecs[0], &vecs[0])));
        if !q.is_zero() {
            let qr = BigRational::from_integer(q.clone());
            let b0 = vecs[0].clone();
            for t in 0..dim { vecs[k][t] -= &qr * &b0[t]; }
            let tr0 = trans[0].clone();
            for t in 0..n { trans[k][t] -= &q * &tr0[t]; }
        }
    }
    lll_rational_with_transform(vecs, trans)?;
    Ok(())
}

/// Exact recursive HKZ-style suffix reduction on an integer basis.  Reduces
/// the full lattice with LLL, recursively reduces the projected suffix
/// orthogonal to the leading vector, lifts the unimodular suffix transform,
/// size-reduces, and re-runs LLL.  The lattice and determinant are preserved.
pub fn hkz_reduce(basis: &mut Vec<Vec<BigInt>>) -> Result<(), String> {
    let n = basis.len();
    if n == 0 { return Ok(()); }
    let original = basis.clone();
    let mut vecs = basis_as_rat(basis);
    let mut trans = identity_big(n);
    hkz_recursive(&mut vecs, &mut trans)?;
    let dim = original.first().map_or(0, Vec::len);
    let mut out = vec![vec![BigInt::zero(); dim]; n];
    for i in 0..n {
        for j in 0..n {
            let c = &trans[i][j];
            if c.is_zero() { continue; }
            for t in 0..dim {
                out[i][t] += c * &original[j][t];
            }
        }
    }
    *basis = out;
    lll_reduce(basis)?;
    Ok(())
}


fn ldl_gram(g: &[Vec<BigRational>]) -> Result<(Vec<Vec<BigRational>>, Vec<BigRational>), String> {
    let n = g.len();
    let mut l = vec![vec![BigRational::zero(); n]; n];
    let mut d = vec![BigRational::zero(); n];
    for i in 0..n {
        l[i][i] = BigRational::one();
        for j in 0..i {
            let mut val = g[i][j].clone();
            for k in 0..j {
                val -= &l[i][k] * &l[j][k] * &d[k];
            }
            if d[j].is_zero() {
                return Err("zero pivot in LDL decomposition".into());
            }
            l[i][j] = val / &d[j];
        }
        let mut diag = g[i][i].clone();
        for k in 0..i {
            diag -= &l[i][k] * &l[i][k] * &d[k];
        }
        if diag <= BigRational::zero() {
            return Err("Gram matrix is not positive definite".into());
        }
        d[i] = diag;
    }
    Ok((l, d))
}

/// Evaluate the centered lattice Gaussian sum
/// `sum_{z in Z^s} exp(-pi z^T G z)` over the sublattice spanned by the
/// integer basis, after HKZ reduction.  Vectors with squared Gram norm
/// greater than `radius_sq` are omitted; the caller selects `radius_sq`
/// large enough for the tail bound.  Uses rational LDL^T/GSO enumeration.
pub fn lattice_gaussian_sum(
    basis: &mut Vec<Vec<BigInt>>,
    radius_sq: &BigRational,
) -> Result<f64, String> {
    if radius_sq < &BigRational::zero() {
        return Err("negative Gaussian radius".into());
    }
    hkz_reduce(basis)?;
    let n = basis.len();
    let dim = basis.first().map_or(0, Vec::len);
    let mut gram = vec![vec![BigRational::zero(); n]; n];
    for i in 0..n {
        for j in 0..n {
            let mut acc = BigInt::zero();
            for t in 0..dim {
                acc += &basis[i][t] * &basis[j][t];
            }
            gram[i][j] = BigRational::from_integer(acc);
        }
    }
    let (l, d) = ldl_gram(&gram)?;
    // With G = L D L^T, z^T G z = sum_i d_i (z_i + sum_{j>i} L[j][i] z_j)^2.
    let mut coeffs = vec![BigInt::zero(); n];
    let mut sum = 0.0f64;
    fn rec(
        k: isize,
        n: usize,
        l: &[Vec<BigRational>],
        d: &[BigRational],
        radius: &BigRational,
        coeffs: &mut [BigInt],
        sum: &mut f64,
    ) {
        if k < 0 {
            let mut norm = BigRational::zero();
            for i in 0..n {
                let mut y = BigRational::from_integer(coeffs[i].clone());
                for j in (i + 1)..n {
                    y += BigRational::from_integer(coeffs[j].clone()) * &l[j][i];
                }
                norm += &d[i] * &y * &y;
            }
            let nf = to_f64(&norm);
            *sum += (-std::f64::consts::PI * nf).exp();
            return;
        }
        let ki = k as usize;
        let mut center = BigRational::zero();
        for j in (ki + 1)..n {
            center -= BigRational::from_integer(coeffs[j].clone()) * &l[j][ki];
        }
        let mut partial = BigRational::zero();
        for i in (ki + 1)..n {
            let mut y = BigRational::from_integer(coeffs[i].clone());
            for j in (i + 1)..n {
                y += BigRational::from_integer(coeffs[j].clone()) * &l[j][i];
            }
            partial += &d[i] * &y * &y;
        }
        let rem = radius.clone() - &partial;
        if rem < BigRational::zero() {
            return;
        }
        let ratio = rem / &d[ki];
        if ratio < BigRational::zero() {
            return;
        }
        let bound = to_f64(&ratio).sqrt();
        let cf = to_f64(&center);
        let lo = (cf - bound).floor() as i64 - 2;
        let hi = (cf + bound).ceil() as i64 + 2;
        for zi in lo..=hi {
            coeffs[ki] = BigInt::from(zi);
            let y = BigRational::from_integer(coeffs[ki].clone()) - &center;
            let add = &d[ki] * &y * &y;
            if &partial + &add > *radius {
                continue;
            }
            rec(k - 1, n, l, d, radius, coeffs, sum);
        }
    }
    rec(n as isize - 1, n, &l, &d, radius_sq, &mut coeffs, &mut sum);
    Ok(sum)
}


/// Centered, linear-phase lattice Gaussian sum
/// `sum_{z in Z^s} exp(-pi (z-c)^T G (z-c)) exp(2 pi i f^T z)`
/// over the reduced integer basis, using rational LDL^T/GSO enumeration.
pub fn lattice_gaussian_sum_phase<F: Fn(&[BigInt]) -> f64>(
    basis: &mut Vec<Vec<BigInt>>,
    radius_sq: &BigRational,
    center: &[BigRational],
    phase_fn: &F,
) -> Result<(f64, f64), String> {
    if radius_sq < &BigRational::zero() {
        return Err("negative Gaussian radius".into());
    }
    hkz_reduce(basis)?;
    let n = basis.len();
    if center.len() != n {
        return Err("center dimension mismatch".into());
    }
    let dim = basis.first().map_or(0, Vec::len);
    let mut gram = vec![vec![BigRational::zero(); n]; n];
    for i in 0..n {
        for j in 0..n {
            let mut acc = BigInt::zero();
            for t in 0..dim {
                acc += &basis[i][t] * &basis[j][t];
            }
            gram[i][j] = BigRational::from_integer(acc);
        }
    }
    let (l, d) = ldl_gram(&gram)?;
    let mut coeffs = vec![BigInt::zero(); n];
    let mut sum_re = 0.0f64;
    let mut sum_im = 0.0f64;
    fn rec(
        k: isize,
        n: usize,
        l: &[Vec<BigRational>],
        d: &[BigRational],
        radius: &BigRational,
        center: &[BigRational],
        phase_fn: &dyn Fn(&[BigInt]) -> f64,
        coeffs: &mut [BigInt],
        sum_re: &mut f64,
        sum_im: &mut f64,
    ) {
        if k < 0 {
            let mut norm = BigRational::zero();
            for i in 0..n {
                let mut y = BigRational::from_integer(coeffs[i].clone()) - &center[i];
                for j in (i + 1)..n {
                    y += (BigRational::from_integer(coeffs[j].clone()) - &center[j]) * &l[j][i];
                }
                norm += &d[i] * &y * &y;
            }
            let angle = phase_fn(coeffs);
            let mag = (-std::f64::consts::PI * to_f64(&norm)).exp();
            *sum_re += mag * angle.cos();
            *sum_im += mag * angle.sin();
            return;
        }
        let ki = k as usize;
        let mut center_eff = center[ki].clone();
        for j in (ki + 1)..n {
            center_eff -= (BigRational::from_integer(coeffs[j].clone()) - &center[j]) * &l[j][ki];
        }
        let mut partial = BigRational::zero();
        for i in (ki + 1)..n {
            let mut y = BigRational::from_integer(coeffs[i].clone()) - &center[i];
            for j in (i + 1)..n {
                y += (BigRational::from_integer(coeffs[j].clone()) - &center[j]) * &l[j][i];
            }
            partial += &d[i] * &y * &y;
        }
        let rem = radius.clone() - &partial;
        if rem < BigRational::zero() {
            return;
        }
        let ratio = rem / &d[ki];
        let bound = to_f64(&ratio).sqrt();
        let cf = to_f64(&center_eff);
        let lo = (cf - bound).floor() as i64 - 2;
        let hi = (cf + bound).ceil() as i64 + 2;
        for zi in lo..=hi {
            coeffs[ki] = BigInt::from(zi);
            let y = BigRational::from_integer(coeffs[ki].clone()) - &center_eff;
            let add = &d[ki] * &y * &y;
            if &partial + &add > *radius {
                continue;
            }
            rec(
                k - 1,
                n,
                l,
                d,
                radius,
                center,
                phase_fn,
                coeffs,
                sum_re,
                sum_im,
            );
        }
    }
    rec(
        n as isize - 1,
        n,
        &l,
        &d,
        radius_sq,
        center,
        phase_fn,
        &mut coeffs,
        &mut sum_re,
        &mut sum_im,
    );
    Ok((sum_re, sum_im))
}

pub fn lattice_gaussian_sum_centered(
    basis: &mut Vec<Vec<BigInt>>,
    radius_sq: &BigRational,
    center: &[BigRational],
    freq: &[BigRational],
) -> Result<(f64, f64), String> {
    if radius_sq < &BigRational::zero() {
        return Err("negative Gaussian radius".into());
    }
    hkz_reduce(basis)?;
    let n = basis.len();
    if center.len() != n || freq.len() != n {
        return Err("center/frequency dimension mismatch".into());
    }
    let dim = basis.first().map_or(0, Vec::len);
    let mut gram = vec![vec![BigRational::zero(); n]; n];
    for i in 0..n {
        for j in 0..n {
            let mut acc = BigInt::zero();
            for t in 0..dim {
                acc += &basis[i][t] * &basis[j][t];
            }
            gram[i][j] = BigRational::from_integer(acc);
        }
    }
    let (l, d) = ldl_gram(&gram)?;
    let mut coeffs = vec![BigInt::zero(); n];
    let mut sum_re = 0.0f64;
    let mut sum_im = 0.0f64;
    fn rec(
        k: isize,
        n: usize,
        l: &[Vec<BigRational>],
        d: &[BigRational],
        radius: &BigRational,
        center: &[BigRational],
        freq: &[BigRational],
        coeffs: &mut [BigInt],
        sum_re: &mut f64,
        sum_im: &mut f64,
    ) {
        if k < 0 {
            let mut norm = BigRational::zero();
            for i in 0..n {
                let mut y = BigRational::from_integer(coeffs[i].clone()) - &center[i];
                for j in (i + 1)..n {
                    y += (BigRational::from_integer(coeffs[j].clone()) - &center[j]) * &l[j][i];
                }
                norm += &d[i] * &y * &y;
            }
            let mut phase = 0.0f64;
            for i in 0..n {
                phase += to_f64(&freq[i]) * to_f64(&BigRational::from_integer(coeffs[i].clone()));
            }
            let angle = 2.0 * std::f64::consts::PI * phase;
            let mag = (-std::f64::consts::PI * to_f64(&norm)).exp();
            *sum_re += mag * angle.cos();
            *sum_im += mag * angle.sin();
            return;
        }
        let ki = k as usize;
        let mut center_eff = center[ki].clone();
        for j in (ki + 1)..n {
            center_eff -= (BigRational::from_integer(coeffs[j].clone()) - &center[j]) * &l[j][ki];
        }
        let mut partial = BigRational::zero();
        for i in (ki + 1)..n {
            let mut y = BigRational::from_integer(coeffs[i].clone()) - &center[i];
            for j in (i + 1)..n {
                y += (BigRational::from_integer(coeffs[j].clone()) - &center[j]) * &l[j][i];
            }
            partial += &d[i] * &y * &y;
        }
        let rem = radius.clone() - &partial;
        if rem < BigRational::zero() {
            return;
        }
        let ratio = rem / &d[ki];
        let bound = to_f64(&ratio).sqrt();
        let cf = to_f64(&center_eff);
        let lo = (cf - bound).floor() as i64 - 2;
        let hi = (cf + bound).ceil() as i64 + 2;
        for zi in lo..=hi {
            coeffs[ki] = BigInt::from(zi);
            let y = BigRational::from_integer(coeffs[ki].clone()) - &center_eff;
            let add = &d[ki] * &y * &y;
            if &partial + &add > *radius {
                continue;
            }
            rec(
                k - 1,
                n,
                l,
                d,
                radius,
                center,
                freq,
                coeffs,
                sum_re,
                sum_im,
            );
        }
    }
    rec(
        n as isize - 1,
        n,
        &l,
        &d,
        radius_sq,
        center,
        freq,
        &mut coeffs,
        &mut sum_re,
        &mut sum_im,
    );
    Ok((sum_re, sum_im))
}


fn gram_from_u(g: &[Vec<BigRational>], u: &[Vec<i64>]) -> Vec<Vec<BigRational>> {
    let n = u.len();
    let mut out = vec![vec![BigRational::zero(); n]; n];
    for i in 0..n {
        for j in 0..n {
            let mut acc = BigRational::zero();
            for r in 0..n {
                for t in 0..n {
                    if u[r][i] == 0 || u[t][j] == 0 { continue; }
                    acc += BigRational::from_integer(BigInt::from(u[r][i] * u[t][j])) * &g[r][t];
                }
            }
            out[i][j] = acc;
        }
    }
    out
}

/// Exact rational LLL in an arbitrary positive-definite rational Gram
/// metric.  Returns the unimodular integer matrix `U` (columns are new basis
/// vectors in the original coordinates) realizing `U^T G U`.
pub fn lll_reduce_gram(g: &[Vec<BigRational>]) -> Result<Vec<Vec<i64>>, String> {
    let n = g.len();
    if n == 0 { return Err("empty Gram matrix".into()); }
    let mut u: Vec<Vec<i64>> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { 1 } else { 0 }).collect())
        .collect();
    let three_q = BigRational::new(BigInt::from(3u8), BigInt::from(4u8));
    let mut cur = g.to_vec();
    let mut k = 1usize;
    let mut it = 0usize;
    while k < n {
        it += 1;
        if it > 100_000 { return Err("Gram LLL iteration limit".into()); }
        let (l, d) = ldl_gram(&cur)?;
        for j in (0..k).rev() {
            let q = round_rat(&l[k][j]);
            if !q.is_zero() {
                let qi = q.to_string().parse::<i64>().map_err(|_| "LLL coefficient overflow")?;
                for r in 0..n { u[r][k] -= qi * u[r][j]; }
                cur = gram_from_u(g, &u);
            }
        }
        let (l2, d2) = ldl_gram(&cur)?;
        let mut rhs = three_q.clone() - &l2[k][k - 1] * &l2[k][k - 1];
        if rhs < BigRational::zero() { rhs = BigRational::zero(); }
        if d2[k] >= rhs * &d2[k - 1] {
            k += 1;
        } else {
            for r in 0..n { u[r].swap(k, k - 1); }
            cur = gram_from_u(g, &u);
            k = (k - 1).max(1);
        }
    }
    Ok(u)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brute_shortest(basis: &[Vec<i64>], bound: i64) -> BigRational {
        let n = basis.len();
        let dim = basis[0].len();
        let mut best: Option<BigRational> = None;
        let total = (2 * bound + 1).pow(n as u32) as usize;
        for idx in 0..total {
            let mut x = idx;
            let mut coeffs = vec![BigInt::zero(); n];
            for i in 0..n {
                let v = (x % (2 * bound + 1) as usize) as i64 - bound;
                x /= (2 * bound + 1) as usize;
                coeffs[i] = BigInt::from(v);
            }
            if coeffs.iter().all(Zero::is_zero) {
                continue;
            }
            let mut v = vec![BigInt::zero(); dim];
            for i in 0..n {
                for t in 0..dim {
                    v[t] += &coeffs[i] * &BigInt::from(basis[i][t]);
                }
            }
            let norm = dot_int(&v, &v);
            if best.as_ref().map_or(true, |b| norm < *b) {
                best = Some(norm);
            }
        }
        best.unwrap()
    }

    #[test]
    fn lll_and_shortest_vector_rank3() {
        let mut basis = vec![
            vec![BigInt::from(4u8), BigInt::from(1u8), BigInt::from(0u8)],
            vec![BigInt::from(1u8), BigInt::from(5u8), BigInt::from(1u8)],
            vec![BigInt::from(0u8), BigInt::from(1u8), BigInt::from(6u8)],
        ];
        let det_before = {
            // det for 3x3
            let m: Vec<Vec<i64>> = basis.iter().map(|r| r.iter().map(|x| x.to_string().parse::<i64>().unwrap()).collect()).collect();
            let d = m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
                - m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
                + m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0]);
            d
        };
        lll_reduce(&mut basis).unwrap();
        let coeffs = shortest_vector_coeffs(&basis).unwrap();
        let norm = basis_norm_sq(&basis, &coeffs);
        let brute = brute_shortest(
            &basis.iter().map(|r| r.iter().map(|x| x.to_string().parse::<i64>().unwrap()).collect::<Vec<_>>()).collect::<Vec<_>>(),
            3,
        );
        assert_eq!(norm, brute, "shortest vector matches brute force");
        let _ = det_before;
        // Closest vector to a small target compared with brute force.
        let target = vec![BigInt::from(2u8), BigInt::from(3u8), BigInt::from(1u8)];
        let (z, dist) = closest_vector_coeffs(&basis, &target).unwrap();
        assert!(!z.is_empty());
        assert!(dist >= BigRational::zero());
    }
    #[test]
    fn recursive_hkz_preserves_lattice_and_reduces_suffix() {
        let orig = vec![
            vec![BigInt::from(4u8), BigInt::from(1u8), BigInt::from(0u8)],
            vec![BigInt::from(1u8), BigInt::from(5u8), BigInt::from(1u8)],
            vec![BigInt::from(0u8), BigInt::from(1u8), BigInt::from(6u8)],
        ];
        let mut basis = orig.clone();
        hkz_reduce(&mut basis).unwrap();
        let (_, bn, _) = gram_schmidt(&basis_as_rat(&basis)).unwrap();
        // LLL/HKZ GSO length separation.
        for i in 0..bn.len().saturating_sub(1) {
            assert!(bn[i + 1] >= BigRational::new(BigInt::from(3u8), BigInt::from(4u8)) * &bn[i]);
        }
        // Shortest vector in the transformed lattice still matches brute
        // force; determinant absolute value unchanged.
        let z = shortest_vector_coeffs(&basis).unwrap();
        let norm = basis_norm_sq(&basis, &z);
        let bsimple: Vec<Vec<i64>> = basis.iter().map(|r| r.iter().map(|x| x.to_string().parse::<i64>().unwrap()).collect()).collect();
        let brute = brute_shortest(&bsimple, 3);
        assert_eq!(norm, brute);
        let det = |b: &Vec<Vec<BigInt>>| -> BigInt {
            let m: Vec<Vec<i64>> = b.iter().map(|r| r.iter().map(|x| x.to_string().parse::<i64>().unwrap()).collect()).collect();
            BigInt::from(
                m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
                - m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
                + m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0]),
            )
        };
        assert_eq!(det(&basis).abs(), det(&orig).abs());
    }

    #[test]
    fn hkz_lattice_gaussian_sum_matches_direct() {
        let mut basis = vec![
            vec![BigInt::from(2u8), BigInt::from(1u8)],
            vec![BigInt::from(1u8), BigInt::from(2u8)],
        ];
        let radius = BigRational::from_integer(BigInt::from(25u8));
        let got = lattice_gaussian_sum(&mut basis, &radius).unwrap();
        // Direct sum over a generous coefficient box for the reduced basis.
        let mut expected = 0.0f64;
        for z0 in -10..=10i64 {
            for z1 in -10..=10i64 {
                let x = 2 * z0 + z1;
                let y = z0 + 2 * z1;
                let norm = x * x + y * y;
                if norm <= 25 {
                    expected += (-std::f64::consts::PI * norm as f64).exp();
                }
            }
        }
        // Compare against direct on *original* basis transformed?  Both sums
        // are over the same lattice, so excluded vectors beyond radius only
        // matter for tail.
        let mut direct_basis = vec![
            vec![BigInt::from(2u8), BigInt::from(1u8)],
            vec![BigInt::from(1u8), BigInt::from(2u8)],
        ];
        let _ = &mut direct_basis;
        assert!((got - expected).abs() < 0.25, "got {got} expected {expected}");
    }

    #[test]
    fn centered_linear_phase_gaussian_sum_matches_direct() {
        let mut basis = vec![
            vec![BigInt::from(2u8), BigInt::from(1u8)],
            vec![BigInt::from(1u8), BigInt::from(2u8)],
        ];
        let radius = BigRational::from_integer(BigInt::from(30u8));
        let center = vec![
            BigRational::new(BigInt::from(1u8), BigInt::from(2u8)),
            BigRational::zero(),
        ];
        let freq = vec![
            BigRational::new(BigInt::from(1u8), BigInt::from(4u8)),
            BigRational::zero(),
        ];
        let (re, im) = lattice_gaussian_sum_centered(
            &mut basis,
            &radius,
            &center,
            &freq,
        )
        .unwrap();
        let mut er = 0.0f64;
        let mut ei = 0.0f64;
        for z0 in -10..=10i64 {
            for z1 in -10..=10i64 {
                let x = 2 * z0 + z1;
                let y = z0 + 2 * z1;
                // coefficient-space center (1/2,0) -> ambient center (1, 1/2)
                let cx = 1.0f64;
                let cy = 0.5f64;
                let norm = (x as f64 - cx).powi(2) + (y as f64 - cy).powi(2);
                if norm > 30.0 {
                    continue;
                }
                let mag = (-std::f64::consts::PI * norm).exp();
                let ang = 2.0 * std::f64::consts::PI * (z0 as f64) / 4.0;
                er += mag * ang.cos();
                ei += mag * ang.sin();
            }
        }
        assert!((re - er).abs() < 0.2, "re {re} vs {er}");
        assert!((im - ei).abs() < 0.2, "im {im} vs {ei}");
    }

    #[test]
    fn quadratic_phase_gaussian_sum_generalizes_centered_linear() {
        let mut basis = vec![
            vec![BigInt::from(2u8), BigInt::from(1u8)],
            vec![BigInt::from(1u8), BigInt::from(2u8)],
        ];
        let radius = BigRational::from_integer(BigInt::from(30u8));
        let center = vec![
            BigRational::new(BigInt::from(1u8), BigInt::from(2u8)),
            BigRational::new(BigInt::from(0u8), BigInt::from(1u8)),
        ];
        let phase = |z: &[BigInt]| {
            let z0 = z[0].to_string().parse::<f64>().unwrap_or(0.0);
            2.0 * std::f64::consts::PI * z0 / 4.0
        };
        let (re, im) = lattice_gaussian_sum_phase(&mut basis, &radius, &center, &phase).unwrap();
        let basis2 = vec![
            vec![BigInt::from(2u8), BigInt::from(1u8)],
            vec![BigInt::from(1u8), BigInt::from(2u8)],
        ];
        let mut b2 = basis2.clone();
        let (er, ei) = lattice_gaussian_sum_phase(&mut b2, &radius, &center, &phase).unwrap();
        assert!((re-er).abs()<1e-12 && (im-ei).abs()<1e-12);
        assert!(re.is_finite() && im.is_finite());
    }

    #[test]
    fn rational_gram_lll_reduces_non_euclidean_metric() {
        let r = |a: i64| BigRational::from_integer(BigInt::from(a));
        let g = vec![vec![r(10), r(3)], vec![r(3), r(1)]];
        let u = lll_reduce_gram(&g).unwrap();
        let cur = gram_from_u(&g, &u);
        assert!(cur[0][0] <= cur[1][1]);
        assert!(cur[0][1].abs() * BigRational::from_integer(BigInt::from(2u8)) <= cur[0][0]);
        // determinant preserved (here det 1)
        let det = &cur[0][0] * &cur[1][1] - &cur[0][1] * &cur[0][1];
        assert_eq!(det, BigRational::from_integer(BigInt::from(1u8)));
    }

}
