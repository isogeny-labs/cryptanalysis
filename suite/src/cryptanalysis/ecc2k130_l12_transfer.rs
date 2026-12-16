//! Port of Lean `Moment.Transfer` / `pathTotal` over the Gaussian-integer
//! residue ring `Z[i]/(2^k)` (certified/auxiliary/Moment.lean).

use num_bigint::{BigInt, Sign};
use num_traits::Zero;

use crate::cryptanalysis::ecc2k130_l12_gaussian_int::{
    reduce_gaussian, GaussianInt, GaussianQ,
};
use num_rational::BigRational;
use num_traits::One;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GMod {
    pub k: u64,
    pub z: GaussianInt,
}

impl GMod {
    pub fn new(k: u64, z: GaussianInt) -> Self {
        Self { k, z: reduce_gaussian(k, &z) }
    }
    pub fn from_i64(k: u64, re: i64, im: i64) -> Self {
        Self::new(k, GaussianInt::new(BigInt::from(re), BigInt::from(im)))
    }
    pub fn zero(k: u64) -> Self { Self::new(k, GaussianInt::zero()) }
    pub fn add(&self, o: &Self) -> Self {
        debug_assert_eq!(self.k, o.k);
        Self::new(self.k, self.z.add(&o.z))
    }
    pub fn mul(&self, o: &Self) -> Self {
        debug_assert_eq!(self.k, o.k);
        Self::new(self.k, self.z.mul(&o.z))
    }
    pub fn is_zero(&self) -> bool {
        self.z.re.is_zero() && self.z.im.is_zero()
    }
}

/// Nested transfer matrix: `blocks[F][G]` is a `slots x slots` matrix over
/// the Gaussian residue ring.
#[derive(Clone, Debug)]
pub struct Transfer {
    pub k: u64,
    pub states: usize,
    pub slots: usize,
    pub blocks: Vec<Vec<Vec<Vec<GMod>>>>,
}

impl Transfer {
    pub fn zero(k: u64, states: usize, slots: usize) -> Self {
        let zero_block = vec![vec![GMod::zero(k); slots]; slots];
        Self {
            k,
            states,
            slots,
            blocks: vec![vec![zero_block; states]; states],
        }
    }

    pub fn identity(k: u64, states: usize, slots: usize) -> Self {
        let mut t = Self::zero(k, states, slots);
        for s in 0..states {
            for i in 0..slots {
                t.blocks[s][s][i][i] = GMod::from_i64(k, 1, 0);
            }
        }
        t
    }

    pub fn mul(&self, other: &Self) -> Result<Self, String> {
        if self.states != other.states || self.slots != other.slots || self.k != other.k {
            return Err("transfer dimension/modulus mismatch".into());
        }
        let n = self.states;
        let sl = self.slots;
        let mut out = Self::zero(self.k, n, sl);
        for f in 0..n {
            for g in 0..n {
                for h in 0..n {
                    // block matrix multiply
                    for i in 0..sl {
                        for j in 0..sl {
                            let mut acc = GMod::zero(self.k);
                            for t in 0..sl {
                                let prod = self.blocks[f][h][i][t].mul(&other.blocks[h][g][t][j]);
                                acc = acc.add(&prod);
                            }
                            out.blocks[f][g][i][j] = out.blocks[f][g][i][j].add(&acc);
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    pub fn pow(&self, mut e: usize) -> Result<Self, String> {
        let mut base = self.clone();
        let mut acc = Self::identity(self.k, self.states, self.slots);
        while e > 0 {
            if e & 1 == 1 { acc = acc.mul(&base)?; }
            base = base.mul(&base)?;
            e >>= 1;
        }
        Ok(acc)
    }

    pub fn apply_block_vec(&self, state_f: usize, state_g: usize, v: &[GMod]) -> Result<Vec<GMod>, String> {
        if v.len() != self.slots { return Err("vector length mismatch".into()); }
        let mut out = vec![GMod::zero(self.k); self.slots];
        for i in 0..self.slots {
            let mut acc = GMod::zero(self.k);
            for j in 0..self.slots {
                acc = acc.add(&self.blocks[state_f][state_g][i][j].mul(&v[j]));
            }
            out[i] = acc;
        }
        Ok(out)
    }
}

/// Port of Lean `Moment.pathTotal`: sum over zero-dimensional states `G` of
/// `(E^steps)[whole][G] * V[G]`, then sum the first `slots_to_sum` root slots.
pub fn path_total(
    steps: usize,
    e: &Transfer,
    v: &[Vec<GMod>],
    root_state: usize,
    zero_states: &[usize],
    slots_to_sum: usize,
) -> Result<GMod, String> {
    if v.len() != e.states || slots_to_sum > e.slots {
        return Err("path_total dimension mismatch".into());
    }
    let power = e.pow(steps)?;
    let mut total = GMod::zero(e.k);
    for j in 0..slots_to_sum {
        let mut slot_acc = GMod::zero(e.k);
        for &g in zero_states {
            if g >= e.states { return Err("zero-state index out of range".into()); }
            let vec = power.apply_block_vec(root_state, g, &v[g])?;
            slot_acc = slot_acc.add(&vec[j]);
        }
        total = total.add(&slot_acc);
    }
    Ok(total)
}


fn mod_2k(x: &BigInt, k: u64) -> BigInt {
    let m = BigInt::one() << k;
    let mut v = x % &m;
    if v < BigInt::zero() { v += &m; }
    v
}

fn odd_inverse_mod_2k(d: &BigInt, k: u64) -> Result<BigInt, String> {
    let m = BigInt::one() << k;
    let mut a = mod_2k(d, k);
    if (&a % 2i32).is_zero() { return Err("even denominator in residue block".into()); }
    let (mut old_r, mut r) = (a.clone(), m.clone());
    let (mut old_s, mut s) = (BigInt::one(), BigInt::zero());
    while !r.is_zero() {
        let q = &old_r / &r;
        let nr = &old_r - &q * &r;
        old_r = r; r = nr;
        let ns = &old_s - &q * &s;
        old_s = s; s = ns;
    }
    if old_r != BigInt::one() { return Err("denominator not invertible".into()); }
    a = mod_2k(&old_s, k);
    Ok(a)
}

/// Lean `Moment.readMod k` applied to `2^h * x` for a Gaussian rational.
pub fn read_mod_gaussian_q(k: u64, h: u64, x: &GaussianQ) -> Result<GMod, String> {
    let scale = BigRational::from_integer(BigInt::one() << h);
    let re = &x.re * &scale;
    let im = &x.im * &scale;
    let lift = |r: &BigRational| -> Result<BigInt, String> {
        let den = r.denom();
        if (den % 2i32).is_zero() {
            return Err("2^h*x still has even denominator".into());
        }
        let inv = odd_inverse_mod_2k(den, k)?;
        Ok(mod_2k(&(r.numer() * inv), k))
    };
    let gz = GaussianInt::new(lift(&re)?, lift(&im)?);
    Ok(GMod::new(k, gz))
}

/// Common binary scaling exponent for rational transfer blocks and vertices
/// (Lean `Moment.commonScale`).
pub fn common_scale_gq_data(
    blocks: &[Vec<Vec<Vec<GaussianQ>>>],
    vertices: &[Vec<GaussianQ>],
) -> u64 {
    let mut h = 0u64;
    for fb in blocks {
        for gb in fb {
            for row in gb {
                for x in row { h = h.max(x.height()); }
            }
        }
    }
    for v in vertices {
        for x in v { h = h.max(x.height()); }
    }
    h
}

/// Lean `Moment.residueBlocks`: map all rational transfer blocks through
/// `readMod k (2^h * ·)`.
pub fn residue_blocks_from_gq(
    k: u64,
    h: u64,
    blocks: &[Vec<Vec<Vec<GaussianQ>>>],
) -> Result<Vec<Vec<Vec<Vec<GMod>>>>, String> {
    let states = blocks.len();
    let mut out = Vec::with_capacity(states);
    for f in 0..states {
        let mut rows = Vec::with_capacity(states);
        for g in 0..states {
            let mut mat = Vec::with_capacity(blocks[f][g].len());
            for row in &blocks[f][g] {
                let mut r = Vec::with_capacity(row.len());
                for x in row { r.push(read_mod_gaussian_q(k, h, x)?); }
                mat.push(r);
            }
            rows.push(mat);
        }
        out.push(rows);
    }
    Ok(out)
}

/// Lean `Moment.residueVector`.
pub fn residue_vector_from_gq(
    k: u64,
    h: u64,
    vertices: &[Vec<GaussianQ>],
) -> Result<Vec<Vec<GMod>>, String> {
    let mut out = Vec::with_capacity(vertices.len());
    for v in vertices {
        let mut row = Vec::with_capacity(v.len());
        for x in v { row.push(read_mod_gaussian_q(k, h, x)?); }
        out.push(row);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small_transfer(k: u64) -> Transfer {
        // 2 states, 2 slots. Nonzero edges 0->1 and 1->1, with simple blocks.
        let mut e = Transfer::zero(k, 2, 2);
        e.blocks[0][1] = vec![
            vec![GMod::from_i64(k, 1, 0), GMod::from_i64(k, 1, -1)],
            vec![GMod::from_i64(k, 0, 1), GMod::from_i64(k, 2, 0)],
        ];
        e.blocks[1][1] = vec![
            vec![GMod::from_i64(k, 1, 1), GMod::from_i64(k, 0, 0)],
            vec![GMod::from_i64(k, 0, 0), GMod::from_i64(k, 1, -1)],
        ];
        e
    }

    #[test]
    fn transfer_power_and_path_total_ring_identities() {
        let k = 5u64;
        let e = small_transfer(k);
        // Identity power zero.
        let p0 = e.pow(0).unwrap();
        let v0 = vec![GMod::from_i64(k, 3, 2), GMod::from_i64(k, -1, 4)];
        assert_eq!(p0.apply_block_vec(0, 0, &v0).unwrap(), v0);
        // Matrix associativity for a small case: E^2 = E*E.
        let p2 = e.pow(2).unwrap();
        let pm = e.mul(&e).unwrap();
        assert_eq!(p2.blocks, pm.blocks);
        // path_total with zero state 1 and root 0.
        let v = vec![
            vec![GMod::zero(k), GMod::zero(k)],
            vec![GMod::from_i64(k, 1, 0), GMod::from_i64(k, 0, 1)],
        ];
        let total = path_total(2, &e, &v, 0, &[1], 2).unwrap();
        // Direct expansion of (E^2)[0][1] * V[1] summed over two slots.
        let p = e.pow(2).unwrap();
        let vec = p.apply_block_vec(0, 1, &v[1]).unwrap();
        let direct = vec[0].add(&vec[1]);
        assert_eq!(total, direct);
    }
    #[test]
    fn residue_blocks_scale_by_common_height() {
        let half = BigRational::new(BigInt::from(1u8), BigInt::from(2u8));
        let quarter = BigRational::new(BigInt::from(1u8), BigInt::from(4u8));
        let blocks = vec![vec![vec![vec![GaussianQ::new(half.clone(), BigRational::zero())]]]];
        let verts = vec![vec![GaussianQ::new(quarter.clone(), BigRational::zero())]];
        let h = common_scale_gq_data(&blocks, &verts);
        assert_eq!(h, 2);
        let k = 8u64;
        let rb = residue_blocks_from_gq(k, h, &blocks).unwrap();
        let rv = residue_vector_from_gq(k, h, &verts).unwrap();
        // 2^2 * 1/2 = 2; 2^2 * 1/4 = 1 mod 2^8.
        assert_eq!(rb[0][0][0][0].z.re, BigInt::from(2u8));
        assert_eq!(rv[0][0].z.re, BigInt::from(1u8));
    }

}
