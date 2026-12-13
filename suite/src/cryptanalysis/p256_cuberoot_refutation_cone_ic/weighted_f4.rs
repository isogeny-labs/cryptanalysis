//! Weighted `wdegrevlex` F4 Gröbner-basis engine with Gebauer-Möller pair pruning and
//! two-level 64-bit hierarchical bitset sparse accumulator (`SparseFieldAcc`).

#![allow(unused_imports)]
use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::{BuildHasherDefault, Hash, Hasher};
use std::time::{Duration, Instant};

use super::*;

// ── Weighted F4 (`wdegrevlex`) Engine ──

pub const MAX_WEIGHTED_VARS: usize = 72;
pub const PUBLIC_WORDS: usize = 18;

#[derive(Default, Clone, Copy)]
pub struct FastHasher(u64);
impl Hasher for FastHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3) ^ (b as u64);
        }
    }
    #[inline]
    fn write_u64(&mut self, i: u64) {
        if self.0 == 0 {
            self.0 = i;
        } else {
            self.0 = self.0.rotate_left(23).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ i;
        }
    }
    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.0 = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ self.0.rotate_left(19);
    }
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
}

pub type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<FastHasher>>;
pub type FastSet<K> = HashSet<K, BuildHasherDefault<FastHasher>>;

const WORD_MIX_18: [u64; PUBLIC_WORDS] = [
    0x9E37_79B9_7F4A_7C15,
    0xBF58_476D_1CE4_E5B9,
    0x94D0_49BB_1331_11EB,
    0xD6E8_FEB8_6659_FD93,
    0xA5A3_5625_AA39_649D,
    0xC2B2_AE3D_27D4_EB4F,
    0x1656_67B1_9E37_79F9,
    0x85EB_CA77_C2B2_AE63,
    0x27D4_EB2F_1656_67C5,
    0x9E37_79B1_85EB_CA87,
    0x517C_C1B7_2722_0A95,
    0x90B1_5A32_614F_87C3,
    0x6C62_272E_07BB_0143,
    0xD816_3841_2F9A_BC57,
    0x7F4A_7C15_9E37_79B9,
    0x1CE4_E5B9_BF58_476D,
    0x1331_11EB_94D0_49BB,
    0x6659_FD93_D6E8_FEB9,
];

#[inline(always)]
pub(super) fn word_hash_contrib(k: usize, w: u64) -> u64 {
    w.wrapping_mul(WORD_MIX_18[k]).rotate_left(31)
}

#[inline(always)]
pub(super) fn finalize_mono_hash(word_sum: u64, d1: u32, d2: u32) -> u64 {
    let mut h = word_sum ^ (((d1 as u64) << 32) | (d2 as u64));
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

/// Packed weighted monomial (`wdegrevlex`, up to 72 variables).
#[repr(C, align(16))]
#[derive(Clone, Copy, Debug)]
pub struct Mono72W {
    pub wdeg: u32,
    pub udeg: u32,
    pub exps: [[u16; 4]; PUBLIC_WORDS],
}

impl Default for Mono72W {
    #[inline(always)]
    fn default() -> Self {
        Self {
            wdeg: 0,
            udeg: 0,
            exps: [[0u16; 4]; PUBLIC_WORDS],
        }
    }
}

impl PartialEq for Mono72W {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.wdeg == other.wdeg && self.udeg == other.udeg && self.exps == other.exps
    }
}
impl Eq for Mono72W {}

impl Hash for Mono72W {
    #[inline(always)]
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.fast_hash());
    }
}

impl Mono72W {
    #[inline(always)]
    pub fn one() -> Self {
        Self::default()
    }

    #[inline(always)]
    pub fn word4(&self, k: usize) -> u64 {
        let [a, b, c, d] = self.exps[k];
        (a as u64) | ((b as u64) << 16) | ((c as u64) << 32) | ((d as u64) << 48)
    }

    #[inline(always)]
    pub fn word_hash_sum(&self, active_words: usize) -> u64 {
        let mut s = 0u64;
        for k in 0..active_words.min(PUBLIC_WORDS) {
            let w = self.word4(k);
            if w != 0 {
                s = s.wrapping_add(word_hash_contrib(k, w));
            }
        }
        s
    }

    #[inline(always)]
    pub fn fast_hash(&self) -> u64 {
        finalize_mono_hash(self.word_hash_sum(PUBLIC_WORDS), self.wdeg, self.udeg)
    }

    #[inline(always)]
    pub fn eq_active(&self, other: &Self, active_words: usize) -> bool {
        self.wdeg == other.wdeg
            && self.udeg == other.udeg
            && self.exps[..active_words] == other.exps[..active_words]
    }

    pub fn from_exps(exps: &[u16], weights: &[u32]) -> Self {
        assert!(exps.len() <= MAX_WEIGHTED_VARS && exps.len() == weights.len());
        let mut arr = [[0u16; 4]; PUBLIC_WORDS];
        let mut udeg = 0u32;
        let mut wdeg = 0u64;
        for (i, &e) in exps.iter().enumerate() {
            arr[i >> 2][i & 3] = e;
            udeg += e as u32;
            wdeg += (e as u64) * (weights[i] as u64);
        }
        Self {
            wdeg: wdeg as u32,
            udeg,
            exps: arr,
        }
    }

    pub fn to_exps(&self, n_vars: usize) -> Vec<u16> {
        (0..n_vars).map(|i| self.exps[i >> 2][i & 3]).collect()
    }

    #[inline(always)]
    pub fn exp(&self, i: usize) -> u16 {
        self.exps[i >> 2][i & 3]
    }

    #[inline(always)]
    pub fn mul(self, rhs: Self, active_words: usize) -> Self {
        let mut exps = [[0u16; 4]; PUBLIC_WORDS];
        for k in 0..active_words {
            exps[k] = [
                self.exps[k][0] + rhs.exps[k][0],
                self.exps[k][1] + rhs.exps[k][1],
                self.exps[k][2] + rhs.exps[k][2],
                self.exps[k][3] + rhs.exps[k][3],
            ];
        }
        Self {
            wdeg: self.wdeg + rhs.wdeg,
            udeg: self.udeg + rhs.udeg,
            exps,
        }
    }

    #[inline(always)]
    pub fn div_exact(self, divisor: Self, active_words: usize) -> Self {
        let mut exps = [[0u16; 4]; PUBLIC_WORDS];
        for k in 0..active_words {
            exps[k] = [
                self.exps[k][0] - divisor.exps[k][0],
                self.exps[k][1] - divisor.exps[k][1],
                self.exps[k][2] - divisor.exps[k][2],
                self.exps[k][3] - divisor.exps[k][3],
            ];
        }
        Self {
            wdeg: self.wdeg - divisor.wdeg,
            udeg: self.udeg - divisor.udeg,
            exps,
        }
    }

    #[inline(always)]
    pub fn divides(&self, target: &Self, active_words: usize) -> bool {
        if self.wdeg > target.wdeg || self.udeg > target.udeg {
            return false;
        }
        for k in 0..active_words {
            let [a0, a1, a2, a3] = self.exps[k];
            let [b0, b1, b2, b3] = target.exps[k];
            if (a0 > b0) | (a1 > b1) | (a2 > b2) | (a3 > b3) {
                return false;
            }
        }
        true
    }

    #[inline(always)]
    pub fn lcm_equals(&self, rhs: &Self, target: &Self, active_words: usize) -> bool {
        for k in 0..active_words {
            let [a0, a1, a2, a3] = self.exps[k];
            let [b0, b1, b2, b3] = rhs.exps[k];
            let [t0, t1, t2, t3] = target.exps[k];
            if (a0.max(b0) != t0) | (a1.max(b1) != t1) | (a2.max(b2) != t2) | (a3.max(b3) != t3) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub fn lcm_padded(
        &self,
        rhs: &Self,
        weights_padded: &[[u32; 4]; PUBLIC_WORDS],
        active_words: usize,
    ) -> Self {
        let mut exps = [[0u16; 4]; PUBLIC_WORDS];
        let mut udeg = 0u32;
        let mut wdeg = 0u64;
        for k in 0..active_words {
            let [a0, a1, a2, a3] = self.exps[k];
            let [b0, b1, b2, b3] = rhs.exps[k];
            if (a0 | a1 | a2 | a3 | b0 | b1 | b2 | b3) == 0 {
                continue;
            }
            let e0 = a0.max(b0);
            let e1 = a1.max(b1);
            let e2 = a2.max(b2);
            let e3 = a3.max(b3);
            exps[k] = [e0, e1, e2, e3];
            udeg += (e0 as u32) + (e1 as u32) + (e2 as u32) + (e3 as u32);
            let [w0, w1, w2, w3] = weights_padded[k];
            wdeg += (e0 as u64) * (w0 as u64)
                + (e1 as u64) * (w1 as u64)
                + (e2 as u64) * (w2 as u64)
                + (e3 as u64) * (w3 as u64);
        }
        Self {
            wdeg: wdeg as u32,
            udeg,
            exps,
        }
    }

    #[inline(always)]
    pub fn supp_mask(&self, active_words: usize) -> u128 {
        let mut mask = 0u128;
        for k in 0..active_words {
            let [e0, e1, e2, e3] = self.exps[k];
            if (e0 | e1 | e2 | e3) == 0 {
                continue;
            }
            let base = k * 4;
            if e0 != 0 {
                mask |= 1u128 << base;
            }
            if e1 != 0 {
                mask |= 1u128 << (base + 1);
            }
            if e2 != 0 {
                mask |= 1u128 << (base + 2);
            }
            if e3 != 0 {
                mask |= 1u128 << (base + 3);
            }
        }
        mask
    }

    #[inline(always)]
    pub fn cmp_wgrevlex(&self, other: &Self, active_words: usize) -> Ordering {
        match self.wdeg.cmp(&other.wdeg) {
            Ordering::Equal => {}
            ord => return ord,
        }
        for k in (0..active_words).rev() {
            let wa = self.word4(k);
            let wb = other.word4(k);
            if wa != wb {
                return wb.cmp(&wa);
            }
        }
        Ordering::Equal
    }
}

pub type WF4Poly = Vec<(Mono72W, u32)>;

#[derive(Clone, Debug)]
pub struct WF4Config {
    pub max_wdegree: u32,
    pub max_cols_cap: usize,
    pub max_nnz_cap: usize,
    pub budget: Option<Duration>,
}

impl Default for WF4Config {
    fn default() -> Self {
        Self {
            max_wdegree: 10_000_000,
            max_cols_cap: 500_000,
            max_nnz_cap: 100_000_000,
            budget: Some(Duration::from_secs(30)),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct WF4Metrics {
    pub inconsistent: bool,
    pub timed_out: bool,
    pub capped: bool,
    pub d_f4_weighted: u32,
    pub d_new_weighted: u32,
    pub degree_reached_weighted: u32,
    pub max_unweighted_deg: u32,
    pub refutation_step_w_deg: Option<u32>,
    pub refutation_step_u_deg: Option<u32>,
    pub steps: usize,
    pub total_macaulay_rows: usize,
    pub max_rows: usize,
    pub max_cols: usize,
    pub field_ops: u64,
    pub inv_count: u64,
    pub basis_size: usize,
    pub ms: f64,
}

#[derive(Clone, Debug)]
pub struct WF4Result {
    pub basis: Vec<WF4Poly>,
    pub metrics: WF4Metrics,
}

#[derive(Clone)]
pub(super) struct CritPairW {
    pub(super) seq: u64,
    pub(super) i: usize,
    pub(super) j: usize,
    pub(super) supp: u128,
    pub(super) lcm: Mono72W,
}

pub(super) fn gm_update_w(
    h: Mono72W,
    lms: &[Mono72W],
    lm_supps: &[u128],
    pairs: &mut Vec<CritPairW>,
    pair_refcnt: &mut [u32],
    alive: &mut [bool],
    k: usize,
    weights_padded: &[[u32; 4]; PUBLIC_WORDS],
    active_words: usize,
) -> Vec<(usize, u128, Mono72W)> {
    let h_supp = h.supp_mask(active_words);
    let mut write_idx = 0usize;
    for read_idx in 0..pairs.len() {
        let keep = {
            let pr = &pairs[read_idx];
            (h_supp & !pr.supp) != 0
                || h.wdeg > pr.lcm.wdeg
                || h.udeg > pr.lcm.udeg
                || !h.divides(&pr.lcm, active_words)
                || lms[pr.i].lcm_equals(&h, &pr.lcm, active_words)
                || lms[pr.j].lcm_equals(&h, &pr.lcm, active_words)
        };
        if keep {
            if write_idx != read_idx {
                pairs[write_idx] = pairs[read_idx].clone();
            }
            write_idx += 1;
        } else {
            let pr = &pairs[read_idx];
            pair_refcnt[pr.i] -= 1;
            pair_refcnt[pr.j] -= 1;
        }
    }
    pairs.truncate(write_idx);

    let mut cand: Vec<(usize, usize, u128, bool, Mono72W)> = Vec::with_capacity(k);
    for i in 0..k {
        if !alive[i] {
            continue;
        }
        let lmi = lms[i];
        let i_supp = lm_supps[i];
        if (h_supp & !i_supp) == 0 && h.divides(&lmi, active_words) {
            alive[i] = false;
        }
        let cp = (h_supp & i_supp) == 0;
        let l = if cp {
            h.mul(lmi, active_words)
        } else {
            h.lcm_padded(&lmi, weights_padded, active_words)
        };
        cand.push((cand.len(), i, h_supp | i_supp, cp, l));
    }

    cand.sort_unstable_by(|a, b| {
        a.4.wdeg
            .cmp(&b.4.wdeg)
            .then_with(|| a.4.udeg.cmp(&b.4.udeg))
            .then_with(|| a.0.cmp(&b.0))
    });

    let n_c = cand.len();
    let mut kept = vec![true; n_c];
    for a in 0..n_c {
        if cand[a].3 {
            continue;
        }
        let a_supp = cand[a].2;
        let a_wdeg = cand[a].4.wdeg;
        let a_udeg = cand[a].4.udeg;
        let a_orig = cand[a].0;
        for b in 0..n_c {
            if cand[b].4.wdeg > a_wdeg {
                break;
            }
            if b == a || !kept[b] || (cand[b].2 & !a_supp) != 0 || cand[b].4.udeg > a_udeg {
                continue;
            }
            if cand[b].4.divides(&cand[a].4, active_words) {
                if cand[b].4.eq_active(&cand[a].4, active_words) && cand[b].0 < a_orig {
                    continue;
                }
                kept[a] = false;
                break;
            }
        }
    }

    cand.into_iter()
        .zip(kept)
        .filter_map(|((_, i, s, cp, l), keep)| (!cp && keep).then_some((i, s, l)))
        .collect()
}

/// Generic two-level 64-bit hierarchical bitset sparse accumulator over any [`ConeField`].
pub struct SparseFieldAcc<F: ConeField> {
    vals: Vec<F::Elem>,
    l2: Vec<u64>,
    l1: Vec<u64>,
    active_l1_len: usize,
}

impl<F: ConeField> Default for SparseFieldAcc<F> {
    fn default() -> Self {
        Self::new()
    }
}

impl<F: ConeField> SparseFieldAcc<F> {
    pub fn new() -> Self {
        Self {
            vals: Vec::new(),
            l2: Vec::new(),
            l1: Vec::new(),
            active_l1_len: 0,
        }
    }

    #[inline]
    pub fn clear_all(&mut self, fld: &F) {
        let z = fld.zero();
        for i1 in 0..self.active_l1_len {
            let mut w1 = self.l1[i1];
            if w1 != 0 {
                self.l1[i1] = 0;
                while w1 != 0 {
                    let b1 = w1.trailing_zeros() as usize;
                    w1 &= w1 - 1;
                    let i2 = (i1 << 6) | b1;
                    let mut w2 = self.l2[i2];
                    self.l2[i2] = 0;
                    while w2 != 0 {
                        let b2 = w2.trailing_zeros() as usize;
                        w2 &= w2 - 1;
                        self.vals[(i2 << 6) | b2] = z;
                    }
                }
            }
        }
    }

    #[inline]
    pub fn prepare(&mut self, n_cols: usize, fld: &F) {
        self.clear_all(fld);
        let n_cols = n_cols.max(1);
        let l2_len = n_cols.div_ceil(64);
        let l1_len = l2_len.div_ceil(64);
        if self.vals.len() < n_cols {
            self.vals
                .resize(n_cols.next_power_of_two().max(64), fld.zero());
        }
        if self.l2.len() < l2_len {
            self.l2.resize(l2_len.next_power_of_two().max(4), 0);
        }
        if self.l1.len() < l1_len {
            self.l1.resize(l1_len.next_power_of_two().max(4), 0);
        }
        self.active_l1_len = l1_len;
    }

    #[inline(always)]
    pub fn set_nonzero(&mut self, col: usize, val: F::Elem, fld: &F) {
        if fld.is_zero(val) {
            return;
        }
        self.vals[col] = val;
        let i2 = col >> 6;
        let prev2 = self.l2[i2];
        self.l2[i2] = prev2 | (1u64 << (col & 63));
        if prev2 == 0 {
            self.l1[i2 >> 6] |= 1u64 << (i2 & 63);
        }
    }

    #[inline(always)]
    pub fn add_single(&mut self, col: usize, val: F::Elem, fld: &F) {
        if fld.is_zero(val) {
            return;
        }
        let cur = self.vals[col];
        if fld.is_zero(cur) {
            let i2 = col >> 6;
            let prev2 = self.l2[i2];
            self.l2[i2] = prev2 | (1u64 << (col & 63));
            if prev2 == 0 {
                self.l1[i2 >> 6] |= 1u64 << (i2 & 63);
            }
            self.vals[col] = val;
        } else {
            self.vals[col] = fld.add(cur, val);
        }
    }

    #[inline(always)]
    pub fn add_mul_zip(&mut self, neg_f: F::Elem, cols: &[u32], coeffs: &[F::Elem], fld: &F) {
        if cols.is_empty() {
            return;
        }
        let mut cur_i2 = (cols[0] as usize) >> 6;
        let mut acc_w2 = 0u64;
        for (&cc_u32, &rv) in cols.iter().zip(coeffs) {
            if fld.is_zero(rv) {
                continue;
            }
            let cc = cc_u32 as usize;
            let i2 = cc >> 6;
            if i2 != cur_i2 {
                if acc_w2 != 0 {
                    let prev2 = self.l2[cur_i2];
                    self.l2[cur_i2] = prev2 | acc_w2;
                    if prev2 == 0 {
                        self.l1[cur_i2 >> 6] |= 1u64 << (cur_i2 & 63);
                    }
                    acc_w2 = 0;
                }
                cur_i2 = i2;
            }
            let prod = fld.mul(neg_f, rv);
            let cur = self.vals[cc];
            if fld.is_zero(cur) {
                acc_w2 |= 1u64 << (cc & 63);
                self.vals[cc] = prod;
            } else {
                self.vals[cc] = fld.add(cur, prod);
            }
        }
        if acc_w2 != 0 {
            let prev2 = self.l2[cur_i2];
            self.l2[cur_i2] = prev2 | acc_w2;
            if prev2 == 0 {
                self.l1[cur_i2 >> 6] |= 1u64 << (cur_i2 & 63);
            }
        }
    }

    #[inline(always)]
    pub fn add_mul_slice(&mut self, neg_f: F::Elem, tail: &[(u32, F::Elem)], fld: &F) {
        if tail.is_empty() {
            return;
        }
        let mut cur_i2 = (tail[0].0 as usize) >> 6;
        let mut acc_w2 = 0u64;
        for &(cc_u32, rv) in tail {
            let cc = cc_u32 as usize;
            let i2 = cc >> 6;
            if i2 != cur_i2 {
                if acc_w2 != 0 {
                    let prev2 = self.l2[cur_i2];
                    self.l2[cur_i2] = prev2 | acc_w2;
                    if prev2 == 0 {
                        self.l1[cur_i2 >> 6] |= 1u64 << (cur_i2 & 63);
                    }
                    acc_w2 = 0;
                }
                cur_i2 = i2;
            }
            let prod = fld.mul(neg_f, rv);
            let cur = self.vals[cc];
            if fld.is_zero(cur) {
                acc_w2 |= 1u64 << (cc & 63);
                self.vals[cc] = prod;
            } else {
                self.vals[cc] = fld.add(cur, prod);
            }
        }
        if acc_w2 != 0 {
            let prev2 = self.l2[cur_i2];
            self.l2[cur_i2] = prev2 | acc_w2;
            if prev2 == 0 {
                self.l1[cur_i2 >> 6] |= 1u64 << (cur_i2 & 63);
            }
        }
    }

    #[inline(always)]
    pub fn next_and_clear(&mut self, cur_idx1: &mut usize, fld: &F) -> Option<(usize, F::Elem)> {
        let l1_len = self.active_l1_len;
        let z = fld.zero();
        let mut i1 = *cur_idx1;
        while i1 < l1_len {
            let w1 = self.l1[i1];
            if w1 != 0 {
                *cur_idx1 = i1;
                let b1 = w1.trailing_zeros() as usize;
                let i2 = (i1 << 6) | b1;
                let w2 = self.l2[i2];
                let b2 = w2.trailing_zeros() as usize;
                let col = (i2 << 6) | b2;
                let val = self.vals[col];
                self.vals[col] = z;
                let nw2 = w2 & (w2 - 1);
                self.l2[i2] = nw2;
                if nw2 == 0 {
                    self.l1[i1] = w1 & (w1 - 1);
                }
                return Some((col, val));
            }
            i1 += 1;
        }
        *cur_idx1 = l1_len;
        None
    }
}

pub(super) struct WInterner {
    slots: Vec<(u64, u32, u32)>,
    cur_gen: u32,
}

impl WInterner {
    pub(super) fn with_capacity(cap: usize) -> Self {
        Self {
            slots: vec![(0, 0, 0); cap.next_power_of_two().max(1024)],
            cur_gen: 1,
        }
    }
    pub(super) fn begin_round(&mut self) {
        self.cur_gen = self.cur_gen.wrapping_add(1);
        if self.cur_gen == 0 {
            self.slots.fill((0, 0, 0));
            self.cur_gen = 1;
        }
    }
    fn grow(&mut self, monos: &[Mono72W], aw: usize) {
        let new_cap = (self.slots.len() * 2).max(2048);
        self.slots = vec![(0, 0, 0); new_cap];
        self.cur_gen = 1;
        let mask = new_cap - 1;
        for (id, m) in monos.iter().enumerate() {
            let h = finalize_mono_hash(m.word_hash_sum(aw), m.wdeg, m.udeg);
            let mut s = (h as usize) & mask;
            while self.slots[s].1 == 1 {
                s = (s + 1) & mask;
            }
            self.slots[s] = (h, 1, id as u32);
        }
    }
    #[inline]
    pub(super) fn intern(
        &mut self,
        m: &Mono72W,
        aw: usize,
        monos: &mut Vec<Mono72W>,
        done: &mut Vec<bool>,
        queue: &mut Vec<u32>,
    ) -> u32 {
        if (monos.len() + 1) * 2 > self.slots.len() {
            self.grow(monos, aw);
        }
        let h = finalize_mono_hash(m.word_hash_sum(aw), m.wdeg, m.udeg);
        let g = self.cur_gen;
        let mask = self.slots.len() - 1;
        let mut s = (h as usize) & mask;
        loop {
            let (sh, sg, sid) = self.slots[s];
            if sg != g {
                let id = monos.len() as u32;
                self.slots[s] = (h, g, id);
                monos.push(*m);
                done.push(false);
                queue.push(id);
                return id;
            }
            if sh == h && monos[sid as usize].eq_active(m, aw) {
                return sid;
            }
            s = (s + 1) & mask;
        }
    }
}

pub(super) struct TraceBasisPoly {
    pub(super) hdrs: Vec<(u32, u32)>,
    pub(super) nz: Vec<(u16, u16)>,
}

impl TraceBasisPoly {
    pub(super) fn from_monos(monos: &[Mono72W], aw: usize) -> Self {
        let mut hdrs = Vec::with_capacity(monos.len());
        let mut nz = Vec::with_capacity(monos.len() * 2);
        for m in monos {
            for k in 0..aw {
                let [e0, e1, e2, e3] = m.exps[k];
                if (e0 | e1 | e2 | e3) == 0 {
                    continue;
                }
                let base = (k * 4) as u16;
                if e0 != 0 {
                    nz.push((base, e0));
                }
                if e1 != 0 {
                    nz.push((base + 1, e1));
                }
                if e2 != 0 {
                    nz.push((base + 2, e2));
                }
                if e3 != 0 {
                    nz.push((base + 3, e3));
                }
            }
            hdrs.push((m.wdeg, nz.len() as u32));
        }
        Self { hdrs, nz }
    }

    pub(super) fn to_wf4poly(&self, coeffs: &[u64]) -> WF4Poly {
        let mut out = Vec::with_capacity(self.hdrs.len());
        let mut prev = 0usize;
        for (&(wdeg, nz_end_u32), &c) in self.hdrs.iter().zip(coeffs) {
            let nz_end = nz_end_u32 as usize;
            let mut exps = [[0u16; 4]; PUBLIC_WORDS];
            let mut udeg = 0u32;
            for &(vi, e) in &self.nz[prev..nz_end] {
                let v = vi as usize;
                exps[v >> 2][v & 3] = e;
                udeg += e as u32;
            }
            out.push((Mono72W { wdeg, udeg, exps }, c as u32));
            prev = nz_end;
        }
        out
    }

    pub(super) fn push_multiplied_ids(
        &self,
        mult: Mono72W,
        aw: usize,
        interner: &mut WInterner,
        monos: &mut Vec<Mono72W>,
        done: &mut Vec<bool>,
        queue: &mut Vec<u32>,
        out_ids: &mut Vec<u32>,
    ) {
        let mut work = mult;
        let mut prev = 0usize;
        for &(twdeg, nz_end_u32) in &self.hdrs {
            let nz_end = nz_end_u32 as usize;
            let mut uadd = 0u32;
            for &(vi, e) in &self.nz[prev..nz_end] {
                let v = vi as usize;
                work.exps[v >> 2][v & 3] += e;
                uadd += e as u32;
            }
            work.wdeg = mult.wdeg + twdeg;
            work.udeg = mult.udeg + uadd;
            let id = interner.intern(&work, aw, monos, done, queue);
            out_ids.push(id);
            for &(vi, _) in &self.nz[prev..nz_end] {
                let v = vi as usize;
                work.exps[v >> 2][v & 3] = mult.exps[v >> 2][v & 3];
            }
            prev = nz_end;
        }
    }
}

pub fn mpoly_to_wf4poly(f: &MPoly, weights: &[u32], p: u64, active_words: usize) -> WF4Poly {
    let fp = Barrett::new(p);
    let mut out: WF4Poly = f
        .terms
        .iter()
        .filter_map(|(e, &c)| {
            let v = (c % p) as u32;
            (v != 0).then(|| (Mono72W::from_exps(e, weights), v))
        })
        .collect();
    normalise_wf4poly(&mut out, fp, active_words);
    out
}

pub fn wf4poly_to_mpoly(f: &WF4Poly, n_vars: usize) -> MPoly {
    let mut out = MPoly::zero(n_vars);
    for &(m, c) in f {
        if c != 0 {
            out.terms.insert(m.to_exps(n_vars), c as u64);
        }
    }
    out
}

fn normalise_wf4poly(out: &mut WF4Poly, fp: Barrett, active_words: usize) {
    let p = fp.p as u32;
    out.retain(|(_, c)| !c.is_multiple_of(p));
    out.sort_unstable_by(|(a, _), (b, _)| b.cmp_wgrevlex(a, active_words));
    out.dedup_by(|later, kept| {
        if later.0 == kept.0 {
            let s = kept.1 + later.1;
            kept.1 = if s >= p { s - p } else { s };
            true
        } else {
            false
        }
    });
    out.retain(|(_, c)| *c != 0);
    if !out.is_empty() && out[0].1 != 1 {
        let inv = fp.inv(out[0].1 as u64);
        out[0].1 = 1;
        for (_, c) in &mut out[1..] {
            *c = fp.mul(*c as u64, inv) as u32;
        }
    }
}

#[derive(Clone, Copy)]
struct WHeapTerm {
    m: Mono72W,
    c: u32,
}
impl PartialEq for WHeapTerm {
    fn eq(&self, other: &Self) -> bool {
        self.m == other.m
    }
}
impl Eq for WHeapTerm {}
impl PartialOrd for WHeapTerm {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for WHeapTerm {
    fn cmp(&self, other: &Self) -> Ordering {
        self.m.cmp_wgrevlex(&other.m, PUBLIC_WORDS)
    }
}

fn interreduce_wf4_basis(basis: &mut [WF4Poly], fp: Barrett, active_words: usize, ops: &mut u64) {
    let p = fp.p as u32;
    let supps: Vec<u128> = basis
        .iter()
        .map(|g| g[0].0.supp_mask(active_words))
        .collect();
    let mut heap: BinaryHeap<WHeapTerm> = BinaryHeap::new();

    for i in 1..basis.len() {
        let (earlier, rest) = basis.split_at_mut(i);
        let target = &mut rest[0];
        if target.len() <= 1 {
            continue;
        }
        let any_reducible = target[1..].iter().any(|&(tm, _)| {
            let t_supp = tm.supp_mask(active_words);
            earlier.iter().enumerate().any(|(j, g)| {
                (supps[j] & !t_supp) == 0
                    && g[0].0.wdeg <= tm.wdeg
                    && g[0].0.udeg <= tm.udeg
                    && g[0].0.divides(&tm, active_words)
            })
        });
        if !any_reducible {
            continue;
        }
        heap.clear();
        for &(m, c) in &target[1..] {
            heap.push(WHeapTerm { m, c });
        }
        let mut out: WF4Poly = Vec::with_capacity(target.len());
        out.push(target[0]);
        while let Some(top) = heap.pop() {
            let tm = top.m;
            let mut tc = top.c;
            while let Some(nxt) = heap.peek() {
                if nxt.m == tm {
                    let s = tc + nxt.c;
                    tc = if s >= p { s - p } else { s };
                    heap.pop();
                } else {
                    break;
                }
            }
            if tc == 0 {
                continue;
            }
            let t_supp = tm.supp_mask(active_words);
            if let Some((_, red)) = earlier.iter().enumerate().find(|&(j, g)| {
                (supps[j] & !t_supp) == 0
                    && g[0].0.wdeg <= tm.wdeg
                    && g[0].0.udeg <= tm.udeg
                    && g[0].0.divides(&tm, active_words)
            }) {
                let mult = tm.div_exact(red[0].0, active_words);
                let neg = p - tc;
                for &(rm, rc) in &red[1..] {
                    let v = fp.mul(neg as u64, rc as u64) as u32;
                    if v != 0 {
                        heap.push(WHeapTerm {
                            m: rm.mul(mult, active_words),
                            c: v,
                        });
                        *ops += 1;
                    }
                }
            } else {
                out.push((tm, tc));
            }
        }
        *target = out;
    }
}

/// Computes the reduced weighted `wdegrevlex` Gröbner basis via sparse Gebauer-Möller F4 over `F_p`.
pub fn wf4_solve_gb(eqs: &[MPoly], weights: &[u32], p: u64, cfg: &WF4Config) -> WF4Result {
    let n_vars = weights.len();
    let aw = n_vars.div_ceil(4).max(1);
    let fp = Barrett::new(p);
    let mut init_ops = 0u64;
    let mut init_invs = 0u64;
    let mut polys: Vec<WF4Poly> = Vec::with_capacity(eqs.len());
    for f in eqs {
        let mut out: WF4Poly = f
            .terms
            .iter()
            .filter_map(|(e, &c)| {
                let v = (c % p) as u32;
                (v != 0).then(|| (Mono72W::from_exps(e, weights), v))
            })
            .collect();
        out.sort_unstable_by(|(a, _), (b, _)| b.cmp_wgrevlex(a, aw));
        if !out.is_empty() && out[0].1 != 1 {
            init_invs += 1;
            let inv = fp.inv(out[0].1 as u64);
            out[0].1 = 1;
            for (_, c) in &mut out[1..] {
                *c = fp.mul(*c as u64, inv) as u32;
                init_ops += 1;
            }
        }
        if !out.is_empty() {
            polys.push(out);
        }
    }
    let mut res = wf4_core(&polys, weights, p, cfg);
    res.metrics.field_ops += init_ops;
    res.metrics.inv_count += init_invs;
    res
}

/// Reusable scratch workspace for [`wf4_core_with_workspace`], eliminating per-query hash-table
/// and sparse-accumulator allocations across repeated cold/fallback F4 evaluations.
pub struct WF4Workspace {
    interner: WInterner,
    monos: Vec<Mono72W>,
    done: Vec<bool>,
    queue: Vec<u32>,
    selected: Vec<CritPairW>,
    seed_rows: Vec<(usize, Mono72W)>,
    seen_mult: FastSet<(usize, Mono72W)>,
    col_acc: SparseFieldAcc<Fp64Field>,
    free_acc: SparseFieldAcc<Fp64Field>,
    rref_acc: SparseFieldAcc<Fp64Field>,
}

impl Default for WF4Workspace {
    fn default() -> Self {
        Self::new()
    }
}

impl WF4Workspace {
    pub fn new() -> Self {
        Self {
            interner: WInterner::with_capacity(1024),
            monos: Vec::with_capacity(512),
            done: Vec::with_capacity(512),
            queue: Vec::with_capacity(512),
            selected: Vec::new(),
            seed_rows: Vec::new(),
            seen_mult: FastSet::default(),
            col_acc: SparseFieldAcc::new(),
            free_acc: SparseFieldAcc::new(),
            rref_acc: SparseFieldAcc::new(),
        }
    }
}

fn wf4_core(input: &[WF4Poly], weights: &[u32], p: u64, cfg: &WF4Config) -> WF4Result {
    let mut ws = WF4Workspace::new();
    wf4_core_with_workspace(input, weights, p, cfg, &mut ws)
}

pub fn wf4_core_with_workspace(
    input: &[WF4Poly],
    weights: &[u32],
    p: u64,
    cfg: &WF4Config,
    ws: &mut WF4Workspace,
) -> WF4Result {
    const NONE_U32: u32 = u32::MAX;
    let t0 = Instant::now();
    let deadline = cfg.budget.map(|b| t0 + b);
    let fld = Fp64Field::new(p);
    let aw = weights.len().div_ceil(4).max(1);
    let mut weights_padded = [[0u32; 4]; PUBLIC_WORDS];
    for (i, &w) in weights.iter().enumerate() {
        weights_padded[i >> 2][i & 3] = w;
    }

    let mut metrics = WF4Metrics::default();
    let mut basis_polys: Vec<TraceBasisPoly> = Vec::new();
    let mut basis_coeffs: Vec<Vec<u64>> = Vec::new();
    let mut lms: Vec<Mono72W> = Vec::new();
    let mut lm_supps: Vec<u128> = Vec::new();
    let mut alive: Vec<bool> = Vec::new();
    let mut pair_refcnt: Vec<u32> = Vec::new();
    let mut pairs: Vec<CritPairW> = Vec::new();
    let mut next_seq = 0u64;
    let mut pairs_dirty = false;

    let add_poly = |f: WF4Poly,
                    basis_polys: &mut Vec<TraceBasisPoly>,
                    basis_coeffs: &mut Vec<Vec<u64>>,
                    lms: &mut Vec<Mono72W>,
                    lm_supps: &mut Vec<u128>,
                    alive: &mut Vec<bool>,
                    pair_refcnt: &mut Vec<u32>,
                    pairs: &mut Vec<CritPairW>,
                    next_seq: &mut u64,
                    pairs_dirty: &mut bool,
                    metrics: &mut WF4Metrics| {
        let k = basis_polys.len();
        let h = f[0].0;
        let new_p = gm_update_w(
            h,
            lms,
            lm_supps,
            pairs,
            pair_refcnt,
            alive,
            k,
            &weights_padded,
            aw,
        );
        pair_refcnt.push(0);
        for (i, s, l) in new_p {
            if l.wdeg <= cfg.max_wdegree {
                pair_refcnt[i] += 1;
                pair_refcnt[k] += 1;
                let seq = *next_seq;
                *next_seq += 1;
                pairs.push(CritPairW {
                    seq,
                    i,
                    j: k,
                    supp: s,
                    lcm: l,
                });
                *pairs_dirty = true;
            } else {
                metrics.capped = true;
            }
        }
        lms.push(h);
        lm_supps.push(h.supp_mask(aw));
        let monos_f: Vec<Mono72W> = f.iter().map(|&(m, _)| m).collect();
        let coeffs_f: Vec<u64> = f.iter().map(|&(_, c)| c as u64).collect();
        basis_polys.push(TraceBasisPoly::from_monos(&monos_f, aw));
        basis_coeffs.push(coeffs_f);
        alive.push(true);
    };

    let mut sorted_in: Vec<WF4Poly> = input.iter().filter(|f| !f.is_empty()).cloned().collect();
    sorted_in.sort_by(|a, b| a[0].0.cmp_wgrevlex(&b[0].0, aw));
    for mut f in sorted_in {
        normalise_wf4poly(&mut f, fld.barrett, aw);
        if f.is_empty() {
            continue;
        }
        if f[0].0.udeg == 0 {
            metrics.inconsistent = true;
            metrics.refutation_step_w_deg = Some(0);
            metrics.refutation_step_u_deg = Some(0);
            metrics.basis_size = 1;
            metrics.ms = t0.elapsed().as_secs_f64() * 1e3;
            return WF4Result {
                basis: vec![vec![(Mono72W::one(), 1)]],
                metrics,
            };
        }
        add_poly(
            f,
            &mut basis_polys,
            &mut basis_coeffs,
            &mut lms,
            &mut lm_supps,
            &mut alive,
            &mut pair_refcnt,
            &mut pairs,
            &mut next_seq,
            &mut pairs_dirty,
            &mut metrics,
        );
    }

    let mut ops = 0u64;
    let mut inv_count = 0u64;
    let WF4Workspace {
        interner,
        monos,
        done,
        queue,
        selected,
        seed_rows,
        seen_mult,
        col_acc,
        free_acc,
        rref_acc,
    } = ws;

    while !pairs.is_empty() {
        if deadline.is_some_and(|dl| Instant::now() >= dl) {
            metrics.timed_out = true;
            break;
        }
        if pairs_dirty {
            pairs.sort_by(|a, b| b.lcm.wdeg.cmp(&a.lcm.wdeg).then_with(|| b.seq.cmp(&a.seq)));
            pairs_dirty = false;
        }
        let d = pairs.last().unwrap().lcm.wdeg;
        metrics.degree_reached_weighted = metrics.degree_reached_weighted.max(d);
        selected.clear();
        while pairs.last().is_some_and(|pr| pr.lcm.wdeg == d) {
            selected.push(pairs.pop().unwrap());
        }

        seed_rows.clear();
        seen_mult.clear();
        for pr in &*selected {
            for idx in [pr.i, pr.j] {
                let m = pr.lcm.div_exact(lms[idx], aw);
                if seen_mult.insert((idx, m)) {
                    seed_rows.push((idx, m));
                }
            }
        }

        let alive_lms: Vec<(usize, u128, u32, u32)> = (0..basis_polys.len())
            .filter(|&i| alive[i])
            .map(|i| (i, lm_supps[i], lms[i].wdeg, lms[i].udeg))
            .collect();

        interner.begin_round();
        monos.clear();
        done.clear();
        queue.clear();

        let mut raw_row_meta: Vec<(usize, usize, usize)> = Vec::new();
        let mut raw_col_ids: Vec<u32> = Vec::new();
        let n_pair_rows = seed_rows.len();
        for &(idx, mult) in &*seed_rows {
            let start = raw_col_ids.len();
            basis_polys[idx].push_multiplied_ids(
                mult,
                aw,
                interner,
                monos,
                done,
                queue,
                &mut raw_col_ids,
            );
            done[raw_col_ids[start] as usize] = true;
            raw_row_meta.push((idx, start, basis_coeffs[idx].len()));
        }

        let mut q_head = 0usize;
        while q_head < queue.len() {
            if (q_head & 1023) == 0
                && (monos.len() > cfg.max_cols_cap || raw_col_ids.len() > cfg.max_nnz_cap)
            {
                metrics.capped = true;
                break;
            }
            let id = queue[q_head];
            q_head += 1;
            if done[id as usize] {
                continue;
            }
            done[id as usize] = true;
            let mono = monos[id as usize];
            let m_supp = mono.supp_mask(aw);
            let found = alive_lms
                .iter()
                .find(|&&(i, s, wd, ud)| {
                    (s & !m_supp) == 0
                        && wd <= mono.wdeg
                        && ud <= mono.udeg
                        && lms[i].divides(&mono, aw)
                })
                .map(|x| x.0);
            if let Some(b_idx) = found {
                let mult = mono.div_exact(lms[b_idx], aw);
                let start = raw_col_ids.len();
                basis_polys[b_idx].push_multiplied_ids(
                    mult,
                    aw,
                    interner,
                    monos,
                    done,
                    queue,
                    &mut raw_col_ids,
                );
                raw_row_meta.push((b_idx, start, basis_coeffs[b_idx].len()));
            }
        }
        if metrics.capped {
            break;
        }

        let n_cols = monos.len();
        let n_rows = raw_row_meta.len();
        let mut step_max_udeg = 0u32;
        let mut col_order: Vec<(u32, u32)> = Vec::with_capacity(n_cols);
        for (id, m) in monos.iter().enumerate() {
            step_max_udeg = step_max_udeg.max(m.udeg);
            col_order.push((u32::MAX - m.wdeg, id as u32));
        }
        metrics.max_unweighted_deg = metrics.max_unweighted_deg.max(step_max_udeg);
        col_order.sort_unstable_by(|a, b| match a.0.cmp(&b.0) {
            Ordering::Equal => monos[b.1 as usize].cmp_wgrevlex(&monos[a.1 as usize], aw),
            ord => ord,
        });

        let mut col_of_id = vec![0u32; n_cols];
        for (col, &(_, id)) in col_order.iter().enumerate() {
            col_of_id[id as usize] = col as u32;
        }
        for id in &mut raw_col_ids {
            *id = col_of_id[*id as usize];
        }

        let (pair_meta, red_meta) = raw_row_meta.split_at(n_pair_rows);
        let mut red_at_col = vec![NONE_U32; n_cols];
        for (r_idx, &(_, start, _)) in red_meta.iter().enumerate() {
            red_at_col[raw_col_ids[start] as usize] = r_idx as u32;
        }
        let mut input_lm = vec![false; n_cols];
        for &(_, start, _) in &raw_row_meta {
            input_lm[raw_col_ids[start] as usize] = true;
        }

        let mut free_cols = Vec::new();
        let mut free_idx_of_col = vec![NONE_U32; n_cols];
        for c in 0..n_cols {
            if red_at_col[c] == NONE_U32 {
                free_idx_of_col[c] = free_cols.len() as u32;
                free_cols.push(c as u32);
            }
        }
        let n_free = free_cols.len();

        metrics.steps += 1;
        metrics.total_macaulay_rows += n_rows;
        metrics.max_rows = metrics.max_rows.max(n_rows);
        metrics.max_cols = metrics.max_cols.max(n_cols);

        let mut pivot_at_free = vec![NONE_U32; n_free];
        let mut piv_rows_sparse: Vec<Vec<(u32, u64)>> = Vec::new();
        let mut found_unit = false;

        for &(b_idx, start, len) in pair_meta {
            let r_cols = &raw_col_ids[start..(start + len)];
            let r_coeffs = &basis_coeffs[b_idx];
            col_acc.prepare(n_cols, &fld);
            free_acc.prepare(n_free, &fld);
            for (&c, &v) in r_cols.iter().zip(r_coeffs) {
                col_acc.set_nonzero(c as usize, v, &fld);
            }
            let mut cur_idx1 = (r_cols[0] as usize) >> 12;
            while let Some((c, f)) = col_acc.next_and_clear(&mut cur_idx1, &fld) {
                if f == 0 {
                    continue;
                }
                let r_idx = red_at_col[c];
                if r_idx == NONE_U32 {
                    free_acc.set_nonzero(free_idx_of_col[c] as usize, f, &fld);
                } else {
                    let (rb_idx, rstart, rlen) = red_meta[r_idx as usize];
                    let red_tail_cols = &raw_col_ids[(rstart + 1)..(rstart + rlen)];
                    let red_tail_coeffs = &basis_coeffs[rb_idx][1..];
                    col_acc.add_mul_zip(fld.neg(f), red_tail_cols, red_tail_coeffs, &fld);
                    ops += red_tail_cols.len() as u64;
                }
            }

            let mut out_row: Vec<(u32, u64)> = Vec::new();
            let mut f_idx1 = 0usize;
            while let Some((fc, f)) = free_acc.next_and_clear(&mut f_idx1, &fld) {
                if f == 0 {
                    continue;
                }
                let pidx = pivot_at_free[fc];
                if pidx != NONE_U32 {
                    let piv_tail = &piv_rows_sparse[pidx as usize][1..];
                    free_acc.add_mul_slice(fld.neg(f), piv_tail, &fld);
                    ops += piv_tail.len() as u64;
                } else {
                    out_row.push((fc as u32, f));
                }
            }
            if out_row.is_empty() {
                continue;
            }
            let lead_fc = out_row[0].0;
            let lead_val = out_row[0].1;
            if lead_val != 1 {
                inv_count += 1;
                let inv = fld.inv(lead_val);
                out_row[0].1 = 1;
                for (_, coeff) in &mut out_row[1..] {
                    *coeff = fld.mul(*coeff, inv);
                }
                ops += (out_row.len() - 1) as u64;
            }
            let new_pidx = piv_rows_sparse.len() as u32;
            pivot_at_free[lead_fc as usize] = new_pidx;
            piv_rows_sparse.push(out_row);

            let orig_col = free_cols[lead_fc as usize] as usize;
            if !input_lm[orig_col] && monos[col_order[orig_col].1 as usize].udeg == 0 {
                found_unit = true;
                break;
            }
            if piv_rows_sparse.len() == n_free {
                break;
            }
        }

        for pr in &*selected {
            pair_refcnt[pr.i] -= 1;
            pair_refcnt[pr.j] -= 1;
        }

        if found_unit {
            metrics.inconsistent = true;
            metrics.d_f4_weighted = metrics.d_f4_weighted.max(d);
            metrics.d_new_weighted = d;
            metrics.refutation_step_w_deg = Some(d);
            metrics.refutation_step_u_deg = Some(step_max_udeg);
            metrics.field_ops = ops;
            metrics.inv_count = inv_count;
            metrics.basis_size = 1;
            metrics.ms = t0.elapsed().as_secs_f64() * 1e3;
            return WF4Result {
                basis: vec![vec![(Mono72W::one(), 1)]],
                metrics,
            };
        }

        let n_piv = piv_rows_sparse.len();
        let mut order: Vec<u32> = (0..n_piv as u32).collect();
        order.sort_unstable_by_key(|&pidx| piv_rows_sparse[pidx as usize][0].0);

        let mut is_prod = vec![false; n_piv];
        let mut any_prod = false;
        for pidx in 0..n_piv {
            let oc = free_cols[piv_rows_sparse[pidx][0].0 as usize] as usize;
            if !input_lm[oc] {
                is_prod[pidx] = true;
                any_prod = true;
            }
        }
        if !any_prod {
            continue;
        }

        let mut needed = is_prod.clone();
        for &pidx_u32 in &order {
            let pidx = pidx_u32 as usize;
            if !needed[pidx] {
                continue;
            }
            for &(fc, _) in &piv_rows_sparse[pidx][1..] {
                let p2 = pivot_at_free[fc as usize];
                if p2 != NONE_U32 {
                    needed[p2 as usize] = true;
                }
            }
        }

        let mut rref_rows: Vec<Vec<(u32, u64)>> = vec![Vec::new(); n_piv];
        for &pidx_u32 in order.iter().rev() {
            let pidx = pidx_u32 as usize;
            if !needed[pidx] {
                continue;
            }
            rref_acc.prepare(n_free, &fld);
            for &(fc, v) in &piv_rows_sparse[pidx][1..] {
                let p2 = pivot_at_free[fc as usize];
                if p2 == NONE_U32 {
                    rref_acc.add_single(fc as usize, v, &fld);
                } else {
                    let r2_tail = &rref_rows[p2 as usize][1..];
                    rref_acc.add_mul_slice(fld.neg(v), r2_tail, &fld);
                    ops += r2_tail.len() as u64;
                }
            }
            let lead_fc = piv_rows_sparse[pidx][0].0;
            let mut out = vec![(lead_fc, 1u64)];
            let mut idx1 = ((lead_fc as usize) + 1) >> 12;
            while let Some((fc, f)) = rref_acc.next_and_clear(&mut idx1, &fld) {
                if f != 0 {
                    out.push((fc as u32, f));
                }
            }
            rref_rows[pidx] = out;
        }

        metrics.d_f4_weighted = metrics.d_f4_weighted.max(d);
        metrics.d_new_weighted = d;
        for &pidx_u32 in &order {
            let pidx = pidx_u32 as usize;
            if !is_prod[pidx] {
                continue;
            }
            let poly: WF4Poly = rref_rows[pidx]
                .iter()
                .map(|&(fc, v)| {
                    let oc = free_cols[fc as usize] as usize;
                    (monos[col_order[oc].1 as usize], v as u32)
                })
                .collect();
            add_poly(
                poly,
                &mut basis_polys,
                &mut basis_coeffs,
                &mut lms,
                &mut lm_supps,
                &mut alive,
                &mut pair_refcnt,
                &mut pairs,
                &mut next_seq,
                &mut pairs_dirty,
                &mut metrics,
            );
        }
    }

    if metrics.timed_out || metrics.capped {
        metrics.field_ops = ops;
        metrics.inv_count = inv_count;
        metrics.ms = t0.elapsed().as_secs_f64() * 1e3;
        return WF4Result {
            basis: Vec::new(),
            metrics,
        };
    }

    let mut kept: Vec<WF4Poly> = basis_polys
        .into_iter()
        .zip(basis_coeffs)
        .zip(alive)
        .filter_map(|((f, coeffs), a)| a.then(|| f.to_wf4poly(&coeffs)))
        .collect();
    kept.sort_by(|a, b| a[0].0.cmp_wgrevlex(&b[0].0, aw));
    interreduce_wf4_basis(&mut kept, fld.barrett, aw, &mut ops);
    metrics.field_ops = ops;
    metrics.inv_count = inv_count;
    metrics.basis_size = kept.len();
    metrics.ms = t0.elapsed().as_secs_f64() * 1e3;
    WF4Result {
        basis: kept,
        metrics,
    }
}

pub(super) fn eval_wf4poly(f: &WF4Poly, vals: &[u64], p: u64) -> u64 {
    if p < (1u64 << 32) {
        let fp = Barrett::new(p);
        let mut acc = 0u64;
        for &(m, c) in f {
            let mut t = c as u64;
            for (i, &v) in vals.iter().enumerate() {
                let e = m.exp(i);
                if e == 1 {
                    t = fp.mul(t, v);
                } else if e == 2 {
                    t = fp.mul(t, fp.mul(v, v));
                } else if e > 2 {
                    t = fp.mul(t, powm(v, e as u64, p));
                }
            }
            acc = addm(acc, t, p);
        }
        return acc;
    }
    let mut acc = 0u64;
    for &(m, c) in f {
        let mut t = c as u64;
        for (i, &v) in vals.iter().enumerate() {
            let e = m.exp(i);
            if e == 1 {
                t = mulm(t, v, p);
            } else if e > 1 {
                t = mulm(t, powm(v, e as u64, p), p);
            }
        }
        acc = addm(acc, t, p);
    }
    acc
}

fn normal_form_wf4(
    poly: WF4Poly,
    gb: &[WF4Poly],
    gb_supps: &[u128],
    fp: Barrett,
    active_words: usize,
) -> WF4Poly {
    let p = fp.p as u32;
    let mut heap: BinaryHeap<WHeapTerm> = BinaryHeap::with_capacity(poly.len());
    for (m, c) in poly {
        let c = c % p;
        if c != 0 {
            heap.push(WHeapTerm { m, c });
        }
    }
    let mut out: WF4Poly = Vec::new();
    while let Some(top) = heap.pop() {
        let lm = top.m;
        let mut lc = top.c;
        while let Some(nxt) = heap.peek() {
            if nxt.m == lm {
                let s = lc + nxt.c;
                lc = if s >= p { s - p } else { s };
                heap.pop();
            } else {
                break;
            }
        }
        if lc == 0 {
            continue;
        }
        let l_supp = lm.supp_mask(active_words);
        if let Some((_, red)) = gb.iter().enumerate().find(|&(j, g)| {
            (gb_supps[j] & !l_supp) == 0
                && g[0].0.wdeg <= lm.wdeg
                && g[0].0.udeg <= lm.udeg
                && g[0].0.divides(&lm, active_words)
        }) {
            let mult = lm.div_exact(red[0].0, active_words);
            let neg = p - lc;
            for &(rm, rc) in &red[1..] {
                let v = fp.mul(neg as u64, rc as u64) as u32;
                if v != 0 {
                    heap.push(WHeapTerm {
                        m: rm.mul(mult, active_words),
                        c: v,
                    });
                }
            }
        } else {
            out.push((lm, lc));
        }
    }
    out
}

fn minimal_poly_wf4(
    gb: &[WF4Poly],
    gb_supps: &[u128],
    staircase: &[Mono72W],
    mono_idx: &FastMap<Mono72W, usize>,
    var_mono: Mono72W,
    fp: Barrett,
    active_words: usize,
) -> Vec<u64> {
    let d = staircase.len();
    let p = fp.p;
    let mut rref_pivots: Vec<(usize, Vec<u64>, Vec<u64>)> = Vec::with_capacity(d);
    let mut cur_poly: WF4Poly = vec![(Mono72W::one(), 1)];

    for step in 0..=d {
        let mut vec_d = vec![0u64; d];
        for &(m, c) in &cur_poly {
            if let Some(&pos) = mono_idx.get(&m) {
                vec_d[pos] = c as u64;
            }
        }
        let mut comb = vec![0u64; step + 1];
        comb[step] = 1;
        for (pc, prow, pcomb) in &rref_pivots {
            let f = vec_d[*pc];
            if f != 0 {
                for j in *pc..d {
                    vec_d[j] = subm(vec_d[j], mulm(f, prow[j], p), p);
                }
                for (j, &cv) in pcomb.iter().enumerate() {
                    comb[j] = subm(comb[j], mulm(f, cv, p), p);
                }
            }
        }
        if let Some(lead) = vec_d.iter().position(|&v| v != 0) {
            let inv = invm(vec_d[lead], p);
            for x in &mut vec_d[lead..] {
                *x = mulm(*x, inv, p);
            }
            for x in &mut comb {
                *x = mulm(*x, inv, p);
            }
            let ins = rref_pivots.partition_point(|(pc, _, _)| *pc < lead);
            rref_pivots.insert(ins, (lead, vec_d, comb));
        } else {
            return comb;
        }
        if step < d {
            let next_raw: WF4Poly = cur_poly
                .iter()
                .map(|&(m, c)| (m.mul(var_mono, active_words), c))
                .collect();
            cur_poly = normal_form_wf4(next_raw, gb, gb_supps, fp, active_words);
        }
    }
    vec![1]
}

fn compute_staircase_qdim_mono72w(gb: &[WF4Poly], weights: &[u32], cap: usize) -> Option<usize> {
    let n_vars = weights.len();
    let aw = n_vars.div_ceil(4).max(1);
    if gb.iter().any(|g| !g.is_empty() && g[0].0.udeg == 0) {
        return Some(0);
    }
    let gb_supps: Vec<u128> = gb.iter().map(|g| g[0].0.supp_mask(aw)).collect();
    let mut staircase: Vec<Mono72W> = vec![Mono72W::one()];
    let mut visited: FastSet<Mono72W> = FastSet::default();
    visited.insert(Mono72W::one());
    let mut head = 0usize;
    while head < staircase.len() {
        if staircase.len() > cap {
            return None;
        }
        let cur = staircase[head];
        head += 1;
        for j in 0..n_vars {
            let mut nxt = cur;
            nxt.exps[j >> 2][j & 3] += 1;
            nxt.udeg += 1;
            nxt.wdeg += weights[j];
            if visited.contains(&nxt) {
                continue;
            }
            let nxt_supp = nxt.supp_mask(aw);
            if gb
                .iter()
                .enumerate()
                .any(|(gi, g)| (gb_supps[gi] & !nxt_supp) == 0 && g[0].0.divides(&nxt, aw))
            {
                continue;
            }
            visited.insert(nxt);
            staircase.push(nxt);
        }
    }
    Some(staircase.len())
}

/// Extracts all `F_p^n` roots directly from a [`WF4Poly`] weighted Gröbner basis without
/// converting to or from [`MPoly`].
pub fn extract_fp_solutions_from_wf4_polys(
    gb_in: &[WF4Poly],
    weights: &[u32],
    p: u64,
) -> (Option<usize>, Vec<Vec<u64>>) {
    let mut ws = WF4Workspace::new();
    extract_fp_solutions_from_wf4_polys_with_workspace(gb_in, weights, p, &mut ws)
}

pub fn extract_fp_solutions_from_wf4_polys_with_workspace(
    gb_in: &[WF4Poly],
    weights: &[u32],
    p: u64,
    ws: &mut WF4Workspace,
) -> (Option<usize>, Vec<Vec<u64>>) {
    let fp = Barrett::new(p);
    let gb: Vec<&WF4Poly> = gb_in.iter().filter(|f| !f.is_empty()).collect();
    if gb.iter().any(|g| g[0].0.udeg == 0) {
        return (Some(0), Vec::new());
    }
    let gb_owned: Vec<WF4Poly> = gb.into_iter().cloned().collect();
    let Some(qdim) = compute_staircase_qdim_mono72w(&gb_owned, weights, 2048) else {
        return (None, Vec::new());
    };
    if qdim == 0 {
        return (Some(0), Vec::new());
    }

    fn solve_rec(
        gb: &[WF4Poly],
        weights: &[u32],
        p: u64,
        fp: Barrett,
        ws: &mut WF4Workspace,
    ) -> Vec<Vec<u64>> {
        let n_vars = weights.len();
        if n_vars == 0 {
            return if gb.iter().any(|g| !g.is_empty()) {
                Vec::new()
            } else {
                vec![Vec::new()]
            };
        }
        let aw = n_vars.div_ceil(4).max(1);
        if gb.iter().any(|g| !g.is_empty() && g[0].0.udeg == 0) {
            return Vec::new();
        }
        let mut lin_vals: Vec<Option<u64>> = vec![None; n_vars];
        for g in gb {
            if g[0].0.udeg == 1 && g.iter().all(|(m, _)| m.udeg <= 1) && g.len() <= 2 {
                if let Some(vi) = (0..n_vars).find(|&i| g[0].0.exp(i) == 1) {
                    if g.len() == 1 {
                        lin_vals[vi] = Some(0);
                    } else if g[1].0.udeg == 0 {
                        lin_vals[vi] = Some(negm(g[1].1 as u64, p));
                    }
                }
            }
        }
        if lin_vals.iter().all(Option::is_some) {
            let cand: Vec<u64> = lin_vals.into_iter().map(Option::unwrap).collect();
            return if gb.iter().all(|g| eval_wf4poly(g, &cand, p) == 0) {
                vec![cand]
            } else {
                Vec::new()
            };
        }

        let gb_supps: Vec<u128> = gb.iter().map(|g| g[0].0.supp_mask(aw)).collect();
        let mut staircase: Vec<Mono72W> = vec![Mono72W::one()];
        let mut mono_idx: FastMap<Mono72W, usize> = FastMap::default();
        mono_idx.insert(Mono72W::one(), 0);
        let mut head = 0usize;
        while head < staircase.len() && staircase.len() <= 512 {
            let cur = staircase[head];
            head += 1;
            for j in 0..n_vars {
                let mut nxt = cur;
                nxt.exps[j >> 2][j & 3] += 1;
                nxt.udeg += 1;
                nxt.wdeg += weights[j];
                if mono_idx.contains_key(&nxt) {
                    continue;
                }
                let nxt_supp = nxt.supp_mask(aw);
                if gb
                    .iter()
                    .enumerate()
                    .any(|(gi, g)| (gb_supps[gi] & !nxt_supp) == 0 && g[0].0.divides(&nxt, aw))
                {
                    continue;
                }
                let idx = staircase.len();
                staircase.push(nxt);
                mono_idx.insert(nxt, idx);
            }
        }
        if staircase.len() > 512 {
            return Vec::new();
        }

        let branch_var = n_vars - 1;
        let mut var_mono = Mono72W::one();
        var_mono.exps[branch_var >> 2][branch_var & 3] = 1;
        var_mono.udeg = 1;
        var_mono.wdeg = weights[branch_var];
        let min_poly = minimal_poly_wf4(gb, &gb_supps, &staircase, &mono_idx, var_mono, fp, aw);
        let mut dummy = 0u64;
        let roots = UPolyFp { p, c: min_poly }.roots_fp_counted(&mut dummy);
        if roots.is_empty() {
            return Vec::new();
        }

        let sub_weights = &weights[..branch_var];
        let next_aw = sub_weights.len().div_ceil(4).max(1);
        let cfg = WF4Config::default();
        let mut all_sols = Vec::new();
        for rval in roots {
            let mut spec_polys: Vec<WF4Poly> = Vec::with_capacity(gb.len());
            for g in gb {
                let mut out: WF4Poly = Vec::with_capacity(g.len());
                for &(m, c) in g {
                    let k = m.exp(branch_var);
                    let mut sub_m = m;
                    sub_m.exps[branch_var >> 2][branch_var & 3] = 0;
                    sub_m.udeg -= k as u32;
                    sub_m.wdeg -= (k as u32) * weights[branch_var];
                    let factor = if k == 0 {
                        1
                    } else if k == 1 {
                        rval % p
                    } else {
                        powm(rval, k as u64, p)
                    };
                    let nc = fp.mul(c as u64, factor) as u32;
                    if nc != 0 {
                        out.push((sub_m, nc));
                    }
                }
                normalise_wf4poly(&mut out, fp, next_aw);
                if !out.is_empty() {
                    spec_polys.push(out);
                }
            }
            if sub_weights.is_empty() {
                if spec_polys.is_empty() {
                    all_sols.push(vec![rval]);
                }
                continue;
            }
            let sub_res = wf4_core_with_workspace(&spec_polys, sub_weights, p, &cfg, ws);
            if !sub_res.metrics.inconsistent
                && !sub_res.metrics.timed_out
                && !sub_res.metrics.capped
            {
                for mut s in solve_rec(&sub_res.basis, sub_weights, p, fp, ws) {
                    s.push(rval);
                    if gb.iter().all(|g| eval_wf4poly(g, &s, p) == 0) {
                        all_sols.push(s);
                    }
                }
            }
        }
        all_sols
    }

    (Some(qdim), solve_rec(&gb_owned, weights, p, fp, ws))
}

/// Extracts all `F_p^n` roots of a zero-dimensional weighted Gröbner basis algebraically.
pub fn extract_fp_solutions_from_wf4_gb(
    gb_mpolys: &[MPoly],
    weights: &[u32],
    p: u64,
) -> (Option<usize>, Vec<Vec<u64>>) {
    let n_vars = weights.len();
    let aw = n_vars.div_ceil(4).max(1);
    let gb: Vec<WF4Poly> = gb_mpolys
        .iter()
        .map(|f| mpoly_to_wf4poly(f, weights, p, aw))
        .filter(|f| !f.is_empty())
        .collect();
    extract_fp_solutions_from_wf4_polys(&gb, weights, p)
}
