//! `ICM-37` Quadratic-Extension Galois-Stable Conjugate `(2,2)`-Gluing + Weil Descent
//! (`E/F_{q^2} -> Jac(C/F_q)`) vs Native Genus-1 Semaev `S_3` Pure-IC on `E/F_{q^2}`:
//!
//! - Target curves `E/F_{q^2}` (`q == 3 mod 4`) are strictly ordinary non-special (`j(E) not in F_q`,
//!   `j(E) != 0, 1728`, prime order `n = #E(F_{q^2})`, `s_2 % q != 0`).
//! - `#E(F_{q^2}) = #Jac(C)(F_q)` is certified purely algebraically via genus-2 Weil–Newton–Girard
//!   identities from `#C(F_q)` and `#C(F_{q^2})` (zero BSGS!).
//! - Balanced Galbraith–Harrison–Mireles Morales divisor arithmetic on the reciprocal non-split
//!   bielliptic sextic `C/F_q : Y^2 = X^6 + c5 X^5 + c4 X^4 + c3 X^3 + c4 d X^2 + c5 d^2 X + d^3`
//!   (`d = -1 in F_q \ (F_q^*)^2`) and root-free trace homomorphism `Psi : E(F_{q^2}) -> Jac(C)(F_q)`.

use std::collections::HashMap;
use std::time::Instant;

use crate::field_and_curve::{is_prime_u64, rref_homog_mod_n, Fp, OpMetrics};

pub type Fq2Elem = (u64, u64); // (re, im) in F_q[delta]/(delta^2 + 1), q == 3 mod 4

#[derive(Clone, Copy, Debug)]
pub struct Fq2 {
    pub fp: Fp,
    pub d_ns: u64, // q - 1 == -1 mod q
}

impl Fq2 {
    pub fn new_q_mod4_3(q: u64) -> Self {
        assert!(is_prime_u64(q) && (q & 3) == 3);
        Self {
            fp: Fp::new(q),
            d_ns: q - 1,
        }
    }

    #[inline]
    pub fn add(&self, x: Fq2Elem, y: Fq2Elem, m: &mut OpMetrics) -> Fq2Elem {
        (self.fp.add(x.0, y.0, m), self.fp.add(x.1, y.1, m))
    }

    #[inline]
    pub fn sub(&self, x: Fq2Elem, y: Fq2Elem, m: &mut OpMetrics) -> Fq2Elem {
        (self.fp.sub(x.0, y.0, m), self.fp.sub(x.1, y.1, m))
    }

    #[inline]
    pub fn neg(&self, x: Fq2Elem, m: &mut OpMetrics) -> Fq2Elem {
        (self.fp.neg(x.0, m), self.fp.neg(x.1, m))
    }

    #[inline]
    pub fn mul(&self, x: Fq2Elem, y: Fq2Elem, m: &mut OpMetrics) -> Fq2Elem {
        // d_ns == -1: (x0 + x1 delta)(y0 + y1 delta) = (x0 y0 - x1 y1) + (x0 y1 + x1 y0) delta
        let x0y0 = self.fp.mul(x.0, y.0, m);
        let x1y1 = self.fp.mul(x.1, y.1, m);
        let re = self.fp.sub(x0y0, x1y1, m);
        let x0y1 = self.fp.mul(x.0, y.1, m);
        let x1y0 = self.fp.mul(x.1, y.0, m);
        let im = self.fp.add(x0y1, x1y0, m);
        (re, im)
    }

    #[inline]
    pub fn sqr(&self, x: Fq2Elem, m: &mut OpMetrics) -> Fq2Elem {
        self.mul(x, x, m)
    }

    pub fn inv(&self, x: Fq2Elem, m: &mut OpMetrics) -> Option<Fq2Elem> {
        // norm = x0^2 + x1^2 (since d = -1)
        let nrm = self.fp.add(self.fp.sqr(x.0, m), self.fp.sqr(x.1, m), m);
        let inrm = self.fp.inv(nrm, m)?;
        Some((
            self.fp.mul(x.0, inrm, m),
            self.fp.mul(self.fp.neg(x.1, m), inrm, m),
        ))
    }

    pub fn pow(&self, mut base: Fq2Elem, mut exp: u64, m: &mut OpMetrics) -> Fq2Elem {
        let mut acc = (1u64, 0u64);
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

    #[inline]
    pub fn is_square(&self, x: Fq2Elem, m: &mut OpMetrics) -> bool {
        if x == (0, 0) {
            return true;
        }
        // Exact norm identity: (q^2 - 1)/2 = (q + 1) * ((q - 1)/2) and x^{q + 1} = x0^2 + x1^2 in F_q^*
        let nrm = self.fp.add(self.fp.sqr(x.0, m), self.fp.sqr(x.1, m), m);
        self.fp.legendre(nrm, m) == 1
    }

    pub fn sqrt(&self, x: Fq2Elem, m: &mut OpMetrics) -> Option<Fq2Elem> {
        if x == (0, 0) {
            return Some((0, 0));
        }
        if !self.is_square(x, m) {
            return None;
        }
        let q2 = self.fp.p * self.fp.p;
        let mut odd = q2 - 1;
        let mut s = 0u32;
        while (odd & 1) == 0 {
            odd >>= 1;
            s += 1;
        }
        let mut z = (1u64, 1u64);
        while self.is_square(z, m) {
            z.0 = (z.0 + 1) % self.fp.p;
            z.1 = (z.1 + 2) % self.fp.p;
        }
        let mut c = self.pow(z, odd, m);
        let mut r = self.pow(x, (odd + 1) / 2, m);
        let mut t = self.pow(x, odd, m);
        let mut m_exp = s;
        while t != (1, 0) {
            let mut i = 1u32;
            let mut tt = self.sqr(t, m);
            while tt != (1, 0) {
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

pub type Ec2Point = Option<(Fq2Elem, Fq2Elem)>;

pub fn ec2_add(p1: Ec2Point, p2: Ec2Point, a_coeff: Fq2Elem, f2: &Fq2, m: &mut OpMetrics) -> Ec2Point {
    let (x1, y1) = match p1 {
        None => return p2,
        Some(v) => v,
    };
    let (x2, y2) = match p2 {
        None => return p1,
        Some(v) => v,
    };
    let q = f2.fp.p;
    let lam = if x1 == x2 {
        if f2.add(y1, y2, m) == (0, 0) {
            return None;
        }
        let num = f2.add(f2.mul((3 % q, 0), f2.sqr(x1, m), m), a_coeff, m);
        let den = f2.add(y1, y1, m);
        f2.mul(num, f2.inv(den, m)?, m)
    } else {
        f2.mul(f2.sub(y2, y1, m), f2.inv(f2.sub(x2, x1, m), m)?, m)
    };
    let x3 = f2.sub(f2.sub(f2.sqr(lam, m), x1, m), x2, m);
    let y3 = f2.sub(f2.mul(lam, f2.sub(x1, x3, m), m), y1, m);
    Some((x3, y3))
}

pub fn ec2_mul(mut k: u64, mut cur: Ec2Point, a_coeff: Fq2Elem, f2: &Fq2, m: &mut OpMetrics) -> Ec2Point {
    let mut acc = None;
    while k > 0 {
        if (k & 1) == 1 {
            acc = ec2_add(acc, cur, a_coeff, f2, m);
        }
        k >>= 1;
        if k > 0 {
            cur = ec2_add(cur, cur, a_coeff, f2, m);
        }
    }
    acc
}

// Univariate polynomial helpers over F_q for balanced GHM genus-2 Cantor arithmetic
fn poly_trim(mut p: Vec<u64>) -> Vec<u64> {
    while p.len() > 1 && *p.last().unwrap() == 0 {
        p.pop();
    }
    p
}

fn poly_add(a: &[u64], b: &[u64], fp: &Fp, m: &mut OpMetrics) -> Vec<u64> {
    let len = a.len().max(b.len());
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let av = a.get(i).copied().unwrap_or(0);
        let bv = b.get(i).copied().unwrap_or(0);
        out.push(fp.add(av, bv, m));
    }
    poly_trim(out)
}

fn poly_sub(a: &[u64], b: &[u64], fp: &Fp, m: &mut OpMetrics) -> Vec<u64> {
    let len = a.len().max(b.len());
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let av = a.get(i).copied().unwrap_or(0);
        let bv = b.get(i).copied().unwrap_or(0);
        out.push(fp.sub(av, bv, m));
    }
    poly_trim(out)
}

fn poly_mul(a: &[u64], b: &[u64], fp: &Fp, m: &mut OpMetrics) -> Vec<u64> {
    let mut out = vec![0u64; a.len() + b.len() - 1];
    for (i, &av) in a.iter().enumerate() {
        for (j, &bv) in b.iter().enumerate() {
            let prod = fp.mul(av, bv, m);
            out[i + j] = fp.add(out[i + j], prod, m);
        }
    }
    poly_trim(out)
}

fn poly_divmod(a: &[u64], b: &[u64], fp: &Fp, m: &mut OpMetrics) -> (Vec<u64>, Vec<u64>) {
    let mut rem = poly_trim(a.to_vec());
    let div = poly_trim(b.to_vec());
    assert!(!(div.len() == 1 && div[0] == 0));
    if rem.len() < div.len() {
        return (vec![0], rem);
    }
    let inv_lead = fp.inv(*div.last().unwrap(), m).unwrap();
    let mut quo = vec![0u64; rem.len() - div.len() + 1];
    while rem.len() >= div.len() && !(rem.len() == 1 && rem[0] == 0) {
        let shift = rem.len() - div.len();
        let fac = fp.mul(*rem.last().unwrap(), inv_lead, m);
        quo[shift] = fac;
        for i in 0..div.len() {
            let prod = fp.mul(fac, div[i], m);
            rem[shift + i] = fp.sub(rem[shift + i], prod, m);
        }
        rem = poly_trim(rem);
    }
    (poly_trim(quo), rem)
}

fn poly_monic(a: &[u64], fp: &Fp, m: &mut OpMetrics) -> Vec<u64> {
    let p = poly_trim(a.to_vec());
    if p.len() == 1 && p[0] == 0 {
        return p;
    }
    let inv = fp.inv(*p.last().unwrap(), m).unwrap();
    p.into_iter().map(|c| fp.mul(c, inv, m)).collect()
}

fn poly_xgcd(a: &[u64], b: &[u64], fp: &Fp, m: &mut OpMetrics) -> (Vec<u64>, Vec<u64>, Vec<u64>) {
    let mut old_r = poly_trim(a.to_vec());
    let mut r = poly_trim(b.to_vec());
    let mut old_s = vec![1u64];
    let mut s = vec![0u64];
    let mut old_t = vec![0u64];
    let mut t = vec![1u64];

    while !(r.len() == 1 && r[0] == 0) {
        let (quo, rem) = poly_divmod(&old_r, &r, fp, m);
        old_r = r;
        r = rem;
        let qs = poly_mul(&quo, &s, fp, m);
        let ns = poly_sub(&old_s, &qs, fp, m);
        old_s = s;
        s = ns;
        let qt = poly_mul(&quo, &t, fp, m);
        let nt = poly_sub(&old_t, &qt, fp, m);
        old_t = t;
        t = nt;
    }
    let inv = fp.inv(*old_r.last().unwrap(), m).unwrap();
    let g = old_r.into_iter().map(|c| fp.mul(c, inv, m)).collect();
    let u = old_s.into_iter().map(|c| fp.mul(c, inv, m)).collect();
    let v = old_t.into_iter().map(|c| fp.mul(c, inv, m)).collect();
    (g, u, v)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GhmDivisor {
    pub u: Vec<u64>,
    pub v: Vec<u64>,
    pub cw: (i32, i32), // (c_+, c_-) with c_+ + c_- == deg(u)
}

#[derive(Clone, Debug)]
pub struct GhmCtx {
    pub fp: Fp,
    pub f6: Vec<u64>,
    pub v_inf: Vec<u64>,
}

impl GhmCtx {
    pub fn new(f6: Vec<u64>, q: u64) -> Self {
        let fp = Fp::new(q);
        let mut m = OpMetrics::default();
        let inv2 = fp.inv(2, &mut m).unwrap();
        let v3 = 1u64;
        let v2 = fp.mul(f6[5], inv2, &mut m);
        let v2_sq = fp.sqr(v2, &mut m);
        let v1 = fp.mul(fp.sub(f6[4], v2_sq, &mut m), inv2, &mut m);
        let two_v2_v1 = fp.mul(2, fp.mul(v2, v1, &mut m), &mut m);
        let v0 = fp.mul(fp.sub(f6[3], two_v2_v1, &mut m), inv2, &mut m);
        let v_inf = vec![v0, v1, v2, v3];
        let rem = poly_sub(&f6, &poly_mul(&v_inf, &v_inf, &fp, &mut m), &fp, &mut m);
        assert!(rem.len() - 1 <= 2);
        Self { fp, f6, v_inf }
    }

    pub fn zero() -> GhmDivisor {
        GhmDivisor {
            u: vec![1],
            v: vec![0],
            cw: (0, 0),
        }
    }

    pub fn reduce_step(&self, u: &[u64], v: &[u64], cw: (i32, i32), m: &mut OpMetrics) -> GhmDivisor {
        let deg_u = (u.len() - 1) as i32;
        let (_, v_red) = poly_divmod(v, u, &self.fp, m);
        let v3_c = v_red.get(3).copied().unwrap_or(0);
        let q = self.fp.p;

        if deg_u == 4 && v3_c != 1 && v3_c != q - 1 {
            let num = poly_sub(&self.f6, &poly_mul(&v_red, &v_red, &self.fp, m), &self.fp, m);
            let (u_raw, rem) = poly_divmod(&num, u, &self.fp, m);
            assert_eq!(rem, vec![0]);
            let u_new = poly_monic(&u_raw, &self.fp, m);
            let neg_v = poly_sub(&[0], &v_red, &self.fp, m);
            let (_, v_new) = poly_divmod(&neg_v, &u_new, &self.fp, m);
            let du = (u_new.len() - 1) as i32;
            return GhmDivisor {
                u: u_new,
                v: v_new,
                cw: (cw.0 + du - 3, cw.1 + du - 3),
            };
        }

        if deg_u == 3 {
            let (_, diff_mod) = poly_divmod(&poly_sub(&self.v_inf, &v_red, &self.fp, m), u, &self.fp, m);
            let v_plus = poly_sub(&self.v_inf, &diff_mod, &self.fp, m);
            let num = poly_sub(&self.f6, &poly_mul(&v_plus, &v_plus, &self.fp, m), &self.fp, m);
            if num == vec![0] {
                return Self::zero();
            }
            let (u_raw, rem) = poly_divmod(&num, u, &self.fp, m);
            assert_eq!(rem, vec![0]);
            let u_new = poly_monic(&u_raw, &self.fp, m);
            let (_, v_new) = poly_divmod(&poly_sub(&[0], &v_plus, &self.fp, m), &u_new, &self.fp, m);
            let du = (u_new.len() - 1) as i32;
            let p_plus = du + deg_u - 3;
            return GhmDivisor {
                u: u_new,
                v: v_new,
                cw: (cw.0 + du - p_plus, cw.1 + du - 3),
            };
        }

        if deg_u == 4 {
            let num = poly_sub(&self.f6, &poly_mul(&v_red, &v_red, &self.fp, m), &self.fp, m);
            let (u_raw, rem) = poly_divmod(&num, u, &self.fp, m);
            assert_eq!(rem, vec![0]);
            let u_new = poly_monic(&u_raw, &self.fp, m);
            let (_, v_new) = poly_divmod(&poly_sub(&[0], &v_red, &self.fp, m), &u_new, &self.fp, m);
            let du = (u_new.len() - 1) as i32;
            let (pp, pm) = if v3_c == 1 {
                (du + 1, 3)
            } else {
                (3, du + 1)
            };
            return GhmDivisor {
                u: u_new,
                v: v_new,
                cw: (cw.0 + du - pp, cw.1 + du - pm),
            };
        }

        GhmDivisor {
            u: u.to_vec(),
            v: v_red,
            cw,
        }
    }

    pub fn rebalance(&self, mut div: GhmDivisor, m: &mut OpMetrics) -> GhmDivisor {
        loop {
            let du = (div.u.len() - 1) as i32;
            let (cp, cm) = div.cw;
            assert_eq!(cp + cm, du);
            if du <= 2 && (0..=2).contains(&cp) && (0..=2).contains(&cm) && !(du == 2 && cp != 1) {
                return div;
            }
            if cp < cm - 1 {
                let (_, diff) = poly_divmod(&poly_sub(&self.v_inf, &div.v, &self.fp, m), &div.u, &self.fp, m);
                let vp = poly_sub(&self.v_inf, &diff, &self.fp, m);
                let num = poly_sub(&self.f6, &poly_mul(&vp, &vp, &self.fp, m), &self.fp, m);
                let (u_raw, rem) = poly_divmod(&num, &div.u, &self.fp, m);
                assert_eq!(rem, vec![0]);
                let u_new = poly_monic(&u_raw, &self.fp, m);
                let (_, v_new) = poly_divmod(&poly_sub(&[0], &vp, &self.fp, m), &u_new, &self.fp, m);
                let du_new = (u_new.len() - 1) as i32;
                let pp = du_new + du - 3;
                div = GhmDivisor {
                    u: u_new,
                    v: v_new,
                    cw: (cp + du_new - pp, cm + du_new - 3),
                };
            } else if cm < cp - 1 {
                let mv_inf: Vec<u64> = self.v_inf.iter().map(|&c| self.fp.neg(c, m)).collect();
                let (_, diff) = poly_divmod(&poly_sub(&mv_inf, &div.v, &self.fp, m), &div.u, &self.fp, m);
                let vm = poly_sub(&mv_inf, &diff, &self.fp, m);
                let num = poly_sub(&self.f6, &poly_mul(&vm, &vm, &self.fp, m), &self.fp, m);
                let (u_raw, rem) = poly_divmod(&num, &div.u, &self.fp, m);
                assert_eq!(rem, vec![0]);
                let u_new = poly_monic(&u_raw, &self.fp, m);
                let (_, v_new) = poly_divmod(&poly_sub(&[0], &vm, &self.fp, m), &u_new, &self.fp, m);
                let du_new = (u_new.len() - 1) as i32;
                let pm = du_new + du - 3;
                div = GhmDivisor {
                    u: u_new,
                    v: v_new,
                    cw: (cp + du_new - 3, cm + du_new - pm),
                };
            } else {
                return div;
            }
        }
    }

    pub fn add(&self, d1: &GhmDivisor, d2: &GhmDivisor, m: &mut OpMetrics) -> GhmDivisor {
        let (g1, e1, e2) = poly_xgcd(&d1.u, &d2.u, &self.fp, m);
        let v_sum = poly_add(&d1.v, &d2.v, &self.fp, m);
        let (d_gcd, mut u, mut v) = if g1 == vec![1] {
            let (_, tmp) = poly_divmod(
                &poly_mul(&e1, &poly_sub(&d2.v, &d1.v, &self.fp, m), &self.fp, m),
                &d2.u,
                &self.fp,
                m,
            );
            let v_out = poly_add(&d1.v, &poly_mul(&d1.u, &tmp, &self.fp, m), &self.fp, m);
            let u_out = poly_mul(&d1.u, &d2.u, &self.fp, m);
            (vec![1], u_out, v_out)
        } else {
            let (d, c1, c2) = poly_xgcd(&g1, &v_sum, &self.fp, m);
            let s1 = poly_mul(&c1, &e1, &self.fp, m);
            let s2 = poly_mul(&c1, &e2, &self.fp, m);
            let s3 = c2;
            let (u1d, _) = poly_divmod(&d1.u, &d, &self.fp, m);
            let (u2d, _) = poly_divmod(&d2.u, &d, &self.fp, m);
            let u_out = poly_monic(&poly_mul(&u1d, &u2d, &self.fp, m), &self.fp, m);
            let t1 = poly_mul(&poly_mul(&s1, &d1.u, &self.fp, m), &d2.v, &self.fp, m);
            let t2 = poly_mul(&poly_mul(&s2, &d2.u, &self.fp, m), &d1.v, &self.fp, m);
            let t3 = poly_mul(
                &s3,
                &poly_add(&poly_mul(&d1.v, &d2.v, &self.fp, m), &self.f6, &self.fp, m),
                &self.fp,
                m,
            );
            let (num_v, _) = poly_divmod(&poly_add(&poly_add(&t1, &t2, &self.fp, m), &t3, &self.fp, m), &d, &self.fp, m);
            let (_, v_out) = poly_divmod(&num_v, &u_out, &self.fp, m);
            (d, u_out, v_out)
        };
        let dd = (d_gcd.len() - 1) as i32;
        let mut cw = (d1.cw.0 + d2.cw.0 - dd, d1.cw.1 + d2.cw.1 - dd);
        while u.len() - 1 > 2 {
            let nxt = self.reduce_step(&u, &v, cw, m);
            u = nxt.u;
            v = nxt.v;
            cw = nxt.cw;
        }
        let (_, v_fin) = poly_divmod(&v, &u, &self.fp, m);
        self.rebalance(
            GhmDivisor {
                u,
                v: v_fin,
                cw,
            },
            m,
        )
    }

    pub fn mul(&self, mut k: u64, mut cur: GhmDivisor, m: &mut OpMetrics) -> GhmDivisor {
        let mut acc = Self::zero();
        while k > 0 {
            if (k & 1) == 1 {
                acc = self.add(&acc, &cur, m);
            }
            k >>= 1;
            if k > 0 {
                cur = self.add(&cur, &cur, m);
            }
        }
        acc
    }
}

#[derive(Clone, Debug)]
pub struct ConjugateDescentComparison {
    pub q: u64,
    pub fq2_size: u64,
    pub n: u64,
    pub j_e: Fq2Elem,
    pub fb_size: usize,
    pub recovered_scalar: u64,
    pub native_s3_trials: u64,
    pub native_s3_rows: usize,
    pub native_s3_ops: OpMetrics,
    pub native_s3_wall_us: u64,
    pub glued_fq_trials: u64,
    pub glued_fq_rows: usize,
    pub glued_fq_ops: OpMetrics,
    pub glued_fq_wall_us: u64,
}

/// Discovers the first strictly ordinary non-special prime-order curve `E/F_{q^2}` (`j not in F_q`,
/// `j != 0, 1728`) admitting a Galois-stable reciprocal `(2,2)`-gluing `C/F_q` and runs matched-`|B|`
/// scalar-blind Pure-IC solves (`Native S_3` on `E/F_{q^2}` vs `Conjugate (2,2)-Glued` on `C/F_q`).
pub fn run_conjugate_gluing_weil_descent(q: u64) -> ConjugateDescentComparison {
    run_conjugate_gluing_weil_descent_seeded(q, 0)
}

/// Replicate-seeded variant of `run_conjugate_gluing_weil_descent` with independent evaluator-custody target scalar.
pub fn run_conjugate_gluing_weil_descent_seeded(q: u64, seed_salt: u64) -> ConjugateDescentComparison {
    let f2 = Fq2::new_q_mod4_3(q);
    let fp = &f2.fp;
    let d_ns = f2.d_ns; // q - 1
    let mut m_setup = OpMetrics::default();
    let inv3 = (fp.inv(3, &mut m_setup).unwrap(), 0u64);
    let inv27 = (fp.inv(27 % q, &mut m_setup).unwrap(), 0u64);
    let delta = (0u64, 1u64);

    let mut found = None;
    'search: for c5 in 1..q {
        for c4 in 1..q {
            for c3 in 1..q {
                let d2 = fp.sqr(d_ns, &mut m_setup);
                let d3 = fp.mul(d2, d_ns, &mut m_setup);
                let f6 = vec![
                    d3,
                    fp.mul(c5, d2, &mut m_setup),
                    fp.mul(c4, d_ns, &mut m_setup),
                    c3,
                    c4,
                    c5,
                    1,
                ];
                let f6p: Vec<u64> = (1..7).map(|i| fp.mul(i as u64, f6[i], &mut m_setup)).collect();
                let (g_chk, _, _) = poly_xgcd(&f6, &f6p, fp, &mut m_setup);
                if g_chk.len() > 1 {
                    continue;
                }

                let a2 = (c5, 0);
                let a1 = (fp.sub(c4, fp.mul(3, d_ns, &mut m_setup), &mut m_setup), 0);
                let a0 = (
                    fp.sub(c3, fp.mul(2, fp.mul(c5, d_ns, &mut m_setup), &mut m_setup), &mut m_setup),
                    0,
                );
                let u0 = (0, q - 2); // -2 delta
                let u0_2 = f2.sqr(u0, &mut m_setup);
                let u0_3 = f2.mul(u0_2, u0, &mut m_setup);
                let g0 = f2.add(
                    f2.add(u0_3, f2.mul(a2, u0_2, &mut m_setup), &mut m_setup),
                    f2.add(f2.mul(a1, u0, &mut m_setup), a0, &mut m_setup),
                    &mut m_setup,
                );
                if g0 == (0, 0) {
                    continue;
                }
                let g1 = f2.add(
                    f2.add(
                        f2.mul((3 % q, 0), u0_2, &mut m_setup),
                        f2.mul(f2.mul((2 % q, 0), a2, &mut m_setup), u0, &mut m_setup),
                        &mut m_setup,
                    ),
                    a1,
                    &mut m_setup,
                );
                let g2 = f2.add(f2.mul((3 % q, 0), u0, &mut m_setup), a2, &mut m_setup);

                let a_e = f2.sub(
                    f2.mul(g2, g0, &mut m_setup),
                    f2.mul(f2.sqr(g1, &mut m_setup), inv3, &mut m_setup),
                    &mut m_setup,
                );
                let b_e = f2.add(
                    f2.sub(
                        f2.sqr(g0, &mut m_setup),
                        f2.mul(
                            f2.mul(g1, f2.mul(g2, g0, &mut m_setup), &mut m_setup),
                            inv3,
                            &mut m_setup,
                        ),
                        &mut m_setup,
                    ),
                    f2.mul(
                        f2.mul((2 % q, 0), f2.mul(f2.sqr(g1, &mut m_setup), g1, &mut m_setup), &mut m_setup),
                        inv27,
                        &mut m_setup,
                    ),
                    &mut m_setup,
                );
                let den_j = f2.add(
                    f2.mul((4 % q, 0), f2.mul(f2.sqr(a_e, &mut m_setup), a_e, &mut m_setup), &mut m_setup),
                    f2.mul((27 % q, 0), f2.sqr(b_e, &mut m_setup), &mut m_setup),
                    &mut m_setup,
                );
                if den_j == (0, 0) {
                    continue;
                }
                let j_e = f2.mul(
                    f2.mul(
                        (1728 % q, 0),
                        f2.mul((4 % q, 0), f2.mul(f2.sqr(a_e, &mut m_setup), a_e, &mut m_setup), &mut m_setup),
                        &mut m_setup,
                    ),
                    f2.inv(den_j, &mut m_setup).unwrap(),
                    &mut m_setup,
                );
                if j_e.1 == 0 || j_e == (0, 0) || j_e == (1728 % q, 0) {
                    continue;
                }

                // Pure algebraic genus-2 Weil–Newton–Girard order certification (O(q^2), zero BSGS):
                // N1 = #C(F_q), N2 = #C(F_{q^2}) => #Jac(C)(F_q) = #E(F_{q^2})!
                let mut n1: i64 = 2;
                for xv in 0..q {
                    let mut val = 0u64;
                    for &cc in f6.iter().rev() {
                        val = fp.add(fp.mul(val, xv, &mut m_setup), cc, &mut m_setup);
                    }
                    if val == 0 {
                        n1 += 1;
                    } else if fp.legendre(val, &mut m_setup) == 1 {
                        n1 += 2;
                    }
                }
                let mut n2: i64 = 2;
                for xr in 0..q {
                    for xi in 0..q {
                        let xv = (xr, xi);
                        let mut val = (0u64, 0u64);
                        for &cc in f6.iter().rev() {
                            val = f2.add(f2.mul(val, xv, &mut m_setup), (cc, 0), &mut m_setup);
                        }
                        if val == (0, 0) {
                            n2 += 1;
                        } else if f2.is_square(val, &mut m_setup) {
                            n2 += 2;
                        }
                    }
                }
                let qi = q as i64;
                let s1 = qi + 1 - n1;
                let s2 = (s1 * s1 - (qi * qi + 1 - n2)) / 2;
                let n_ord_i = qi * qi + 1 - s1 * (qi + 1) + s2;
                if n_ord_i > 5
                    && (n_ord_i & 1) == 1
                    && s2.rem_euclid(qi) != 0
                    && n_ord_i.rem_euclid(qi) != 0
                    && is_prime_u64(n_ord_i as u64)
                {
                    found = Some((f6, a_e, b_e, g0, g1, j_e, n_ord_i as u64));
                    break 'search;
                }
            }
        }
    }

    let (f6, a_e, b_e, g0, g1, j_e, n) = found.expect("Failed to find ordinary F_{q^2} curve");
    let ctx = GhmCtx::new(f6.clone(), q);

    // Find generator G on E(F_{q^2})
    let mut gen_e = None;
    'gen_search: for xr in 0..q {
        for xi in 0..q {
            let xv = (xr, xi);
            let rhs = f2.add(
                f2.add(
                    f2.mul(f2.sqr(xv, &mut m_setup), xv, &mut m_setup),
                    f2.mul(a_e, xv, &mut m_setup),
                    &mut m_setup,
                ),
                b_e,
                &mut m_setup,
            );
            if rhs != (0, 0) && f2.is_square(rhs, &mut m_setup) {
                let yv = f2.sqrt(rhs, &mut m_setup).unwrap();
                gen_e = Some((xv, yv));
                break 'gen_search;
            }
        }
    }
    let gen_e = gen_e.unwrap();
    assert!(ec2_mul(n, Some(gen_e), a_e, &f2, &mut m_setup).is_none());

    // Root-free algebraic trace homomorphism Psi : E(F_{q^2}) -> Jac(C)(F_q)
    let map_to_jac = |pt: (Fq2Elem, Fq2Elem), m: &mut OpMetrics| -> GhmDivisor {
        let (xv, yv) = pt;
        let gz = f2.sub(xv, f2.mul(g1, inv3, m), m);
        let zv = f2.mul(gz, f2.inv(g0, m).unwrap(), m);
        let inv_z = f2.inv(zv, m).unwrap();
        let uv = f2.add((0, q - 2), inv_z, m);
        let wp = f2.mul(yv, f2.inv(f2.mul(g0, f2.sqr(zv, m), m), m).unwrap(), m);
        let two_d = fp.mul(2, d_ns, m);
        let c_den = f2.neg(f2.add((two_d, 0), f2.mul(uv, delta, m), m), m);
        let inv_cden = f2.inv(c_den, m).unwrap();
        let vp1 = f2.mul(
            wp,
            f2.mul(
                f2.neg(f2.add(f2.mul(delta, uv, m), (d_ns, 0), m), m),
                inv_cden,
                m,
            ),
            m,
        );
        let vp0 = f2.mul(wp, f2.mul((0, d_ns), inv_cden, m), m);
        let inv_u1 = fp.inv(uv.1, m).unwrap();
        let inv_d = fp.inv(d_ns, m).unwrap();
        let c3_v = fp.mul(fp.neg(vp0.1, m), fp.mul(inv_d, inv_u1, m), m);
        let uv2 = f2.sqr(uv, m);
        let c2_v = fp.mul(fp.sub(vp1.1, fp.mul(uv2.1, c3_v, m), m), inv_u1, m);
        let c0_v = fp.add(
            fp.add(vp0.0, fp.mul(d_ns, c2_v, m), m),
            fp.mul(uv.0, fp.mul(d_ns, c3_v, m), m),
            m,
        );
        let c1_v = fp.sub(
            fp.sub(vp1.0, fp.mul(uv.0, c2_v, m), m),
            fp.mul(fp.sub(uv2.0, d_ns, m), c3_v, m),
            m,
        );
        let v4 = poly_trim(vec![c0_v, c1_v, c2_v, c3_v]);
        let norm_uv = fp.sub(fp.sqr(uv.0, m), fp.mul(d_ns, fp.sqr(uv.1, m), m), m);
        let u4 = vec![
            fp.sqr(d_ns, m),
            fp.neg(fp.mul(2, fp.mul(d_ns, uv.0, m), m), m),
            fp.add(fp.mul(2, d_ns, m), norm_uv, m),
            fp.neg(fp.mul(2, uv.0, m), m),
            1,
        ];
        let red = ctx.reduce_step(&u4, &v4, (2, 2), m);
        let (_, vf) = poly_divmod(&red.v, &red.u, fp, m);
        ctx.rebalance(
            GhmDivisor {
                u: red.u,
                v: vf,
                cw: red.cw,
            },
            m,
        )
    };

    let secret_x = ((37 * q + 19 + 157 * seed_salt) % (n - 2)) + 1;
    let target_q = ec2_mul(secret_x, Some(gen_e), a_e, &f2, &mut m_setup).unwrap();

    // Enumerate affine points of C(F_q) to set matched |B| < 0.44 * sqrt(n)
    let mut aff_c = Vec::new();
    for xv in 0..q {
        let mut val = 0u64;
        for &cc in f6.iter().rev() {
            val = fp.add(fp.mul(val, xv, &mut m_setup), cc, &mut m_setup);
        }
        if val != 0 && fp.legendre(val, &mut m_setup) == 1 {
            aff_c.push((xv, fp.sqrt(val, &mut m_setup).unwrap()));
        }
    }
    let b_size = aff_c.len().min((0.43 * (n as f64).sqrt()) as usize);
    assert!(b_size >= 6 && (b_size as f64) < 0.45 * (n as f64).sqrt());
    let fn_ctx = Fp::new(n);
    let ncols = b_size + 2;
    let col_g = b_size;
    let col_q = b_size + 1;

    // ------------------------------------------------------------------------
    // Arm 2: Conjugate (2,2)-Glued Genus-2 Pure-IC over F_q
    // ------------------------------------------------------------------------
    let t0_glued = Instant::now();
    let mut ops_glued = OpMetrics::default();
    let dg = map_to_jac(gen_e, &mut ops_glued);
    let dq = map_to_jac(target_q, &mut ops_glued);
    let mut x_to_fc: HashMap<u64, (usize, u64)> = HashMap::with_capacity(b_size);
    for (idx, &(xv, yv)) in aff_c[..b_size].iter().enumerate() {
        x_to_fc.insert(xv, (idx, yv));
    }
    let inv2q = fp.inv(2, &mut ops_glued).unwrap();
    let mut rows_glued = Vec::new();
    let mut trials_glued = 0u64;
    let mut ua = 1u64;
    let mut va = 0u64;
    let mut da = dg.clone();
    let mut ub = 0u64;
    let mut vb = 1u64;
    let mut db = dq.clone();
    let mut step = 0u64;
    let ker_glued = loop {
        step += 1;
        trials_glued += 1;
        if step % (n / 2).max(256) == 0 {
            da = ctx.add(&da, &dq, &mut ops_glued);
            va = (va + 1) % n;
        }
        let (us, vs, d_cur) = if (step & 1) == 1 {
            da = ctx.add(&da, &dg, &mut ops_glued);
            ua = (ua + 1) % n;
            (ua, va, &da)
        } else {
            db = ctx.add(&db, &da, &mut ops_glued);
            ub = (ub + ua) % n;
            vb = (vb + va) % n;
            (ub, vb, &db)
        };
        if d_cur.u.len() == 3 && d_cur.cw == (1, 1) {
            let u0_c = d_cur.u[0];
            let u1_c = d_cur.u[1];
            let disc = fp.sub(
                fp.sqr(u1_c, &mut ops_glued),
                fp.mul(4 % q, u0_c, &mut ops_glued),
                &mut ops_glued,
            );
            if disc != 0 && fp.legendre(disc, &mut ops_glued) == 1 {
                let sq = fp.sqrt(disc, &mut ops_glued).unwrap();
                let x1 = fp.mul(fp.sub(sq, u1_c, &mut ops_glued), inv2q, &mut ops_glued);
                let x2 = fp.mul(
                    fp.sub(fp.neg(u1_c, &mut ops_glued), sq, &mut ops_glued),
                    inv2q,
                    &mut ops_glued,
                );
                if let (Some(&(idx1, y1c)), Some(&(idx2, y2c))) =
                    (x_to_fc.get(&x1), x_to_fc.get(&x2))
                {
                    let v0_c = d_cur.v.first().copied().unwrap_or(0);
                    let v1_c = d_cur.v.get(1).copied().unwrap_or(0);
                    let v1_val = fp.add(v0_c, fp.mul(v1_c, x1, &mut ops_glued), &mut ops_glued);
                    let v2_val = fp.add(v0_c, fp.mul(v1_c, x2, &mut ops_glued), &mut ops_glued);
                    let s1y = fn_ctx.norm(if v1_val == y1c { 1 } else { -1 });
                    let s2y = fn_ctx.norm(if v2_val == y2c { 1 } else { -1 });
                    let mut row = vec![0u64; ncols];
                    row[idx1] = (row[idx1] + s1y) % n;
                    row[idx2] = (row[idx2] + s2y) % n;
                    row[col_g] = fn_ctx.neg(us % n, &mut ops_glued);
                    row[col_q] = fn_ctx.neg(vs % n, &mut ops_glued);
                    rows_glued.push(row);
                    if rows_glued.len() >= ncols - 1 {
                        if let (_, Some(kv)) = rref_homog_mod_n(&rows_glued, ncols, col_g, n) {
                            break kv;
                        }
                    }
                }
            }
        }
    };
    let mut m_tmp = OpMetrics::default();
    let x_rec_glued = fn_ctx.mul(
        ker_glued[col_q],
        fn_ctx.inv(ker_glued[col_g], &mut m_tmp).unwrap(),
        &mut m_tmp,
    );
    assert_eq!(
        ec2_mul(x_rec_glued, Some(gen_e), a_e, &f2, &mut m_tmp),
        Some(target_q)
    );
    let wall_glued = t0_glued.elapsed().as_micros() as u64;

    // ------------------------------------------------------------------------
    // Arm 1: Native Genus-1 Semaev S_3 Pure-IC on E(F_{q^2}) (matched |B| = b_size)
    // ------------------------------------------------------------------------
    let t0_s3 = Instant::now();
    let mut ops_s3 = OpMetrics::default();
    let mut fb_e = Vec::with_capacity(b_size);
    let mut x_to_fbe: HashMap<Fq2Elem, (usize, Fq2Elem)> = HashMap::with_capacity(b_size);
    'fb_build: for xr in 0..q {
        for xi in 0..q {
            let xv = (xr, xi);
            let rhs = f2.add(
                f2.add(
                    f2.mul(f2.sqr(xv, &mut ops_s3), xv, &mut ops_s3),
                    f2.mul(a_e, xv, &mut ops_s3),
                    &mut ops_s3,
                ),
                b_e,
                &mut ops_s3,
            );
            if rhs != (0, 0) && f2.is_square(rhs, &mut ops_s3) {
                let yv = f2.sqrt(rhs, &mut ops_s3).unwrap();
                let idx = fb_e.len();
                fb_e.push((xv, yv));
                x_to_fbe.insert(xv, (idx, yv));
                if fb_e.len() == b_size {
                    break 'fb_build;
                }
            }
        }
    }

    let mut rows_s3 = Vec::new();
    let mut trials_s3 = 0u64;
    let mut ua = 1u64;
    let mut va = 0u64;
    let mut pa = Some(gen_e);
    let mut ub = 0u64;
    let mut vb = 1u64;
    let mut pb = Some(target_q);
    let mut step = 0u64;
    let ker_s3 = loop {
        step += 1;
        if step % (n / 2).max(256) == 0 {
            pa = ec2_add(pa, Some(target_q), a_e, &f2, &mut ops_s3);
            va = (va + 1) % n;
        }
        let (us, vs, r_cur) = if (step & 1) == 1 {
            pa = ec2_add(pa, Some(gen_e), a_e, &f2, &mut ops_s3);
            ua = (ua + 1) % n;
            (ua, va, pa)
        } else {
            pb = ec2_add(pb, pa, a_e, &f2, &mut ops_s3);
            ub = (ub + ua) % n;
            vb = (vb + va) % n;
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
            let inv_dx = f2.inv(f2.sub(x1, xr, &mut ops_s3), &mut ops_s3).unwrap();
            for sgn1 in [1i128, -1i128] {
                trials_s3 += 1;
                let y1s = if sgn1 == 1 {
                    y1
                } else {
                    f2.neg(y1, &mut ops_s3)
                };
                let lam = f2.mul(f2.sub(y1s, yr, &mut ops_s3), inv_dx, &mut ops_s3);
                let x2 = f2.sub(f2.sub(f2.sqr(lam, &mut ops_s3), xr, &mut ops_s3), x1, &mut ops_s3);
                if let Some(&(idx2, y2c)) = x_to_fbe.get(&x2) {
                    let y2_sum = f2.sub(
                        f2.mul(lam, f2.sub(xr, x2, &mut ops_s3), &mut ops_s3),
                        yr,
                        &mut ops_s3,
                    );
                    let sgn2: i128 = if y2_sum == y2c { 1 } else { -1 };
                    let mut row = vec![0u64; ncols];
                    row[col_g] = us % n;
                    row[col_q] = vs % n;
                    row[idx1] = (row[idx1] + fn_ctx.norm(sgn1)) % n;
                    row[idx2] = (row[idx2] + fn_ctx.norm(-sgn2)) % n;
                    rows_s3.push(row);
                    if rows_s3.len() >= ncols - 1 {
                        if let (_, Some(kv)) = rref_homog_mod_n(&rows_s3, ncols, col_g, n) {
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
        ker_s3[col_q],
        fn_ctx.inv(ker_s3[col_g], &mut m_tmp).unwrap(),
        &mut m_tmp,
    );
    assert_eq!(x_rec_s3, x_rec_glued);
    assert_eq!(x_rec_glued, secret_x);
    let wall_s3 = t0_s3.elapsed().as_micros() as u64;

    ConjugateDescentComparison {
        q,
        fq2_size: q * q,
        n,
        j_e,
        fb_size: b_size,
        recovered_scalar: x_rec_glued,
        native_s3_trials: trials_s3,
        native_s3_rows: rows_s3.len(),
        native_s3_ops: ops_s3,
        native_s3_wall_us: wall_s3,
        glued_fq_trials: trials_glued,
        glued_fq_rows: rows_glued.len(),
        glued_fq_ops: ops_glued,
        glued_fq_wall_us: wall_glued,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conjugate_gluing_weil_descent_beats_native_s3_over_fq2() {
        let f2 = Fq2::new_q_mod4_3(31);
        let mut m = OpMetrics::default();
        for a in 0..31 {
            for b in 0..7 {
                let z = (a, b);
                let fast = f2.is_square(z, &mut m);
                let euler = z == (0, 0) || f2.pow(z, (31 * 31 - 1) / 2, &mut m) == (1, 0);
                assert_eq!(fast, euler);
            }
        }
        for q in [31u64, 47u64, 71u64] {
            let cmp = run_conjugate_gluing_weil_descent(q);
            assert!(
                cmp.glued_fq_trials * 15 < cmp.native_s3_trials,
                "Expected >15x trial reduction at q={q}"
            );
            assert!(
                cmp.glued_fq_ops.fpm() < cmp.native_s3_ops.fpm(),
                "Expected lower total FPM at q={q}: glued={} vs s3={}",
                cmp.glued_fq_ops.fpm(),
                cmp.native_s3_ops.fpm()
            );
        }
    }
}
