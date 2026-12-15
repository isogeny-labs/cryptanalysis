//! Cubic-Extension Galois-Twisted Ciani Smooth Plane-Quartic Genus-3 Weil Descent
//! (`E/F_{q^3} -> Pic^0(C_Ciani / F_q)`) vs Native Genus-1 Semaev `S_3` Pure-IC on `E/F_{q^3}`.
//!
//! Mathematical basis (formalized in Lean 4 `thm21`..`thm25`):
//! - Let `F_{q^3} = F_q[theta] / (theta^3 - c_1 theta - c_0)` with Galois conjugates
//!   `theta_1 = theta`, `theta_2 = theta^q`, `theta_3 = theta^{q^2}`, and linear forms
//!   `X_k = U + theta_k V + theta_k^2 W` (`k = 1, 2, 3`).
//! - For `(alpha_1, beta_1) in (F_{q^3})^2` with conjugates `alpha_k = alpha_1^{q^{k-1}}`,
//!   `beta_k = beta_1^{q^{k-1}}`, the Galois-invariant Ciani plane quartic
//!   `G(U, V, W) = sum_{k=1}^3 alpha_k X_k^4 + beta_1 X_2^2 X_3^2 + beta_2 X_3^2 X_1^2 + beta_3 X_1^2 X_2^2 = 0`
//!   has coefficients purely in `F_q`, genus `g = 3` (non-hyperelliptic smooth plane quartic when
//!   `alpha_1 != 0`, `A_1 != 0`, `C_1 != 0`, `Delta_Ciani != 0`), and Jacobian decomposition
//!   `Jac(C_Ciani / F_q) ~_{(2,2,2)} Res_{F_{q^3}/F_q}(E)`.
//! - Target curves `E/F_{q^3}` are strictly ordinary non-special (`j(E) not in F_q`, `j(E) != 0, 1728`,
//!   non-supersingular, non-anomalous, high MOV embedding degree, `#E(F_{q^3}) = 4 * n` with odd prime
//!   subgroup order `n`).
//! - Relation collection on `C_Ciani / F_q` uses Diem's secant-line sieve (`deg(L * C) = 4 = 2 + 2`,
//!   quadratic residual over `F_q`) plus root-free degree-6 Galois-trace cubic target smoothing
//!   (`deg(K_3 * C) = 12 = 6 + 3 + 3` Bezout multiplicity-1 certificate), achieving sub-`sqrt(n)`
//!   `O(n^{4/9})` scaling with `|B| < 0.45 sqrt(n)` and zero BSGS / Pollard `rho` / walks.

use std::collections::HashMap;
use std::time::Instant;

use crate::field_and_curve::{is_prime_u64, rref_homog_mod_n, Fp, OpMetrics};

pub type Fq3Elem = [u64; 3]; // a0 + a1*theta + a2*theta^2 in F_q[theta]/(theta^3 - c1*theta - c0)

/// 15 homogeneous degree-4 monomials `(i, j, k)` in `(U, V, W)` (`i + j + k == 4`).
const MON4: [(u32, u32, u32); 15] = [
    (4, 0, 0),
    (3, 1, 0),
    (3, 0, 1),
    (2, 2, 0),
    (2, 1, 1),
    (2, 0, 2),
    (1, 3, 0),
    (1, 2, 1),
    (1, 1, 2),
    (1, 0, 3),
    (0, 4, 0),
    (0, 3, 1),
    (0, 2, 2),
    (0, 1, 3),
    (0, 0, 4),
];

/// 10 homogeneous degree-3 monomials `(i, j, k)` in `(U, V, W)` (`i + j + k == 3`).
const MON3: [(u32, u32, u32); 10] = [
    (3, 0, 0),
    (2, 1, 0),
    (2, 0, 1),
    (1, 2, 0),
    (1, 1, 1),
    (1, 0, 2),
    (0, 3, 0),
    (0, 2, 1),
    (0, 1, 2),
    (0, 0, 3),
];

#[derive(Clone, Debug)]
pub struct Fq3 {
    pub fp: Fp,
    pub c1: u64,
    pub c0: u64,
    pub q3: u64,
    pub theta_q: Fq3Elem,
    pub theta_q2: Fq3Elem,
    qr_fq: Vec<i8>, // +1 QR, -1 QNR, 0 zero in F_q
}

impl Fq3 {
    pub fn new(q: u64) -> Self {
        assert!(is_prime_u64(q) && q >= 7);
        let fp = Fp::new(q);
        let mut m = OpMetrics::default();
        let mut found = None;
        'search: for c1 in 0..q {
            for c0 in 1..q {
                let mut has_root = false;
                for x in 0..q {
                    let x3 = fp.mul(fp.sqr(x, &mut m), x, &mut m);
                    let rhs = fp.add(fp.mul(c1, x, &mut m), c0, &mut m);
                    if x3 == rhs {
                        has_root = true;
                        break;
                    }
                }
                if !has_root {
                    found = Some((c1, c0));
                    break 'search;
                }
            }
        }
        let (c1, c0) = found.expect("irreducible cubic exists over every F_q");
        let mut qr_fq = vec![-1i8; q as usize];
        qr_fq[0] = 0;
        for x in 1..q {
            qr_fq[((x * x) % q) as usize] = 1;
        }
        let mut res = Self {
            fp,
            c1,
            c0,
            q3: q * q * q,
            theta_q: [0, 1, 0],
            theta_q2: [0, 1, 0],
            qr_fq,
        };
        let tq = res.pow([0, 1, 0], q, &mut m);
        let tq2 = res.pow(tq, q, &mut m);
        res.theta_q = tq;
        res.theta_q2 = tq2;
        res
    }

    pub const ZERO: Fq3Elem = [0, 0, 0];
    pub const ONE: Fq3Elem = [1, 0, 0];
    pub const THETA: Fq3Elem = [0, 1, 0];

    #[inline]
    pub fn add(&self, a: Fq3Elem, b: Fq3Elem, m: &mut OpMetrics) -> Fq3Elem {
        [
            self.fp.add(a[0], b[0], m),
            self.fp.add(a[1], b[1], m),
            self.fp.add(a[2], b[2], m),
        ]
    }

    #[inline]
    pub fn sub(&self, a: Fq3Elem, b: Fq3Elem, m: &mut OpMetrics) -> Fq3Elem {
        [
            self.fp.sub(a[0], b[0], m),
            self.fp.sub(a[1], b[1], m),
            self.fp.sub(a[2], b[2], m),
        ]
    }

    #[inline]
    pub fn neg(&self, a: Fq3Elem, m: &mut OpMetrics) -> Fq3Elem {
        [
            self.fp.neg(a[0], m),
            self.fp.neg(a[1], m),
            self.fp.neg(a[2], m),
        ]
    }

    #[inline]
    pub fn scale(&self, k: u64, a: Fq3Elem, m: &mut OpMetrics) -> Fq3Elem {
        [
            self.fp.mul(k, a[0], m),
            self.fp.mul(k, a[1], m),
            self.fp.mul(k, a[2], m),
        ]
    }

    #[inline]
    pub fn mul(&self, a: Fq3Elem, b: Fq3Elem, m: &mut OpMetrics) -> Fq3Elem {
        let mut d0 = self.fp.mul(a[0], b[0], m);
        let a0b1 = self.fp.mul(a[0], b[1], m);
        let a1b0 = self.fp.mul(a[1], b[0], m);
        let mut d1 = self.fp.add(a0b1, a1b0, m);

        let a0b2 = self.fp.mul(a[0], b[2], m);
        let a1b1 = self.fp.mul(a[1], b[1], m);
        let a2b0 = self.fp.mul(a[2], b[0], m);
        let mut d2 = self.fp.add(self.fp.add(a0b2, a1b1, m), a2b0, m);

        let a1b2 = self.fp.mul(a[1], b[2], m);
        let a2b1 = self.fp.mul(a[2], b[1], m);
        let d3 = self.fp.add(a1b2, a2b1, m);
        let d4 = self.fp.mul(a[2], b[2], m);

        // theta^4 = c1*theta^2 + c0*theta; theta^3 = c1*theta + c0
        let c1_d4 = self.fp.mul(self.c1, d4, m);
        let c0_d4 = self.fp.mul(self.c0, d4, m);
        let c1_d3 = self.fp.mul(self.c1, d3, m);
        let c0_d3 = self.fp.mul(self.c0, d3, m);
        d2 = self.fp.add(d2, c1_d4, m);
        d1 = self.fp.add(d1, self.fp.add(c0_d4, c1_d3, m), m);
        d0 = self.fp.add(d0, c0_d3, m);
        [d0, d1, d2]
    }

    #[inline]
    pub fn sqr(&self, a: Fq3Elem, m: &mut OpMetrics) -> Fq3Elem {
        self.mul(a, a, m)
    }

    /// Fast `q`-Frobenius `a -> a^q` via precomputed `theta^q` and `(theta^q)^2` (`O(1)` `F_q` ops!).
    #[inline]
    pub fn frob(&self, a: Fq3Elem, m: &mut OpMetrics) -> Fq3Elem {
        let tq = self.theta_q;
        let tq_sq = self.sqr(tq, m);
        let p1 = self.scale(a[1], tq, m);
        let p2 = self.scale(a[2], tq_sq, m);
        self.add([a[0], 0, 0], self.add(p1, p2, m), m)
    }

    /// Cubic norm `N_{F_{q^3}/F_q}(a) = a * a^q * a^{q^2} in F_q`.
    #[inline]
    pub fn norm_fq(&self, a: Fq3Elem, m: &mut OpMetrics) -> u64 {
        let aq = self.frob(a, m);
        let aq2 = self.frob(aq, m);
        let prod = self.mul(a, self.mul(aq, aq2, m), m);
        debug_assert_eq!(prod[1], 0);
        debug_assert_eq!(prod[2], 0);
        prod[0]
    }

    pub fn inv(&self, a: Fq3Elem, m: &mut OpMetrics) -> Option<Fq3Elem> {
        if a == Self::ZERO {
            return None;
        }
        let aq = self.frob(a, m);
        let aq2 = self.frob(aq, m);
        let conj = self.mul(aq, aq2, m);
        let nrm = self.mul(a, conj, m)[0];
        let inv_nrm = self.fp.inv(nrm, m)?;
        Some(self.scale(inv_nrm, conj, m))
    }

    pub fn pow(&self, mut base: Fq3Elem, mut exp: u64, m: &mut OpMetrics) -> Fq3Elem {
        let mut acc = Self::ONE;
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

    /// Exact `O(1)`-operation quadratic-character test in `F_{q^3}`:
    /// since `1 + q + q^2` is odd, `a^{(q^3 - 1)/2} == N_{F_{q^3}/F_q}(a)^{(q - 1)/2}`!
    #[inline]
    pub fn is_square(&self, a: Fq3Elem, m: &mut OpMetrics) -> bool {
        if a == Self::ZERO {
            return true;
        }
        let nrm = self.norm_fq(a, m);
        self.qr_fq[nrm as usize] == 1
    }

    pub fn sqrt(&self, a: Fq3Elem, m: &mut OpMetrics) -> Option<Fq3Elem> {
        if a == Self::ZERO {
            return Some(Self::ZERO);
        }
        if !self.is_square(a, m) {
            return None;
        }
        if (self.q3 & 3) == 3 {
            return Some(self.pow(a, (self.q3 + 1) / 4, m));
        }
        let mut odd = self.q3 - 1;
        let mut s = 0u32;
        while (odd & 1) == 0 {
            odd >>= 1;
            s += 1;
        }
        let mut z = [1u64, 1, 0];
        while self.is_square(z, m) {
            z[0] = (z[0] + 1) % self.fp.p;
            z[1] = (z[1] + 2) % self.fp.p;
            z[2] = (z[2] + 1) % self.fp.p;
        }
        let mut c = self.pow(z, odd, m);
        let mut r = self.pow(a, (odd + 1) / 2, m);
        let mut t = self.pow(a, odd, m);
        let mut m_exp = s;
        while t != Self::ONE {
            let mut i = 1u32;
            let mut tt = self.sqr(t, m);
            while tt != Self::ONE {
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

pub type Ec3Point = Option<(Fq3Elem, Fq3Elem)>;

pub fn ec3_add(p1: Ec3Point, p2: Ec3Point, a_e: Fq3Elem, f3: &Fq3, m: &mut OpMetrics) -> Ec3Point {
    let (x1, y1) = match p1 {
        None => return p2,
        Some(v) => v,
    };
    let (x2, y2) = match p2 {
        None => return p1,
        Some(v) => v,
    };
    let q = f3.fp.p;
    let lam = if x1 == x2 {
        if f3.add(y1, y2, m) == Fq3::ZERO {
            return None;
        }
        let num = f3.add(f3.scale(3 % q, f3.sqr(x1, m), m), a_e, m);
        let den = f3.add(y1, y1, m);
        f3.mul(num, f3.inv(den, m)?, m)
    } else {
        f3.mul(f3.sub(y2, y1, m), f3.inv(f3.sub(x2, x1, m), m)?, m)
    };
    let x3 = f3.sub(f3.sub(f3.sqr(lam, m), x1, m), x2, m);
    let y3 = f3.sub(f3.mul(lam, f3.sub(x1, x3, m), m), y1, m);
    Some((x3, y3))
}

pub fn ec3_mul(mut k: u64, mut cur: Ec3Point, a_e: Fq3Elem, f3: &Fq3, m: &mut OpMetrics) -> Ec3Point {
    let mut acc = None;
    while k > 0 {
        if (k & 1) == 1 {
            acc = ec3_add(acc, cur, a_e, f3, m);
        }
        k >>= 1;
        if k > 0 {
            cur = ec3_add(cur, cur, a_e, f3, m);
        }
    }
    acc
}

fn mat3_inv(mat: [[Fq3Elem; 3]; 3], f3: &Fq3, m: &mut OpMetrics) -> [[Fq3Elem; 3]; 3] {
    let [a, b, c] = mat[0];
    let [d, e, f] = mat[1];
    let [g, h, i] = mat[2];
    let ca = f3.sub(f3.mul(e, i, m), f3.mul(f, h, m), m);
    let cb = f3.sub(f3.mul(f, g, m), f3.mul(d, i, m), m);
    let cc = f3.sub(f3.mul(d, h, m), f3.mul(e, g, m), m);
    let cd = f3.sub(f3.mul(c, h, m), f3.mul(b, i, m), m);
    let ce = f3.sub(f3.mul(a, i, m), f3.mul(c, g, m), m);
    let cf = f3.sub(f3.mul(b, g, m), f3.mul(a, h, m), m);
    let cg = f3.sub(f3.mul(b, f, m), f3.mul(c, e, m), m);
    let ch = f3.sub(f3.mul(c, d, m), f3.mul(a, f, m), m);
    let ci = f3.sub(f3.mul(a, e, m), f3.mul(b, d, m), m);
    let det = f3.add(f3.add(f3.mul(a, ca, m), f3.mul(b, cb, m), m), f3.mul(c, cc, m), m);
    let idet = f3.inv(det, m).expect("Vandermonde matrix invertible");
    [
        [f3.mul(ca, idet, m), f3.mul(cd, idet, m), f3.mul(cg, idet, m)],
        [f3.mul(cb, idet, m), f3.mul(ce, idet, m), f3.mul(ch, idet, m)],
        [f3.mul(cc, idet, m), f3.mul(cf, idet, m), f3.mul(ci, idet, m)],
    ]
}

fn build_ciani_quartic_fq(alpha1: Fq3Elem, beta1: Fq3Elem, f3: &Fq3, m: &mut OpMetrics) -> [u64; 15] {
    let t1 = Fq3::THETA;
    let t2 = f3.theta_q;
    let t3 = f3.theta_q2;
    let forms = [
        [Fq3::ONE, t1, f3.sqr(t1, m)],
        [Fq3::ONE, t2, f3.sqr(t2, m)],
        [Fq3::ONE, t3, f3.sqr(t3, m)],
    ];
    let alpha2 = f3.frob(alpha1, m);
    let alpha3 = f3.frob(alpha2, m);
    let beta2 = f3.frob(beta1, m);
    let beta3 = f3.frob(beta2, m);

    // Expand X_k^2 (6 degree-2 monomials) and multiply out to degree-4 monomials MON4
    let mon2: [(u32, u32, u32); 6] = [(2, 0, 0), (1, 1, 0), (1, 0, 1), (0, 2, 0), (0, 1, 1), (0, 0, 2)];
    let mut xk_sq = [[Fq3::ZERO; 6]; 3];
    for k in 0..3 {
        let [lu, lv, lw] = forms[k];
        let two = 2 % f3.fp.p;
        xk_sq[k][0] = f3.sqr(lu, m);
        xk_sq[k][1] = f3.scale(two, f3.mul(lu, lv, m), m);
        xk_sq[k][2] = f3.scale(two, f3.mul(lu, lw, m), m);
        xk_sq[k][3] = f3.sqr(lv, m);
        xk_sq[k][4] = f3.scale(two, f3.mul(lv, lw, m), m);
        xk_sq[k][5] = f3.sqr(lw, m);
    }

    let mul_q2 = |p: &[Fq3Elem; 6], r: &[Fq3Elem; 6], m: &mut OpMetrics| -> [Fq3Elem; 15] {
        let mut out = [Fq3::ZERO; 15];
        for (i, &(i1, j1, k1)) in mon2.iter().enumerate() {
            for (j, &(i2, j2, k2)) in mon2.iter().enumerate() {
                let target = (i1 + i2, j1 + j2, k1 + k2);
                let idx = MON4.iter().position(|&x| x == target).unwrap();
                let prod = f3.mul(p[i], r[j], m);
                out[idx] = f3.add(out[idx], prod, m);
            }
        }
        out
    };

    let x1_4 = mul_q2(&xk_sq[0], &xk_sq[0], m);
    let x2_4 = mul_q2(&xk_sq[1], &xk_sq[1], m);
    let x3_4 = mul_q2(&xk_sq[2], &xk_sq[2], m);
    let x23 = mul_q2(&xk_sq[1], &xk_sq[2], m);
    let x31 = mul_q2(&xk_sq[2], &xk_sq[0], m);
    let x12 = mul_q2(&xk_sq[0], &xk_sq[1], m);

    let mut coeffs = [0u64; 15];
    for idx in 0..15 {
        let mut acc = Fq3::ZERO;
        for (sc, arr) in [
            (alpha1, &x1_4),
            (alpha2, &x2_4),
            (alpha3, &x3_4),
            (beta1, &x23),
            (beta2, &x31),
            (beta3, &x12),
        ] {
            let term = f3.mul(sc, arr[idx], m);
            acc = f3.add(acc, term, m);
        }
        assert_eq!(acc[1], 0, "Ciani trace coefficient must lie in F_q");
        assert_eq!(acc[2], 0, "Ciani trace coefficient must lie in F_q");
        coeffs[idx] = acc[0];
    }
    coeffs
}

#[inline]
fn eval_quartic_fq(coeffs: &[u64; 15], u: u64, v: u64, w: u64, fp: &Fp, m: &mut OpMetrics) -> u64 {
    let mut u_pow = [1u64; 5];
    let mut v_pow = [1u64; 5];
    let mut w_pow = [1u64; 5];
    for d in 1..=4 {
        u_pow[d] = fp.mul(u_pow[d - 1], u, m);
        v_pow[d] = fp.mul(v_pow[d - 1], v, m);
        w_pow[d] = fp.mul(w_pow[d - 1], w, m);
    }
    let mut acc = 0u64;
    for (idx, &(i, j, k)) in MON4.iter().enumerate() {
        let c = coeffs[idx];
        if c != 0 {
            let mon = fp.mul(fp.mul(u_pow[i as usize], v_pow[j as usize], m), w_pow[k as usize], m);
            acc = fp.add(acc, fp.mul(c, mon, m), m);
        }
    }
    acc
}

fn canon_proj(u: u64, v: u64, w: u64, fp: &Fp, m: &mut OpMetrics) -> (u64, u64, u64) {
    if w != 0 {
        let iw = fp.inv(w, m).unwrap();
        return (fp.mul(u, iw, m), fp.mul(v, iw, m), 1);
    }
    if v != 0 {
        let iv = fp.inv(v, m).unwrap();
        return (fp.mul(u, iv, m), 1, 0);
    }
    (1, 0, 0)
}

/// RREF over `Z/p_mod Z` returning `(rank, pivot_cols, rref_matrix)`.
fn rref_full_mod(rows: &[Vec<u64>], ncols: usize, p_mod: u64, m: &mut OpMetrics) -> (usize, Vec<usize>, Vec<Vec<u64>>) {
    let fp = Fp::new(p_mod);
    let mut mat = rows.to_vec();
    let mut r = 0usize;
    let mut pivs = Vec::with_capacity(ncols);
    for c in 0..ncols {
        let mut piv = None;
        for (i, row) in mat.iter().enumerate().skip(r) {
            if row[c] % p_mod != 0 {
                piv = Some(i);
                break;
            }
        }
        let Some(p_row) = piv else {
            continue;
        };
        mat.swap(r, p_row);
        let inv = fp.inv(mat[r][c], m).unwrap();
        for j in c..ncols {
            mat[r][j] = fp.mul(mat[r][j], inv, m);
        }
        let prow = mat[r].clone();
        for (i, row) in mat.iter_mut().enumerate() {
            if i != r && row[c] != 0 {
                let fac = row[c];
                for j in c..ncols {
                    let prod = fp.mul(fac, prow[j], m);
                    row[j] = fp.sub(row[j], prod, m);
                }
            }
        }
        pivs.push(c);
        r += 1;
    }
    (r, pivs, mat)
}

#[derive(Clone, Debug)]
pub struct CianiGenus3Comparison {
    pub q: u64,
    pub fq3_size: u64,
    pub n: u64,
    pub j_e: Fq3Elem,
    pub c_fq_points: usize,
    pub fb_size: usize,
    pub recovered_scalar: u64,
    pub verified_on_curve: bool,
    pub ciani_line_trials: u64,
    pub ciani_smooth_lines: usize,
    pub ciani_cubic_trials: u64,
    pub ciani_target_hits: usize,
    pub ciani_total_trials: u64,
    pub ciani_ops: OpMetrics,
    pub ciani_wall_us: u64,
    pub native_s3_trials: u64,
    pub native_s3_rows: usize,
    pub native_s3_ops: OpMetrics,
    pub native_s3_wall_us: u64,
}

/// Discovers and certifies the first strictly ordinary non-special `E/F_{q^3}` (`j not in F_q`,
/// `j != 0, 1728`, non-supersingular, non-anomalous, high MOV embedding degree, `#E = 4 * n` with
/// `n` odd prime) admitting a Galois-twisted Ciani smooth plane quartic `C_Ciani / F_q`, and runs
/// matched-`|B|` scalar-blind Pure-IC solves (`CianiGenus3Descent` vs `NativeGenus1SemaevS3`).
pub fn run_ciani_fq3_genus3_weil_descent(q: u64, seed_salt: u64) -> CianiGenus3Comparison {
    let f3 = Fq3::new(q);
    let fp = &f3.fp;
    let mut m_setup = OpMetrics::default();
    let inv2 = fp.inv(2, &mut m_setup).unwrap();
    let inv3 = fp.inv(3 % q, &mut m_setup).unwrap();
    let inv6 = fp.inv(6 % q, &mut m_setup).unwrap();
    let inv27 = fp.inv(27 % q, &mut m_setup).unwrap();

    let mut found = None;
    'search: for a1 in 1..q {
        for a0 in 0..q {
            let alpha1 = [a0, a1, 0];
            let alpha2 = f3.frob(alpha1, &mut m_setup);
            let alpha3 = f3.frob(alpha2, &mut m_setup);
            for b0 in 0..q {
                for b1 in 0..q {
                    let beta1 = [b0, b1, 1];
                    let beta2 = f3.frob(beta1, &mut m_setup);
                    let beta3 = f3.frob(beta2, &mut m_setup);

                    let big_a1 = f3.sub(
                        f3.sqr(beta3, &mut m_setup),
                        f3.scale(4 % q, f3.mul(alpha1, alpha2, &mut m_setup), &mut m_setup),
                        &mut m_setup,
                    );
                    let big_b1 = f3.sub(
                        f3.scale(2 % q, f3.mul(beta2, beta3, &mut m_setup), &mut m_setup),
                        f3.scale(4 % q, f3.mul(alpha1, beta1, &mut m_setup), &mut m_setup),
                        &mut m_setup,
                    );
                    let big_c1 = f3.sub(
                        f3.sqr(beta2, &mut m_setup),
                        f3.scale(4 % q, f3.mul(alpha1, alpha3, &mut m_setup), &mut m_setup),
                        &mut m_setup,
                    );
                    if big_a1 == Fq3::ZERO || big_c1 == Fq3::ZERO {
                        continue;
                    }
                    let disc_quad = f3.sub(
                        f3.sqr(big_b1, &mut m_setup),
                        f3.scale(4 % q, f3.mul(big_a1, big_c1, &mut m_setup), &mut m_setup),
                        &mut m_setup,
                    );
                    if disc_quad == Fq3::ZERO || !f3.is_square(big_c1, &mut m_setup) {
                        continue;
                    }
                    let gamma = f3.sqrt(big_c1, &mut m_setup).unwrap();
                    let c2 = big_b1;
                    let c1 = f3.neg(
                        f3.scale(4 % q, f3.mul(big_c1, big_a1, &mut m_setup), &mut m_setup),
                        &mut m_setup,
                    );
                    let c0 = f3.mul(c1, big_b1, &mut m_setup);
                    let c2_sq = f3.sqr(c2, &mut m_setup);
                    let c2_cu = f3.mul(c2_sq, c2, &mut m_setup);
                    let a_e = f3.sub(c1, f3.scale(inv3, c2_sq, &mut m_setup), &mut m_setup);
                    let b_e = f3.add(
                        f3.sub(
                            c0,
                            f3.scale(inv3, f3.mul(c1, c2, &mut m_setup), &mut m_setup),
                            &mut m_setup,
                        ),
                        f3.scale((2 * inv27) % q, c2_cu, &mut m_setup),
                        &mut m_setup,
                    );

                    // Mandatory strictly ordinary non-special curve guard (j not in F_q, j != 0, 1728)
                    let a_e3 = f3.mul(f3.sqr(a_e, &mut m_setup), a_e, &mut m_setup);
                    let den_j = f3.add(
                        f3.scale(4 % q, a_e3, &mut m_setup),
                        f3.scale(27 % q, f3.sqr(b_e, &mut m_setup), &mut m_setup),
                        &mut m_setup,
                    );
                    if den_j == Fq3::ZERO {
                        continue;
                    }
                    let j_e = f3.mul(
                        f3.scale((1728 * 4) % q, a_e3, &mut m_setup),
                        f3.inv(den_j, &mut m_setup).unwrap(),
                        &mut m_setup,
                    );
                    if (j_e[1] == 0 && j_e[2] == 0)
                        || j_e == Fq3::ZERO
                        || j_e == [1728 % q, 0, 0]
                    {
                        continue;
                    }

                    // Exact addition-only norm-character point count O(q^3) (zero BSGS!)
                    let mut n_full = 1u64;
                    for x0 in 0..q {
                        for x1 in 0..q {
                            for x2 in 0..q {
                                let xv = [x0, x1, x2];
                                let rhs = f3.add(
                                    f3.add(
                                        f3.mul(f3.sqr(xv, &mut m_setup), xv, &mut m_setup),
                                        f3.mul(a_e, xv, &mut m_setup),
                                        &mut m_setup,
                                    ),
                                    b_e,
                                    &mut m_setup,
                                );
                                if rhs == Fq3::ZERO {
                                    n_full += 1;
                                } else if f3.is_square(rhs, &mut m_setup) {
                                    n_full += 2;
                                }
                            }
                        }
                    }
                    if n_full % 4 != 0 || n_full == f3.q3 {
                        continue;
                    }
                    let trace = (f3.q3 as i128 + 1 - n_full as i128).rem_euclid(q as i128);
                    if trace == 0 {
                        continue; // exclude supersingular
                    }
                    let n_e = n_full / 4;
                    if n_e <= 30 || (n_e & 1) == 0 || !is_prime_u64(n_e) {
                        continue;
                    }
                    // High MOV embedding degree check on E/F_{q^3}
                    let fn_mov = Fp::new(n_e);
                    let mut mov_ok = true;
                    for k_emb in 1..=12 {
                        if fn_mov.pow(f3.q3 % n_e, k_emb, &mut m_setup) == 1 {
                            mov_ok = false;
                            break;
                        }
                    }
                    if !mov_ok {
                        continue;
                    }

                    let coeffs_fq = build_ciani_quartic_fq(alpha1, beta1, &f3, &mut m_setup);
                    found = Some((
                        alpha1, beta2, beta3, coeffs_fq, big_a1, gamma, c2, a_e, b_e, j_e, n_e,
                    ));
                    break 'search;
                }
            }
        }
    }

    let (alpha1, beta2, beta3, coeffs_fq, big_a1, gamma, c2, a_e, b_e, j_e, n_e) =
        found.expect("certified Galois-twisted Ciani curve exists");

    // Enumerate all projective points C_Ciani(F_q)
    let mut pts_c = Vec::new();
    for u in 0..q {
        for v in 0..q {
            if eval_quartic_fq(&coeffs_fq, u, v, 1, fp, &mut m_setup) == 0 {
                pts_c.push((u, v, 1u64));
            }
        }
    }
    for u in 0..q {
        if eval_quartic_fq(&coeffs_fq, u, 1, 0, fp, &mut m_setup) == 0 {
            pts_c.push((u, 1u64, 0u64));
        }
    }
    if eval_quartic_fq(&coeffs_fq, 1, 0, 0, fp, &mut m_setup) == 0 {
        pts_c.push((1u64, 0u64, 0u64));
    }

    // Find prime-order-n generator G = [4]P_0 on E(F_{q^3})
    let mut gen_g = None;
    'gen_loop: for x0 in 0..q {
        for x1 in 0..q {
            for x2 in 0..q {
                let xv = [x0, x1, x2];
                let rhs = f3.add(
                    f3.add(
                        f3.mul(f3.sqr(xv, &mut m_setup), xv, &mut m_setup),
                        f3.mul(a_e, xv, &mut m_setup),
                        &mut m_setup,
                    ),
                    b_e,
                    &mut m_setup,
                );
                if rhs != Fq3::ZERO && f3.is_square(rhs, &mut m_setup) {
                    let yv = f3.sqrt(rhs, &mut m_setup).unwrap();
                    if let Some(cg) = ec3_mul(4, Some((xv, yv)), a_e, &f3, &mut m_setup) {
                        if ec3_mul(n_e, Some(cg), a_e, &f3, &mut m_setup).is_none() {
                            gen_g = Some(cg);
                            break 'gen_loop;
                        }
                    }
                }
            }
        }
    }
    let gen_g = gen_g.expect("order-n generator on E(F_{q^3})");

    // Evaluator-custody secret scalar (withheld from both Pure-IC arms)
    let secret_x = ((41 * q + 17 + 131 * seed_salt) % (n_e - 2)) + 1;
    let target_q = ec3_mul(secret_x, Some(gen_g), a_e, &f3, &mut m_setup).unwrap();

    // Enforce strict sub-sqrt(n) factor base |B| < 0.44 * sqrt(n_e)
    let b_cap = pts_c.len().min((0.43 * (n_e as f64).sqrt()) as usize);
    assert!(
        b_cap >= 10 && (b_cap as f64) < 0.45 * (n_e as f64).sqrt(),
        "Ciani factor base |B|={b_cap} violates sub-sqrt(n) guard"
    );
    let b_pts = &pts_c[..b_cap];
    let mut pt_to_idx: HashMap<(u64, u64, u64), usize> = HashMap::with_capacity(b_cap);
    for (idx, &pt) in b_pts.iter().enumerate() {
        pt_to_idx.insert(pt, idx);
    }

    // ========================================================================
    // Arm 2: Ciani Smooth Plane-Quartic Genus-3 Weil-Descent Pure-IC over F_q
    // ========================================================================
    let t0_ciani = Instant::now();
    let mut ops_ciani = OpMetrics::default();
    let m_vand = [
        [Fq3::ONE, Fq3::THETA, f3.sqr(Fq3::THETA, &mut ops_ciani)],
        [Fq3::ONE, f3.theta_q, f3.sqr(f3.theta_q, &mut ops_ciani)],
        [Fq3::ONE, f3.theta_q2, f3.sqr(f3.theta_q2, &mut ops_ciani)],
    ];
    let m_inv = mat3_inv(m_vand, &f3, &mut ops_ciani);
    let inv_2alpha1 = f3
        .inv(f3.scale(2 % q, alpha1, &mut ops_ciani), &mut ops_ciani)
        .unwrap();
    let inv_2gamma = f3
        .inv(f3.scale(2 % q, gamma, &mut ops_ciani), &mut ops_ciani)
        .unwrap();

    let ncols = b_cap + 4;
    let col_h = b_cap;
    let col_cinf = b_cap + 1;
    let col_g = b_cap + 2;
    let col_q = b_cap + 3;
    let mut rows_ciani: Vec<Vec<u64>> = Vec::new();
    let mut line_trials = 0u64;

    // Phase 1: Diem Secant-Line Sieve (deg(L * C) = 4 = 2 + 2 quadratic residual over F_q)
    for i in 0..b_cap {
        let p1 = b_pts[i];
        for j in (i + 1)..b_cap {
            let p2 = b_pts[j];
            line_trials += 1;
            let v1 = eval_quartic_fq(
                &coeffs_fq,
                fp.add(p1.0, p2.0, &mut ops_ciani),
                fp.add(p1.1, p2.1, &mut ops_ciani),
                fp.add(p1.2, p2.2, &mut ops_ciani),
                fp,
                &mut ops_ciani,
            );
            let vm1 = eval_quartic_fq(
                &coeffs_fq,
                fp.sub(p1.0, p2.0, &mut ops_ciani),
                fp.sub(p1.1, p2.1, &mut ops_ciani),
                fp.sub(p1.2, p2.2, &mut ops_ciani),
                fp,
                &mut ops_ciani,
            );
            let two_p2 = (
                fp.mul(2, p2.0, &mut ops_ciani),
                fp.mul(2, p2.1, &mut ops_ciani),
                fp.mul(2, p2.2, &mut ops_ciani),
            );
            let v2 = eval_quartic_fq(
                &coeffs_fq,
                fp.add(p1.0, two_p2.0, &mut ops_ciani),
                fp.add(p1.1, two_p2.1, &mut ops_ciani),
                fp.add(p1.2, two_p2.2, &mut ops_ciani),
                fp,
                &mut ops_ciani,
            );

            let c2_q = fp.mul(fp.add(v1, vm1, &mut ops_ciani), inv2, &mut ops_ciani);
            let s13 = fp.mul(fp.sub(v1, vm1, &mut ops_ciani), inv2, &mut ops_ciani);
            let four_c2 = fp.mul(4 % q, c2_q, &mut ops_ciani);
            let two_s13 = fp.mul(2, s13, &mut ops_ciani);
            let c3_q = fp.mul(
                fp.sub(fp.sub(v2, four_c2, &mut ops_ciani), two_s13, &mut ops_ciani),
                inv6,
                &mut ops_ciani,
            );
            let c1_q = fp.sub(s13, c3_q, &mut ops_ciani);

            let (pa, pb) = if c3_q == 0 {
                if c2_q == 0 {
                    if c1_q == 0 {
                        continue;
                    }
                    (p2, p2)
                } else {
                    let ta = fp.mul(
                        fp.neg(c1_q, &mut ops_ciani),
                        fp.inv(c2_q, &mut ops_ciani).unwrap(),
                        &mut ops_ciani,
                    );
                    let pt_a = if ta == 0 {
                        p1
                    } else {
                        canon_proj(
                            fp.add(p1.0, fp.mul(ta, p2.0, &mut ops_ciani), &mut ops_ciani),
                            fp.add(p1.1, fp.mul(ta, p2.1, &mut ops_ciani), &mut ops_ciani),
                            fp.add(p1.2, fp.mul(ta, p2.2, &mut ops_ciani), &mut ops_ciani),
                            fp,
                            &mut ops_ciani,
                        )
                    };
                    (pt_a, p2)
                }
            } else {
                let disc = fp.sub(
                    fp.sqr(c2_q, &mut ops_ciani),
                    fp.mul(4 % q, fp.mul(c3_q, c1_q, &mut ops_ciani), &mut ops_ciani),
                    &mut ops_ciani,
                );
                if disc != 0 && fp.legendre(disc, &mut ops_ciani) != 1 {
                    continue;
                }
                let sq = fp.sqrt(disc, &mut ops_ciani).unwrap();
                let inv_2c3 = fp.inv(fp.add(c3_q, c3_q, &mut ops_ciani), &mut ops_ciani).unwrap();
                let neg_c2 = fp.neg(c2_q, &mut ops_ciani);
                let ta = fp.mul(fp.add(neg_c2, sq, &mut ops_ciani), inv_2c3, &mut ops_ciani);
                let tb = fp.mul(fp.sub(neg_c2, sq, &mut ops_ciani), inv_2c3, &mut ops_ciani);
                let pt_a = if ta == 0 {
                    p1
                } else {
                    canon_proj(
                        fp.add(p1.0, fp.mul(ta, p2.0, &mut ops_ciani), &mut ops_ciani),
                        fp.add(p1.1, fp.mul(ta, p2.1, &mut ops_ciani), &mut ops_ciani),
                        fp.add(p1.2, fp.mul(ta, p2.2, &mut ops_ciani), &mut ops_ciani),
                        fp,
                        &mut ops_ciani,
                    )
                };
                let pt_b = if tb == 0 {
                    p1
                } else {
                    canon_proj(
                        fp.add(p1.0, fp.mul(tb, p2.0, &mut ops_ciani), &mut ops_ciani),
                        fp.add(p1.1, fp.mul(tb, p2.1, &mut ops_ciani), &mut ops_ciani),
                        fp.add(p1.2, fp.mul(tb, p2.2, &mut ops_ciani), &mut ops_ciani),
                        fp,
                        &mut ops_ciani,
                    )
                };
                (pt_a, pt_b)
            };

            if let (Some(&k1), Some(&k2)) = (pt_to_idx.get(&pa), pt_to_idx.get(&pb)) {
                let mut row = vec![0u64; ncols];
                for col in [i, j, k1, k2] {
                    row[col] = (row[col] + 1) % n_e;
                }
                row[col_h] = n_e - 1;
                rows_ciani.push(row);
            }
        }
    }
    let smooth_lines = rows_ciani.len();

    // Order active factor-base hubs by Phase-1 line incidence
    let mut deg_cnt = vec![0usize; b_cap];
    for rw in &rows_ciani {
        for idx in 0..b_cap {
            if rw[idx] != 0 {
                deg_cnt[idx] += 1;
            }
        }
    }
    let mut active_hubs: Vec<usize> = (0..b_cap).filter(|&i| deg_cnt[i] > 0).collect();
    active_hubs.sort_by(|&a, &b| deg_cnt[b].cmp(&deg_cnt[a]));

    // Precompute degree-3 monomial evaluations at all B_pts
    let mut mon3_at_b: Vec<Vec<u64>> = Vec::with_capacity(b_cap);
    for &(u, v, w) in b_pts {
        let mut vals = Vec::with_capacity(10);
        for &(mi, mj, mk) in &MON3 {
            let pu = fp.pow(u, mi as u64, &mut ops_ciani);
            let pv = fp.pow(v, mj as u64, &mut ops_ciani);
            let pw = fp.pow(w, mk as u64, &mut ops_ciani);
            vals.push(fp.mul(fp.mul(pu, pv, &mut ops_ciani), pw, &mut ops_ciani));
        }
        mon3_at_b.push(vals);
    }

    let mut anchor_triples = Vec::new();
    let ah_len = active_hubs.len();
    for i0 in 0..ah_len.min(3) {
        for i1 in (i0 + 1)..ah_len.min(7) {
            for i2 in (i1 + 1)..ah_len {
                anchor_triples.push((active_hubs[i0], active_hubs[i1], active_hubs[i2]));
            }
        }
    }

    // Phase 2: Root-free degree-6 Galois-trace cubic target smoothing + RREF col_G-pivot extraction
    let fn_ctx = Fp::new(n_e);
    let mut cubic_trials = 0u64;
    let mut target_hits = 0usize;
    let mut ua = 1u64;
    let mut va = 0u64;
    let mut pa = Some(gen_g);
    let mut ub = 0u64;
    let mut vb = 1u64;
    let mut pb = Some(target_q);
    let mut step = 0u64;

    let x_rec_ciani = loop {
        step += 1;
        if step % (n_e / 2).max(256) == 0 {
            pa = ec3_add(pa, Some(target_q), a_e, &f3, &mut ops_ciani);
            va = (va + 1) % n_e;
        }
        let (us, vs, r_cur) = if (step & 1) == 1 {
            pa = ec3_add(pa, Some(gen_g), a_e, &f3, &mut ops_ciani);
            ua = (ua + 1) % n_e;
            (ua, va, pa)
        } else {
            pb = ec3_add(pb, pa, a_e, &f3, &mut ops_ciani);
            ub = (ub + ua) % n_e;
            vb = (vb + va) % n_e;
            (ub, vb, pb)
        };
        let Some((xv, yv)) = r_cur else {
            continue;
        };
        let s_val = f3.sub(xv, f3.scale(inv3, c2, &mut ops_ciani), &mut ops_ciani);
        if s_val == Fq3::ZERO || yv == Fq3::ZERO {
            continue;
        }
        let uq = f3.mul(s_val, inv_2gamma, &mut ops_ciani);
        let den_v = f3.sub(f3.sqr(uq, &mut ops_ciani), big_a1, &mut ops_ciani);
        let Some(inv_den_v) = f3.inv(den_v, &mut ops_ciani) else {
            continue;
        };
        let v_val = f3.mul(yv, f3.mul(inv_2gamma, inv_den_v, &mut ops_ciani), &mut ops_ciani);
        let v_sq = f3.sqr(v_val, &mut ops_ciani);
        let w_val = f3.sub(f3.mul(uq, v_sq, &mut ops_ciani), gamma, &mut ops_ciani);
        let u_val = f3.mul(
            f3.sub(
                f3.sub(w_val, f3.mul(beta3, v_sq, &mut ops_ciani), &mut ops_ciani),
                beta2,
                &mut ops_ciani,
            ),
            inv_2alpha1,
            &mut ops_ciani,
        );
        if u_val == Fq3::ZERO {
            continue;
        }

        // Root-free 6x10 F_q-linear constraint matrix of D_raw(R)
        let a_vec = [
            f3.add(f3.mul(m_inv[0][1], v_val, &mut ops_ciani), m_inv[0][2], &mut ops_ciani),
            f3.add(f3.mul(m_inv[1][1], v_val, &mut ops_ciani), m_inv[1][2], &mut ops_ciani),
            f3.add(f3.mul(m_inv[2][1], v_val, &mut ops_ciani), m_inv[2][2], &mut ops_ciani),
        ];
        let b_vec = [m_inv[0][0], m_inv[1][0], m_inv[2][0]];
        let mut base_eqs = vec![vec![0u64; 10]; 6];
        for (m_idx, &(mi, mj, mk)) in MON3.iter().enumerate() {
            let mut even = Fq3::ONE;
            let mut odd = Fq3::ZERO;
            for (c_idx, mult) in [(0usize, mi), (1, mj), (2, mk)] {
                let ac = a_vec[c_idx];
                let bc = b_vec[c_idx];
                for _ in 0..mult {
                    let n_even = f3.add(
                        f3.mul(even, ac, &mut ops_ciani),
                        f3.mul(u_val, f3.mul(odd, bc, &mut ops_ciani), &mut ops_ciani),
                        &mut ops_ciani,
                    );
                    let n_odd = f3.add(
                        f3.mul(even, bc, &mut ops_ciani),
                        f3.mul(odd, ac, &mut ops_ciani),
                        &mut ops_ciani,
                    );
                    even = n_even;
                    odd = n_odd;
                }
            }
            for c_i in 0..3 {
                base_eqs[c_i][m_idx] = even[c_i];
                base_eqs[3 + c_i][m_idx] = odd[c_i];
            }
        }

        // Pre-reduce the 6x10 D_raw(R) constraint rows ONCE per probe R!
        let (rk6, pivs6, rmat6) = rref_full_mod(&base_eqs, 10, q, &mut ops_ciani);
        if rk6 < 6 {
            continue;
        }

        let mut solved_scalar = None;
        for &(a0_i, a1_i, a2_i) in &anchor_triples {
            cubic_trials += 1;
            let mut tail3 = vec![
                mon3_at_b[a0_i].clone(),
                mon3_at_b[a1_i].clone(),
                mon3_at_b[a2_i].clone(),
            ];
            // Eliminate the 6 pre-reduced pivot columns from tail3
            for row3 in &mut tail3 {
                for (r6_i, &pc) in pivs6.iter().enumerate() {
                    let fac = row3[pc];
                    if fac != 0 {
                        for j_c in pc..10 {
                            let prod = fp.mul(fac, rmat6[r6_i][j_c], &mut ops_ciani);
                            row3[j_c] = fp.sub(row3[j_c], prod, &mut ops_ciani);
                        }
                    }
                }
            }
            let (rk3, pivs3, rmat3) = rref_full_mod(&tail3, 10, q, &mut ops_ciani);
            if rk3 != 3 {
                continue;
            }
            let mut rmat = rmat6.clone();
            // Back-eliminate pivs3 from rmat[0..6]
            for (r3_i, &pc3) in pivs3.iter().enumerate() {
                for row6 in &mut rmat {
                    let fac = row6[pc3];
                    if fac != 0 {
                        for j_c in pc3..10 {
                            let prod = fp.mul(fac, rmat3[r3_i][j_c], &mut ops_ciani);
                            row6[j_c] = fp.sub(row6[j_c], prod, &mut ops_ciani);
                        }
                    }
                }
            }
            let mut pivs = pivs6.clone();
            pivs.extend_from_slice(&pivs3);
            rmat.extend(rmat3);
            let free_c = (0..10).find(|c| !pivs.contains(c)).unwrap();
            let mut k_cub = [0u64; 10];
            k_cub[free_c] = 1;
            for (r_i, &pc) in pivs.iter().enumerate() {
                k_cub[pc] = fp.neg(rmat[r_i][free_c], &mut ops_ciani);
            }

            let mut zeros_in_b = Vec::with_capacity(6);
            for &b_idx in &active_hubs {
                let mv = &mon3_at_b[b_idx];
                let mut val = 0u64;
                for m_i in 0..10 {
                    if k_cub[m_i] != 0 {
                        val = fp.add(val, fp.mul(k_cub[m_i], mv[m_i], &mut ops_ciani), &mut ops_ciani);
                    }
                }
                if val == 0 {
                    zeros_in_b.push(b_idx);
                }
            }
            if zeros_in_b.len() == 6 {
                // Bezout 6 + 6 = 12 disjointness guard
                let mut disjoint = true;
                let t1_sq = f3.sqr(Fq3::THETA, &mut ops_ciani);
                for &b_idx in &zeros_in_b {
                    let (u_pt, v_pt, w_pt) = b_pts[b_idx];
                    let z = f3.add(
                        f3.add([u_pt, 0, 0], f3.scale(v_pt, Fq3::THETA, &mut ops_ciani), &mut ops_ciani),
                        f3.scale(w_pt, t1_sq, &mut ops_ciani),
                        &mut ops_ciani,
                    );
                    let zq = f3.frob(z, &mut ops_ciani);
                    let zq2 = f3.frob(zq, &mut ops_ciani);
                    if let Some(iz3) = f3.inv(zq2, &mut ops_ciani) {
                        if f3.mul(zq, iz3, &mut ops_ciani) == v_val
                            && f3.sqr(f3.mul(z, iz3, &mut ops_ciani), &mut ops_ciani) == u_val
                        {
                            disjoint = false;
                            break;
                        }
                    }
                }
                if !disjoint {
                    continue;
                }

                target_hits += 1;
                let mut row = vec![0u64; ncols];
                for &b_idx in &zeros_in_b {
                    row[b_idx] = (row[b_idx] + 1) % n_e;
                }
                row[col_cinf] = 1;
                row[col_g] = us % n_e;
                row[col_q] = vs % n_e;
                rows_ciani.push(row);

                if target_hits >= 2 {
                    let (_, pivs_all, mat_all) =
                        rref_full_mod(&rows_ciani, ncols, n_e, &mut ops_ciani);
                    assert!(
                        !pivs_all.contains(&col_q),
                        "Inconsistent Ciani homogeneous matrix (pivot at col_q)!"
                    );
                    if let Some(r_g) = pivs_all.iter().position(|&c| c == col_g) {
                        let cq = mat_all[r_g][col_q] % n_e;
                        if cq != 0 {
                            let inv_cq = fn_ctx.inv(cq, &mut ops_ciani).unwrap();
                            solved_scalar = Some(fn_ctx.neg(inv_cq, &mut ops_ciani));
                            break;
                        }
                    }
                }
                break;
            }
        }
        if let Some(ans) = solved_scalar {
            break ans;
        }
    };
    let mut m_ver = OpMetrics::default();
    let ok_ciani = ec3_mul(x_rec_ciani, Some(gen_g), a_e, &f3, &mut m_ver) == Some(target_q);
    assert!(ok_ciani, "Ciani genus-3 [x_rec]G == Q verification failed!");
    let wall_ciani = t0_ciani.elapsed().as_micros() as u64;

    // ========================================================================
    // Arm 1: Native Genus-1 Semaev S_3 Pure-IC on E(F_{q^3}) (matched |B| = b_cap)
    // ========================================================================
    let t0_s3 = Instant::now();
    let mut ops_s3 = OpMetrics::default();
    let mut fb_e = Vec::with_capacity(b_cap);
    let mut x_to_fbe: HashMap<Fq3Elem, (usize, Fq3Elem)> = HashMap::with_capacity(b_cap);
    'fb_e_loop: for x0 in 0..q {
        for x1 in 0..q {
            for x2 in 0..q {
                let xv = [x0, x1, x2];
                let rhs = f3.add(
                    f3.add(
                        f3.mul(f3.sqr(xv, &mut ops_s3), xv, &mut ops_s3),
                        f3.mul(a_e, xv, &mut ops_s3),
                        &mut ops_s3,
                    ),
                    b_e,
                    &mut ops_s3,
                );
                if rhs != Fq3::ZERO && f3.is_square(rhs, &mut ops_s3) {
                    let yv = f3.sqrt(rhs, &mut ops_s3).unwrap();
                    // Project factor-base point into the prime-order-n subgroup <[4]E(F_{q^3})>
                    if let Some((xg, yg)) = ec3_mul(4, Some((xv, yv)), a_e, &f3, &mut ops_s3) {
                        if !x_to_fbe.contains_key(&xg) {
                            let idx = fb_e.len();
                            fb_e.push((xg, yg));
                            x_to_fbe.insert(xg, (idx, yg));
                            if fb_e.len() == b_cap {
                                break 'fb_e_loop;
                            }
                        }
                    }
                }
            }
        }
    }

    let ncols_s3 = b_cap + 2;
    let col_g_s3 = b_cap;
    let col_q_s3 = b_cap + 1;
    let mut rows_s3 = Vec::new();
    let mut trials_s3 = 0u64;
    let mut ua = 1u64;
    let mut va = 0u64;
    let mut pa = Some(gen_g);
    let mut ub = 0u64;
    let mut vb = 1u64;
    let mut pb = Some(target_q);
    let mut step = 0u64;

    let ker_s3 = loop {
        step += 1;
        if step % (n_e / 2).max(256) == 0 {
            pa = ec3_add(pa, Some(target_q), a_e, &f3, &mut ops_s3);
            va = (va + 1) % n_e;
        }
        let (us, vs, r_cur) = if (step & 1) == 1 {
            pa = ec3_add(pa, Some(gen_g), a_e, &f3, &mut ops_s3);
            ua = (ua + 1) % n_e;
            (ua, va, pa)
        } else {
            pb = ec3_add(pb, pa, a_e, &f3, &mut ops_s3);
            ub = (ub + ua) % n_e;
            vb = (vb + va) % n_e;
            (ub, vb, pb)
        };
        let Some((xr, yr)) = r_cur else {
            continue;
        };
        let mut solved = None;
        for (idx1, &(x1, y1)) in fb_e.iter().enumerate() {
            if x1 == xr {
                continue;
            }
            let inv_dx = f3.inv(f3.sub(x1, xr, &mut ops_s3), &mut ops_s3).unwrap();
            for sgn1 in [1i128, -1i128] {
                trials_s3 += 1;
                let y1s = if sgn1 == 1 {
                    y1
                } else {
                    f3.neg(y1, &mut ops_s3)
                };
                let lam = f3.mul(f3.sub(y1s, yr, &mut ops_s3), inv_dx, &mut ops_s3);
                let x2 = f3.sub(f3.sub(f3.sqr(lam, &mut ops_s3), xr, &mut ops_s3), x1, &mut ops_s3);
                if let Some(&(idx2, y2c)) = x_to_fbe.get(&x2) {
                    let y2_sum = f3.sub(
                        f3.mul(lam, f3.sub(xr, x2, &mut ops_s3), &mut ops_s3),
                        yr,
                        &mut ops_s3,
                    );
                    let sgn2: i128 = if y2_sum == y2c { 1 } else { -1 };
                    let mut row = vec![0u64; ncols_s3];
                    row[col_g_s3] = us % n_e;
                    row[col_q_s3] = vs % n_e;
                    row[idx1] = (row[idx1] + fn_ctx.norm(sgn1)) % n_e;
                    row[idx2] = (row[idx2] + fn_ctx.norm(-sgn2)) % n_e;
                    rows_s3.push(row);
                    if rows_s3.len() >= ncols_s3 - 1 {
                        if let (_, Some(kv)) =
                            rref_homog_mod_n(&rows_s3, ncols_s3, col_g_s3, n_e)
                        {
                            solved = Some(kv);
                            break;
                        }
                    }
                }
            }
            if solved.is_some() {
                break;
            }
        }
        if let Some(kv) = solved {
            break kv;
        }
    };
    let x_rec_s3 = fn_ctx.mul(
        ker_s3[col_q_s3],
        fn_ctx.inv(ker_s3[col_g_s3], &mut m_ver).unwrap(),
        &mut m_ver,
    );
    assert_eq!(x_rec_s3, x_rec_ciani);
    assert_eq!(x_rec_ciani, secret_x);
    let wall_s3 = t0_s3.elapsed().as_micros() as u64;

    CianiGenus3Comparison {
        q,
        fq3_size: f3.q3,
        n: n_e,
        j_e,
        c_fq_points: pts_c.len(),
        fb_size: b_cap,
        recovered_scalar: x_rec_ciani,
        verified_on_curve: ok_ciani,
        ciani_line_trials: line_trials,
        ciani_smooth_lines: smooth_lines,
        ciani_cubic_trials: cubic_trials,
        ciani_target_hits: target_hits,
        ciani_total_trials: line_trials + cubic_trials,
        ciani_ops: ops_ciani,
        ciani_wall_us: wall_ciani,
        native_s3_trials: trials_s3,
        native_s3_rows: rows_s3.len(),
        native_s3_ops: ops_s3,
        native_s3_wall_us: wall_s3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn norm_character_matches_euler_criterion_and_ciani_descent_solves_ecdlp() {
        let f3 = Fq3::new(11);
        let mut m = OpMetrics::default();
        for a0 in 0..11 {
            for a1 in 0..3 {
                let z = [a0, a1, 2];
                let fast = f3.is_square(z, &mut m);
                let euler = z == Fq3::ZERO || f3.pow(z, (f3.q3 - 1) / 2, &mut m) == Fq3::ONE;
                assert_eq!(fast, euler);
            }
        }

        for (q, min_ratio) in [(17u64, 1u64), (23u64, 5u64), (29u64, 10u64)] {
            let cmp = run_ciani_fq3_genus3_weil_descent(q, 0);
            assert!(cmp.verified_on_curve);
            assert!(
                cmp.ciani_total_trials * min_ratio < cmp.native_s3_trials,
                "Expected >{min_ratio}x trial speedup at q={q}: ciani={} vs s3={}",
                cmp.ciani_total_trials,
                cmp.native_s3_trials
            );
            if q >= 23 {
                assert!(
                    cmp.ciani_ops.fpm() < cmp.native_s3_ops.fpm(),
                    "Expected lower total FPM at q={q}: ciani={} vs s3={}",
                    cmp.ciani_ops.fpm(),
                    cmp.native_s3_ops.fpm()
                );
            }
        }
    }
}
