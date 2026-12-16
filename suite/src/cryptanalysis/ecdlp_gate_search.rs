//! Searching for the conventions under which the gate identity holds.
//!
//! The candidate is `W_{M v} = zeta^{1 - D_v} * J(v) * W_v`, but four
//! things in it are ambiguous, and the supplement gives different answers
//! in different places:
//!
//!   * `D_v`: the supplement's Frobenius blocks use
//!     `D_v = sum_j v_j^2 - sum_{i<j} v_i v_j`; the sqrt12 paper's net
//!     normalisation gives `sum_j A_j(v) + sum_{i<j} B_ij(v)`, which
//!     evaluates to the same number.  The *rank* still matters: on one
//!     base it is `v^2`, on two bases it is `a^2 + b^2 - ab`.
//!   * `J(v)`: the net-quotient note's `phi`-product
//!     (`J(v) W_v = phi(R_v)`) versus the `psi`-product of the
//!     multiplication formula (`W_{hv} = W_{[h]P}(v) * psi-product`).
//!   * the index: `W_{M v}` on the one-base net versus `W_{(M v, -1)}`
//!     and friends on the two-base net the search actually uses.
//!   * the exponent of `zeta`: `1 - D_v` versus `D_v - 1`.
//!
//! Rather than guess, this measures.  `zeta` is taken from a relation
//! the supplement states outright and that does *not* involve the gate:
//! the Frobenius scaling
//!
//!     W^{[q]P}(v) = zeta^{D_v - 1} W_v,
//!
//! whose consistency across `v` is itself a check.  Every candidate is
//! then evaluated against that `zeta`, and the ones that agree at every
//! measured index are reported.

use num_traits::Signed;

use crate::cryptanalysis::ecdlp_l12::{Curve, Fp, Net1, Net2, Point};

/// The paper's own F_47 example: `y^2 + (44x + 28)y = x^3 + 33x^2`,
/// `P = (0, 0)`, `Q = (26, 43)`, `ord(P) = 53` and `Q = [17]P`.
pub fn paper_example() -> (Curve, Point, Point, u64) {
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

/// One candidate convention and the residual it gives at each index.
#[derive(Clone, Debug)]
pub struct GateConvention {
    /// How the left-hand side is read off the net.
    pub lhs_form: &'static str,
    /// The scale `M` in `M v`.
    pub m: u64,
    /// Which index vector the exponent `D_v` is computed from.
    pub d_form: &'static str,
    /// Which `J(v)` is used.
    pub j_form: &'static str,
    /// The exponent of `zeta`.
    pub exp_form: &'static str,
    /// `(v, lhs, rhs)` at each measured index.
    pub residuals: Vec<(i64, u64, u64)>,
}

impl GateConvention {
    /// The number of indices at which the two sides agree exactly.
    pub fn matches(&self) -> usize {
        self.residuals.iter().filter(|(_, l, r)| l == r).count()
    }
    pub fn total(&self) -> usize {
        self.residuals.len()
    }
}

/// The `D_v` of the supplement's Frobenius blocks on a one-base index.
pub fn d_v_one_base(v: i64) -> i64 {
    v * v
}

/// The `D_v` of the supplement's Frobenius blocks on a two-base index.
pub fn d_v_two_base(a: i64, b: i64) -> i64 {
    a * a + b * b - a * b
}

/// The `D_v` the sqrt12 paper's net normalisation gives: the same value,
/// written the other way.  Kept so the two can be compared directly.
pub fn d_v_two_base_sqrt12(a: i64, b: i64) -> i64 {
    let sum: i64 = a + b;
    let sq: i64 = a * a + b * b;
    (3 * sq - sum * sum) / 2
}

/// The outcome of the whole search.
#[derive(Clone, Debug)]
pub struct GateSearch {
    /// The root of unity derived from the Frobenius relation.
    pub zeta: u64,
    /// Its multiplicative order, when it has one.
    pub zeta_order: Option<u64>,
    /// The indices at which the Frobenius relation itself was checked.
    pub frobenius_consistent: Vec<i64>,
    /// The indices at which it failed.
    pub frobenius_failed: Vec<i64>,
    /// Every candidate, best first.
    pub candidates: Vec<GateConvention>,
}

/// Run the search.
pub fn gate_convention_search() -> GateSearch {
    let (curve, pt_p, pt_q, r) = paper_example();
    let p = curve.p;
    let q = p; // the example is over the prime field F_47
    let ell = q - 1;

    // The indices measured.  v = 1 is degenerate for the rank-one D_v
    // (D_1 = 1, so 1 - D_1 = 0), which is itself worth recording.
    let indices: Vec<i64> = vec![1, 2, 3, 4, 5, 6];

    // ---- zeta from the Frobenius relation, which does not use the gate --
    // W^{[q]P}(v) = zeta^{D_v - 1} W_v on the one-base net.
    let frob_pt = curve.mul(pt_p, q as u64);
    let mut net_p = Net1::new(&curve, pt_p);
    let mut net_frob = Net1::new(&curve, frob_pt);
    let m_mod = (p - 1) as u128;

    // Derive at the first index whose exponent is invertible mod p-1.
    let mut zeta: Option<Fp> = None;
    for &v in &indices {
        let d = d_v_one_base(v);
        let e = (d - 1).rem_euclid(m_mod as i64) as u128;
        if e == 0 {
            continue;
        }
        let Some(inv) = mod_inverse(e, m_mod) else { continue };
        let ratio = net_frob.w(v) * net_p.w(v).inv().expect("nonzero");
        zeta = Some(ratio.pow(inv));
        break;
    }
    let zeta = zeta.expect("no index gives an invertible D_v - 1");
    let zeta_val = zeta.v;

    // Check the Frobenius relation at every index.
    let mut consistent = Vec::new();
    let mut failed = Vec::new();
    for &v in &indices {
        let d = d_v_one_base(v);
        let e = (d - 1).rem_euclid(m_mod as i64) as u128;
        let lhs = net_frob.w(v);
        let rhs = zeta.pow(e) * net_p.w(v);
        if lhs == rhs {
            consistent.push(v);
        } else {
            failed.push(v);
        }
    }

    // ---- J(v) in its two forms ------------------------------------------
    // phi(A) = (psi_l(A) / psi_{l+r}(A))^{1/r^2}, with psi_n(A) = W_n on
    // the one-base net over A.
    let r2 = (r as u128) * (r as u128);
    let inv_r2 = mod_inverse(r2 % m_mod, m_mod).expect("r^2 is invertible mod p-1");
    let phi_of = |_pt: Point, net: &mut Net1| -> Fp {
        let num = net.w(ell as i64);
        let den = net.w((ell + r) as i64);
        let ratio = num * den.inv().expect("psi_{l+r} is nonzero");
        ratio.pow(inv_r2)
    };
    let mut net_q = Net1::new(&curve, pt_q);
    let mut net_pq = Net1::new(&curve, curve.add(pt_p, pt_q));
    let phi_p = phi_of(pt_p, &mut net_p);
    let phi_q = phi_of(pt_q, &mut net_q);
    let phi_pq = phi_of(curve.add(pt_p, pt_q), &mut net_pq);

    // The phi-product J(v) of net-quotient.md eq (7), on a two-base index.
    let j_phi_two = |a: i64, b: i64| -> Fp {
        let sa = a + b;
        let e_p = 2 * a * a - a * sa;
        let e_q = 2 * b * b - b * sa;
        let e_pq = a * b;
        phi_p.pow(e_p.rem_euclid(m_mod as i64) as u128)
            * phi_q.pow(e_q.rem_euclid(m_mod as i64) as u128)
            * phi_pq.pow(e_pq.rem_euclid(m_mod as i64) as u128)
    };
    // The psi-product of the multiplication formula, with h = q.
    let psi_q_p = net_p.w(q as i64);
    let psi_q_q = net_q.w(q as i64);
    let psi_q_pq = net_pq.w(q as i64);
    let j_psi_two = |a: i64, b: i64| -> Fp {
        let sa = a + b;
        let e_p = 2 * a * a - a * sa;
        let e_q = 2 * b * b - b * sa;
        let e_pq = a * b;
        psi_q_p.pow(e_p.rem_euclid(m_mod as i64) as u128)
            * psi_q_q.pow(e_q.rem_euclid(m_mod as i64) as u128)
            * psi_q_pq.pow(e_pq.rem_euclid(m_mod as i64) as u128)
    };

    // ---- the candidate space ---------------------------------------------
    let mut net2 = Net2::new(&curve, pt_p, pt_q);
    let mut candidates: Vec<GateConvention> = Vec::new();

    let m_values = [q, ell, ell + r, r];
    let lhs_forms: [(&'static str, fn(&mut Net1, &mut Net2, i64, i64, u64) -> Fp); 4] = [
        ("one-base W_{Mv}", |np: &mut Net1, _n2: &mut Net2, v: i64, _b: i64, m: u64| {
            np.w((m as i64) * v)
        }),
        ("two-base W_{(Mv,-1)}", |_np: &mut Net1, n2: &mut Net2, v: i64, _b: i64, m: u64| {
            n2.w((m as i64) * v, -1)
        }),
        ("two-base W_{(Mv,0)}", |_np: &mut Net1, n2: &mut Net2, v: i64, _b: i64, m: u64| {
            n2.w((m as i64) * v, 0)
        }),
        ("two-base W_{(Mv,1)}", |_np: &mut Net1, n2: &mut Net2, v: i64, _b: i64, m: u64| {
            n2.w((m as i64) * v, 1)
        }),
    ];

    for (li, (lhs_name, lhs_fn)) in lhs_forms.iter().enumerate() {
        for &m in m_values.iter() {
            for d_form in ["one-base v^2", "two-base a^2+b^2-ab", "two-base sqrt12"] {
                for j_form in ["phi-product", "psi-product", "one"] {
                    for exp_form in ["1-D_v", "D_v-1", "D_v-1 neg"] {
                        let mut residuals = Vec::new();
                        for &v in &indices {
                            let lhs = lhs_fn(&mut net_p, &mut net2, v, 0, m);
                            // D_v and J(v) are read from the one-base index
                            // (v, -1): the two-base net's index in the
                            // search is (i, -1).
                            let (d, jv) = match (li, d_form, j_form) {
                                (0, _, "phi-product") => {
                                    (d_v_one_base(v), phi_p.pow((v * v).rem_euclid(m_mod as i64) as u128))
                                }
                                (0, _, "psi-product") => (
                                    d_v_one_base(v),
                                    psi_q_p.pow((v * v).rem_euclid(m_mod as i64) as u128),
                                ),
                                (0, _, _) => (d_v_one_base(v), Fp::one(p)),
                                (_, "one-base v^2", "phi-product") => (
                                    d_v_one_base(v),
                                    phi_p.pow((v * v).rem_euclid(m_mod as i64) as u128),
                                ),
                                (_, "one-base v^2", "psi-product") => (
                                    d_v_one_base(v),
                                    psi_q_p.pow((v * v).rem_euclid(m_mod as i64) as u128),
                                ),
                                (_, "one-base v^2", _) => (d_v_one_base(v), Fp::one(p)),
                                (_, _, "phi-product") => (d_v_two_base(v, -1), j_phi_two(v, -1)),
                                (_, _, "psi-product") => (d_v_two_base(v, -1), j_psi_two(v, -1)),
                                (_, _, _) => (d_v_two_base(v, -1), Fp::one(p)),
                            };
                            let e = match exp_form {
                                "1-D_v" => (1 - d).rem_euclid(m_mod as i64) as u128,
                                "D_v-1" => (d - 1).rem_euclid(m_mod as i64) as u128,
                                _ => (-(d - 1)).rem_euclid(m_mod as i64) as u128,
                            };
                            let rhs = zeta.pow(e) * jv * net_p.w(v);
                            residuals.push((v, lhs.v, rhs.v));
                        }
                        candidates.push(GateConvention {
                            lhs_form: lhs_name,
                            m: m,
                            d_form,
                            j_form,
                            exp_form,
                            residuals,
                        });
                    }
                }
            }
        }
    }
    candidates.sort_by(|a, b| b.matches().cmp(&a.matches()));

    GateSearch {
        zeta: zeta_val,
        zeta_order: multiplicative_order(zeta_val, p),
        frobenius_consistent: consistent,
        frobenius_failed: failed,
        candidates,
    }
}

/// Modular inverse by the extended Euclidean algorithm, with signed
/// coefficients and the remainder taken with `%`.
/// The modular inverse used to recover a root of unity from a relation.
pub fn mod_inverse_pub(a: u128, m: u128) -> Option<u128> {
    mod_inverse(a, m)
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

/// The multiplicative order of `x` in `F_p^*`, if it has one.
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

    /// The search: which convention makes the gate identity hold at every
    /// measured index?
    #[test]
    fn gate_convention_search_report() {
        let s = gate_convention_search();
        println!("zeta derived from the Frobenius relation: {} (order {:?})", s.zeta, s.zeta_order);
        println!("Frobenius relation W^[qP](v) = zeta^(D_v-1) W_v:");
        println!("  consistent at v = {:?}", s.frobenius_consistent);
        println!("  FAILED at     v = {:?}", s.frobenius_failed);
        println!("\n{} candidate conventions; the best:", s.candidates.len());
        let mut shown = 0;
        for c in &s.candidates {
            if c.matches() == c.total() {
                println!(
                    "  MATCH  lhs={:<20} M={:<5} D={:<20} J={:<12} exp={:<10}",
                    c.lhs_form, c.m, c.d_form, c.j_form, c.exp_form
                );
                shown += 1;
                if shown >= 20 {
                    break;
                }
            }
        }
        if shown == 0 {
            println!("  (no convention matches at every index)");
            println!("\n  best partial matches:");
            for c in s.candidates.iter().take(12) {
                println!(
                    "  {}/{}  lhs={:<20} M={:<5} D={:<20} J={:<12} exp={:<10}  {:?}",
                    c.matches(),
                    c.total(),
                    c.lhs_form,
                    c.m,
                    c.d_form,
                    c.j_form,
                    c.exp_form,
                    c.residuals
                );
            }
        }
    }
}
