//! Counted prime-field arithmetic, strictly ordinary non-special curve validation,
//! `O(log p)` cubic Frobenius reduction `r^p mod f(r)`, and exact `Z/nZ` RREF linear solver.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpMetrics {
    pub fmul: u64,
    pub fsqr: u64,
    pub finv: u64,
    pub fadd: u64,
}

impl OpMetrics {
    #[inline]
    pub fn fpm(&self) -> u64 {
        self.fmul + self.fsqr + 10 * self.finv
    }

    pub fn merge(&mut self, other: &OpMetrics) {
        self.fmul += other.fmul;
        self.fsqr += other.fsqr;
        self.finv += other.finv;
        self.fadd += other.fadd;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Fp {
    pub p: u64,
}

impl Fp {
    pub const fn new(p: u64) -> Self {
        Self { p }
    }

    #[inline]
    pub fn norm(&self, x: i128) -> u64 {
        let m = self.p as i128;
        let r = x % m;
        if r < 0 {
            (r + m) as u64
        } else {
            r as u64
        }
    }

    #[inline]
    pub fn add(&self, a: u64, b: u64, m: &mut OpMetrics) -> u64 {
        m.fadd += 1;
        let s = a + b;
        if s >= self.p {
            s - self.p
        } else {
            s
        }
    }

    #[inline]
    pub fn sub(&self, a: u64, b: u64, m: &mut OpMetrics) -> u64 {
        m.fadd += 1;
        if a >= b {
            a - b
        } else {
            self.p - (b - a)
        }
    }

    #[inline]
    pub fn neg(&self, a: u64, m: &mut OpMetrics) -> u64 {
        m.fadd += 1;
        if a == 0 {
            0
        } else {
            self.p - a
        }
    }

    #[inline]
    pub fn mul(&self, a: u64, b: u64, m: &mut OpMetrics) -> u64 {
        m.fmul += 1;
        ((a as u128 * b as u128) % (self.p as u128)) as u64
    }

    #[inline]
    pub fn sqr(&self, a: u64, m: &mut OpMetrics) -> u64 {
        m.fsqr += 1;
        ((a as u128 * a as u128) % (self.p as u128)) as u64
    }

    pub fn pow(&self, mut base: u64, mut exp: u64, m: &mut OpMetrics) -> u64 {
        let mut acc = 1u64;
        base %= self.p;
        while exp > 0 {
            if (exp & 1) == 1 {
                acc = self.mul(acc, base, m);
            }
            exp >>= 1;
            if exp > 0 {
                base = self.sqr(base, m);
            }
        }
        acc
    }

    pub fn inv(&self, a: u64, m: &mut OpMetrics) -> Option<u64> {
        let a = a % self.p;
        if a == 0 {
            return None;
        }
        m.finv += 1;
        // Extended Euclidean Algorithm (0 recursive mul charges; 1 finv = 10 FPM)
        let mut t: i128 = 0;
        let mut new_t: i128 = 1;
        let mut r: i128 = self.p as i128;
        let mut new_r: i128 = a as i128;
        while new_r != 0 {
            let q = r / new_r;
            let tmp_t = t - q * new_t;
            t = new_t;
            new_t = tmp_t;
            let tmp_r = r - q * new_r;
            r = new_r;
            new_r = tmp_r;
        }
        if r != 1 {
            return None;
        }
        if t < 0 {
            t += self.p as i128;
        }
        Some(t as u64)
    }

    /// Returns `0` if `a == 0`, `+1` if quadratic residue, `-1` if non-residue.
    pub fn legendre(&self, a: u64, m: &mut OpMetrics) -> i8 {
        let a = a % self.p;
        if a == 0 {
            return 0;
        }
        let e = self.pow(a, (self.p - 1) / 2, m);
        if e == 1 {
            1
        } else {
            -1
        }
    }

    /// Square root in `F_p` (fast `(p+1)/4` when `p == 3 mod 4`, Tonelli–Shanks otherwise).
    pub fn sqrt(&self, a: u64, m: &mut OpMetrics) -> Option<u64> {
        let a = a % self.p;
        if a == 0 {
            return Some(0);
        }
        if self.legendre(a, m) != 1 {
            return None;
        }
        if (self.p & 3) == 3 {
            return Some(self.pow(a, (self.p + 1) / 4, m));
        }
        let mut q = self.p - 1;
        let mut s = 0u32;
        while (q & 1) == 0 {
            q >>= 1;
            s += 1;
        }
        let mut z = 2u64;
        while self.legendre(z, m) != -1 {
            z += 1;
        }
        let mut c = self.pow(z, q, m);
        let mut r = self.pow(a, (q + 1) / 2, m);
        let mut t = self.pow(a, q, m);
        let mut m_exp = s;
        while t != 1 {
            let mut i = 1u32;
            let mut tt = self.sqr(t, m);
            while tt != 1 {
                tt = self.sqr(tt, m);
                i += 1;
            }
            let b = self.pow(c, 1u64 << (m_exp - i - 1), m);
            r = self.mul(r, b, m);
            c = self.sqr(b, m);
            t = self.mul(t, c, m);
            m_exp = i;
        }
        Some(r)
    }
}

pub fn is_prime_u64(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n % 2 == 0 {
        return n == 2;
    }
    if n % 3 == 0 {
        return n == 3;
    }
    let mut d = 5u64;
    while d.saturating_mul(d) <= n {
        if n % d == 0 || n % (d + 2) == 0 {
            return false;
        }
        d += 6;
    }
    true
}

pub fn is_perfect_square_i128(k: i128) -> bool {
    if k < 0 {
        return false;
    }
    let u = k as u128;
    let mut x = (u as f64).sqrt() as u128;
    while (x + 1) * (x + 1) <= u {
        x += 1;
    }
    while x * x > u {
        x -= 1;
    }
    x * x == u
}

pub type EcPoint = Option<(u64, u64)>;

#[derive(Clone, Debug)]
pub struct OrdinaryCurve {
    pub fp: Fp,
    pub a: u64,
    pub b: u64,
    pub n: u64,
    pub j: u64,
    pub trace: i64,
    pub gen: (u64, u64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CurveGuardError {
    NonPrimeField(u64),
    NonPrimeOrder(u64),
    SingularDiscriminant,
    ExcludedJZero,
    ExcludedJ1728,
    Supersingular,
    Anomalous,
    IsogenousToJ1728,
    IsogenousToJZero,
    LowMovEmbeddingDegree(u64),
    PointCountMismatch { expected: u64, actual: u64 },
    GeneratorInvalid,
}

impl OrdinaryCurve {
    /// Constructs and programmatically certifies a strictly ordinary non-special prime-order
    /// elliptic curve `E/F_p : y^2 = x^3 + a x + b` (`j != 0, 1728`, non-isogenous to `j in {0, 1728}`,
    /// non-supersingular, non-anomalous, high MOV embedding degree, verified point count).
    pub fn new_certified(
        p: u64,
        a_signed: i64,
        b_signed: i64,
        n: u64,
        gen: (u64, u64),
        verify_exact_point_count: bool,
    ) -> Result<Self, CurveGuardError> {
        if !is_prime_u64(p) || p <= 5 {
            return Err(CurveGuardError::NonPrimeField(p));
        }
        if !is_prime_u64(n) || (n & 1) == 0 {
            return Err(CurveGuardError::NonPrimeOrder(n));
        }
        let fp = Fp::new(p);
        let mut m = OpMetrics::default();
        let a = fp.norm(a_signed as i128);
        let b = fp.norm(b_signed as i128);

        let a2 = fp.sqr(a, &mut m);
        let a3 = fp.mul(a2, a, &mut m);
        let four_a3 = fp.mul(4 % p, a3, &mut m);
        let b2 = fp.sqr(b, &mut m);
        let t27_b2 = fp.mul(27 % p, b2, &mut m);
        let denom = fp.add(four_a3, t27_b2, &mut m);
        if denom == 0 {
            return Err(CurveGuardError::SingularDiscriminant);
        }
        let inv_den = fp.inv(denom, &mut m).ok_or(CurveGuardError::SingularDiscriminant)?;
        let c1728 = 1728 % p;
        let j = fp.mul(c1728, fp.mul(four_a3, inv_den, &mut m), &mut m);
        if j == 0 {
            return Err(CurveGuardError::ExcludedJZero);
        }
        if j == c1728 {
            return Err(CurveGuardError::ExcludedJ1728);
        }

        let trace = (p as i128 + 1 - n as i128) as i64;
        if (trace as i128).rem_euclid(p as i128) == 0 {
            return Err(CurveGuardError::Supersingular);
        }
        if n == p {
            return Err(CurveGuardError::Anomalous);
        }

        // Tate's Isogeny Theorem guard against F_p-isogeny to j = 1728 (Q(i)) or j = 0 (Q(sqrt(-3))):
        let d_abs = 4 * (p as i128) - (trace as i128) * (trace as i128);
        if d_abs <= 0 || is_perfect_square_i128(d_abs) {
            return Err(CurveGuardError::IsogenousToJ1728);
        }
        if d_abs % 3 == 0 && is_perfect_square_i128(d_abs / 3) {
            return Err(CurveGuardError::IsogenousToJZero);
        }

        // High MOV embedding degree check
        let k_cap = (n - 1).min(24);
        let fp_mod_n = Fp::new(n);
        let mut m_n = OpMetrics::default();
        for k in 1..=k_cap {
            if fp_mod_n.pow(p % n, k, &mut m_n) == 1 {
                return Err(CurveGuardError::LowMovEmbeddingDegree(k));
            }
        }

        if verify_exact_point_count {
            // Addition-only Legendre scan O(p) (strictly zero non-IC point-counting algorithms)
            let mut cnt = 1u64;
            for x in 0..p {
                let rhs = fp.add(fp.add(fp.mul(fp.sqr(x, &mut m), x, &mut m), fp.mul(a, x, &mut m), &mut m), b, &mut m);
                if rhs == 0 {
                    cnt += 1;
                } else if fp.legendre(rhs, &mut m) == 1 {
                    cnt += 2;
                }
            }
            if cnt != n {
                return Err(CurveGuardError::PointCountMismatch {
                    expected: n,
                    actual: cnt,
                });
            }
        }

        let curve = Self {
            fp,
            a,
            b,
            n,
            j,
            trace,
            gen,
        };
        if !curve.is_on_curve(Some(gen)) || curve.ec_mul(n, Some(gen), &mut m).is_some() {
            return Err(CurveGuardError::GeneratorInvalid);
        }
        Ok(curve)
    }

    /// Deterministically discovers the first strictly ordinary non-special prime-order curve
    /// `y^2 = x^3 - 3 x + b` over `F_p`.
    pub fn find_first_ordinary_a_neg3(p: u64) -> Self {
        assert!(is_prime_u64(p) && p > 5);
        let fp = Fp::new(p);
        let a = fp.norm(-3);
        let mut m = OpMetrics::default();
        for b in 1..p {
            let mut cnt = 1u64;
            let mut first_pt: Option<(u64, u64)> = None;
            for x in 0..p {
                let rhs = fp.add(
                    fp.add(fp.mul(fp.sqr(x, &mut m), x, &mut m), fp.mul(a, x, &mut m), &mut m),
                    b,
                    &mut m,
                );
                if rhs == 0 {
                    cnt += 1;
                } else if fp.legendre(rhs, &mut m) == 1 {
                    cnt += 2;
                    if first_pt.is_none() {
                        if let Some(y) = fp.sqrt(rhs, &mut m) {
                            first_pt = Some((x, y));
                        }
                    }
                }
            }
            if let Some(g) = first_pt {
                if let Ok(c) = Self::new_certified(p, -3, b as i64, cnt, g, false) {
                    return c;
                }
            }
        }
        panic!("No certified ordinary prime-order curve found for p={p}");
    }

    #[inline]
    pub fn eval_f(&self, x: u64, m: &mut OpMetrics) -> u64 {
        let x2 = self.fp.sqr(x, m);
        let x3 = self.fp.mul(x2, x, m);
        let ax = self.fp.mul(self.a, x, m);
        self.fp.add(self.fp.add(x3, ax, m), self.b, m)
    }

    pub fn is_on_curve(&self, pt: EcPoint) -> bool {
        match pt {
            None => true,
            Some((x, y)) => {
                let mut m = OpMetrics::default();
                x < self.fp.p && y < self.fp.p && self.fp.sqr(y, &mut m) == self.eval_f(x, &mut m)
            }
        }
    }

    pub fn ec_add(&self, p1: EcPoint, p2: EcPoint, m: &mut OpMetrics) -> EcPoint {
        let (x1, y1) = match p1 {
            None => return p2,
            Some(v) => v,
        };
        let (x2, y2) = match p2 {
            None => return p1,
            Some(v) => v,
        };
        let lam = if x1 == x2 {
            if self.fp.add(y1, y2, m) == 0 {
                return None;
            }
            let num = self.fp.add(self.fp.mul(3 % self.fp.p, self.fp.sqr(x1, m), m), self.a, m);
            let den = self.fp.add(y1, y1, m);
            let inv_den = self.fp.inv(den, m)?;
            self.fp.mul(num, inv_den, m)
        } else {
            let num = self.fp.sub(y2, y1, m);
            let den = self.fp.sub(x2, x1, m);
            let inv_den = self.fp.inv(den, m)?;
            self.fp.mul(num, inv_den, m)
        };
        let x3 = self.fp.sub(self.fp.sub(self.fp.sqr(lam, m), x1, m), x2, m);
        let y3 = self.fp.sub(self.fp.mul(lam, self.fp.sub(x1, x3, m), m), y1, m);
        Some((x3, y3))
    }

    pub fn ec_mul(&self, mut k: u64, mut cur: EcPoint, m: &mut OpMetrics) -> EcPoint {
        let mut acc: EcPoint = None;
        while k > 0 {
            if (k & 1) == 1 {
                acc = self.ec_add(acc, cur, m);
            }
            k >>= 1;
            if k > 0 {
                cur = self.ec_add(cur, cur, m);
            }
        }
        acc
    }

    /// Computes `r^p mod (r^3 + a r + b)` in `O(log p)` `F_p`-operations, returning `[u0, u1, u2]`.
    pub fn frobenius_cubic_mod_f(&self, m: &mut OpMetrics) -> [u64; 3] {
        let poly3_mul = |x: [u64; 3], y: [u64; 3], fp: &Fp, a: u64, b: u64, m: &mut OpMetrics| -> [u64; 3] {
            let mut c0 = fp.mul(x[0], y[0], m);
            let t01 = fp.mul(x[0], y[1], m);
            let t10 = fp.mul(x[1], y[0], m);
            let mut c1 = fp.add(t01, t10, m);
            let t02 = fp.mul(x[0], y[2], m);
            let t11 = fp.mul(x[1], y[1], m);
            let t20 = fp.mul(x[2], y[0], m);
            let mut c2 = fp.add(fp.add(t02, t11, m), t20, m);
            let c3 = fp.add(fp.mul(x[1], y[2], m), fp.mul(x[2], y[1], m), m);
            let c4 = fp.mul(x[2], y[2], m);
            // r^4 = -a r^2 - b r; r^3 = -a r - b
            let ac4 = fp.mul(a, c4, m);
            let bc4 = fp.mul(b, c4, m);
            c2 = fp.sub(c2, ac4, m);
            c1 = fp.sub(c1, bc4, m);
            let ac3 = fp.mul(a, c3, m);
            let bc3 = fp.mul(b, c3, m);
            c1 = fp.sub(c1, ac3, m);
            c0 = fp.sub(c0, bc3, m);
            [c0, c1, c2]
        };

        let mut res = [1u64, 0, 0];
        let mut cur = [0u64, 1, 0];
        let mut exp = self.fp.p;
        while exp > 0 {
            if (exp & 1) == 1 {
                res = poly3_mul(res, cur, &self.fp, self.a, self.b, m);
            }
            exp >>= 1;
            if exp > 0 {
                cur = poly3_mul(cur, cur, &self.fp, self.a, self.b, m);
            }
        }
        res
    }
}

/// Exact homogeneous RREF over `Z/nZ` (`n` prime) with columns `0..col_g` (factor base),
/// `col_g = ncols - 2` (`G`), and `col_q = ncols - 1` (`Q`). Returns `(rank, Some(kernel_vec))`
/// as soon as `col_g` is a pivot column and `col_q` is free, constructing an exact right-kernel
/// vector `A * vec = 0 (mod n)` with `vec[col_q] = 1` and `vec[col_g] != 0` even when unused
/// factor-base vertices outside the active 2-core remain free.
pub fn rref_homog_mod_n(rows: &[Vec<u64>], ncols: usize, col_g: usize, n: u64) -> (usize, Option<Vec<u64>>) {
    assert!(ncols >= 2 && col_g + 1 < ncols);
    let col_q = ncols - 1;
    let fn_ctx = Fp::new(n);
    let mut m = OpMetrics::default();
    let mut mat: Vec<Vec<u64>> = rows.to_vec();
    let mut r_idx = 0usize;
    let mut pivs = Vec::with_capacity(ncols);

    for c in 0..ncols {
        let mut piv = None;
        for (i, row) in mat.iter().enumerate().skip(r_idx) {
            if row[c] % n != 0 {
                piv = Some(i);
                break;
            }
        }
        let Some(p_row) = piv else {
            continue;
        };
        mat.swap(r_idx, p_row);
        let inv = fn_ctx.inv(mat[r_idx][c], &mut m).expect("prime modulus n");
        for j in c..ncols {
            mat[r_idx][j] = fn_ctx.mul(mat[r_idx][j], inv, &mut m);
        }
        let piv_copy = mat[r_idx].clone();
        for (i, row) in mat.iter_mut().enumerate() {
            if i != r_idx && row[c] != 0 {
                let fac = row[c];
                for j in c..ncols {
                    let prod = fn_ctx.mul(fac, piv_copy[j], &mut m);
                    row[j] = fn_ctx.sub(row[j], prod, &mut m);
                }
            }
        }
        pivs.push(c);
        r_idx += 1;
    }

    assert!(
        !pivs.contains(&col_q),
        "Inconsistent homogeneous relation matrix (pivot at col_q)!"
    );
    let Some(r_g) = pivs.iter().position(|&c| c == col_g) else {
        return (r_idx, None);
    };
    if mat[r_g][col_q] % n == 0 {
        return (r_idx, None);
    }
    let mut vec = vec![0u64; ncols];
    vec[col_q] = 1;
    for (idx, &pc) in pivs.iter().enumerate() {
        vec[pc] = fn_ctx.neg(mat[idx][col_q], &mut m);
    }
    if vec[col_g] == 0 {
        return (r_idx, None);
    }
    (r_idx, Some(vec))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_guards_reject_excluded_j0_j1728_and_anomalous_curves() {
        // j = 0 curve: y^2 = x^3 + 2 over F_1019 (a = 0 -> j = 0)
        let err_j0 = OrdinaryCurve::new_certified(1019, 0, 2, 1019, (1, 1), false).unwrap_err();
        assert_eq!(err_j0, CurveGuardError::ExcludedJZero);

        // j = 1728 curve: y^2 = x^3 + 5 x over F_1019 (b = 0 -> j = 1728)
        let err_j1728 = OrdinaryCurve::new_certified(1019, 5, 0, 1013, (1, 1), false).unwrap_err();
        assert_eq!(err_j1728, CurveGuardError::ExcludedJ1728);

        // Singular curve: y^2 = x^3 - 3 x + 2 (4(-3)^3 + 27(4) = 0)
        let err_sing = OrdinaryCurve::new_certified(1019, -3, 2, 1013, (1, 0), false).unwrap_err();
        assert_eq!(err_sing, CurveGuardError::SingularDiscriminant);

        // Anomalous curve (#E == p): rejected even if j != 0, 1728
        let err_anom = OrdinaryCurve::new_certified(1019, -3, 15, 1019, (1, 1), false).unwrap_err();
        assert_eq!(err_anom, CurveGuardError::Anomalous);

        // Positive control: certified ordinary curve over F_1019
        let c = OrdinaryCurve::find_first_ordinary_a_neg3(1019);
        assert_eq!(c.n, 977);
        assert_eq!(c.j, 1);
    }
}
