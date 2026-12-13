//! Standard `grevlex` sparse-accumulator F4 Gröbner-basis engine and exact
//! `FirstCriterionOnly` Buchberger S-polynomial certifier.

#![allow(unused_imports)]
use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::{BuildHasherDefault, Hash, Hasher};
use std::time::{Duration, Instant};

use super::weighted_f4::{finalize_mono_hash, word_hash_contrib};
use super::*;

// ============================================================================
// Section 4: Pure-Rust Standard-Grevlex F4, Exact `FirstCriterionOnly`
// Buchberger GB Certifier, & Branch-1 PKM (`Kummer` vs `DicksonT2`) Systems
// ============================================================================

/// Maximum number of variables supported by packed `Mono32` in standard `grevlex` F4.
pub const MAX_GREVLEX_VARS: usize = 32;
const GREVLEX_WORDS: usize = 8; // 8 * 4 = 32 u16 lanes

/// Packed 32-variable exponent vector with cached total degree and variable support bitmask,
/// ordered by exact standard `grevlex` (`x_0 > x_1 > ... > x_{n-1}`).
#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mono32 {
    pub deg: u32,
    pub supp: u32,
    pub exps: [[u16; 4]; GREVLEX_WORDS],
}

impl Hash for Mono32 {
    #[inline(always)]
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.fast_hash());
    }
}

impl Mono32 {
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
        for k in 0..active_words {
            let w = self.word4(k);
            if w != 0 {
                s = s.wrapping_add(word_hash_contrib(k, w));
            }
        }
        s
    }

    #[inline(always)]
    pub fn fast_hash(&self) -> u64 {
        finalize_mono_hash(self.word_hash_sum(GREVLEX_WORDS), self.deg, self.supp)
    }

    pub fn from_exps(exps: &[u16]) -> Self {
        assert!(
            exps.len() <= MAX_GREVLEX_VARS,
            "n_vars={} > {MAX_GREVLEX_VARS}",
            exps.len()
        );
        let mut arr = [[0u16; 4]; GREVLEX_WORDS];
        let mut deg = 0u32;
        let mut supp = 0u32;
        for (i, &e) in exps.iter().enumerate() {
            if e != 0 {
                arr[i >> 2][i & 3] = e;
                deg += e as u32;
                supp |= 1u32 << i;
            }
        }
        Self {
            deg,
            supp,
            exps: arr,
        }
    }

    pub fn var(i: usize) -> Self {
        assert!(i < MAX_GREVLEX_VARS);
        let mut arr = [[0u16; 4]; GREVLEX_WORDS];
        arr[i >> 2][i & 3] = 1;
        Self {
            deg: 1,
            supp: 1u32 << i,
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
    pub fn eq_active(&self, other: &Self, active_words: usize) -> bool {
        self.deg == other.deg
            && self.supp == other.supp
            && self.exps[..active_words] == other.exps[..active_words]
    }

    #[inline(always)]
    pub fn mul(self, rhs: Self, active_words: usize) -> Self {
        let deg = self.deg + rhs.deg;
        debug_assert!(deg <= u16::MAX as u32);
        let supp = self.supp | rhs.supp;
        let mut exps = [[0u16; 4]; GREVLEX_WORDS];
        for k in 0..active_words {
            exps[k] = [
                self.exps[k][0] + rhs.exps[k][0],
                self.exps[k][1] + rhs.exps[k][1],
                self.exps[k][2] + rhs.exps[k][2],
                self.exps[k][3] + rhs.exps[k][3],
            ];
        }
        Self { deg, supp, exps }
    }

    #[inline(always)]
    pub fn div_exact(self, divisor: Self, active_words: usize) -> Self {
        let mut exps = [[0u16; 4]; GREVLEX_WORDS];
        let mut supp = 0u32;
        for k in 0..active_words {
            let e0 = self.exps[k][0] - divisor.exps[k][0];
            let e1 = self.exps[k][1] - divisor.exps[k][1];
            let e2 = self.exps[k][2] - divisor.exps[k][2];
            let e3 = self.exps[k][3] - divisor.exps[k][3];
            exps[k] = [e0, e1, e2, e3];
            let base = k * 4;
            if e0 != 0 {
                supp |= 1u32 << base;
            }
            if e1 != 0 {
                supp |= 1u32 << (base + 1);
            }
            if e2 != 0 {
                supp |= 1u32 << (base + 2);
            }
            if e3 != 0 {
                supp |= 1u32 << (base + 3);
            }
        }
        Self {
            deg: self.deg - divisor.deg,
            supp,
            exps,
        }
    }

    #[inline(always)]
    pub fn divides(&self, target: &Self, active_words: usize) -> bool {
        if (self.supp & !target.supp) != 0 || self.deg > target.deg {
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
    pub fn lcm(&self, rhs: &Self, active_words: usize) -> Self {
        let mut exps = [[0u16; 4]; GREVLEX_WORDS];
        let mut deg = 0u32;
        for k in 0..active_words {
            let [a0, a1, a2, a3] = self.exps[k];
            let [b0, b1, b2, b3] = rhs.exps[k];
            let e0 = a0.max(b0);
            let e1 = a1.max(b1);
            let e2 = a2.max(b2);
            let e3 = a3.max(b3);
            exps[k] = [e0, e1, e2, e3];
            deg += (e0 as u32) + (e1 as u32) + (e2 as u32) + (e3 as u32);
        }
        Self {
            deg,
            supp: self.supp | rhs.supp,
            exps,
        }
    }

    #[inline(always)]
    pub fn lcm_equals(&self, rhs: &Self, target: &Self, active_words: usize) -> bool {
        if (self.supp | rhs.supp) != target.supp {
            return false;
        }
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

    /// Standard `grevlex` (`x_0 > x_1 > ... > x_{n-1}`): larger total degree first; ties broken by
    /// smaller exponent in the last differing variable.
    #[inline(always)]
    pub fn cmp_grevlex(&self, other: &Self, active_words: usize) -> Ordering {
        match self.deg.cmp(&other.deg) {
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

impl PartialOrd for Mono32 {
    #[inline(always)]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Mono32 {
    #[inline(always)]
    fn cmp(&self, other: &Self) -> Ordering {
        self.cmp_grevlex(other, GREVLEX_WORDS)
    }
}

/// Monic descending-`grevlex` sparse polynomial over `F_p` (`p < 2^32`).
pub type GPoly = Vec<(Mono32, u32)>;

/// Converts [`MPoly`] into a monic descending-`grevlex` [`GPoly`].
pub fn mpoly_to_gpoly(f: &MPoly, p: u64, active_words: usize) -> GPoly {
    let fp = Barrett::new(p);
    let mut out: GPoly = f
        .terms
        .iter()
        .filter_map(|(e, &c)| {
            let v = (c % p) as u32;
            (v != 0).then(|| (Mono32::from_exps(e), v))
        })
        .collect();
    normalise_gpoly(&mut out, fp, active_words);
    out
}

/// Converts [`GPoly`] back into [`MPoly`].
pub fn gpoly_to_mpoly(f: &GPoly, n_vars: usize) -> MPoly {
    let mut out = MPoly::zero(n_vars);
    for &(m, c) in f {
        if c != 0 {
            out.terms.insert(m.to_exps(n_vars), c as u64);
        }
    }
    out
}

/// Evaluates [`GPoly`] at `vals` modulo `p`.
pub fn eval_gpoly(f: &GPoly, vals: &[u64], p: u64) -> u64 {
    let mut acc = 0u64;
    for &(m, c) in f {
        let mut t = (c as u64) % p;
        let mut s = m.supp;
        while s != 0 {
            let i = s.trailing_zeros() as usize;
            s &= s - 1;
            let e = m.exp(i);
            if e == 1 {
                t = mulm(t, vals[i], p);
            } else if e > 1 {
                t = mulm(t, powm(vals[i], e as u64, p), p);
            }
        }
        acc = addm(acc, t, p);
    }
    acc
}

/// Sorts, merges like terms modulo `p`, and normalizes leading coefficient to `1`.
pub fn normalise_gpoly(out: &mut GPoly, fp: Barrett, active_words: usize) {
    let p = fp.p as u32;
    out.retain(|(_, c)| !c.is_multiple_of(p));
    out.sort_unstable_by(|(a, _), (b, _)| b.cmp_grevlex(a, active_words));
    out.dedup_by(|later, kept| {
        if later.0.eq_active(&kept.0, active_words) {
            let s = kept.1 + (later.1 % p);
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

/// Two-level 64-bit hierarchical bitset sparse row accumulator (`O(nnz)` scatter, scan, and clear).
struct GrevlexSparseAcc {
    vals: Vec<u64>,
    l2: Vec<u64>,
    l1: Vec<u64>,
    active_l1_len: usize,
}

impl GrevlexSparseAcc {
    fn new() -> Self {
        Self {
            vals: Vec::new(),
            l2: Vec::new(),
            l1: Vec::new(),
            active_l1_len: 0,
        }
    }

    #[inline]
    fn prepare(&mut self, n_cols: usize) {
        self.clear_all();
        if self.vals.len() < n_cols {
            self.vals.resize(n_cols, 0);
        }
        let n_l2 = n_cols.div_ceil(64);
        if self.l2.len() < n_l2 {
            self.l2.resize(n_l2, 0);
        }
        let n_l1 = n_l2.div_ceil(64);
        if self.l1.len() < n_l1 {
            self.l1.resize(n_l1, 0);
        }
        self.active_l1_len = n_l1;
    }

    #[inline]
    fn clear_all(&mut self) {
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
                        self.vals[(i2 << 6) | b2] = 0;
                    }
                }
            }
        }
    }

    #[inline(always)]
    fn set_nonzero(&mut self, col: usize, val: u64) {
        if val == 0 {
            return;
        }
        let cur = self.vals[col];
        if cur == 0 {
            let i2 = col >> 6;
            self.l2[i2] |= 1u64 << (col & 63);
            self.l1[i2 >> 6] |= 1u64 << (i2 & 63);
        }
        self.vals[col] = cur + val;
    }

    #[inline(always)]
    fn add_single(&mut self, col: usize, val: u64, overflow_guard: u64, fp: Barrett) {
        if val == 0 {
            return;
        }
        let mut cur = self.vals[col];
        if cur == 0 {
            let i2 = col >> 6;
            self.l2[i2] |= 1u64 << (col & 63);
            self.l1[i2 >> 6] |= 1u64 << (i2 & 63);
        } else if cur > overflow_guard {
            cur = fp.reduce(cur);
        }
        self.vals[col] = cur + val;
    }

    #[inline(always)]
    fn add_mul_zip(
        &mut self,
        factor: u64,
        cols: &[u32],
        coeffs: &[u32],
        overflow_guard: u64,
        fp: Barrett,
    ) {
        debug_assert_eq!(cols.len(), coeffs.len());
        let mut prev_i2 = usize::MAX;
        let mut acc_w2 = 0u64;
        for (&c_u32, &v_u32) in cols.iter().zip(coeffs) {
            let cc = c_u32 as usize;
            let mut cur = self.vals[cc];
            if cur == 0 {
                let i2 = cc >> 6;
                if i2 != prev_i2 {
                    if acc_w2 != 0 {
                        self.l2[prev_i2] |= acc_w2;
                        self.l1[prev_i2 >> 6] |= 1u64 << (prev_i2 & 63);
                    }
                    prev_i2 = i2;
                    acc_w2 = 0;
                }
                acc_w2 |= 1u64 << (cc & 63);
            } else if cur > overflow_guard {
                cur = fp.reduce(cur);
            }
            self.vals[cc] = cur + factor * (v_u32 as u64);
        }
        if acc_w2 != 0 {
            self.l2[prev_i2] |= acc_w2;
            self.l1[prev_i2 >> 6] |= 1u64 << (prev_i2 & 63);
        }
    }

    #[inline(always)]
    fn next_and_clear(&mut self, cur_i1: &mut usize, fp: Barrett) -> Option<(usize, u64)> {
        while *cur_i1 < self.active_l1_len {
            let w1 = self.l1[*cur_i1];
            if w1 == 0 {
                *cur_i1 += 1;
                continue;
            }
            let b1 = w1.trailing_zeros() as usize;
            let i2 = (*cur_i1 << 6) | b1;
            let w2 = self.l2[i2];
            debug_assert!(w2 != 0);
            let b2 = w2.trailing_zeros() as usize;
            let w2_new = w2 & (w2 - 1);
            self.l2[i2] = w2_new;
            if w2_new == 0 {
                self.l1[*cur_i1] = w1 & !(1u64 << b1);
            }
            let col = (i2 << 6) | b2;
            let raw = self.vals[col];
            self.vals[col] = 0;
            return Some((col, fp.reduce(raw)));
        }
        None
    }
}

struct Mono32Interner {
    gen: u32,
    mask: usize,
    gens: Vec<u32>,
    hashes: Vec<u64>,
    ids: Vec<u32>,
    len: usize,
}

impl Mono32Interner {
    fn with_capacity(cap: usize) -> Self {
        let sz = (cap * 2).next_power_of_two().max(1024);
        Self {
            gen: 1,
            mask: sz - 1,
            gens: vec![0; sz],
            hashes: vec![0; sz],
            ids: vec![0; sz],
            len: 0,
        }
    }

    fn begin_round(&mut self) {
        self.len = 0;
        self.gen = self.gen.wrapping_add(1);
        if self.gen == 0 {
            self.gens.fill(0);
            self.gen = 1;
        }
    }

    #[inline(always)]
    fn intern_with_hash(
        &mut self,
        m: &Mono32,
        h: u64,
        active_words: usize,
        monos: &mut Vec<Mono32>,
        done: &mut Vec<bool>,
        queue: &mut Vec<u32>,
    ) -> u32 {
        if (self.len + 1) * 10 >= (self.mask + 1) * 7 {
            self.grow();
        }
        let mut pos = (h as usize) & self.mask;
        loop {
            if self.gens[pos] != self.gen {
                let id = monos.len() as u32;
                monos.push(*m);
                done.push(false);
                queue.push(id);
                self.gens[pos] = self.gen;
                self.hashes[pos] = h;
                self.ids[pos] = id;
                self.len += 1;
                return id;
            }
            if self.hashes[pos] == h && monos[self.ids[pos] as usize].eq_active(m, active_words) {
                return self.ids[pos];
            }
            pos = (pos + 1) & self.mask;
        }
    }

    fn grow(&mut self) {
        let new_sz = (self.mask + 1) * 2;
        let new_mask = new_sz - 1;
        let mut new_gens = vec![0u32; new_sz];
        let mut new_hashes = vec![0u64; new_sz];
        let mut new_ids = vec![0u32; new_sz];
        for i in 0..=self.mask {
            if self.gens[i] == self.gen {
                let h = self.hashes[i];
                let mut pos = (h as usize) & new_mask;
                while new_gens[pos] == self.gen {
                    pos = (pos + 1) & new_mask;
                }
                new_gens[pos] = self.gen;
                new_hashes[pos] = h;
                new_ids[pos] = self.ids[i];
            }
        }
        self.mask = new_mask;
        self.gens = new_gens;
        self.hashes = new_hashes;
        self.ids = new_ids;
    }
}

struct CompactBasisPoly {
    len: u32,
    hdrs: Vec<(u32, u32, u32)>,
    nz: Vec<(u16, u16)>,
}

impl CompactBasisPoly {
    fn from_gpoly(f: &GPoly, active_words: usize) -> Self {
        let mut hdrs = Vec::with_capacity(f.len());
        let mut nz = Vec::with_capacity(f.len() * 2);
        for (m, _) in f {
            for k in 0..active_words {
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
            hdrs.push((m.deg, m.supp, nz.len() as u32));
        }
        hdrs.shrink_to_fit();
        nz.shrink_to_fit();
        Self {
            len: f.len() as u32,
            hdrs,
            nz,
        }
    }

    #[inline]
    fn len(&self) -> usize {
        self.len as usize
    }

    #[inline]
    fn free_memory(&mut self) {
        self.hdrs = Vec::new();
        self.nz = Vec::new();
    }

    fn to_gpoly(&self, coeffs: &[u32]) -> GPoly {
        assert_eq!(self.hdrs.len(), self.len as usize);
        assert_eq!(coeffs.len(), self.len as usize);
        let mut out = Vec::with_capacity(self.len as usize);
        let mut prev_end = 0usize;
        for (&(deg, supp, nz_end_u32), &c) in self.hdrs.iter().zip(coeffs) {
            let nz_end = nz_end_u32 as usize;
            let mut exps = [[0u16; 4]; GREVLEX_WORDS];
            for &(vi, e) in &self.nz[prev_end..nz_end] {
                let v = vi as usize;
                exps[v >> 2][v & 3] = e;
            }
            out.push((Mono32 { deg, supp, exps }, c));
            prev_end = nz_end;
        }
        out
    }

    #[inline(always)]
    fn push_multiplied_ids(
        &self,
        mult: Mono32,
        active_words: usize,
        interner: &mut Mono32Interner,
        monos: &mut Vec<Mono32>,
        done: &mut Vec<bool>,
        queue: &mut Vec<u32>,
        raw_col_ids: &mut Vec<u32>,
    ) {
        let mult_sum = mult.word_hash_sum(active_words);
        let mut work = mult;
        let mut prev_end = 0usize;
        for &(term_deg, term_supp, nz_end_u32) in &self.hdrs {
            let nz_end = nz_end_u32 as usize;
            let term_len = nz_end - prev_end;
            if term_len == 1 {
                let (vi, e) = self.nz[prev_end];
                let v = vi as usize;
                let k = v >> 2;
                let lane = v & 3;
                let old_w = mult.word4(k);
                work.exps[k][lane] += e;
                work.deg = mult.deg + term_deg;
                work.supp = mult.supp | term_supp;
                let new_w = work.word4(k);
                let h_sum = mult_sum
                    .wrapping_sub(word_hash_contrib(k, old_w))
                    .wrapping_add(word_hash_contrib(k, new_w));
                let h = finalize_mono_hash(h_sum, work.deg, work.supp);
                let id = interner.intern_with_hash(&work, h, active_words, monos, done, queue);
                raw_col_ids.push(id);
                work.exps[k][lane] = mult.exps[k][lane];
            } else if term_len == 0 {
                let h = finalize_mono_hash(mult_sum, mult.deg, mult.supp);
                let id = interner.intern_with_hash(&mult, h, active_words, monos, done, queue);
                raw_col_ids.push(id);
            } else {
                let mut h_sum = mult_sum;
                let mut touched: u32 = 0;
                for &(vi, e) in &self.nz[prev_end..nz_end] {
                    let v = vi as usize;
                    let k = v >> 2;
                    let bit = 1u32 << k;
                    if (touched & bit) == 0 {
                        touched |= bit;
                        let old_w = mult.word4(k);
                        if old_w != 0 {
                            h_sum = h_sum.wrapping_sub(word_hash_contrib(k, old_w));
                        }
                    }
                    work.exps[k][v & 3] += e;
                }
                work.deg = mult.deg + term_deg;
                work.supp = mult.supp | term_supp;
                let mut tm = touched;
                while tm != 0 {
                    let k = tm.trailing_zeros() as usize;
                    tm &= tm - 1;
                    h_sum = h_sum.wrapping_add(word_hash_contrib(k, work.word4(k)));
                }
                let h = finalize_mono_hash(h_sum, work.deg, work.supp);
                let id = interner.intern_with_hash(&work, h, active_words, monos, done, queue);
                raw_col_ids.push(id);
                let mut rm = touched;
                while rm != 0 {
                    let k = rm.trailing_zeros() as usize;
                    rm &= rm - 1;
                    work.exps[k] = mult.exps[k];
                }
            }
            prev_end = nz_end;
        }
    }
}

/// Configuration for standard `grevlex` F4 ([`f4_solve_grevlex`]).
#[derive(Clone, Debug)]
pub struct F4Config {
    pub max_degree: u32,
    pub max_cols_cap: usize,
    pub max_nnz_cap: usize,
    pub max_pivot_nnz_cap: usize,
    pub budget: Option<Duration>,
    pub parallel_la: bool,
}

impl Default for F4Config {
    fn default() -> Self {
        Self {
            max_degree: 64,
            max_cols_cap: 1_500_000,
            max_nnz_cap: 350_000_000,
            max_pivot_nnz_cap: 200_000_000,
            budget: Some(Duration::from_secs(180)),
            parallel_la: true,
        }
    }
}

/// Metrics emitted by standard `grevlex` F4 ([`f4_solve_grevlex`]).
#[derive(Clone, Debug, Default)]
pub struct F4GrevlexMetrics {
    pub inconsistent: bool,
    pub timed_out: bool,
    pub capped: bool,
    pub cap_reason: String,
    pub solving_degree_max: u32,
    pub last_productive_degree: u32,
    pub degree_reached: u32,
    pub productive_degrees: Vec<u32>,
    pub steps: usize,
    pub max_rows: usize,
    pub max_cols: usize,
    pub max_free_cols: usize,
    pub max_nnz: usize,
    pub max_pivot_nnz: usize,
    pub field_ops: u64,
    pub basis_size_reduced: usize,
    pub basis_size_inserted: usize,
    pub wall_ms: f64,
}

/// Reduced Gröbner basis and metrics returned by [`f4_solve_grevlex`].
#[derive(Clone, Debug)]
pub struct F4GrevlexResult {
    pub basis: Vec<GPoly>,
    pub metrics: F4GrevlexMetrics,
}

#[derive(Clone)]
struct CritPair32 {
    seq: u64,
    i: usize,
    j: usize,
    lcm: Mono32,
}

/// Exact Gebauer-Möller critical-pair update when inserting element `k` with leading monomial `h`.
fn gm_update_32(
    h: Mono32,
    lms: &[Mono32],
    pairs: &mut Vec<CritPair32>,
    pair_refcnt: &mut [u32],
    alive: &mut [bool],
    k: usize,
    active_words: usize,
    div_buckets: &mut [Vec<(usize, u32, u32)>],
) -> Vec<(usize, Mono32)> {
    let h_supp = h.supp;
    let mut write_idx = 0usize;
    for read_idx in 0..pairs.len() {
        let keep = {
            let pr = &pairs[read_idx];
            (h_supp & !pr.lcm.supp) != 0
                || h.deg > pr.lcm.deg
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

    let mut cand: Vec<(usize, usize, bool, Mono32)> = Vec::with_capacity(k);
    for i in 0..k {
        if !alive[i] {
            continue;
        }
        let lmi = lms[i];
        if (h_supp & !lmi.supp) == 0 && h.divides(&lmi, active_words) {
            alive[i] = false;
        }
        let cp = (h_supp & lmi.supp) == 0;
        let l = if cp {
            h.mul(lmi, active_words)
        } else {
            h.lcm(&lmi, active_words)
        };
        cand.push((cand.len(), i, cp, l));
    }

    cand.sort_unstable_by(|a, b| a.3.deg.cmp(&b.3.deg).then_with(|| a.0.cmp(&b.0)));

    let n_c = cand.len();
    let mut kept = vec![true; n_c];
    if n_c <= 64 {
        for a in 0..n_c {
            if cand[a].2 {
                continue;
            }
            let a_lcm = cand[a].3;
            let a_orig = cand[a].0;
            for b in 0..n_c {
                if cand[b].3.deg > a_lcm.deg {
                    break;
                }
                if b == a || !kept[b] || (cand[b].3.supp & !a_lcm.supp) != 0 {
                    continue;
                }
                if cand[b].3.divides(&a_lcm, active_words) {
                    if cand[b].3.eq_active(&a_lcm, active_words) && cand[b].0 < a_orig {
                        continue;
                    }
                    kept[a] = false;
                    break;
                }
            }
        }
    } else {
        for b in div_buckets.iter_mut() {
            b.clear();
        }
        let mut grp_order: Vec<(u64, usize)> = Vec::new();
        let mut grp_start = 0usize;
        while grp_start < n_c {
            let g_deg = cand[grp_start].3.deg;
            let mut grp_end = grp_start + 1;
            while grp_end < n_c && cand[grp_end].3.deg == g_deg {
                grp_end += 1;
            }
            let grp_len = grp_end - grp_start;
            if grp_len <= 8 {
                for a in grp_start..grp_end {
                    if cand[a].2 {
                        continue;
                    }
                    let has_later_dup =
                        ((a + 1)..grp_end).any(|b| cand[b].3.eq_active(&cand[a].3, active_words));
                    if has_later_dup {
                        kept[a] = false;
                        continue;
                    }
                    let a_supp = cand[a].3.supp;
                    let mut rem = a_supp;
                    'outer8: while rem != 0 {
                        let v = rem.trailing_zeros() as usize;
                        rem &= rem - 1;
                        for &(b, b_supp, b_deg) in &div_buckets[v] {
                            if (b_supp & !a_supp) == 0
                                && b_deg < g_deg
                                && cand[b].3.divides(&cand[a].3, active_words)
                            {
                                kept[a] = false;
                                break 'outer8;
                            }
                        }
                    }
                }
                for a in grp_start..grp_end {
                    if kept[a]
                        && !((a + 1)..grp_end)
                            .any(|b| kept[b] && cand[b].3.eq_active(&cand[a].3, active_words))
                    {
                        let a_supp = cand[a].3.supp;
                        debug_assert!(a_supp != 0);
                        let anchor = 31 - (a_supp.leading_zeros() as usize);
                        div_buckets[anchor].push((a, a_supp, g_deg));
                    }
                }
            } else {
                grp_order.clear();
                grp_order.reserve(grp_len);
                for (idx, item) in cand.iter().enumerate().take(grp_end).skip(grp_start) {
                    let h_val =
                        finalize_mono_hash(item.3.word_hash_sum(active_words), g_deg, item.3.supp);
                    grp_order.push((h_val, idx));
                }
                grp_order.sort_unstable_by(|x, y| {
                    x.0.cmp(&y.0)
                        .then_with(|| {
                            cand[x.1].3.exps[..active_words].cmp(&cand[y.1].3.exps[..active_words])
                        })
                        .then_with(|| x.1.cmp(&y.1))
                });
                let mut r0 = 0usize;
                while r0 < grp_len {
                    let base_idx = grp_order[r0].1;
                    let mut r1 = r0 + 1;
                    while r1 < grp_len
                        && grp_order[r1].0 == grp_order[r0].0
                        && cand[grp_order[r1].1]
                            .3
                            .eq_active(&cand[base_idx].3, active_words)
                    {
                        r1 += 1;
                    }
                    for item in grp_order.iter().take(r1 - 1).skip(r0) {
                        let idx = item.1;
                        if !cand[idx].2 {
                            kept[idx] = false;
                        }
                    }
                    let rep = grp_order[r1 - 1].1;
                    let rep_supp = cand[rep].3.supp;
                    if !cand[rep].2 {
                        let mut rem = rep_supp;
                        'outer_g: while rem != 0 {
                            let v = rem.trailing_zeros() as usize;
                            rem &= rem - 1;
                            for &(b, b_supp, b_deg) in &div_buckets[v] {
                                if (b_supp & !rep_supp) == 0
                                    && b_deg < g_deg
                                    && cand[b].3.divides(&cand[rep].3, active_words)
                                {
                                    kept[rep] = false;
                                    break 'outer_g;
                                }
                            }
                        }
                    }
                    let any_kept = kept[rep]
                        || grp_order
                            .iter()
                            .take(r1 - 1)
                            .skip(r0)
                            .any(|item| kept[item.1]);
                    if any_kept {
                        let anchor = 31 - (rep_supp.leading_zeros() as usize);
                        div_buckets[anchor].push((rep, rep_supp, g_deg));
                    }
                    r0 = r1;
                }
            }
            grp_start = grp_end;
        }
    }

    cand.into_iter()
        .zip(kept)
        .filter_map(|((_, i, cp, l), keep)| (!cp && keep).then_some((i, l)))
        .collect()
}

/// Hybrid Schur-complement pivot storage: uses contiguous SIMD-friendly dense `u32` tails for
/// high-density pivots when `n_free <= 16_384` and branchless SoA `(cols, vals)` for sparse pivots.
struct HybridSchurPivots {
    pivot_at_free: Vec<u32>,
    lead_fcs: Vec<u32>,
    /// Sparse tail storage (`SoA`) for ALL pivots (also used by sparse fallback & RREF).
    sp_ranges: Vec<(u32, u32)>,
    sp_cols: Vec<u32>,
    sp_vals: Vec<u32>,
    /// Optional contiguous dense tail `dense_pool[d_start..d_end]` covering `(lead_fc + 1)..=max_fc`.
    dense_meta: Vec<Option<(u32, u32, u32)>>, // (d_start, d_end, tail_nnz_for_op_count)
    dense_pool: Vec<u32>,
}

impl HybridSchurPivots {
    fn new() -> Self {
        Self {
            pivot_at_free: Vec::new(),
            lead_fcs: Vec::new(),
            sp_ranges: Vec::new(),
            sp_cols: Vec::new(),
            sp_vals: Vec::new(),
            dense_meta: Vec::new(),
            dense_pool: Vec::new(),
        }
    }

    fn reset(&mut self, n_free: usize, none_val: u32) {
        self.pivot_at_free.clear();
        self.pivot_at_free.resize(n_free, none_val);
        self.lead_fcs.clear();
        self.sp_ranges.clear();
        self.sp_cols.clear();
        self.sp_vals.clear();
        self.dense_meta.clear();
        self.dense_pool.clear();
    }

    #[inline]
    fn len(&self) -> usize {
        self.lead_fcs.len()
    }

    #[inline]
    fn total_nnz(&self) -> usize {
        self.lead_fcs.len() + self.sp_cols.len()
    }

    fn push_monic_row(
        &mut self,
        lead_fc: u32,
        tail_cols: &[u32],
        tail_vals: &[u32],
        allow_dense: bool,
    ) {
        debug_assert_eq!(tail_cols.len(), tail_vals.len());
        let pidx = self.lead_fcs.len() as u32;
        self.lead_fcs.push(lead_fc);
        let ps = self.sp_cols.len() as u32;
        self.sp_cols.extend_from_slice(tail_cols);
        self.sp_vals.extend_from_slice(tail_vals);
        let pe = self.sp_cols.len() as u32;
        self.sp_ranges.push((ps, pe));

        if allow_dense && !tail_cols.is_empty() {
            let max_fc = *tail_cols.last().unwrap();
            let span = (max_fc - lead_fc) as usize;
            if tail_cols.len() * 16 >= span && span >= 32 {
                let d_start = self.dense_pool.len() as u32;
                self.dense_pool.resize(d_start as usize + span, 0);
                let base = (lead_fc + 1) as usize;
                let slice = &mut self.dense_pool[(d_start as usize)..(d_start as usize + span)];
                for (&c, &v) in tail_cols.iter().zip(tail_vals) {
                    slice[(c as usize) - base] = v;
                }
                let d_end = self.dense_pool.len() as u32;
                self.dense_meta
                    .push(Some((d_start, d_end, tail_cols.len() as u32)));
            } else {
                self.dense_meta.push(None);
            }
        } else {
            self.dense_meta.push(None);
        }
        self.pivot_at_free[lead_fc as usize] = pidx;
    }

    #[inline(always)]
    fn eliminate_into_dense(
        &self,
        pidx: usize,
        fc: usize,
        neg_f: u64,
        dense_row: &mut [u64],
    ) -> u64 {
        if let Some((ds, de, nnz)) = self.dense_meta[pidx] {
            let dpiv = &self.dense_pool[(ds as usize)..(de as usize)];
            let dst_slice = &mut dense_row[(fc + 1)..(fc + 1 + dpiv.len())];
            for (dst, &v) in dst_slice.iter_mut().zip(dpiv) {
                *dst += neg_f * (v as u64);
            }
            nnz as u64
        } else {
            let (ps, pe) = self.sp_ranges[pidx];
            let cols = &self.sp_cols[(ps as usize)..(pe as usize)];
            let vals = &self.sp_vals[(ps as usize)..(pe as usize)];
            for (&cc, &v) in cols.iter().zip(vals) {
                dense_row[cc as usize] += neg_f * (v as u64);
            }
            cols.len() as u64
        }
    }
}

/// Computes the exact reduced Gröbner basis of `eqs` over `F_p` under standard `grevlex`
/// (`x_0 > x_1 > ... > x_{n-1}`), recording the exact `solving_degree_max`.
pub fn f4_solve_grevlex(eqs: &[MPoly], n_vars: usize, p: u64, cfg: &F4Config) -> F4GrevlexResult {
    assert!(
        n_vars <= MAX_GREVLEX_VARS,
        "n_vars={n_vars} > {MAX_GREVLEX_VARS}"
    );
    let active_words = n_vars.div_ceil(4).max(1);
    let polys: Vec<GPoly> = eqs
        .iter()
        .map(|f| mpoly_to_gpoly(f, p, active_words))
        .filter(|f| !f.is_empty())
        .collect();
    f4_grevlex_core(&polys, n_vars, p, cfg)
}

/// Core standard `grevlex` F4 solver operating on pre-normalized [`GPoly`] slices.
pub fn f4_grevlex_core(input: &[GPoly], n_vars: usize, p: u64, cfg: &F4Config) -> F4GrevlexResult {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering as AtomicOrd};

    let t0 = Instant::now();
    let deadline = cfg.budget.map(|b| t0 + b);
    let fp = Barrett::new(p);
    let active_words = n_vars.div_ceil(4).max(1);
    let max_prod = ((p - 1) as u128) * ((p - 1) as u128);
    let overflow_guard = (u64::MAX as u128 - max_prod) as u64;
    let max_unreduced_steps: usize = ((u64::MAX as u128) - ((p - 1) as u128))
        .checked_div(max_prod)
        .map_or(usize::MAX, |q| q.min(usize::MAX as u128) as usize);

    let mut metrics = F4GrevlexMetrics::default();

    let mut basis: Vec<CompactBasisPoly> = Vec::new();
    let mut basis_coeffs: Vec<Vec<u32>> = Vec::new();
    let mut lms: Vec<Mono32> = Vec::new();
    let mut alive: Vec<bool> = Vec::new();
    let mut pair_refcnt: Vec<u32> = Vec::new();
    let mut pairs: Vec<CritPair32> = Vec::new();
    let mut next_pair_seq = 0u64;
    let mut pairs_dirty = false;
    let mut gm_div_buckets: Vec<Vec<(usize, u32, u32)>> = vec![Vec::new(); MAX_GREVLEX_VARS];

    let add_poly = |f: GPoly,
                    basis: &mut Vec<CompactBasisPoly>,
                    basis_coeffs: &mut Vec<Vec<u32>>,
                    lms: &mut Vec<Mono32>,
                    alive: &mut Vec<bool>,
                    pair_refcnt: &mut Vec<u32>,
                    pairs: &mut Vec<CritPair32>,
                    next_seq: &mut u64,
                    pairs_dirty: &mut bool,
                    div_buckets: &mut [Vec<(usize, u32, u32)>],
                    metrics: &mut F4GrevlexMetrics| {
        let k = basis.len();
        let h = f[0].0;
        let new_p = gm_update_32(
            h,
            lms,
            pairs,
            pair_refcnt,
            alive,
            k,
            active_words,
            div_buckets,
        );
        pair_refcnt.push(0);
        for (i, l) in new_p {
            if l.deg <= cfg.max_degree {
                pair_refcnt[i] += 1;
                pair_refcnt[k] += 1;
                let seq = *next_seq;
                *next_seq += 1;
                pairs.push(CritPair32 {
                    seq,
                    i,
                    j: k,
                    lcm: l,
                });
                *pairs_dirty = true;
            } else {
                metrics.capped = true;
                if metrics.cap_reason.is_empty() {
                    metrics.cap_reason =
                        format!("pair deg {} > max_degree {}", l.deg, cfg.max_degree);
                }
            }
        }
        lms.push(h);
        let mut coeffs: Vec<u32> = f.iter().map(|&(_, c)| c).collect();
        coeffs.shrink_to_fit();
        basis_coeffs.push(coeffs);
        basis.push(CompactBasisPoly::from_gpoly(&f, active_words));
        alive.push(true);
    };

    let mut sorted_in: Vec<GPoly> = input.iter().filter(|f| !f.is_empty()).cloned().collect();
    sorted_in.sort_by(|a, b| a[0].0.cmp_grevlex(&b[0].0, active_words));

    for mut f in sorted_in {
        normalise_gpoly(&mut f, fp, active_words);
        if f.is_empty() {
            continue;
        }
        if f[0].0.deg == 0 {
            metrics.inconsistent = true;
            metrics.basis_size_reduced = 1;
            metrics.basis_size_inserted = 1;
            metrics.wall_ms = t0.elapsed().as_secs_f64() * 1e3;
            return F4GrevlexResult {
                basis: vec![vec![(Mono32::one(), 1)]],
                metrics,
            };
        }
        add_poly(
            f,
            &mut basis,
            &mut basis_coeffs,
            &mut lms,
            &mut alive,
            &mut pair_refcnt,
            &mut pairs,
            &mut next_pair_seq,
            &mut pairs_dirty,
            &mut gm_div_buckets,
            &mut metrics,
        );
    }
    for idx in 0..basis.len() {
        if !alive[idx] && pair_refcnt[idx] == 0 {
            basis[idx].free_memory();
            basis_coeffs[idx] = Vec::new();
        }
    }

    let total_ops = AtomicU64::new(0);
    let mut interner = Mono32Interner::with_capacity(4096);
    let mut monos: Vec<Mono32> = Vec::with_capacity(4096);
    let mut done: Vec<bool> = Vec::with_capacity(4096);
    let mut queue: Vec<u32> = Vec::with_capacity(4096);
    let mut selected: Vec<CritPair32> = Vec::new();
    let mut seed_rows: Vec<(usize, Mono32)> = Vec::new();
    let mut seen_mult: FastSet<(usize, Mono32)> = FastSet::default();
    let mut lm_buckets: Vec<Vec<(usize, u32, u32)>> = vec![Vec::new(); MAX_GREVLEX_VARS];
    let mut lms_dirty = true;

    let mut raw_row_meta: Vec<(u32, u32, u32)> = Vec::new();
    let mut raw_col_ids: Vec<u32> = Vec::new();
    let mut col_order: Vec<(u32, u32)> = Vec::new();
    let mut col_of_id: Vec<u32> = Vec::new();
    let mut col_dispatch: Vec<u32> = Vec::new();
    let mut input_lm: Vec<bool> = Vec::new();
    let mut free_cols: Vec<u32> = Vec::new();

    let mut schur = HybridSchurPivots::new();
    let mut serial_dense_buf: Vec<u64> = Vec::new();
    let mut serial_free_acc = GrevlexSparseAcc::new();
    let mut rref_acc = GrevlexSparseAcc::new();
    let mut worker_col_acc_a = GrevlexSparseAcc::new();
    let mut worker_free_acc_a = GrevlexSparseAcc::new();
    let mut worker_dense_a: Vec<u64> = Vec::new();
    let mut worker_col_dense_a: Vec<u64> = Vec::new();
    let mut worker_col_acc_b = GrevlexSparseAcc::new();
    let mut worker_free_acc_b = GrevlexSparseAcc::new();
    let mut worker_dense_b: Vec<u64> = Vec::new();
    let mut worker_col_dense_b: Vec<u64> = Vec::new();
    let mut red_dense_meta: Vec<Option<(u32, u32, u32)>> = Vec::new();
    let mut red_dense_pool: Vec<u32> = Vec::new();

    const NONE: u32 = u32::MAX;
    const IS_FREE_BIT: u32 = 0x8000_0000;

    while !pairs.is_empty() {
        if deadline.is_some_and(|dl| Instant::now() >= dl) {
            metrics.timed_out = true;
            break;
        }

        if pairs_dirty {
            pairs.sort_by(|a, b| b.lcm.deg.cmp(&a.lcm.deg).then_with(|| b.seq.cmp(&a.seq)));
            pairs_dirty = false;
        }

        let d = pairs.last().unwrap().lcm.deg;
        metrics.degree_reached = metrics.degree_reached.max(d);

        selected.clear();
        while pairs.last().is_some_and(|pr| pr.lcm.deg == d) {
            selected.push(pairs.pop().unwrap());
        }

        seed_rows.clear();
        seen_mult.clear();
        for pr in &selected {
            for &idx in &[pr.i, pr.j] {
                let m = pr.lcm.div_exact(lms[idx], active_words);
                if seen_mult.insert((idx, m)) {
                    seed_rows.push((idx, m));
                }
            }
        }

        if lms_dirty {
            for b in &mut lm_buckets {
                b.clear();
            }
            for i in 0..basis.len() {
                if alive[i] {
                    let s = lms[i].supp;
                    debug_assert!(s != 0);
                    let anchor = 31 - (s.leading_zeros() as usize);
                    lm_buckets[anchor].push((i, s, lms[i].deg));
                }
            }
            lms_dirty = false;
        }

        interner.begin_round();
        monos.clear();
        done.clear();
        queue.clear();
        raw_row_meta.clear();
        raw_col_ids.clear();

        let n_pair_rows = seed_rows.len();
        for &(idx, mult) in &seed_rows {
            let poly = &basis[idx];
            let start = raw_col_ids.len() as u32;
            poly.push_multiplied_ids(
                mult,
                active_words,
                &mut interner,
                &mut monos,
                &mut done,
                &mut queue,
                &mut raw_col_ids,
            );
            let first_id = raw_col_ids[start as usize] as usize;
            done[first_id] = true;
            raw_row_meta.push((idx as u32, start, poly.len() as u32));
        }

        let mut hit_cap = false;
        let mut hit_timeout = false;
        let mut q_head = 0usize;
        while q_head < queue.len() {
            if (q_head & 1023) == 0 {
                if deadline.is_some_and(|dl| Instant::now() >= dl) {
                    hit_timeout = true;
                    break;
                }
                if monos.len() > cfg.max_cols_cap || raw_col_ids.len() > cfg.max_nnz_cap {
                    hit_cap = true;
                    metrics.cap_reason = format!(
                        "symbolic cap (cols={}, nnz={})",
                        monos.len(),
                        raw_col_ids.len()
                    );
                    break;
                }
            }
            let id = queue[q_head];
            q_head += 1;
            if done[id as usize] {
                continue;
            }
            done[id as usize] = true;
            let red_opt = {
                let mono = &monos[id as usize];
                let m_supp = mono.supp;
                let mut best_b = usize::MAX;
                let mut rem = m_supp;
                while rem != 0 {
                    let v = 31 - (rem.leading_zeros() as usize);
                    rem &= !(1u32 << v);
                    for &(i, s, dg) in &lm_buckets[v] {
                        if i >= best_b {
                            break;
                        }
                        if (s & !m_supp) == 0
                            && dg <= mono.deg
                            && lms[i].divides(mono, active_words)
                        {
                            best_b = i;
                            break;
                        }
                    }
                }
                (best_b != usize::MAX).then(|| (best_b, mono.div_exact(lms[best_b], active_words)))
            };
            if let Some((b_idx, mult)) = red_opt {
                let poly = &basis[b_idx];
                let start = raw_col_ids.len() as u32;
                poly.push_multiplied_ids(
                    mult,
                    active_words,
                    &mut interner,
                    &mut monos,
                    &mut done,
                    &mut queue,
                    &mut raw_col_ids,
                );
                raw_row_meta.push((b_idx as u32, start, poly.len() as u32));
            }
        }

        let total_nnz = raw_col_ids.len();
        if hit_timeout {
            metrics.max_rows = metrics.max_rows.max(raw_row_meta.len());
            metrics.max_cols = metrics.max_cols.max(monos.len());
            metrics.max_nnz = metrics.max_nnz.max(total_nnz);
            metrics.timed_out = true;
            break;
        }
        if hit_cap || monos.len() > cfg.max_cols_cap || total_nnz > cfg.max_nnz_cap {
            if metrics.cap_reason.is_empty() {
                metrics.cap_reason =
                    format!("symbolic cap (cols={}, nnz={total_nnz})", monos.len());
            }
            metrics.max_rows = metrics.max_rows.max(raw_row_meta.len());
            metrics.max_cols = metrics.max_cols.max(monos.len());
            metrics.max_nnz = metrics.max_nnz.max(total_nnz);
            metrics.capped = true;
            break;
        }

        let n_cols = monos.len();
        let n_rows = raw_row_meta.len();
        col_order.clear();
        col_order.reserve(n_cols);
        for (id, m) in monos.iter().enumerate() {
            col_order.push((u32::MAX - m.deg, id as u32));
        }

        col_order.sort_unstable_by(|a, b| match a.0.cmp(&b.0) {
            Ordering::Equal => monos[b.1 as usize].cmp_grevlex(&monos[a.1 as usize], active_words),
            ord => ord,
        });

        col_of_id.clear();
        col_of_id.resize(n_cols, 0);
        for (col, &(_, id)) in col_order.iter().enumerate() {
            col_of_id[id as usize] = col as u32;
        }

        for id in &mut raw_col_ids {
            *id = col_of_id[*id as usize];
        }

        let (pair_meta, red_meta) = raw_row_meta.split_at(n_pair_rows);

        col_dispatch.clear();
        col_dispatch.resize(n_cols, NONE);
        for (k, &(_, start, _)) in red_meta.iter().enumerate() {
            col_dispatch[raw_col_ids[start as usize] as usize] = k as u32;
        }

        input_lm.clear();
        input_lm.resize(n_cols, false);
        for &(_, start, _) in &raw_row_meta {
            input_lm[raw_col_ids[start as usize] as usize] = true;
        }

        free_cols.clear();
        for c in 0..n_cols {
            if col_dispatch[c] == NONE {
                let fc = free_cols.len() as u32;
                col_dispatch[c] = IS_FREE_BIT | fc;
                free_cols.push(c as u32);
            }
        }
        let n_free = free_cols.len();
        let use_dense_free = n_free > 0 && n_free <= 16_384 && n_free <= max_unreduced_steps;
        let use_dense_cols = use_dense_free && n_cols <= 24_576 && n_cols <= max_unreduced_steps;

        metrics.steps += 1;
        metrics.max_rows = metrics.max_rows.max(n_rows);
        metrics.max_cols = metrics.max_cols.max(n_cols);
        metrics.max_free_cols = metrics.max_free_cols.max(n_free);
        metrics.max_nnz = metrics.max_nnz.max(total_nnz);

        schur.reset(n_free, NONE);
        if use_dense_free {
            if serial_dense_buf.len() < n_free {
                serial_dense_buf.resize(n_free, 0);
            }
            if worker_dense_a.len() < n_free {
                worker_dense_a.resize(n_free, 0);
            }
            if worker_dense_b.len() < n_free {
                worker_dense_b.resize(n_free, 0);
            }
        }
        red_dense_meta.clear();
        red_dense_pool.clear();
        if use_dense_cols {
            if worker_col_dense_a.len() < n_cols {
                worker_col_dense_a.resize(n_cols, 0);
            }
            if worker_col_dense_b.len() < n_cols {
                worker_col_dense_b.resize(n_cols, 0);
            }
            red_dense_meta.reserve(red_meta.len());
            for &(rb_idx, rstart, rlen) in red_meta {
                if rlen > 1 {
                    let lead_col = raw_col_ids[rstart as usize];
                    let red_cols =
                        &raw_col_ids[(rstart as usize + 1)..(rstart as usize + rlen as usize)];
                    let last_col = *red_cols.last().unwrap();
                    let span = (last_col - lead_col) as usize;
                    if red_cols.len() * 16 >= span && span >= 32 {
                        let ds = red_dense_pool.len() as u32;
                        red_dense_pool.resize((ds as usize) + span, 0);
                        let base = (lead_col + 1) as usize;
                        let slice = &mut red_dense_pool[(ds as usize)..((ds as usize) + span)];
                        let red_coeffs = &basis_coeffs[rb_idx as usize][1..];
                        for (&cc, &rc) in red_cols.iter().zip(red_coeffs) {
                            slice[(cc as usize) - base] = rc;
                        }
                        let de = red_dense_pool.len() as u32;
                        red_dense_meta.push(Some((ds, de, red_cols.len() as u32)));
                    } else {
                        red_dense_meta.push(None);
                    }
                } else {
                    red_dense_meta.push(None);
                }
            }
        }

        let abort_flag = AtomicBool::new(false);
        let mut hit_mem_cap = false;
        const CHUNK: usize = 64;

        let reduce_slice = |rows_slice: &[(u32, u32, u32)],
                            col_acc: &mut GrevlexSparseAcc,
                            free_acc: &mut GrevlexSparseAcc,
                            dense_buf: &mut [u64],
                            col_dense_buf: &mut [u64],
                            schur_ref: &HybridSchurPivots|
         -> Vec<Option<(u32, Vec<u32>, Vec<u32>)>> {
            let mut out_batch = Vec::with_capacity(rows_slice.len());
            let mut local_ops = 0u64;
            for &(b_idx, start, len) in rows_slice {
                if abort_flag.load(AtomicOrd::Relaxed) {
                    out_batch.push(None);
                    continue;
                }
                if len == 0 {
                    out_batch.push(None);
                    continue;
                }
                let r_cols = &raw_col_ids[(start as usize)..(start as usize + len as usize)];
                let r_coeffs = &basis_coeffs[b_idx as usize];
                let mut step_checks = 0usize;

                if use_dense_cols {
                    let dcol = &mut col_dense_buf[..n_cols];
                    let drow = &mut dense_buf[..n_free];
                    for (&c, &v) in r_cols.iter().zip(r_coeffs) {
                        dcol[c as usize] += v as u64;
                    }
                    let mut min_fc = n_free;
                    let mut aborted = false;
                    let start_c = r_cols[0] as usize;
                    for c in start_c..n_cols {
                        let raw = dcol[c];
                        if raw == 0 {
                            continue;
                        }
                        dcol[c] = 0;
                        step_checks += 1;
                        if (step_checks & 2047) == 0
                            && deadline.is_some_and(|dl| Instant::now() >= dl)
                        {
                            abort_flag.store(true, AtomicOrd::Relaxed);
                            dcol[(c + 1)..n_cols].fill(0);
                            drow[min_fc.min(n_free)..n_free].fill(0);
                            aborted = true;
                            break;
                        }
                        let f = fp.reduce(raw);
                        if f == 0 {
                            continue;
                        }
                        let tag = col_dispatch[c];
                        if (tag & IS_FREE_BIT) != 0 {
                            let fc = (tag & !IS_FREE_BIT) as usize;
                            drow[fc] += f;
                            if fc < min_fc {
                                min_fc = fc;
                            }
                        } else {
                            let ridx = tag as usize;
                            let neg_f = fp.p - f;
                            if let Some((ds, de, nnz)) = red_dense_meta[ridx] {
                                let dred = &red_dense_pool[(ds as usize)..(de as usize)];
                                let dst_slice = &mut dcol[(c + 1)..(c + 1 + dred.len())];
                                for (dst, &rc) in dst_slice.iter_mut().zip(dred) {
                                    *dst += neg_f * (rc as u64);
                                }
                                local_ops += nnz as u64;
                            } else {
                                let (rb_idx, rstart, rlen) = red_meta[ridx];
                                let red_cols = &raw_col_ids
                                    [(rstart as usize + 1)..(rstart as usize + rlen as usize)];
                                let red_coeffs = &basis_coeffs[rb_idx as usize][1..];
                                for (&cc, &rc) in red_cols.iter().zip(red_coeffs) {
                                    dcol[cc as usize] += neg_f * (rc as u64);
                                }
                                local_ops += red_cols.len() as u64;
                            }
                        }
                    }
                    if aborted || min_fc >= n_free {
                        out_batch.push(None);
                        continue;
                    }
                    let mut lead_opt: Option<u32> = None;
                    let mut lead_val: u32 = 0;
                    let mut out_cols: Vec<u32> = Vec::new();
                    let mut out_vals: Vec<u32> = Vec::new();
                    for fc in min_fc..n_free {
                        let raw = drow[fc];
                        if raw == 0 {
                            continue;
                        }
                        drow[fc] = 0;
                        let f = fp.reduce(raw);
                        if f == 0 {
                            continue;
                        }
                        let pidx = schur_ref.pivot_at_free[fc];
                        if pidx != NONE {
                            local_ops +=
                                schur_ref.eliminate_into_dense(pidx as usize, fc, fp.p - f, drow);
                        } else if lead_opt.is_none() {
                            lead_opt = Some(fc as u32);
                            lead_val = f as u32;
                        } else {
                            out_cols.push(fc as u32);
                            out_vals.push(f as u32);
                        }
                    }
                    if let Some(lfc) = lead_opt {
                        if lead_val != 1 {
                            let inv = fp.inv(lead_val as u64);
                            for v in &mut out_vals {
                                *v = fp.mul(*v as u64, inv) as u32;
                            }
                            local_ops += out_vals.len() as u64;
                        }
                        out_batch.push(Some((lfc, out_cols, out_vals)));
                    } else {
                        out_batch.push(None);
                    }
                } else if use_dense_free {
                    col_acc.prepare(n_cols);
                    for (&c, &v) in r_cols.iter().zip(r_coeffs) {
                        col_acc.set_nonzero(c as usize, v as u64);
                    }
                    let mut cur_idx1 = (r_cols[0] as usize) >> 12;
                    let drow = &mut dense_buf[..n_free];
                    let mut min_fc = n_free;
                    let mut aborted = false;
                    while let Some((c, f)) = col_acc.next_and_clear(&mut cur_idx1, fp) {
                        step_checks += 1;
                        if (step_checks & 2047) == 0
                            && deadline.is_some_and(|dl| Instant::now() >= dl)
                        {
                            abort_flag.store(true, AtomicOrd::Relaxed);
                            col_acc.clear_all();
                            drow[min_fc.min(n_free)..n_free].fill(0);
                            aborted = true;
                            break;
                        }
                        if f == 0 {
                            continue;
                        }
                        let tag = col_dispatch[c];
                        if (tag & IS_FREE_BIT) != 0 {
                            let fc = (tag & !IS_FREE_BIT) as usize;
                            drow[fc] += f;
                            if fc < min_fc {
                                min_fc = fc;
                            }
                        } else {
                            let (rb_idx, rstart, rlen) = red_meta[tag as usize];
                            let red_cols = &raw_col_ids
                                [(rstart as usize + 1)..(rstart as usize + rlen as usize)];
                            let red_coeffs = &basis_coeffs[rb_idx as usize][1..];
                            col_acc.add_mul_zip(fp.p - f, red_cols, red_coeffs, overflow_guard, fp);
                            local_ops += red_cols.len() as u64;
                        }
                    }
                    if aborted || min_fc >= n_free {
                        out_batch.push(None);
                        continue;
                    }
                    let mut lead_opt: Option<u32> = None;
                    let mut lead_val: u32 = 0;
                    let mut out_cols: Vec<u32> = Vec::new();
                    let mut out_vals: Vec<u32> = Vec::new();
                    for fc in min_fc..n_free {
                        let raw = drow[fc];
                        if raw == 0 {
                            continue;
                        }
                        drow[fc] = 0;
                        let f = fp.reduce(raw);
                        if f == 0 {
                            continue;
                        }
                        let pidx = schur_ref.pivot_at_free[fc];
                        if pidx != NONE {
                            local_ops +=
                                schur_ref.eliminate_into_dense(pidx as usize, fc, fp.p - f, drow);
                        } else if lead_opt.is_none() {
                            lead_opt = Some(fc as u32);
                            lead_val = f as u32;
                        } else {
                            out_cols.push(fc as u32);
                            out_vals.push(f as u32);
                        }
                    }
                    if let Some(lfc) = lead_opt {
                        if lead_val != 1 {
                            let inv = fp.inv(lead_val as u64);
                            for v in &mut out_vals {
                                *v = fp.mul(*v as u64, inv) as u32;
                            }
                            local_ops += out_vals.len() as u64;
                        }
                        out_batch.push(Some((lfc, out_cols, out_vals)));
                    } else {
                        out_batch.push(None);
                    }
                } else {
                    free_acc.prepare(n_free);
                    col_acc.prepare(n_cols);
                    for (&c, &v) in r_cols.iter().zip(r_coeffs) {
                        col_acc.set_nonzero(c as usize, v as u64);
                    }
                    let mut cur_idx1 = (r_cols[0] as usize) >> 12;
                    let mut aborted = false;
                    while let Some((c, f)) = col_acc.next_and_clear(&mut cur_idx1, fp) {
                        step_checks += 1;
                        if (step_checks & 2047) == 0
                            && deadline.is_some_and(|dl| Instant::now() >= dl)
                        {
                            abort_flag.store(true, AtomicOrd::Relaxed);
                            col_acc.clear_all();
                            free_acc.clear_all();
                            aborted = true;
                            break;
                        }
                        if f == 0 {
                            continue;
                        }
                        let tag = col_dispatch[c];
                        if (tag & IS_FREE_BIT) != 0 {
                            free_acc.set_nonzero((tag & !IS_FREE_BIT) as usize, f);
                        } else {
                            let (rb_idx, rstart, rlen) = red_meta[tag as usize];
                            let red_cols = &raw_col_ids
                                [(rstart as usize + 1)..(rstart as usize + rlen as usize)];
                            let red_coeffs = &basis_coeffs[rb_idx as usize][1..];
                            col_acc.add_mul_zip(fp.p - f, red_cols, red_coeffs, overflow_guard, fp);
                            local_ops += red_cols.len() as u64;
                        }
                    }
                    if aborted {
                        out_batch.push(None);
                        continue;
                    }
                    let mut lead_opt: Option<u32> = None;
                    let mut lead_val: u32 = 0;
                    let mut out_cols: Vec<u32> = Vec::new();
                    let mut out_vals: Vec<u32> = Vec::new();
                    let mut f_idx1 = 0usize;
                    while let Some((fc, f)) = free_acc.next_and_clear(&mut f_idx1, fp) {
                        if f == 0 {
                            continue;
                        }
                        let pidx = schur_ref.pivot_at_free[fc];
                        if pidx != NONE {
                            let (ps, pe) = schur_ref.sp_ranges[pidx as usize];
                            let p_cols = &schur_ref.sp_cols[(ps as usize)..(pe as usize)];
                            let p_vals = &schur_ref.sp_vals[(ps as usize)..(pe as usize)];
                            free_acc.add_mul_zip(fp.p - f, p_cols, p_vals, overflow_guard, fp);
                            local_ops += p_cols.len() as u64;
                        } else if lead_opt.is_none() {
                            lead_opt = Some(fc as u32);
                            lead_val = f as u32;
                        } else {
                            out_cols.push(fc as u32);
                            out_vals.push(f as u32);
                        }
                    }
                    if let Some(lfc) = lead_opt {
                        if lead_val != 1 {
                            let inv = fp.inv(lead_val as u64);
                            for v in &mut out_vals {
                                *v = fp.mul(*v as u64, inv) as u32;
                            }
                            local_ops += out_vals.len() as u64;
                        }
                        out_batch.push(Some((lfc, out_cols, out_vals)));
                    } else {
                        out_batch.push(None);
                    }
                }
            }
            total_ops.fetch_add(local_ops, AtomicOrd::Relaxed);
            out_batch
        };

        for chunk in pair_meta.chunks(CHUNK) {
            if schur.len() == n_free || n_free == 0 {
                break;
            }
            if deadline.is_some_and(|dl| Instant::now() >= dl) {
                abort_flag.store(true, AtomicOrd::Relaxed);
                break;
            }
            if schur.total_nnz() > cfg.max_pivot_nnz_cap {
                hit_mem_cap = true;
                metrics.cap_reason = format!(
                    "Schur pivot guard (pivot_nnz={}, n_free={n_free})",
                    schur.total_nnz()
                );
                break;
            }

            let use_two_threads = cfg.parallel_la && chunk.len() >= 8 && n_cols >= 2_048;
            let chunk_res: Vec<Option<(u32, Vec<u32>, Vec<u32>)>> = if use_two_threads {
                let mid = chunk.len() / 2;
                let (left, right) = chunk.split_at(mid);
                let schur_ref = &schur;
                std::thread::scope(|s| {
                    let h_left = s.spawn(|| {
                        reduce_slice(
                            left,
                            &mut worker_col_acc_a,
                            &mut worker_free_acc_a,
                            &mut worker_dense_a,
                            &mut worker_col_dense_a,
                            schur_ref,
                        )
                    });
                    let mut res_right = reduce_slice(
                        right,
                        &mut worker_col_acc_b,
                        &mut worker_free_acc_b,
                        &mut worker_dense_b,
                        &mut worker_col_dense_b,
                        schur_ref,
                    );
                    let mut res_left = h_left.join().expect("F4 worker thread panicked");
                    res_left.append(&mut res_right);
                    res_left
                })
            } else {
                reduce_slice(
                    chunk,
                    &mut worker_col_acc_a,
                    &mut worker_free_acc_a,
                    &mut worker_dense_a,
                    &mut worker_col_dense_a,
                    &schur,
                )
            };

            if abort_flag.load(AtomicOrd::Relaxed) {
                break;
            }

            let pivots_before = schur.len();
            let mut serial_ops = 0u64;
            for opt_row in chunk_res {
                let Some((mut lead_fc, mut t_cols, mut t_vals)) = opt_row else {
                    continue;
                };
                let needs_re_reduce = schur.len() > pivots_before
                    && (schur.pivot_at_free[lead_fc as usize] != NONE
                        || t_cols
                            .iter()
                            .any(|&fc| schur.pivot_at_free[fc as usize] != NONE));
                if needs_re_reduce {
                    if use_dense_free {
                        let drow = &mut serial_dense_buf[..n_free];
                        let start_fc = lead_fc as usize;
                        drow[start_fc] = 1;
                        for (&c, &v) in t_cols.iter().zip(&t_vals) {
                            drow[c as usize] = v as u64;
                        }
                        t_cols.clear();
                        t_vals.clear();
                        let mut new_lead: Option<u32> = None;
                        let mut new_lead_val: u32 = 0;
                        for fc in start_fc..n_free {
                            let raw = drow[fc];
                            if raw == 0 {
                                continue;
                            }
                            drow[fc] = 0;
                            let f = fp.reduce(raw);
                            if f == 0 {
                                continue;
                            }
                            let pidx = schur.pivot_at_free[fc];
                            if pidx != NONE {
                                serial_ops +=
                                    schur.eliminate_into_dense(pidx as usize, fc, fp.p - f, drow);
                            } else if new_lead.is_none() {
                                new_lead = Some(fc as u32);
                                new_lead_val = f as u32;
                            } else {
                                t_cols.push(fc as u32);
                                t_vals.push(f as u32);
                            }
                        }
                        let Some(nl) = new_lead else {
                            continue;
                        };
                        lead_fc = nl;
                        if new_lead_val != 1 {
                            let inv = fp.inv(new_lead_val as u64);
                            for v in &mut t_vals {
                                *v = fp.mul(*v as u64, inv) as u32;
                            }
                            serial_ops += t_vals.len() as u64;
                        }
                    } else {
                        serial_free_acc.prepare(n_free);
                        serial_free_acc.set_nonzero(lead_fc as usize, 1);
                        for (&c, &v) in t_cols.iter().zip(&t_vals) {
                            serial_free_acc.set_nonzero(c as usize, v as u64);
                        }
                        let mut f_idx1 = (lead_fc as usize) >> 12;
                        t_cols.clear();
                        t_vals.clear();
                        let mut new_lead: Option<u32> = None;
                        let mut new_lead_val: u32 = 0;
                        while let Some((fc, f)) = serial_free_acc.next_and_clear(&mut f_idx1, fp) {
                            if f == 0 {
                                continue;
                            }
                            let pidx = schur.pivot_at_free[fc];
                            if pidx != NONE {
                                let (ps, pe) = schur.sp_ranges[pidx as usize];
                                let p_cols = &schur.sp_cols[(ps as usize)..(pe as usize)];
                                let p_vals = &schur.sp_vals[(ps as usize)..(pe as usize)];
                                serial_free_acc.add_mul_zip(
                                    fp.p - f,
                                    p_cols,
                                    p_vals,
                                    overflow_guard,
                                    fp,
                                );
                                serial_ops += p_cols.len() as u64;
                            } else if new_lead.is_none() {
                                new_lead = Some(fc as u32);
                                new_lead_val = f as u32;
                            } else {
                                t_cols.push(fc as u32);
                                t_vals.push(f as u32);
                            }
                        }
                        let Some(nl) = new_lead else {
                            continue;
                        };
                        lead_fc = nl;
                        if new_lead_val != 1 {
                            let inv = fp.inv(new_lead_val as u64);
                            for v in &mut t_vals {
                                *v = fp.mul(*v as u64, inv) as u32;
                            }
                            serial_ops += t_vals.len() as u64;
                        }
                    }
                }

                schur.push_monic_row(lead_fc, &t_cols, &t_vals, use_dense_free);
                if schur.len() == n_free {
                    break;
                }
            }
            total_ops.fetch_add(serial_ops, AtomicOrd::Relaxed);
        }

        metrics.max_pivot_nnz = metrics.max_pivot_nnz.max(schur.total_nnz());

        for pr in &selected {
            pair_refcnt[pr.i] -= 1;
            pair_refcnt[pr.j] -= 1;
            if !alive[pr.i] && pair_refcnt[pr.i] == 0 && !basis_coeffs[pr.i].is_empty() {
                basis[pr.i].free_memory();
                basis_coeffs[pr.i] = Vec::new();
            }
            if !alive[pr.j] && pair_refcnt[pr.j] == 0 && !basis_coeffs[pr.j].is_empty() {
                basis[pr.j].free_memory();
                basis_coeffs[pr.j] = Vec::new();
            }
        }

        if hit_mem_cap {
            metrics.capped = true;
            break;
        }
        if abort_flag.load(AtomicOrd::Relaxed) || deadline.is_some_and(|dl| Instant::now() >= dl) {
            metrics.timed_out = true;
            break;
        }

        let n_piv = schur.len();
        let mut found_unit = false;
        let mut productive_pidxs: Vec<u32> = Vec::new();
        for pidx in 0..n_piv {
            let lead_fc = schur.lead_fcs[pidx] as usize;
            let orig_col = free_cols[lead_fc] as usize;
            if !input_lm[orig_col] {
                let mono_id = col_order[orig_col].1 as usize;
                if monos[mono_id].deg == 0 {
                    found_unit = true;
                    break;
                }
                productive_pidxs.push(pidx as u32);
            }
        }

        if found_unit {
            metrics.inconsistent = true;
            metrics.solving_degree_max = metrics.solving_degree_max.max(d);
            metrics.last_productive_degree = d;
            metrics.productive_degrees.push(d);
            metrics.field_ops = total_ops.load(AtomicOrd::Relaxed);
            metrics.basis_size_reduced = 1;
            metrics.basis_size_inserted = basis.len() + 1;
            metrics.wall_ms = t0.elapsed().as_secs_f64() * 1e3;
            return F4GrevlexResult {
                basis: vec![vec![(Mono32::one(), 1)]],
                metrics,
            };
        }

        if productive_pidxs.is_empty() {
            continue;
        }

        let mut order: Vec<u32> = (0..n_piv as u32).collect();
        order.sort_unstable_by_key(|&pidx| schur.lead_fcs[pidx as usize]);

        let mut needed = vec![false; n_piv];
        for &pidx in &productive_pidxs {
            needed[pidx as usize] = true;
        }
        for &pidx_u32 in &order {
            let pidx = pidx_u32 as usize;
            if !needed[pidx] {
                continue;
            }
            let (ps, pe) = schur.sp_ranges[pidx];
            for &fc in &schur.sp_cols[(ps as usize)..(pe as usize)] {
                let p2 = schur.pivot_at_free[fc as usize];
                if p2 != NONE {
                    needed[p2 as usize] = true;
                }
            }
        }

        let mut rref_cols: Vec<Vec<u32>> = vec![Vec::new(); n_piv];
        let mut rref_vals: Vec<Vec<u32>> = vec![Vec::new(); n_piv];
        let mut b_ops = 0u64;
        let mut back_aborted = false;

        if use_dense_free {
            let mut rref_dense_meta: Vec<Option<(u32, u32, u32, u32)>> = vec![None; n_piv];
            let mut rref_dense_pool: Vec<u32> = Vec::new();
            let drow = &mut serial_dense_buf[..n_free];
            for (step_k, &pidx_u32) in order.iter().rev().enumerate() {
                let pidx = pidx_u32 as usize;
                if !needed[pidx] {
                    continue;
                }
                if (step_k & 63) == 0 && deadline.is_some_and(|dl| Instant::now() >= dl) {
                    back_aborted = true;
                    break;
                }
                let lead_fc = schur.lead_fcs[pidx];
                let (ps, pe) = schur.sp_ranges[pidx];
                let t_cols = &schur.sp_cols[(ps as usize)..(pe as usize)];
                let t_vals = &schur.sp_vals[(ps as usize)..(pe as usize)];
                for (&fc, &v) in t_cols.iter().zip(t_vals) {
                    let p2 = schur.pivot_at_free[fc as usize];
                    if p2 == NONE {
                        drow[fc as usize] += v as u64;
                    } else {
                        let neg_v = fp.p - (v as u64);
                        if let Some((base_fc, ds, de, nnz)) = rref_dense_meta[p2 as usize] {
                            let drref = &rref_dense_pool[(ds as usize)..(de as usize)];
                            let dst_slice =
                                &mut drow[(base_fc as usize)..((base_fc as usize) + drref.len())];
                            for (dst, &rv) in dst_slice.iter_mut().zip(drref) {
                                *dst += neg_v * (rv as u64);
                            }
                            b_ops += nnz as u64;
                        } else {
                            let r2c = &rref_cols[p2 as usize];
                            let r2v = &rref_vals[p2 as usize];
                            for (&cc, &rv) in r2c.iter().zip(r2v) {
                                drow[cc as usize] += neg_v * (rv as u64);
                            }
                            b_ops += r2c.len() as u64;
                        }
                    }
                }
                let mut out_c = Vec::new();
                let mut out_v = Vec::new();
                for fc in ((lead_fc as usize) + 1)..n_free {
                    let raw = drow[fc];
                    if raw != 0 {
                        drow[fc] = 0;
                        let f = fp.reduce(raw);
                        if f != 0 {
                            out_c.push(fc as u32);
                            out_v.push(f as u32);
                        }
                    }
                }
                if !out_c.is_empty() {
                    let min_fc = out_c[0];
                    let max_fc = *out_c.last().unwrap();
                    let span = (max_fc - min_fc + 1) as usize;
                    if out_c.len() * 16 >= span && span >= 32 {
                        let ds = rref_dense_pool.len() as u32;
                        rref_dense_pool.resize((ds as usize) + span, 0);
                        let slice = &mut rref_dense_pool[(ds as usize)..((ds as usize) + span)];
                        for (&c, &val) in out_c.iter().zip(&out_v) {
                            slice[(c - min_fc) as usize] = val;
                        }
                        let de = rref_dense_pool.len() as u32;
                        rref_dense_meta[pidx] = Some((min_fc, ds, de, out_c.len() as u32));
                    }
                }
                rref_cols[pidx] = out_c;
                rref_vals[pidx] = out_v;
            }
        } else {
            rref_acc.prepare(n_free);
            for (step_k, &pidx_u32) in order.iter().rev().enumerate() {
                let pidx = pidx_u32 as usize;
                if !needed[pidx] {
                    continue;
                }
                if (step_k & 63) == 0 && deadline.is_some_and(|dl| Instant::now() >= dl) {
                    back_aborted = true;
                    break;
                }
                let lead_fc = schur.lead_fcs[pidx];
                let (ps, pe) = schur.sp_ranges[pidx];
                let t_cols = &schur.sp_cols[(ps as usize)..(pe as usize)];
                let t_vals = &schur.sp_vals[(ps as usize)..(pe as usize)];
                for (&fc, &v) in t_cols.iter().zip(t_vals) {
                    let p2 = schur.pivot_at_free[fc as usize];
                    if p2 == NONE {
                        rref_acc.add_single(fc as usize, v as u64, overflow_guard, fp);
                    } else {
                        let r2c = &rref_cols[p2 as usize];
                        let r2v = &rref_vals[p2 as usize];
                        rref_acc.add_mul_zip(fp.p - (v as u64), r2c, r2v, overflow_guard, fp);
                        b_ops += r2c.len() as u64;
                    }
                }
                let mut out_c = Vec::new();
                let mut out_v = Vec::new();
                let mut idx1 = ((lead_fc as usize) + 1) >> 12;
                while let Some((fc, f)) = rref_acc.next_and_clear(&mut idx1, fp) {
                    if f != 0 {
                        out_c.push(fc as u32);
                        out_v.push(f as u32);
                    }
                }
                rref_cols[pidx] = out_c;
                rref_vals[pidx] = out_v;
            }
        }
        total_ops.fetch_add(b_ops, AtomicOrd::Relaxed);

        if back_aborted {
            metrics.timed_out = true;
            break;
        }

        metrics.solving_degree_max = metrics.solving_degree_max.max(d);
        metrics.last_productive_degree = d;
        metrics.productive_degrees.push(d);
        lms_dirty = true;

        let mut add_aborted = false;
        let mut add_cnt = 0usize;
        for &pidx_u32 in &order {
            let pidx = pidx_u32 as usize;
            let lead_fc = schur.lead_fcs[pidx] as usize;
            let orig_col = free_cols[lead_fc] as usize;
            if input_lm[orig_col] {
                continue;
            }
            if (add_cnt & 31) == 0 && deadline.is_some_and(|dl| Instant::now() >= dl) {
                add_aborted = true;
                break;
            }
            add_cnt += 1;
            let rc = std::mem::take(&mut rref_cols[pidx]);
            let rv = std::mem::take(&mut rref_vals[pidx]);
            let mut poly: GPoly = Vec::with_capacity(1 + rc.len());
            let lead_mid = col_order[orig_col].1 as usize;
            poly.push((monos[lead_mid], 1));
            for (fc, v) in rc.into_iter().zip(rv) {
                let oc = free_cols[fc as usize] as usize;
                let mid = col_order[oc].1 as usize;
                poly.push((monos[mid], v));
            }
            add_poly(
                poly,
                &mut basis,
                &mut basis_coeffs,
                &mut lms,
                &mut alive,
                &mut pair_refcnt,
                &mut pairs,
                &mut next_pair_seq,
                &mut pairs_dirty,
                &mut gm_div_buckets,
                &mut metrics,
            );
        }
        for idx in 0..basis.len() {
            if !alive[idx] && pair_refcnt[idx] == 0 && !basis_coeffs[idx].is_empty() {
                basis[idx].free_memory();
                basis_coeffs[idx] = Vec::new();
            }
        }
        if add_aborted {
            metrics.timed_out = true;
            break;
        }
    }

    metrics.basis_size_inserted = basis.len();
    if metrics.timed_out || metrics.capped {
        metrics.field_ops = total_ops.load(AtomicOrd::Relaxed);
        metrics.basis_size_reduced = alive.iter().filter(|&&a| a).count();
        metrics.wall_ms = t0.elapsed().as_secs_f64() * 1e3;
        return F4GrevlexResult {
            basis: Vec::new(),
            metrics,
        };
    }

    let mut kept: Vec<GPoly> = basis
        .into_iter()
        .zip(basis_coeffs)
        .zip(alive)
        .filter_map(|((f, coeffs), a)| a.then(|| f.to_gpoly(&coeffs)))
        .collect();
    kept.sort_by(|a, b| a[0].0.cmp_grevlex(&b[0].0, active_words));
    let mut minimal: Vec<GPoly> = Vec::with_capacity(kept.len());
    for g in kept {
        if !minimal
            .iter()
            .any(|m| m[0].0.divides(&g[0].0, active_words))
        {
            minimal.push(g);
        }
    }
    let mut kept = minimal;
    let mut ir_ops = 0u64;
    interreduce_gpoly_basis(&mut kept, fp, active_words, &mut ir_ops);
    metrics.field_ops = total_ops.load(AtomicOrd::Relaxed) + ir_ops;
    metrics.basis_size_reduced = kept.len();
    metrics.wall_ms = t0.elapsed().as_secs_f64() * 1e3;
    F4GrevlexResult {
        basis: kept,
        metrics,
    }
}

/// Tail interreduction of a minimal `grevlex` basis via hash-deduped max-heap.
pub fn interreduce_gpoly_basis(
    basis: &mut [GPoly],
    fp: Barrett,
    active_words: usize,
    ops: &mut u64,
) {
    let p = fp.p as u32;
    let mut map: FastMap<Mono32, u32> = FastMap::default();
    let mut heap: BinaryHeap<Mono32> = BinaryHeap::new();

    for i in 1..basis.len() {
        let (earlier, rest) = basis.split_at_mut(i);
        let target = &mut rest[0];
        if target.len() <= 1 {
            continue;
        }
        let any_reducible = target[1..]
            .iter()
            .any(|&(tm, _)| earlier.iter().any(|g| g[0].0.divides(&tm, active_words)));
        if !any_reducible {
            continue;
        }

        map.clear();
        heap.clear();
        for &(m, c) in &target[1..] {
            map.insert(m, c);
            heap.push(m);
        }
        let mut out: GPoly = Vec::with_capacity(target.len());
        out.push(target[0]);

        while let Some(tm) = heap.pop() {
            let Some(tc) = map.remove(&tm) else { continue };
            if tc == 0 {
                continue;
            }
            if let Some(red) = earlier.iter().find(|g| g[0].0.divides(&tm, active_words)) {
                let mult = tm.div_exact(red[0].0, active_words);
                let neg = p - tc;
                for &(rm, rc) in &red[1..] {
                    let v = fp.mul(neg as u64, rc as u64) as u32;
                    if v != 0 {
                        *ops += 1;
                        let nm = rm.mul(mult, active_words);
                        match map.get_mut(&nm) {
                            Some(slot) => {
                                let s = *slot + v;
                                *slot = if s >= p { s - p } else { s };
                            }
                            None => {
                                map.insert(nm, v);
                                heap.push(nm);
                            }
                        }
                    }
                }
            } else {
                out.push((tm, tc));
            }
        }
        *target = out;
    }
}

/// Enumerates standard monomials under `<LM(gb)>` up to `bound` (`None` if infinite or `> bound`).
pub fn enumerate_staircase(gb: &[GPoly], n_vars: usize, bound: usize) -> Option<Vec<Mono32>> {
    if gb.is_empty() {
        return None;
    }
    let active_words = n_vars.div_ceil(4).max(1);
    if gb.len() == 1 && gb[0][0].0.deg == 0 {
        return Some(Vec::new());
    }
    let lms: Vec<Mono32> = gb.iter().map(|g| g[0].0).collect();
    let mut cap = vec![0u16; n_vars];
    for (k, slot) in cap.iter_mut().enumerate() {
        let pure_mask = 1u32 << k;
        *slot = lms
            .iter()
            .filter(|m| m.supp == pure_mask)
            .map(|m| m.exp(k))
            .min()?;
    }

    let mut out = Vec::new();
    let mut exps = vec![0u16; n_vars];
    fn dfs(
        k: usize,
        n_vars: usize,
        exps: &mut Vec<u16>,
        cap: &[u16],
        lms: &[Mono32],
        aw: usize,
        bound: usize,
        out: &mut Vec<Mono32>,
    ) -> bool {
        let cur = Mono32::from_exps(exps);
        if lms.iter().any(|l| l.divides(&cur, aw)) {
            return true;
        }
        if k == n_vars {
            out.push(cur);
            return out.len() <= bound;
        }
        for e in 0..cap[k] {
            exps[k] = e;
            if !dfs(k + 1, n_vars, exps, cap, lms, aw, bound, out) {
                exps[k] = 0;
                return false;
            }
        }
        exps[k] = 0;
        true
    }
    if dfs(
        0,
        n_vars,
        &mut exps,
        &cap,
        &lms,
        active_words,
        bound,
        &mut out,
    ) {
        out.sort_by(|a, b| a.cmp_grevlex(b, active_words));
        Some(out)
    } else {
        None
    }
}

/// Normal form of `poly` modulo reduced `grevlex` Gröbner basis `gb` with field-op accounting.
pub fn normal_form_gpoly_counted(
    poly: &GPoly,
    gb: &[GPoly],
    fp: Barrett,
    active_words: usize,
    ops: &mut u64,
) -> GPoly {
    let p = fp.p as u32;
    let mut map: FastMap<Mono32, u32> = FastMap::default();
    let mut heap: BinaryHeap<Mono32> = BinaryHeap::new();
    for &(m, c) in poly {
        let c = c % p;
        if c != 0 {
            map.insert(m, c);
            heap.push(m);
        }
    }
    let mut out = Vec::new();
    while let Some(lm) = heap.pop() {
        let Some(lc) = map.remove(&lm) else { continue };
        if lc == 0 {
            continue;
        }
        if let Some(red) = gb.iter().find(|g| g[0].0.divides(&lm, active_words)) {
            let mult = lm.div_exact(red[0].0, active_words);
            let neg = p - lc;
            for &(rm, rc) in &red[1..] {
                let v = fp.mul(neg as u64, rc as u64) as u32;
                if v != 0 {
                    *ops += 1;
                    let nm = rm.mul(mult, active_words);
                    match map.get_mut(&nm) {
                        Some(slot) => {
                            let s = *slot + v;
                            *slot = if s >= p { s - p } else { s };
                        }
                        None => {
                            map.insert(nm, v);
                            heap.push(nm);
                        }
                    }
                }
            }
        } else {
            out.push((lm, lc));
        }
    }
    out
}

fn minimal_poly_in_gpoly_quotient(
    gb: &[GPoly],
    staircase: &[Mono32],
    var_idx: usize,
    n_vars: usize,
    p: u64,
    ops: &mut u64,
) -> UPolyFp {
    let fp = Barrett::new(p);
    let aw = n_vars.div_ceil(4).max(1);
    let qdim = staircase.len();
    let mut mono_to_col: FastMap<Mono32, usize> = FastMap::default();
    for (idx, &m) in staircase.iter().enumerate() {
        mono_to_col.insert(m, idx);
    }
    let var_m = Mono32::var(var_idx);

    let mut piv_col_for_row: Vec<usize> = Vec::new();
    let mut piv_rows: Vec<Vec<u64>> = Vec::new();
    let mut piv_comb: Vec<Vec<u64>> = Vec::new();

    let mut cur_nf: GPoly = vec![(Mono32::one(), 1)];
    for deg in 0..=qdim {
        let mut vec_st = vec![0u64; qdim];
        for &(m, c) in &cur_nf {
            let col = mono_to_col[&m];
            vec_st[col] = c as u64;
        }
        let mut comb = vec![0u64; deg + 1];
        comb[deg] = 1;

        for r in 0..piv_rows.len() {
            let pc = piv_col_for_row[r];
            let factor = vec_st[pc];
            if factor != 0 {
                for c in pc..qdim {
                    if piv_rows[r][c] != 0 {
                        *ops += 1;
                        vec_st[c] = subm(vec_st[c], mulm(factor, piv_rows[r][c], p), p);
                    }
                }
                for (j, &cv) in piv_comb[r].iter().enumerate() {
                    if cv != 0 {
                        *ops += 1;
                        comb[j] = subm(comb[j], mulm(factor, cv, p), p);
                    }
                }
            }
        }

        if let Some(lead_c) = (0..qdim).find(|&c| vec_st[c] != 0) {
            *ops += 32;
            let inv = invm(vec_st[lead_c], p);
            for slot in &mut vec_st[lead_c..qdim] {
                if *slot != 0 {
                    *ops += 1;
                    *slot = mulm(*slot, inv, p);
                }
            }
            for slot in &mut comb {
                if *slot != 0 {
                    *ops += 1;
                    *slot = mulm(*slot, inv, p);
                }
            }
            piv_col_for_row.push(lead_c);
            piv_rows.push(vec_st);
            piv_comb.push(comb);
        } else {
            let mut up = UPolyFp { p, c: comb };
            up.trim();
            return up;
        }

        if deg < qdim {
            let mut prod: GPoly = cur_nf.iter().map(|&(m, c)| (m.mul(var_m, aw), c)).collect();
            let pm = fp.p as u32;
            prod.retain(|(_, c)| !c.is_multiple_of(pm));
            prod.sort_unstable_by(|(a, _), (b, _)| b.cmp_grevlex(a, aw));
            prod.dedup_by(|later, kept| {
                if later.0.eq_active(&kept.0, aw) {
                    let s = kept.1 + (later.1 % pm);
                    kept.1 = if s >= pm { s - pm } else { s };
                    true
                } else {
                    false
                }
            });
            prod.retain(|(_, c)| *c != 0);
            cur_nf = normal_form_gpoly_counted(&prod, gb, fp, aw, ops);
        }
    }
    unreachable!("qdim + 1 vectors in qdim-dimensional quotient must be dependent");
}

/// Purely algebraic `F_p^n` variety extraction from a zero-dimensional reduced `grevlex` Gröbner
/// basis `gb` (quotient minimal polynomial + Cantor-Zassenhaus + recursive F4 specialization).
pub fn extract_fp_solutions_from_gb(
    gb: &[GPoly],
    n_vars: usize,
    p: u64,
) -> (usize, Vec<Vec<u64>>, u64) {
    let mut ops = 0u64;
    let Some(staircase) = enumerate_staircase(gb, n_vars, 512) else {
        return (usize::MAX, Vec::new(), ops);
    };
    let qdim = staircase.len();
    if qdim == 0 {
        return (0, Vec::new(), ops);
    }

    let mut sols = Vec::new();
    solve_recursive_gpoly_gb(gb, n_vars, p, &mut sols, &mut ops);
    sols.sort();
    sols.dedup();
    (qdim, sols, ops)
}

fn solve_recursive_gpoly_gb(
    gb: &[GPoly],
    n_vars: usize,
    p: u64,
    sols: &mut Vec<Vec<u64>>,
    ops: &mut u64,
) {
    let Some(staircase) = enumerate_staircase(gb, n_vars, 512) else {
        return;
    };
    if staircase.is_empty() {
        return;
    }

    let mut fixed: Vec<Option<u64>> = vec![None; n_vars];
    for g in gb {
        if g[0].0.deg == 1 {
            let v = g[0].0.supp.trailing_zeros() as usize;
            if g.len() == 1 {
                fixed[v] = Some(0);
            } else if g.len() == 2 && g[1].0.deg == 0 {
                fixed[v] = Some((p - (g[1].1 as u64 % p)) % p);
            }
        }
    }
    if fixed.iter().all(Option::is_some) {
        let cand: Vec<u64> = fixed.into_iter().map(|x| x.unwrap()).collect();
        if gb.iter().all(|g| eval_gpoly(g, &cand, p) == 0) {
            sols.push(cand);
        }
        return;
    }

    let Some(v) = (0..n_vars).rev().find(|&i| fixed[i].is_none()) else {
        return;
    };
    let min_poly = minimal_poly_in_gpoly_quotient(gb, &staircase, v, n_vars, p, ops);
    let roots = min_poly.roots_fp_counted(ops);
    if roots.is_empty() {
        return;
    }

    let cfg = F4Config {
        max_degree: 64,
        parallel_la: false,
        budget: Some(Duration::from_secs(10)),
        ..F4Config::default()
    };
    for r in roots {
        let mut aug: Vec<GPoly> = gb.to_vec();
        let mut lin: GPoly = vec![(Mono32::var(v), 1)];
        if !r.is_multiple_of(p) {
            lin.push((Mono32::one(), (p - (r % p)) as u32));
        }
        aug.push(lin);
        let sub = f4_grevlex_core(&aug, n_vars, p, &cfg);
        *ops += sub.metrics.field_ops;
        if !sub.metrics.inconsistent && !sub.metrics.timed_out && !sub.metrics.capped {
            solve_recursive_gpoly_gb(&sub.basis, n_vars, p, sols, ops);
        }
    }
}

// ── Exact Buchberger S-Polynomial Criterion Gröbner-Basis Certifier ──

/// Report emitted by [`certify_groebner_basis`].
#[derive(Clone, Debug, Default)]
pub struct BuchbergerCertReport {
    pub buchberger_certified: bool,
    pub is_minimal_and_tail_reduced: bool,
    pub all_inputs_reduce_to_zero: bool,
    pub prune_mode: String,
    pub basis_size: usize,
    pub total_pairs: usize,
    pub pairs_coprime_skipped: usize,
    pub pairs_chain_skipped: usize,
    pub pairs_spoly_reduced: usize,
    pub spoly_nonzero_remainders: usize,
    pub cert_field_ops: u64,
    pub cert_ms: f64,
}

/// Pair-pruning discipline for [`certify_groebner_basis`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CertPruneMode {
    /// Uses `FirstCriterionOnly` when `|G| <= 600`, else exact Gebauer-Möller.
    AutoExact,
    /// Reduces 100% of non-coprime S-polynomials (Buchberger's First Criterion only; zero chain skips).
    FirstCriterionOnly,
    /// Exact Gebauer-Möller (First + Second/Chain Criterion).
    GebauerMoller,
}

struct IndexedGb<'a> {
    gb: &'a [GPoly],
    lms: Vec<Mono32>,
    buckets: Vec<Vec<(usize, u32, u32)>>,
    active_words: usize,
    fp: Barrett,
}

impl<'a> IndexedGb<'a> {
    fn new(gb: &'a [GPoly], n_vars: usize, p: u64) -> Self {
        let active_words = n_vars.div_ceil(4).max(1);
        let fp = Barrett::new(p);
        let lms: Vec<Mono32> = gb.iter().map(|g| g[0].0).collect();
        let mut buckets: Vec<Vec<(usize, u32, u32)>> = vec![Vec::new(); MAX_GREVLEX_VARS];
        for (i, lm) in lms.iter().enumerate() {
            if lm.supp != 0 {
                let anchor = 31 - (lm.supp.leading_zeros() as usize);
                buckets[anchor].push((i, lm.supp, lm.deg));
            }
        }
        for b in &mut buckets {
            b.sort_by_key(|x| (x.2, x.0));
        }
        Self {
            gb,
            lms,
            buckets,
            active_words,
            fp,
        }
    }

    #[inline(always)]
    fn find_divisor(&self, m: &Mono32) -> Option<usize> {
        if self.lms.len() == 1 && self.lms[0].deg == 0 {
            return Some(0);
        }
        let m_supp = m.supp;
        let m_deg = m.deg;
        let mut rem = m_supp;
        while rem != 0 {
            let v = 31 - (rem.leading_zeros() as usize);
            rem &= !(1u32 << v);
            for &(idx, g_supp, g_deg) in &self.buckets[v] {
                if g_deg > m_deg {
                    break;
                }
                if (g_supp & !m_supp) == 0 && self.lms[idx].divides(m, self.active_words) {
                    return Some(idx);
                }
            }
        }
        None
    }

    fn reduces_poly_to_zero(
        &self,
        poly: &GPoly,
        map: &mut FastMap<Mono32, u32>,
        heap: &mut BinaryHeap<Mono32>,
        ops: &mut u64,
    ) -> bool {
        if poly.is_empty() {
            return true;
        }
        if self.lms.len() == 1 && self.lms[0].deg == 0 {
            return true;
        }
        let p = self.fp.p as u32;
        map.clear();
        heap.clear();
        for &(m, c) in poly {
            let c = c % p;
            if c != 0 {
                map.insert(m, c);
                heap.push(m);
            }
        }
        self.drain_to_zero(map, heap, ops)
    }

    fn spoly_reduces_to_zero(
        &self,
        i: usize,
        j: usize,
        lcm: Mono32,
        map: &mut FastMap<Mono32, u32>,
        heap: &mut BinaryHeap<Mono32>,
        ops: &mut u64,
    ) -> bool {
        let p = self.fp.p as u32;
        let aw = self.active_words;
        let mi = lcm.div_exact(self.lms[i], aw);
        let mj = lcm.div_exact(self.lms[j], aw);
        let gi_tail = &self.gb[i][1..];
        let gj_tail = &self.gb[j][1..];
        if gi_tail.is_empty() && gj_tail.is_empty() {
            return true;
        }

        map.clear();
        heap.clear();
        for &(m, c) in gi_tail {
            let nm = m.mul(mi, aw);
            map.insert(nm, c);
            heap.push(nm);
        }
        for &(m, c) in gj_tail {
            let nm = m.mul(mj, aw);
            let neg_c = p - c;
            match map.get_mut(&nm) {
                Some(slot) => {
                    let s = *slot + neg_c;
                    *slot = if s >= p { s - p } else { s };
                }
                None => {
                    map.insert(nm, neg_c);
                    heap.push(nm);
                }
            }
        }
        self.drain_to_zero(map, heap, ops)
    }

    #[inline]
    fn drain_to_zero(
        &self,
        map: &mut FastMap<Mono32, u32>,
        heap: &mut BinaryHeap<Mono32>,
        ops: &mut u64,
    ) -> bool {
        let p = self.fp.p as u32;
        let aw = self.active_words;
        while let Some(lm) = heap.pop() {
            let Some(lc) = map.remove(&lm) else { continue };
            if lc == 0 {
                continue;
            }
            let Some(red_idx) = self.find_divisor(&lm) else {
                map.clear();
                heap.clear();
                return false;
            };
            let red = &self.gb[red_idx];
            if red.len() > 1 {
                let mult = lm.div_exact(self.lms[red_idx], aw);
                let neg = p - lc;
                for &(rm, rc) in &red[1..] {
                    let v = self.fp.mul(neg as u64, rc as u64) as u32;
                    if v != 0 {
                        *ops += 1;
                        let nm = rm.mul(mult, aw);
                        match map.get_mut(&nm) {
                            Some(slot) => {
                                let s = *slot + v;
                                *slot = if s >= p { s - p } else { s };
                            }
                            None => {
                                map.insert(nm, v);
                                heap.push(nm);
                            }
                        }
                    }
                }
            }
        }
        true
    }
}

/// Certifies that `gb` is the exact reduced Gröbner basis of `<input_eqs>` over `F_p` under
/// standard `grevlex` (checking minimal/tail-reducedness, `NF_G(f_k) == 0` for all inputs, and
/// `NF_G(S(g_i, g_j)) == 0` for every surviving S-polynomial).
pub fn certify_groebner_basis(
    input_eqs: &[MPoly],
    gb: &[GPoly],
    n_vars: usize,
    p: u64,
    mode: CertPruneMode,
) -> BuchbergerCertReport {
    let t0 = Instant::now();
    let aw = n_vars.div_ceil(4).max(1);
    let m_len = gb.len();
    let total_pairs = m_len.saturating_mul(m_len.saturating_sub(1)) / 2;

    if gb.is_empty() {
        let all_zero = input_eqs
            .iter()
            .all(|f| f.terms.values().all(|&c| c.is_multiple_of(p)));
        return BuchbergerCertReport {
            buchberger_certified: all_zero,
            is_minimal_and_tail_reduced: all_zero,
            all_inputs_reduce_to_zero: all_zero,
            prune_mode: "empty".into(),
            basis_size: 0,
            total_pairs: 0,
            pairs_coprime_skipped: 0,
            pairs_chain_skipped: 0,
            pairs_spoly_reduced: 0,
            spoly_nonzero_remainders: 0,
            cert_field_ops: 0,
            cert_ms: t0.elapsed().as_secs_f64() * 1e3,
        };
    }

    // Unit ideal `G == [1]`
    if gb.len() == 1 && gb[0].len() == 1 && gb[0][0].0.deg == 0 && gb[0][0].1 == 1 {
        return BuchbergerCertReport {
            buchberger_certified: true,
            is_minimal_and_tail_reduced: true,
            all_inputs_reduce_to_zero: true,
            prune_mode: "unit_ideal_1".into(),
            basis_size: 1,
            total_pairs: 0,
            pairs_coprime_skipped: 0,
            pairs_chain_skipped: 0,
            pairs_spoly_reduced: 0,
            spoly_nonzero_remainders: 0,
            cert_field_ops: 0,
            cert_ms: t0.elapsed().as_secs_f64() * 1e3,
        };
    }

    let mut is_reduced = true;
    'red_chk: for (i, gi) in gb.iter().enumerate() {
        if gi.is_empty() || gi[0].1 != 1 || gi[0].0.deg == 0 {
            is_reduced = false;
            break;
        }
        for w in gi.windows(2) {
            if w[0].0.cmp_grevlex(&w[1].0, aw) != Ordering::Greater || w[1].1 == 0 {
                is_reduced = false;
                break 'red_chk;
            }
        }
        for &(tm, _) in gi {
            for (j, gj) in gb.iter().enumerate() {
                if i != j && gj[0].0.divides(&tm, aw) {
                    is_reduced = false;
                    break 'red_chk;
                }
            }
        }
    }

    let idx_gb = IndexedGb::new(gb, n_vars, p);
    let mut map: FastMap<Mono32, u32> = FastMap::default();
    let mut heap: BinaryHeap<Mono32> = BinaryHeap::new();
    let mut total_ops = 0u64;

    let mut inputs_ok = true;
    for f in input_eqs {
        let gf = mpoly_to_gpoly(f, p, aw);
        if !idx_gb.reduces_poly_to_zero(&gf, &mut map, &mut heap, &mut total_ops) {
            inputs_ok = false;
            break;
        }
    }

    let use_first_only = match mode {
        CertPruneMode::FirstCriterionOnly => true,
        CertPruneMode::GebauerMoller => false,
        CertPruneMode::AutoExact => m_len <= 600,
    };

    let mut pairs_coprime = 0usize;
    let mut pairs_to_reduce: Vec<(usize, usize, Mono32)> = Vec::new();
    let prune_label: String;

    if use_first_only {
        prune_label = "buchberger_first_criterion_only".into();
        for i in 0..m_len {
            let lmi = idx_gb.lms[i];
            for j in (i + 1)..m_len {
                let lmj = idx_gb.lms[j];
                if (lmi.supp & lmj.supp) == 0 {
                    pairs_coprime += 1;
                } else {
                    pairs_to_reduce.push((i, j, lmi.lcm(&lmj, aw)));
                }
            }
        }
    } else {
        prune_label = "gebauer_moller_first_and_chain".into();
        for i in 0..m_len {
            let lmi = idx_gb.lms[i];
            for j in (i + 1)..m_len {
                if (lmi.supp & idx_gb.lms[j].supp) == 0 {
                    pairs_coprime += 1;
                }
            }
        }
        let mut gm_pairs = Vec::new();
        let mut refcnt = Vec::with_capacity(m_len);
        let mut alive = Vec::with_capacity(m_len);
        let mut div_buckets: Vec<Vec<(usize, u32, u32)>> = vec![Vec::new(); MAX_GREVLEX_VARS];
        let mut seq = 0u64;
        for k in 0..m_len {
            let h = idx_gb.lms[k];
            let new_p = gm_update_32(
                h,
                &idx_gb.lms[..k],
                &mut gm_pairs,
                &mut refcnt,
                &mut alive,
                k,
                aw,
                &mut div_buckets,
            );
            refcnt.push(0);
            alive.push(true);
            for (i, l) in new_p {
                refcnt[i] += 1;
                refcnt[k] += 1;
                gm_pairs.push(CritPair32 {
                    seq,
                    i,
                    j: k,
                    lcm: l,
                });
                seq += 1;
            }
        }
        for pr in gm_pairs {
            pairs_to_reduce.push((pr.i, pr.j, pr.lcm));
        }
    }

    let pairs_spoly_reduced = pairs_to_reduce.len();
    let non_coprime_total = total_pairs - pairs_coprime;
    let pairs_chain_skipped = non_coprime_total.saturating_sub(pairs_spoly_reduced);

    let mut spoly_nonzero = 0usize;
    for &(i, j, lcm) in &pairs_to_reduce {
        if !idx_gb.spoly_reduces_to_zero(i, j, lcm, &mut map, &mut heap, &mut total_ops) {
            spoly_nonzero += 1;
        }
    }

    let certified = is_reduced && inputs_ok && spoly_nonzero == 0;
    BuchbergerCertReport {
        buchberger_certified: certified,
        is_minimal_and_tail_reduced: is_reduced,
        all_inputs_reduce_to_zero: inputs_ok,
        prune_mode: prune_label,
        basis_size: m_len,
        total_pairs,
        pairs_coprime_skipped: pairs_coprime,
        pairs_chain_skipped,
        pairs_spoly_reduced,
        spoly_nonzero_remainders: spoly_nonzero,
        cert_field_ops: total_ops,
        cert_ms: t0.elapsed().as_secs_f64() * 1e3,
    }
}
