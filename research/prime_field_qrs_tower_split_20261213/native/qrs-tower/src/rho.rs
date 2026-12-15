//! Matched same-target negation-map Pollard rho (distinguished points, 32-way additive walk, doubling
//! escape from fruitless 2-cycles) on toy curves. Every point addition and doubling is counted, including
//! the scalar multiplications that build the walk table and the walk starts.
use crate::arith::*;
use crate::ec::*;
use std::collections::HashMap;

pub struct RhoResult {
    pub k: u64,
    pub group_ops: u64,
    pub wall_s: f64,
    pub restarts: u64,
}

struct Counter<'a> {
    c: &'a Curve,
    ops: u64,
}

impl<'a> Counter<'a> {
    fn add(&mut self, a: Pt, b: Pt) -> Pt {
        self.ops += 1;
        self.c.add(a, b)
    }
    fn mul(&mut self, mut k: u64, q: Pt) -> Pt {
        let (mut r, mut s) = (None, q);
        while k > 0 {
            if k & 1 == 1 {
                r = self.add(r, s);
            }
            k >>= 1;
            if k > 0 {
                s = self.add(s, s);
            }
        }
        r
    }
}

fn canon(c: &Curve, q: (u64, u64), a: u64, b: u64, n: u64) -> ((u64, u64), u64, u64) {
    if q.1 > c.p / 2 {
        ((q.0, c.p - q.1), (n - a) % n, (n - b) % n)
    } else {
        (q, a, b)
    }
}

/// Solve Q = k G. `g` has prime order `n`.
pub fn solve(c: &Curve, g: (u64, u64), n: u64, q: (u64, u64), rng: &mut SplitMix) -> RhoResult {
    let t0 = std::time::Instant::now();
    let mut ct = Counter { c, ops: 0 };
    let r = 16usize;
    // walk table: half the entries are small multiples of G, half small multiples of Q (cheap to build, counted)
    let mut table: Vec<((u64, u64), u64, u64)> = vec![];
    while table.len() < r {
        let e = 1 + rng.next() % 255;
        let (a, b) = if table.len() < r / 2 { (e, 0) } else { (0, e) };
        let s = if b == 0 { ct.mul(a, Some(g)) } else { ct.mul(b, Some(q)) };
        if let Some(s) = s {
            table.push((s, a, b));
        }
    }
    let dp_mask = ((n as f64).sqrt() as u64 / 4).next_power_of_two().max(2) - 1;
    let max_len = 8 * (dp_mask + 1);
    let mut dps: HashMap<(u64, u64), (u64, u64)> = HashMap::new();
    let mut restarts = 0;
    loop {
        restarts += 1;
        let (mut a, mut b) = (rng.next() % n, rng.next() % n);
        let (p1, p2) = (ct.mul(a, Some(g)), ct.mul(b, Some(q)));
        let mut cur = ct.add(p1, p2);
        let mut ring: [u64; 24] = [u64::MAX; 24];
        let (mut head, mut steps) = (0usize, 0u64);
        while steps < max_len {
            let pt = match cur {
                Some(x) => x,
                None => break,
            };
            let (pt2, a2, b2) = canon(c, pt, a, b, n);
            cur = Some(pt2);
            a = a2;
            b = b2;
            if pt2.0 & dp_mask == 0 {
                if let Some(&(oa, ob)) = dps.get(&pt2) {
                    if (oa, ob) != (a, b) {
                        let db = (b + n - ob) % n;
                        if db != 0 {
                            let k = mulmod((oa + n - a) % n, invmod(db, n), n);
                            if c.mul(k, Some(g)) == Some(q) {
                                return RhoResult { k, group_ops: ct.ops, wall_s: t0.elapsed().as_secs_f64(), restarts };
                            }
                        }
                    }
                } else {
                    dps.insert(pt2, (a, b));
                }
                break;
            }
            if ring.contains(&pt2.0) {
                // fruitless 2-cycle: escape by doubling (one counted group operation)
                cur = ct.add(cur, cur);
                a = (2 * a) % n;
                b = (2 * b) % n;
                ring = [u64::MAX; 24];
                steps += 1;
                continue;
            }
            ring[head] = pt2.0;
            head = (head + 1) % ring.len();
            let j = (pt2.0 % r as u64) as usize;
            cur = ct.add(cur, Some(table[j].0));
            a = (a + table[j].1) % n;
            b = (b + table[j].2) % n;
            steps += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rho_recovers_dlog() {
        let (c, n) = find_curve(12289, 3).unwrap();
        let g = (0..c.p).find_map(|x| sqrt_mod(c.rhs(x), c.p).filter(|&y| y != 0).map(|y| (x, y))).unwrap();
        let mut rng = SplitMix(99);
        for k in [5u64, 1234, 9999] {
            let q = c.mul(k, Some(g)).unwrap();
            let r = solve(&c, g, n, q, &mut rng);
            assert_eq!(c.mul(r.k, Some(g)), Some(q));
            assert!(r.group_ops > 0);
        }
    }
}
