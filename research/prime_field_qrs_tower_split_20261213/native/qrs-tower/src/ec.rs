//! Short-Weierstrass curve arithmetic, curve selection, Kummer/Dickson factor bases, ground truth.
use crate::arith::*;
use std::collections::{BTreeMap, BTreeSet};

pub type Pt = Option<(u64, u64)>;

#[derive(Clone, Copy, Debug)]
pub struct Curve {
    pub p: u64,
    pub a: u64,
    pub b: u64,
}

impl Curve {
    pub fn rhs(&self, x: u64) -> u64 {
        (mulmod(mulmod(x, x, self.p), x, self.p) + mulmod(self.a, x, self.p) + self.b) % self.p
    }
    pub fn neg(&self, q: Pt) -> Pt {
        q.map(|(x, y)| (x, (self.p - y) % self.p))
    }
    pub fn add(&self, q1: Pt, q2: Pt) -> Pt {
        let p = self.p;
        let (a, b) = match (q1, q2) {
            (None, q) | (q, None) => return q,
            (Some(a), Some(b)) => (a, b),
        };
        let lam = if a.0 == b.0 {
            if (a.1 + b.1) % p == 0 {
                return None;
            }
            mulmod((3 * mulmod(a.0, a.0, p) + self.a) % p, invmod(2 * a.1 % p, p), p)
        } else {
            mulmod((b.1 + p - a.1) % p, invmod((b.0 + p - a.0) % p, p), p)
        };
        let x3 = (mulmod(lam, lam, p) + 2 * p - a.0 - b.0) % p;
        let y3 = (mulmod(lam, (a.0 + p - x3) % p, p) + p - a.1) % p;
        Some((x3, y3))
    }
    pub fn mul(&self, mut k: u64, q: Pt) -> Pt {
        let (mut r, mut s) = (None, q);
        while k > 0 {
            if k & 1 == 1 {
                r = self.add(r, s);
            }
            s = self.add(s, s);
            k >>= 1;
        }
        r
    }
    pub fn on_curve(&self, q: Pt) -> bool {
        match q {
            None => true,
            Some((x, y)) => mulmod(y, y, self.p) == self.rhs(x),
        }
    }
    /// Group order by character sum over a table of squares (toy sizes only).
    pub fn order(&self) -> u64 {
        let p = self.p as usize;
        let mut sq = vec![0u8; p];
        for y in 0..p as u64 {
            sq[mulmod(y, y, self.p) as usize] += 1;
        }
        1 + (0..self.p).map(|x| sq[self.rhs(x) as usize] as u64).sum::<u64>()
    }
    pub fn j_is_special(&self) -> bool {
        let p = self.p;
        let a3 = mulmod(mulmod(self.a, self.a, p), self.a, p);
        let den = (4 * a3 + 27 * mulmod(self.b, self.b, p)) % p;
        if den == 0 {
            return true;
        }
        let j = mulmod(1728 * 4 * a3 % p, invmod(den, p), p);
        j == 0 || j == 1728
    }
}

/// Frozen rule: smallest b in 1..=499 with j not in {0,1728}, prime group order, order != p.
pub fn find_curve(p: u64, a: u64) -> Option<(Curve, u64)> {
    for b in 1..500 {
        let c = Curve { p, a, b };
        if c.j_is_special() {
            continue;
        }
        let n = c.order();
        if n != p && is_prime(n) {
            return Some((c, n));
        }
    }
    None
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Kummer,
    Dickson,
}
impl Kind {
    pub fn name(&self) -> &'static str {
        match self {
            Kind::Kummer => "kummer",
            Kind::Dickson => "dickson",
        }
    }
    pub fn parse(s: &str) -> Kind {
        match s {
            "kummer" => Kind::Kummer,
            "dickson" => Kind::Dickson,
            _ => panic!("kind must be kummer|dickson"),
        }
    }
    /// 0 for Kummer, 2 for Dickson: gamma^2 = c + delta, M_{t} = M_{t-1}^2 - delta.
    pub fn delta(&self) -> u64 {
        if *self == Kind::Dickson {
            2
        } else {
            0
        }
    }
}

/// One factor base: `c_top`, all 2^t abscissae in F_p, and the curve points among them (one y per x; both signs are implicit).
#[derive(Clone, Debug)]
pub struct Base {
    pub kind: Kind,
    pub t: u32,
    pub c_top: u64,
    pub xs: Vec<u64>,
    pub pts: Vec<(u64, u64)>,
}

pub fn m_t(kind: Kind, x: u64, t: u32, p: u64) -> u64 {
    let mut v = x % p;
    for _ in 0..t {
        v = (mulmod(v, v, p) + p - kind.delta()) % p;
    }
    v
}

fn curve_pts(c: &Curve, xs: &[u64]) -> Vec<(u64, u64)> {
    xs.iter().filter_map(|&x| sqrt_mod(c.rhs(x), c.p).filter(|&y| y != 0).map(|y| (x, y))).collect()
}

/// All admissible bases of the kind at depth t, ranked by (on-curve points desc, tie-break asc).
pub fn bases(c: &Curve, kind: Kind, t: u32) -> Vec<Base> {
    let p = c.p;
    let bsz = 1u64 << t;
    let mut out: Vec<(Base, u64)> = vec![];
    match kind {
        Kind::Kummer => {
            if (p - 1) % bsz != 0 {
                return vec![];
            }
            let g = primitive_root(p);
            let zeta = powmod(g, (p - 1) / bsz, p);
            let mut seen = BTreeSet::new();
            for shift in 1..500u64.min(p) {
                let c_top = powmod(shift, bsz, p);
                if !seen.insert(c_top) {
                    continue;
                }
                let mut xs: Vec<u64> = (0..bsz).map(|k| mulmod(shift, powmod(zeta, k, p), p)).collect();
                xs.sort();
                xs.dedup();
                if xs.len() as u64 != bsz {
                    continue;
                }
                let pts = curve_pts(c, &xs);
                out.push((Base { kind, t, c_top, xs, pts }, shift));
            }
        }
        Kind::Dickson => {
            let mut buckets: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
            for x in 0..p {
                buckets.entry(m_t(kind, x, t, p)).or_default().push(x);
            }
            for (c_top, xs) in buckets {
                if xs.len() as u64 == bsz {
                    let pts = curve_pts(c, &xs);
                    out.push((Base { kind, t, c_top, xs, pts }, c_top));
                }
            }
        }
    }
    out.sort_by(|a, b| b.0.pts.len().cmp(&a.0.pts.len()).then(a.1.cmp(&b.1)));
    out.into_iter().map(|x| x.0).collect()
}

/// Ground truth: every point sum of m distinct-abscissa factor-base points with arbitrary signs, with multiplicity of decompositions.
pub fn ground_truth(c: &Curve, base: &Base, m: usize) -> BTreeMap<(u64, u64), u32> {
    let mut out = BTreeMap::new();
    let n = base.pts.len();
    if n < m {
        return out;
    }
    let mut idx: Vec<usize> = (0..m).collect();
    loop {
        for signs in 0u32..(1 << m) {
            let mut acc: Pt = None;
            for (k, &i) in idx.iter().enumerate() {
                let q = Some(base.pts[i]);
                let q = if signs >> k & 1 == 1 { c.neg(q) } else { q };
                acc = c.add(acc, q);
            }
            if let Some(r) = acc {
                *out.entry(r).or_insert(0) += 1;
            }
        }
        // next combination
        let mut i = m;
        loop {
            if i == 0 {
                return out;
            }
            i -= 1;
            if idx[i] != i + n - m {
                break;
            }
            if i == 0 {
                return out;
            }
        }
        idx[i] += 1;
        for j in i + 1..m {
            idx[j] = idx[j - 1] + 1;
        }
    }
}

/// The 2^L preimage targets of c_top under the last L squarings, in a fixed order (+s, -s expanded depth-first).
pub fn split_targets(kind: Kind, c_top: u64, levels: u32, p: u64) -> Option<Vec<u64>> {
    let mut cur = vec![c_top];
    for _ in 0..levels {
        let mut nxt = vec![];
        for tau in cur {
            let s = sqrt_mod((tau + kind.delta()) % p, p)?;
            if s == 0 {
                return None;
            }
            nxt.push(s);
            nxt.push(p - s);
        }
        cur = nxt;
    }
    Some(cur)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frozen_curves_reproduce() {
        let (c, n) = find_curve(12289, 3).unwrap();
        assert_eq!((c.b, n), (9, 12143));
        let (c, n) = find_curve(8191, 3).unwrap();
        assert_eq!((c.b, n), (2, 8219));
    }
    #[test]
    fn group_order_kills_generator() {
        let (c, n) = find_curve(12289, 3).unwrap();
        let g = (0..12289).find_map(|x| sqrt_mod(c.rhs(x), 12289).filter(|&y| y != 0).map(|y| (x, y))).unwrap();
        assert!(c.mul(n, Some(g)).is_none());
        assert!(c.mul(n - 1, Some(g)) == c.neg(Some(g)));
    }
    #[test]
    fn bases_have_full_preimage_sets() {
        let (c, _) = find_curve(12289, 3).unwrap();
        for b in bases(&c, Kind::Kummer, 3) {
            assert_eq!(b.xs.len(), 8);
            assert!(b.xs.iter().all(|&x| m_t(Kind::Kummer, x, 3, 12289) == b.c_top));
        }
        let (c, _) = find_curve(8191, 3).unwrap();
        let bs = bases(&c, Kind::Dickson, 3);
        assert!(!bs.is_empty());
        for b in bs {
            assert!(b.xs.iter().all(|&x| m_t(Kind::Dickson, x, 3, 8191) == b.c_top));
        }
    }
    #[test]
    fn split_targets_square_back() {
        let (c, _) = find_curve(12289, 3).unwrap();
        let b = &bases(&c, Kind::Kummer, 4)[0];
        let tg = split_targets(Kind::Kummer, b.c_top, 2, 12289).unwrap();
        assert_eq!(tg.len(), 4);
        for x in &b.xs {
            assert!(tg.contains(&m_t(Kind::Kummer, *x, 2, 12289)));
        }
    }
    #[test]
    fn sha256_vectors() {
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }
}
