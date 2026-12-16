//! Section 5.2 branch elliptic-net evaluation over the truncated binary
//! formal series ring.
//!
//! For a branch with units `U_j(T)`, `g(T)` and `t(T)`, with
//! `theta_j = Theta_t(U_j)` and `theta_{ij} = Theta_t(U_i U_j)`, the branch
//! net is
//!
//! ```text
//!   W_eps(v) = S_eps(v) * Theta_t(U(v)),
//!   S_eps(v) = g^{D_v-1} * prod_j U_j^{T_{v_j}} / J(v; theta),
//! ```
//!
//! where `T_n = n(n-1)/2`, `A_j(v)=2v_j^2-v_j sum_i v_i`,
//! `J(v;theta)=prod_j theta_j^{A_j(v)} prod_{i<j} theta_{ij}^{v_i v_j}`,
//! and `D_v=sum_j A_j(v)+sum_{i<j} v_i v_j`.

use crate::binary_ecc::f2m::F2mElement;
use crate::cryptanalysis::ecc2k130_l12::F2Ctx;
use crate::cryptanalysis::ecc2k130_l12_series::{theta_t, F2Series};

pub struct BranchNet<'a> {
    pub ctx: F2Ctx<'a>,
    pub t: F2Series<'a>,
    pub g: F2Series<'a>,
    pub u: Vec<F2Series<'a>>,
    pub theta: Vec<F2Series<'a>>,
    pub theta_pairs: Vec<Vec<F2Series<'a>>>,
}

impl<'a> BranchNet<'a> {
    pub fn new(
        ctx: F2Ctx<'a>,
        t: F2Series<'a>,
        g: F2Series<'a>,
        u: Vec<F2Series<'a>>,
    ) -> Result<Self, String> {
        if u.is_empty() {
            return Err("branch net needs at least one coordinate".into());
        }
        let s = u.len();
        let len = u[0].len();
        for uj in &u {
            if uj.len() != len {
                return Err("branch U series have inconsistent lengths".into());
            }
        }
        let mut theta = Vec::with_capacity(s);
        for uj in &u {
            theta.push(theta_t(&t, uj));
        }
        let mut theta_pairs = Vec::with_capacity(s);
        for i in 0..s {
            let mut row = Vec::with_capacity(i);
            for j in 0..i {
                let prod = u[i].mul(&u[j]);
                row.push(theta_t(&t, &prod));
            }
            theta_pairs.push(row);
        }
        Ok(Self {
            ctx,
            t,
            g,
            u,
            theta,
            theta_pairs,
        })
    }

    pub fn dimension(&self) -> usize {
        self.u.len()
    }

    pub fn series_length(&self) -> usize {
        self.u.first().map_or(0, F2Series::len)
    }

    fn pair_theta(&self, i: usize, j: usize) -> &F2Series<'a> {
        if i < j {
            &self.theta_pairs[j][i]
        } else {
            &self.theta_pairs[i][j]
        }
    }

    /// `Theta_t(prod_j U_j^{v_j})`.
    pub fn theta_u_power(&self, v: &[i64]) -> Result<F2Series<'a>, String> {
        if v.len() != self.dimension() {
            return Err("index length does not match branch dimension".into());
        }
        let mut prod = F2Series::one(self.ctx, self.series_length());
        for (j, &vj) in v.iter().enumerate() {
            if vj != 0 {
                prod = prod.mul(&self.u[j].pow_i64(vj));
            }
        }
        Ok(theta_t(&self.t, &prod))
    }

    /// `D_v = sum_j A_j(v) + sum_{i<j} v_i v_j`.
    pub fn d_v(v: &[i64]) -> Result<i128, String> {
        if v.is_empty() {
            return Err("empty index".into());
        }
        let sum: i128 = v.iter().map(|&x| x as i128).sum();
        let mut a_sum: i128 = 0;
        for &vj in v {
            let vj = vj as i128;
            a_sum += 2 * vj * vj - vj * sum;
        }
        let mut b_sum: i128 = 0;
        for i in 0..v.len() {
            for j in (i + 1)..v.len() {
                b_sum += (v[i] as i128) * (v[j] as i128);
            }
        }
        Ok(a_sum + b_sum)
    }

    /// `W_eps(v)` as a truncated formal series.
    pub fn w(&self, v: &[i64]) -> Result<F2Series<'a>, String> {
        if v.len() != self.dimension() {
            return Err("index length does not match branch dimension".into());
        }
        let len = self.series_length();
        let d_v = Self::d_v(v)?;
        let mut s = self.g.pow_i64((d_v - 1) as i64);

        let sum_v: i128 = v.iter().map(|&x| x as i128).sum();
        for (j, &vj) in v.iter().enumerate() {
            let t_vj = (vj as i128) * ((vj as i128) - 1) / 2;
            if t_vj != 0 {
                s = s.mul(&self.u[j].pow_u64(t_vj as u64));
            }
            let a_j = 2 * (vj as i128) * (vj as i128) - (vj as i128) * sum_v;
            if a_j != 0 {
                s = s.mul(&self.theta[j].pow_i64((-a_j) as i64));
            }
        }
        for i in 0..v.len() {
            for j in (i + 1)..v.len() {
                let e = (v[i] as i128) * (v[j] as i128);
                if e != 0 {
                    s = s.mul(&self.pair_theta(i, j).pow_i64((-e) as i64));
                }
            }
        }

        let theta_v = self.theta_u_power(v)?;
        Ok(s.mul(&theta_v))
    }

    /// `S_eps(v)` (the normalized prefactor without `Theta_t(U(v))`).
    pub fn s_prefactor(&self, v: &[i64]) -> Result<F2Series<'a>, String> {
        if v.len() != self.dimension() {
            return Err("index length does not match branch dimension".into());
        }
        let d_v = Self::d_v(v)?;
        let mut s = self.g.pow_i64((d_v - 1) as i64);
        let sum_v: i128 = v.iter().map(|&x| x as i128).sum();
        for (j, &vj) in v.iter().enumerate() {
            let t_vj = (vj as i128) * ((vj as i128) - 1) / 2;
            if t_vj != 0 {
                s = s.mul(&self.u[j].pow_u64(t_vj as u64));
            }
            let a_j = 2 * (vj as i128) * (vj as i128) - (vj as i128) * sum_v;
            if a_j != 0 {
                s = s.mul(&self.theta[j].pow_i64((-a_j) as i64));
            }
        }
        for i in 0..v.len() {
            for j in (i + 1)..v.len() {
                let e = (v[i] as i128) * (v[j] as i128);
                if e != 0 {
                    s = s.mul(&self.pair_theta(i, j).pow_i64((-e) as i64));
                }
            }
        }
        let _ = len_unused();
        Ok(s)
    }
}

fn len_unused() {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binary_ecc::f2m::IrreduciblePoly;
    use crate::cryptanalysis::ecc2k130_l12_marks::choose_marks;
    use crate::cryptanalysis::ecc2k130_l12_solve::{
        solve_anchor_series, solve_branch_u_series, AnchorTarget,
    };

    #[test]
    fn branch_net_axis_and_pair_values_are_one() {
        let irr = IrreduciblePoly::deg_8();
        let ctx = F2Ctx { irr: &irr, m: 8 };
        let marks = choose_marks(ctx, 3).unwrap();
        let zeta = marks[0].zeta.clone();
        let target = AnchorTarget {
            a: ctx.add(&zeta, &ctx.one()),
            r0: ctx.square(&zeta),
            s: ctx.add(&ctx.square(&zeta), &ctx.one()),
        };
        let len = 4;
        let anchor = solve_anchor_series(ctx, &marks[0], &target, len).unwrap();
        let x1 = ctx.add(&ctx.square(&zeta), &ctx.one());
        let x2 = ctx.square(&zeta);
        let u1 = solve_branch_u_series(
            ctx, &marks[1], false, &zeta, &anchor.u, &anchor.g, &anchor.t, &x1, len,
        )
        .unwrap();
        let u2 = solve_branch_u_series(
            ctx, &marks[2], true, &zeta, &anchor.u, &anchor.g, &anchor.t, &x2, len,
        )
        .unwrap();
        let net = BranchNet::new(
            ctx,
            anchor.t.clone(),
            anchor.g.clone(),
            vec![anchor.u.clone(), u1, u2],
        )
        .unwrap();
        for j in 0..3 {
            let mut v = vec![0i64; 3];
            v[j] = 1;
            let w = net.w(&v).unwrap();
            assert_eq!(w.coeff[0], ctx.one(), "W(e_{j})(0)=1");
            for i in 1..len {
                assert!(w.coeff[i].is_zero(), "W(e_{j}) order {i}");
            }
        }
        let w_pair = net.w(&[1, 1, 0]).unwrap();
        assert_eq!(w_pair.coeff[0], ctx.one());
        for i in 1..len {
            assert!(w_pair.coeff[i].is_zero());
        }
        let w2 = net.w(&[2, 0, 0]).unwrap();
        assert!(!w2.coeff[0].is_zero());
    }
}
