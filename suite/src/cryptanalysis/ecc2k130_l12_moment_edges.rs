//! Port of Lean `Moment.forwardEntry`, `edgeEntry`, `edges`, `vertexVector`
//! and `pathTotal` for a small Gaussian-rational quadratic phase.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Zero};

use crate::cryptanalysis::ecc2k130_l12_gaussian_int::{GaussianInt, GaussianQ};
use crate::cryptanalysis::ecc2k130_l12_integral::{eval_at, Pair, taylor};
use crate::cryptanalysis::ecc2k130_l12_transfer::{GMod, Transfer};

fn solve_linear_system_gq(mut a: Vec<Vec<GaussianQ>>, mut b: Vec<GaussianQ>) -> Result<Vec<GaussianQ>, String> {
    let n = a.len();
    for col in 0..n {
        let mut piv = col;
        while piv < n && a[piv][col].is_zero_gq() { piv += 1; }
        if piv == n { return Err("singular Gaussian rational matrix".into()); }
        a.swap(piv, col); b.swap(piv, col);
        let inv = a[col][col].inv().ok_or("zero pivot")?;
        for j in col..n { a[col][j] = a[col][j].mul(&inv); }
        b[col] = b[col].mul(&inv);
        for r in 0..n {
            if r == col || a[r][col].is_zero_gq() { continue; }
            let f = a[r][col].clone();
            for j in col..n {
                let t = f.mul(&a[col][j]);
                a[r][j] = a[r][j].sub(&t);
            }
            let t = f.mul(&b[col]);
            b[r] = b[r].sub(&t);
        }
    }
    Ok(b)
}

impl GaussianQ {
    fn is_zero_gq(&self) -> bool { self.re.is_zero() && self.im.is_zero() }
}


fn solve_overdetermined_gq(
    mut a: Vec<Vec<GaussianQ>>,
    mut b: Vec<GaussianQ>,
) -> Result<Vec<GaussianQ>, String> {
    let m = a.len();
    let n = if m == 0 { 0 } else { a[0].len() };
    let mut pivot_rows: Vec<(usize, usize)> = Vec::new();
    let mut r = 0usize;
    for c in 0..n {
        if r >= m { break; }
        let mut piv = r;
        while piv < m && a[piv][c].is_zero_gq() { piv += 1; }
        if piv == m { continue; }
        a.swap(r, piv); b.swap(r, piv);
        let inv = a[r][c].inv().ok_or("zero pivot")?;
        for j in c..n { a[r][j] = a[r][j].mul(&inv); }
        b[r] = b[r].mul(&inv);
        for i in 0..m {
            if i == r || a[i][c].is_zero_gq() { continue; }
            let f = a[i][c].clone();
            for j in c..n {
                let t = f.mul(&a[r][j]);
                a[i][j] = a[i][j].sub(&t);
            }
            let t = f.mul(&b[r]);
            b[i] = b[i].sub(&t);
        }
        pivot_rows.push((r, c));
        r += 1;
    }
    // Check consistency of zero rows.
    for i in 0..m {
        if i < r { continue; }
        if !b[i].is_zero_gq() {
            // row may still have entries if n==0 or rank columns exhausted
            if a[i].iter().all(|x| x.is_zero_gq()) {
                return Err("inconsistent overdetermined Gaussian rational system".into());
            }
        }
    }
    let mut x = vec![GaussianQ::zero(); n];
    for &(row, col) in pivot_rows.iter().rev() {
        let mut sum = b[row].clone();
        for j in (col + 1)..n {
            if !x[j].is_zero_gq() {
                sum = sum.sub(&a[row][j].mul(&x[j]));
            }
        }
        x[col] = sum;
    }
    Ok(x)
}

/// Lean `forwardEntry d e j k` for a `d`-variable symmetric quadratic matrix.
pub fn forward_entry(d: usize, e: &GaussianQ, j: usize, k: usize) -> GaussianQ {
    if j < k { return GaussianQ::zero(); }
    // Impulse w_n = δ_{n,k}; forward recurrence up to j.
    let mut f_prev = GaussianQ::zero();
    let mut f_cur = GaussianQ::zero();
    for n in 0..=j {
        let w = if n == k { GaussianQ::one() } else { GaussianQ::zero() };
        let mut num = w;
        if n > 0 { num = num.add(&e.mul(&f_prev)); }
        let den = BigRational::from_integer(BigInt::from((d + 2 * n) as u64));
        f_cur = num.scale(&den.clone().recip());
        if n < j { f_prev = f_cur.clone(); }
    }
    f_cur
}

fn fixed_value(v: bool) -> GaussianQ { GaussianQ::from_i64(if v { 1 } else { 0 }) }

/// Slice matrix/vector/constant for state `state: Vec<Option<bool>>`.
fn slice_quadratic(
    q: &[Vec<GaussianQ>],
    u: &[GaussianQ],
    c: &GaussianQ,
    state: &[Option<bool>],
) -> (Vec<Vec<GaussianQ>>, Vec<GaussianQ>, GaussianQ, Vec<usize>) {
    let free: Vec<usize> = (0..state.len()).filter(|&i| state[i].is_none()).collect();
    let fixed: Vec<usize> = (0..state.len()).filter(|&i| state[i].is_some()).collect();
    let d = free.len();
    let mut a = vec![vec![GaussianQ::zero(); d]; d];
    for i in 0..d {
        for j in 0..d { a[i][j] = q[free[i]][free[j]].clone(); }
    }
    let mut b = vec![GaussianQ::zero(); d];
    for fi in 0..d {
        let j = free[fi];
        let mut v = u[j].clone();
        for &i in &fixed {
            let val = fixed_value(state[i].unwrap());
            // A symmetric: sum_i val_i*A[i][j] + sum_i val_i*A[j][i] in Lean sliceB;
            // the paper's sliceB = b_j + fixedPart(A_j) + sum_fixed val_i A_ij.
            // Since A symmetric these are equal, so add once each formulation:
            v = v.add(&q[j][i].mul(&val));
            v = v.add(&q[i][j].mul(&val));
        }
        b[fi] = v;
    }
    let mut cc = c.clone();
    for &i in &fixed {
        let vi = fixed_value(state[i].unwrap());
        cc = cc.add(&u[i].mul(&vi));
    }
    for &i in &fixed {
        for &j in &fixed {
            let term = q[i][j].mul(&fixed_value(state[i].unwrap())).mul(&fixed_value(state[j].unwrap()));
            cc = cc.add(&term);
        }
    }
    (a, b, cc, free)
}

fn all_states(n: usize) -> Vec<Vec<Option<bool>>> {
    let mut states = vec![Vec::new()];
    for _ in 0..n {
        let mut next = Vec::new();
        for s in &states {
            for opt in [None, Some(false), Some(true)] {
                let mut v = s.clone();
                v.push(opt);
                next.push(v);
            }
        }
        states = next;
    }
    states
}

fn state_index(states: &[Vec<Option<bool>>], s: &[Option<bool>]) -> usize {
    states.iter().position(|x| x == s).unwrap()
}

/// Construct Lean `edges` and `vertexVector` for small n and Taylor order N,
/// over Gaussian rationals (then reduced mod 2^k for pathTotal testing).
pub fn build_gq_transfer_edges(
    n: usize,
    q: &[Vec<GaussianQ>],
    u: &[GaussianQ],
    c: &GaussianQ,
    n_order: usize,
) -> Result<(Vec<Vec<Vec<Vec<GaussianQ>>>>, Vec<Vec<GaussianQ>>, Vec<Vec<Option<bool>>>), String> {
    let states = all_states(n);
    let slots = n_order + n + 1;
    let mut blocks = vec![
        vec![vec![vec![GaussianQ::zero(); slots]; slots]; states.len()];
        states.len()
    ];
    let mut verts: Vec<Vec<GaussianQ>> = vec![vec![GaussianQ::zero(); slots]; states.len()];

    // Terminal states: vertexVector = sliceC^j / j!
    for (si, state) in states.iter().enumerate() {
        let free = state.iter().filter(|x| x.is_none()).count();
        if free == 0 {
            let (_, _, cc, _) = slice_quadratic(q, u, c, state);
            let mut pow = GaussianQ::one();
            let mut fact = BigRational::one();
            for j in 0..slots {
                let gq = pow.scale(&(&BigRational::one() / &fact));
                verts[si][j] = gq;
                pow = pow.mul(&cc);
                fact *= BigRational::from_integer(BigInt::from((j + 1) as u64));
            }
        }
    }

    // Nonterminal states: build edge blocks.
    for (fi, state) in states.iter().enumerate() {
        let dim_f = state.iter().filter(|x| x.is_none()).count();
        if dim_f == 0 { continue; }
        let (a, b, cc, free_idx) = slice_quadratic(q, u, c, state);
        let order_f = n_order + n - dim_f;
        // Solve 2*A z = b. In GaussianQ char zero, 2 invertible.
        let mut two_a = a.clone();
        for row in &mut two_a {
            for cell in row { *cell = cell.scale(&BigRational::from_integer(BigInt::from(2u8))); }
        }
        let z_sol = solve_overdetermined_gq(two_a, b.clone());
        let (z_opt, e): (Option<Vec<GaussianQ>>, GaussianQ) = match z_sol {
            Ok(z) => {
                let mut zb = GaussianQ::zero();
                for i in 0..z.len() { zb = zb.add(&z[i].mul(&b[i])); }
                let e = cc.scale(&BigRational::from_integer(BigInt::from(2u8))).sub(&zb);
                (Some(z), e)
            }
            Err(_) => (None, GaussianQ::zero()),
        };
        let d_free = free_idx.len();
        for (local_i, &orig_i) in free_idx.iter().enumerate() {
            for upper in [false, true] {
                let mut child = state.clone();
                child[orig_i] = Some(upper);
                let ci = state_index(&states, &child);
                let mut block = vec![vec![GaussianQ::zero(); slots]; slots];
                if let Some(z) = &z_opt {
                    let mult = if upper {
                        GaussianQ::one().add(&z[local_i])
                    } else {
                        GaussianQ::zero().sub(&z[local_i])
                    };
                    for j in 0..=order_f.min(slots - 1) {
                        for k in 0..=((order_f + 1).min(slots - 1)) {
                            let fe = forward_entry(d_free, &e, j, k);
                            block[j][k] = fe.mul(&mult);
                        }
                    }
                } else {
                    // Normalized kernel v: A v=0, v·b=1 (Lean
                    // normalized_kernel), solved as an augmented system.
                    let mut mat = a.clone();
                    let mut rhs = vec![GaussianQ::zero(); d_free];
                    mat.push(b.clone());
                    rhs.push(GaussianQ::one());
                    let v = solve_overdetermined_gq(mat, rhs)?;
                    let mult = if upper { v[local_i].clone() } else { GaussianQ::zero().sub(&v[local_i]) };
                    for j in 0..=order_f.min(slots - 1) {
                        if j + 1 < slots {
                            block[j][j + 1] = mult.clone();
                        }
                    }
                }
                for j in 0..slots {
                    for kk in 0..slots {
                        if !block[j][kk].is_zero_gq() {
                            blocks[fi][ci][j][kk] =
                                blocks[fi][ci][j][kk].add(&block[j][kk]);
                        }
                    }
                }
            }
        }
    }
    Ok((blocks, verts, states))
}


pub fn build_transfer_edges(
    n: usize,
    q: &[Vec<GaussianQ>],
    u: &[GaussianQ],
    c: &GaussianQ,
    n_order: usize,
    k_mod: u64,
) -> Result<(Transfer, Vec<Vec<GMod>>, Vec<Vec<Option<bool>>>), String> {
    use crate::cryptanalysis::ecc2k130_l12_transfer::{
        common_scale_gq_data, residue_blocks_from_gq, residue_vector_from_gq,
    };
    let (blocks, verts_q, states) = build_gq_transfer_edges(n, q, u, c, n_order)?;
    let h = common_scale_gq_data(&blocks, &verts_q);
    let blocks_mod = residue_blocks_from_gq(k_mod, h, &blocks)?;
    let verts_mod = residue_vector_from_gq(k_mod, h, &verts_q)?;
    let slots = n_order + n + 1;
    let tr = Transfer {
        k: k_mod,
        states: states.len(),
        slots,
        blocks: blocks_mod,
    };
    Ok((tr, verts_mod, states))
}


fn gq_to_mod(k: u64, z: &GaussianQ) -> GMod {
    // For rational denominators odd relative to 2^k, use denominator inverse
    // coordinatewise; otherwise reduce numerator (test inputs integral/odd).
    let lift = |r: &BigRational| -> BigInt {
        let den = r.denom() % (BigInt::one() << k);
        let inv = invert_den_mod2k(den, k);
        let num = r.numer();
        (num * inv) % (BigInt::one() << k)
    };
    let gz = crate::cryptanalysis::ecc2k130_l12_gaussian_int::GaussianInt::new(
        lift(&z.re),
        lift(&z.im),
    );
    GMod::new(k, gz)
}

fn invert_den_mod2k(mut d: BigInt, k: u64) -> BigInt {
    let m = BigInt::one() << k;
    d %= &m;
    if d < BigInt::zero() { d += &m; }
    // d is odd; Newton/Hensel inversion modulo 2^k by brute extended euclid
    // on BigInt (k small in tests).
    let mut t = BigInt::zero();
    let mut newt = BigInt::one();
    let mut r = m.clone();
    let mut newr = d;
    while !newr.is_zero() {
        let q = &r / &newr;
        let nt = &t - &q * &newt;
        t = newt; newt = nt;
        let nr = &r - &q * &newr;
        r = newr; newr = nr;
    }
    if t < BigInt::zero() { t += &m; }
    t
}

fn gcd_big(mut a: BigInt, mut b: BigInt) -> BigInt {
    if a < BigInt::zero() { a = -a; }
    if b < BigInt::zero() { b = -b; }
    while !b.is_zero() {
        let r = &a % &b;
        a = b;
        b = r;
    }
    a
}

fn lcm_big(a: BigInt, b: &BigInt) -> BigInt {
    if a.is_zero() || b.is_zero() { return BigInt::zero(); }
    let g = gcd_big(a.clone(), b.clone());
    (a / g) * b
}

/// Common positive integer clearing the Gaussian-rational denominators of
/// `quadratic(Q,u,c)` (Lean `Moment.denominator_exists`).
pub fn common_polynomial_denominator(
    q: &[Vec<GaussianQ>],
    u: &[GaussianQ],
    c: &GaussianQ,
) -> BigInt {
    let mut d = BigInt::one();
    let mut absorb = |x: &GaussianQ, d: &mut BigInt| {
        *d = lcm_big(d.clone(), x.re.denom());
        *d = lcm_big(d.clone(), x.im.denom());
    };
    for row in q {
        for x in row { absorb(x, &mut d); }
    }
    for x in u { absorb(x, &mut d); }
    absorb(c, &mut d);
    d
}

/// Full Lean `Moment.recover` readout for Gaussian-rational quadratic data:
/// builds `edges`/`vertexVector`, picks `commonScale`, `denominator`, and
/// `bits`, evaluates `pathTotal` over `Z[i]/(2^k)`, and returns the unique
/// centered Gaussian integer `z` with
/// `z / amplitude = integrateTaylor(Q,u,c,N)`.
pub struct RecoveredMomentIntegral {
    pub z: GaussianInt,
    pub denominator: BigInt,
    pub common_scale: u64,
    pub recovery_bits: u64,
    pub amplitude: BigInt,
}

pub fn recover_rational_integral(
    n: usize,
    q: &[Vec<GaussianQ>],
    u: &[GaussianQ],
    c: &GaussianQ,
    n_order: usize,
) -> Result<RecoveredMomentIntegral, String> {
    use crate::cryptanalysis::ecc2k130_l12_gaussian_int::{
        centered, recovery_amplitude_big, recovery_bits_big,
        recover_centered_from_path_total, GaussianInt,
    };
    use crate::cryptanalysis::ecc2k130_l12_integral::taylor_denominator_big;
    use crate::cryptanalysis::ecc2k130_l12_transfer::{
        common_scale_gq_data, path_total, residue_blocks_from_gq, residue_vector_from_gq,
        Transfer,
    };
    if q.len() != n || u.len() != n || q.iter().any(|r| r.len() != n) {
        return Err("quadratic dimension mismatch".into());
    }
    for i in 0..n {
        for j in 0..n {
            if q[i][j] != q[j][i] {
                return Err("quadratic form matrix is not symmetric".into());
            }
        }
    }
    let d = common_polynomial_denominator(q, u, c);
    if d <= BigInt::zero() {
        return Err("nonpositive common denominator".into());
    }
    let d_big = taylor_denominator_big(n as u64, &d, n_order as u64);
    let (blocks, verts_q, states) = build_gq_transfer_edges(n, q, u, c, n_order)?;
    let h = common_scale_gq_data(&blocks, &verts_q);
    let k = recovery_bits_big(n as u64, h, &d_big);
    let blocks_mod = residue_blocks_from_gq(k, h, &blocks)?;
    let verts_mod = residue_vector_from_gq(k, h, &verts_q)?;
    let slots = n_order + n + 1;
    let tr = Transfer {
        k,
        states: states.len(),
        slots,
        blocks: blocks_mod,
    };
    let root = states
        .iter()
        .position(|s| s.iter().all(|x| x.is_none()))
        .ok_or("root state missing")?;
    let zero_states: Vec<usize> = states
        .iter()
        .enumerate()
        .filter(|(_, s)| s.iter().all(|x| x.is_some()))
        .map(|(i, _)| i)
        .collect();
    let path = path_total(n, &tr, &verts_mod, root, &zero_states, n_order + 1)?;
    let z = recover_centered_from_path_total(k, &d_big, &path.z)?;
    if !centered(k, &z) {
        return Err("recovered Gaussian integer is not strictly centered".into());
    }
    let amplitude = recovery_amplitude_big(n as u64, h, &d_big);
    Ok(RecoveredMomentIntegral {
        z,
        denominator: d_big,
        common_scale: h,
        recovery_bits: k,
        amplitude,
    })
}

/// Compute `integrateTaylor` using exact rational tensor quadrature.
pub fn integrate_taylor_reference(
    dim: usize,
    q: &[Vec<GaussianQ>],
    u: &[GaussianQ],
    c: &GaussianQ,
    n_order: usize,
) -> Result<GaussianQ, String> {
    let pair = eval_at(dim, &BigRational::one(), n_order, |x| {
        let mut re = c.re.clone();
        let mut im = c.im.clone();
        for i in 0..dim {
            re += &u[i].re * &x[i];
            im += &u[i].im * &x[i];
            for j in 0..dim {
                let w = &x[i] * &x[j];
                re += &q[i][j].re * &w;
                im += &q[i][j].im * &w;
            }
        }
        (re, im)
    })?;
    Ok(GaussianQ::new(pair.0, pair.1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::ecc2k130_l12_transfer::path_total;

    #[test]
    fn edges_path_total_equals_integrate_taylor_1d() {
        let n = 1usize;
        let q = vec![vec![GaussianQ::from_i64(3)]];
        let u = vec![GaussianQ::zero()];
        let c = GaussianQ::from_i64(1);
        let n_order = 1usize;
        let k_mod = 16u64;
        let (tr, verts, states) = build_transfer_edges(n, &q, &u, &c, n_order, k_mod).unwrap();
        let root = state_index(&states, &vec![None]);
        let zero_states: Vec<usize> = states
            .iter()
            .enumerate()
            .filter(|(_, s)| s.iter().all(|x| x.is_some()))
            .map(|(i, _)| i)
            .collect();
        let path = path_total(n, &tr, &verts, root, &zero_states, n_order + 1).unwrap();
        let integ = integrate_taylor_reference(n, &q, &u, &c, n_order).unwrap();
        // commonScale h=1 (a 1/2! vertex occurs), so pathTotal = 2^(h*(s+1)) I.
        let scaled = integ.scale(&BigRational::from_integer(BigInt::from(4u8)));
        let expected = gq_to_mod(k_mod, &scaled);
        assert_eq!(path, expected);
    }
    #[test]
    fn edges_path_total_equals_integrate_taylor_1d_kernel_branch() {
        // 1D kernel branch: A=0, b=1 => 2Az=b unsolvable; normalized kernel
        // v solves A v=0, v·b=1 so v=1. N=0 => integrateTaylor=1.
        let n = 1usize;
        let q = vec![vec![GaussianQ::zero()]];
        let u = vec![GaussianQ::from_i64(1)];
        let c = GaussianQ::zero();
        let n_order = 0usize;
        let k_mod = 16u64;
        let (tr, verts, states) = build_transfer_edges(n, &q, &u, &c, n_order, k_mod).unwrap();
        let root = state_index(&states, &vec![None]);
        let zero_states: Vec<usize> = states
            .iter()
            .enumerate()
            .filter(|(_, s)| s.iter().all(|x| x.is_some()))
            .map(|(i, _)| i)
            .collect();
        let path = path_total(n, &tr, &verts, root, &zero_states, n_order + 1).unwrap();
        let integ = integrate_taylor_reference(n, &q, &u, &c, n_order).unwrap();
        assert_eq!(path, gq_to_mod(k_mod, &integ));
    }

    #[test]
    fn moment_path_total_recovers_integral_via_centered_readout() {
        use crate::cryptanalysis::ecc2k130_l12_gaussian_int::{
            centered, recover_centered_from_path_total,
        };
        use crate::cryptanalysis::ecc2k130_l12_gaussian_int::GaussianInt;
        use crate::cryptanalysis::ecc2k130_l12_integral::taylor_denominator;
        // q=0,u=0,c=2, N=1, n=1: integralTaylor = 1 + 2 = 3.
        let n = 1usize;
        let q = vec![vec![GaussianQ::zero()]];
        let u = vec![GaussianQ::zero()];
        let c = GaussianQ::from_i64(2);
        let n_order = 1usize;
        let s = n as u64;
        let d = 1u64;
        // denominator(1,1,1) = 1! * 3! = 6.
        let denom_big = taylor_denominator(s, d, n_order as u64);
        let denom_u64: u64 = denom_big.to_string().parse().unwrap();
        let k = crate::cryptanalysis::ecc2k130_l12_gaussian_int::recovery_bits(s, 0, denom_u64);
        let (tr, verts, states) = build_transfer_edges(n, &q, &u, &c, n_order, k).unwrap();
        let root = state_index(&states, &vec![None]);
        let zero_states: Vec<usize> = states
            .iter()
            .enumerate()
            .filter(|(_, st)| st.iter().all(|x| x.is_some()))
            .map(|(i, _)| i)
            .collect();
        let path = path_total(n, &tr, &verts, root, &zero_states, n_order + 1).unwrap();
        let z = recover_centered_from_path_total(k, &BigInt::from(denom_u64), &path.z).unwrap();
        let expected = GaussianInt::new(BigInt::from(denom_u64 * 3), BigInt::zero());
        assert_eq!(z, expected);
        assert!(centered(k, &z));
    }

    #[test]
    fn moment_residue_scaling_recovers_integral_with_h1() {
        use crate::cryptanalysis::ecc2k130_l12_gaussian_int::{
            centered, recover_centered_from_path_total, recovery_bits, GaussianInt,
        };
        use crate::cryptanalysis::ecc2k130_l12_integral::taylor_denominator;
        // q=3,u=0,c=1,N=1,n=1: I=3, commonScale h=1, D=6,
        // amplitude = 2^(1*2)*6 = 24, z_expected = 24*3 = 72.
        let n = 1usize;
        let q = vec![vec![GaussianQ::from_i64(3)]];
        let u = vec![GaussianQ::zero()];
        let c = GaussianQ::from_i64(1);
        let n_order = 1usize;
        let s = n as u64;
        let denom_u64: u64 = taylor_denominator(s, 1, n_order as u64).to_string().parse().unwrap();
        let h = 1u64;
        let k = recovery_bits(s, h, denom_u64);
        let (tr, verts, states) = build_transfer_edges(n, &q, &u, &c, n_order, k).unwrap();
        let root = state_index(&states, &vec![None]);
        let zero_states: Vec<usize> = states
            .iter()
            .enumerate()
            .filter(|(_, st)| st.iter().all(|x| x.is_some()))
            .map(|(i, _)| i)
            .collect();
        let path = path_total(n, &tr, &verts, root, &zero_states, n_order + 1).unwrap();
        let z = recover_centered_from_path_total(k, &BigInt::from(denom_u64), &path.z).unwrap();
        let expected = GaussianInt::new(BigInt::from(72i64), BigInt::zero());
        assert_eq!(z, expected);
        assert!(centered(k, &z));
    }

    #[test]
    fn full_moment_recover_matches_complex_rational_integral() {
        use num_rational::BigRational;
        // 2D complex Gaussian-rational quadratic with nontrivial fractional data.
        let rat = |a: i64, b: i64| BigRational::new(BigInt::from(a), BigInt::from(b));
        let gq = |a: i64, b: i64, c: i64, d: i64| {
            GaussianQ::new(rat(a, b), rat(c, d))
        };
        let n = 2usize;
        let q = vec![
            vec![gq(1, 2, 1, 4), gq(1, 4, -1, 8)],
            vec![gq(1, 4, -1, 8), gq(-1, 2, 1, 2)],
        ];
        let u = vec![gq(1, 4, -1, 4), gq(1, 8, 1, 8)];
        let c = gq(1, 2, -1, 4);
        let n_order = 2usize;
        let rec = recover_rational_integral(n, &q, &u, &c, n_order).unwrap();
        let reference = integrate_taylor_reference(n, &q, &u, &c, n_order).unwrap();
        // y = z / amplitude must equal the exact rational Taylor integral.
        let amp = BigRational::from_integer(rec.amplitude.clone());
        let y_re = BigRational::from_integer(rec.z.re.clone()) / &amp;
        let y_im = BigRational::from_integer(rec.z.im.clone()) / &amp;
        assert_eq!(y_re, reference.re);
        assert_eq!(y_im, reference.im);
        // And the recovered numerator is the scaled exact denominator times I.
        let dref = &rec.denominator;
        let scaled_re = &reference.re * dref;
        let scaled_im = &reference.im * dref;
        assert_eq!(scaled_re.denom(), &BigInt::one());
        assert_eq!(scaled_im.denom(), &BigInt::one());
    }

}
