//! The gate identity on the two-base net, where the paper's identities hold.
//!
//! The first search used the one-base net on both sides.  That was the
//! mistake: the polar identity (4.5) is a statement about the rank-two
//! net, and it does not hold on the one-base net beyond the trivial
//! pairs.  Measured on the commit's own reference:
//!
//!   two-base (P,Q), 625 index pairs: (4.5) holds 625/625
//!   one-base (P,),  49 index pairs: (4.5) holds 28/49 (the trivial u = +-v)
//!
//! So the search below uses the two-base net, with the Frobenius
//! relation
//!
//!     W^{[q]U}(v) = zeta^{D_v - 1} W_v,      U = (P, Q),
//!
//! to derive zeta from the data, and then tests the candidate
//!
//!     W_{M v} = zeta^{1 - D_v} J(v) W_v
//!
//! under the competing conventions.

use crate::cryptanalysis::ecdlp_l12::{Curve, Fp, Net1, Net2, Point};

fn example() -> (Curve, Point, Point, u64) {
    let p = 47u64;
    let curve = Curve::new(p, 44, 33, 28, 0, 0);
    let pt_p = Point::Affine {
        x: Fp::new(p, 0),
        y: Fp::new(p, 0),
    };
    let pt_q = Point::Affine {
        x: Fp::new(p, 26),
        y: Fp::new(p, 43),
    };
    (curve, pt_p, pt_q, 53u64)
}

/// `D_v = a^2 + b^2 - a b` for the two-base index (a, b).
fn d_v(a: i64, b: i64) -> i64 {
    a * a + b * b - a * b
}

/// The outcome of the two-base search.
#[derive(Clone, Debug)]
pub struct GateSearch2 {
    pub zeta: u64,
    pub zeta_order: Option<u64>,
    /// Indices at which the Frobenius relation held.
    pub frobenius_ok: Vec<i64>,
    /// Indices at which it failed.
    pub frobenius_bad: Vec<i64>,
    /// `(label, matches, total)` for every candidate, best first.
    pub candidates: Vec<(String, usize, usize, Vec<(i64, u64, u64)>)>,
}

/// Run the two-base search.
pub fn gate_search_two_base() -> GateSearch2 {
    let (curve, pt_p, pt_q, r) = example();
    let p = curve.p;
    let q = p as u64;
    let ell = q - 1;
    let m_mod = (p - 1) as u128;
    let indices: Vec<i64> = vec![1, 2, 3, 4, 5, 6];

    // The two-base net over (P, Q) and over its Frobenius image.
    let frob_p = curve.mul(pt_p, q);
    let frob_q = curve.mul(pt_q, q);
    let mut net = Net2::new(&curve, pt_p, pt_q);
    let mut net_frob = Net2::new(&curve, frob_p, frob_q);

    // The search index is (v, -1): the rank-two net at the second basis.
    let idx = |v: i64| (v, -1i64);

    // zeta from the Frobenius relation.  It is derived at the index form
    // (v, 0): there D_v - 1 = v^2 - 1 can be odd, while at (v, -1) it is
    // v(v+1), always even and so never invertible modulo p-1 = 46.
    let mut zeta: Option<Fp> = None;
    for &v in &indices {
        let e = (d_v(v, 0) - 1).rem_euclid(m_mod as i64) as u128;
        if e == 0 {
            continue;
        }
        let Some(inv) = mod_inverse(e, m_mod) else { continue };
        let ratio = net_frob.w(v, 0) * net.w(v, 0).inv().expect("nonzero");
        zeta = Some(ratio.pow(inv));
        break;
    }
    let zeta = zeta.expect("no usable index");
    let zeta_val = zeta.v;

    let mut frobenius_ok = Vec::new();
    let mut frobenius_bad = Vec::new();
    for &v in &indices {
        let e = (d_v(v, 0) - 1).rem_euclid(m_mod as i64) as u128;
        let lhs = net_frob.w(v, 0);
        let rhs = zeta.pow(e) * net.w(v, 0);
        if lhs == rhs {
            frobenius_ok.push(v);
        } else {
            frobenius_bad.push(v);
        }
    }

    // J(v) in its two forms, on the two-base index (v, -1).
    let r2 = (r as u128) * (r as u128);
    let inv_r2 = mod_inverse(r2 % m_mod, m_mod).expect("r^2 invertible");
    let mut net_p = Net1::new(&curve, pt_p);
    let mut net_q = Net1::new(&curve, pt_q);
    let mut net_pq = Net1::new(&curve, curve.add(pt_p, pt_q));
    let phi = |net1: &mut Net1, pt: Point| -> Fp {
        let num = net1.w(ell as i64);
        let den = net1.w((ell + r) as i64);
        (num * den.inv().expect("nonzero")).pow(inv_r2)
    };
    let phi_p = phi(&mut net_p, pt_p);
    let phi_q = phi(&mut net_q, pt_q);
    let phi_pq = phi(&mut net_pq, curve.add(pt_p, pt_q));

    let j_phi = |a: i64, b: i64| -> Fp {
        let s = a + b;
        let e_p = 2 * a * a - a * s;
        let e_q = 2 * b * b - b * s;
        let e_pq = a * b;
        phi_p.pow(e_p.rem_euclid(m_mod as i64) as u128)
            * phi_q.pow(e_q.rem_euclid(m_mod as i64) as u128)
            * phi_pq.pow(e_pq.rem_euclid(m_mod as i64) as u128)
    };
    let psi_p = net_p.w(q as i64);
    let psi_q = net_q.w(q as i64);
    let psi_pq = net_pq.w(q as i64);
    let j_psi = |a: i64, b: i64| -> Fp {
        let s = a + b;
        let e_p = 2 * a * a - a * s;
        let e_q = 2 * b * b - b * s;
        let e_pq = a * b;
        psi_p.pow(e_p.rem_euclid(m_mod as i64) as u128)
            * psi_q.pow(e_q.rem_euclid(m_mod as i64) as u128)
            * psi_pq.pow(e_pq.rem_euclid(m_mod as i64) as u128)
    };

    let mut candidates: Vec<(String, usize, usize, Vec<(i64, u64, u64)>)> = Vec::new();
    for m in [q, ell, ell + r, r] {
        for second in [-1i64, 0, 1] {
            for j_form in ["phi-product", "psi-product", "one"] {
                for exp_form in ["1-D_v", "D_v-1", "neg(D_v-1)"] {
                    let mut res = Vec::new();
                    for &v in &indices {
                        let lhs = net.w((m as i64) * v, second);
                        let (a, b) = (v, second);
                        let jv = match j_form {
                            "phi-product" => j_phi(a, b),
                            "psi-product" => j_psi(a, b),
                            _ => Fp::one(p),
                        };
                        let dv = d_v(a, b);
                        let e = match exp_form {
                            "1-D_v" => (1 - dv).rem_euclid(m_mod as i64) as u128,
                            "D_v-1" => (dv - 1).rem_euclid(m_mod as i64) as u128,
                            _ => (-(dv - 1)).rem_euclid(m_mod as i64) as u128,
                        };
                        let rhs = zeta.pow(e) * jv * net.w(a, b);
                        res.push((v, lhs.v, rhs.v));
                    }
                    let matches = res.iter().filter(|(_, l, rr)| l == rr).count();
                    let label = format!(
                        "M={:<4} 2nd={:<3} J={:<12} exp={:<10}",
                        m, second, j_form, exp_form
                    );
                    candidates.push((label, matches, res.len(), res));
                }
            }
        }
    }
    candidates.sort_by(|a, b| b.1.cmp(&a.1));
    GateSearch2 {
        zeta: zeta_val,
        zeta_order: multiplicative_order(zeta_val, p),
        frobenius_ok,
        frobenius_bad,
        candidates,
    }
}

fn mod_inverse(a: u128, m: u128) -> Option<u128> {
    let (mut old_r, mut r) = (a % m, m);
    let (mut old_s, mut s) = (1i128, 0i128);
    while r != 0 {
        let q = (old_r / r) as i128;
        let tmp = old_r % r;
        old_r = r;
        r = tmp;
        let ts = old_s - q * s;
        old_s = s;
        s = ts;
    }
    if old_r != 1 {
        return None;
    }
    Some(old_s.rem_euclid(m as i128) as u128)
}

fn multiplicative_order(x: u64, p: u64) -> Option<u64> {
    if x == 0 {
        return None;
    }
    let mut acc = 1u64;
    for k in 1..=p - 1 {
        acc = (acc as u128 * x as u128 % p as u128) as u64;
        if acc == 1 {
            return Some(k);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_base_gate_search_report() {
        let s = gate_search_two_base();
        println!("zeta from the two-base Frobenius relation: {} (order {:?})", s.zeta, s.zeta_order);
        println!("  Frobenius relation holds at v = {:?}", s.frobenius_ok);
        println!("  Frobenius relation fails at v = {:?}", s.frobenius_bad);
        let full = s.candidates.iter().filter(|c| c.1 == c.2).count();
        println!("\ncandidates matching at EVERY index: {}/{}", full, s.candidates.len());
        for (label, m, t, _) in s.candidates.iter().filter(|c| c.1 == c.2).take(12) {
            println!("  MATCH  {label}  ({m}/{t})");
        }
        if full == 0 {
            println!("\nbest partial matches:");
            for (label, m, t, res) in s.candidates.iter().take(8) {
                println!("  {}/{}  {label}  {:?}", m, t, res);
            }
        }
    }
}
