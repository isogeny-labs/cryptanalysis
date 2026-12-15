//! Matched same-target negation-map Pollard rho, the protocol's reference arm (§5).
//! It runs in this binary, on the same curve, the same generator and the same
//! counters as the instruments, so the two costs are directly comparable.

use crate::curve::{Curve, Pt};
use crate::field::Counters;
use crate::rng::SplitMix64;

#[derive(Clone, Debug)]
pub struct RhoReceipt {
    pub recovered: Option<u64>,
    pub verified: bool,
    pub steps: u64,
    pub restarts: u64,
    pub fruitless_escapes: u64,
    pub cost: Counters,
}

/// Canonical representative of `{P, -P}`: the one with the smaller ordinate.
fn canonical(c: &Curve, p: &Pt) -> (Pt, bool) {
    match p {
        Pt::Inf => (Pt::Inf, false),
        Pt::Aff(x, y) => {
            let ny = c.f.neg(*y);
            if *y <= ny {
                (Pt::Aff(*x, *y), false)
            } else {
                (Pt::Aff(*x, ny), true)
            }
        }
    }
}

/// Solve `[d] G = Q` for `d mod r` with an `r`-adic negation-map rho walk.
/// `d` is never read by the walk; it is only used by the caller's verification.
#[allow(clippy::too_many_arguments)]
pub fn solve(
    c: &Curve,
    g: &Pt,
    q: &Pt,
    r: u64,
    rng: &mut SplitMix64,
    partitions: usize,
    max_steps: u64,
) -> RhoReceipt {
    let before = c.f.counters();
    // Frozen additive partition: each branch adds [u_j] G + [v_j] Q.
    let mut us = Vec::with_capacity(partitions);
    let mut vs = Vec::with_capacity(partitions);
    let mut adds = Vec::with_capacity(partitions);
    for _ in 0..partitions {
        let u = rng.below(r - 1) + 1;
        let v = rng.below(r - 1) + 1;
        us.push(u);
        vs.push(v);
        adds.push(c.add(&c.mul(u, g), &c.mul(v, q)));
    }

    let mut steps = 0u64;
    let mut restarts = 0u64;
    let mut escapes = 0u64;
    let mut trail: std::collections::HashMap<Pt, (u64, u64)> = std::collections::HashMap::new();

    'outer: for _attempt in 0..64 {
        trail.clear();
        let mut a = rng.below(r - 1) + 1;
        let mut b = rng.below(r - 1) + 1;
        let mut w = c.add(&c.mul(a, g), &c.mul(b, q));
        let (mut wc, flipped) = canonical(c, &w);
        if flipped {
            a = (r - a % r) % r;
            b = (r - b % r) % r;
        }
        let mut prev = wc;
        for _ in 0..max_steps {
            steps += 1;
            if let Some(&(a2, b2)) = trail.get(&wc) {
                // collision: (a - a2) + (b - b2) d = 0 mod r
                let da = (a + r - a2 % r) % r;
                let db = (b + r - b2 % r) % r;
                if db.is_multiple_of(r) {
                    restarts += 1;
                    continue 'outer;
                }
                // r is prime: invert db mod r by Fermat
                let inv = mod_pow(db, r - 2, r);
                let d = mul_mod(r - da % r, inv, r) % r;
                let verified = c.mul(d, g) == *q;
                return RhoReceipt {
                    recovered: Some(d),
                    verified,
                    steps,
                    restarts,
                    fruitless_escapes: escapes,
                    cost: c.f.counters().minus(before),
                };
            }
            trail.insert(wc, (a % r, b % r));

            let j = match wc {
                Pt::Inf => 0usize,
                Pt::Aff(x, _) => (x % partitions as u64) as usize,
            };
            w = c.add(&wc, &adds[j]);
            a = (a + us[j]) % r;
            b = (b + vs[j]) % r;
            let (nc, fl) = canonical(c, &w);
            if fl {
                a = (r - a) % r;
                b = (r - b) % r;
            }
            // 2-cycle (fruitless cycle) escape: the negation map can send the walk
            // straight back where it came from.
            if nc == prev {
                escapes += 1;
                let j2 = (j + 1) % partitions;
                w = c.add(&nc, &adds[j2]);
                a = (a + us[j2]) % r;
                b = (b + vs[j2]) % r;
                let (nc2, fl2) = canonical(c, &w);
                if fl2 {
                    a = (r - a) % r;
                    b = (r - b) % r;
                }
                prev = nc;
                wc = nc2;
            } else {
                prev = wc;
                wc = nc;
            }
            if wc == Pt::Inf {
                restarts += 1;
                continue 'outer;
            }
        }
        restarts += 1;
    }

    RhoReceipt {
        recovered: None,
        verified: false,
        steps,
        restarts,
        fruitless_escapes: escapes,
        cost: c.f.counters().minus(before),
    }
}

fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}

fn mod_pow(mut a: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1u64;
    a %= m;
    while e > 0 {
        if e & 1 == 1 {
            r = mul_mod(r, a, m);
        }
        a = mul_mod(a, a, m);
        e >>= 1;
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curve::Curve;
    use crate::field::{largest_prime_factor, Fp};
    use crate::rng::{root, Stream};

    #[test]
    fn rho_recovers_a_held_out_scalar_and_verifies_it() {
        let s = Stream::new("rho", root());
        let f = Fp::new(2003);
        let c = Curve::new(&f, 3, 7);
        let n = c.order(&mut s.at("order")).expect("order");
        let r = largest_prime_factor(n);
        assert!(r > 100, "need a usable prime subgroup, got r={}", r);
        let g = c
            .point_of_order(n, r, &mut s.at("gen"), 128)
            .expect("generator");
        for k in [3u64, 17, r - 2] {
            let q = c.mul(k, &g);
            let rec = solve(&c, &g, &q, r, &mut s.at(&format!("walk|{}", k)), 16, 200_000);
            assert_eq!(rec.recovered, Some(k % r), "rho must recover the scalar");
            assert!(rec.verified, "rho must verify [d]G = Q");
            assert!(rec.cost.group_ops > 0, "rho must charge group operations");
        }
    }
}
