//! Fixture construction: public synthetic toy instances derived from the frozen
//! seed root.
//!
//! Everything here runs outside every measured interval and outside the charged
//! counters, as the repository's measurement rule requires ("generating a target
//! from a known scalar is fixture construction"). The curve order is counted
//! exactly, by summing the quadratic character of `x^3 + a x + b` over the whole
//! field against a precomputed residue bitset, so no order-counting heuristic
//! enters any instance.

use crate::curve::Curve;
use crate::field::{is_prime, pow_uncharged};
use crate::prng::SplitMix64;

/// A frozen instance: the curve, its generator, the held target and the
/// evaluator-custody scalar behind it.
#[derive(Clone, Debug)]
pub struct Instance {
    /// Label, e.g. `p16`.
    pub label: String,
    /// The curve, with `r = #E(F_p)` prime.
    pub curve: Curve,
    /// The single target point `Q = [d] G`.
    pub q: (u64, u64),
    /// `d`. Evaluator custody: the solver path never reads this field; it is
    /// used only to build `Q` and to check the recovered answer.
    pub d: u64,
    /// `j`-invariant of the curve, for the ordinary / non-special guard.
    pub j: u64,
}

/// A bitset of quadratic residues mod `p` (index `v` set iff `v` is a nonzero
/// square). Built once per modulus and reused across coefficient trials.
pub struct ResidueTable {
    p: u64,
    bits: Vec<u64>,
}

impl ResidueTable {
    /// Build the table; `O(p)` multiplications, uncharged.
    pub fn new(p: u64) -> Self {
        let mut bits = vec![0u64; (p as usize / 64) + 1];
        let mut t = 1u64;
        while t <= (p - 1) / 2 {
            let v = (t as u128 * t as u128 % p as u128) as u64;
            bits[v as usize / 64] |= 1 << (v % 64);
            t += 1;
        }
        Self { p, bits }
    }

    /// Is `v` a nonzero square mod `p`?
    #[inline]
    pub fn is_square(&self, v: u64) -> bool {
        debug_assert!(v < self.p);
        self.bits[v as usize / 64] >> (v % 64) & 1 == 1
    }

    /// `#E(F_p)` for `y^2 = x^3 + a x + b`, exactly.
    pub fn curve_order(&self, a: u64, b: u64) -> u64 {
        let p = self.p;
        let pm = p as u128;
        let mut count = p + 1;
        let mut delta: i64 = 0;
        let mut x = 0u64;
        while x < p {
            let x1 = x as u128;
            let v = ((x1 * x1 % pm) * x1 % pm + a as u128 * x1 % pm + b as u128) % pm;
            let v = v as u64;
            if v != 0 {
                if self.is_square(v) {
                    delta += 1;
                } else {
                    delta -= 1;
                }
            }
            x += 1;
        }
        count = (count as i64 + delta) as u64;
        count
    }
}

/// The smallest prime `>= from`.
pub fn next_prime(from: u64) -> u64 {
    let mut n = if from.is_multiple_of(2) { from + 1 } else { from };
    while !is_prime(n) {
        n += 2;
    }
    n
}

/// `j`-invariant `1728 * 4a^3 / (4a^3 + 27b^2)` mod `p`, uncharged.
pub fn j_invariant(p: u64, a: u64, b: u64) -> Option<u64> {
    let pm = p as u128;
    let a3 = (a as u128 * a as u128 % pm) * a as u128 % pm;
    let four_a3 = 4 * a3 % pm;
    let b2 = b as u128 * b as u128 % pm;
    let disc = (four_a3 + 27 * b2) % pm;
    if disc == 0 {
        return None; // singular
    }
    let inv = pow_uncharged(disc as u64, p - 2, p) as u128;
    Some(((1728u128 * four_a3 % pm) * inv % pm) as u64)
}

/// Deterministically derive one instance for a target bit size.
///
/// The derivation is fixed by `SEEDS.json`: `p` is the first prime at or above
/// `2^bits` (so the modulus is a function of `bits` alone), and `(a, b)` is the
/// first pair in the `curve` stream's order that is nonsingular, has
/// `j != 0, 1728`, and has prime `#E(F_p)`. `G` is the point at the first
/// abscissa in the stream's order that lifts. `d` comes from the `targets`
/// stream.
pub fn derive_instance(bits: u32, root: &[u8]) -> Instance {
    let label = format!("p{bits}");
    let p = next_prime(1u64 << bits);
    let table = ResidueTable::new(p);
    let mut curve_rng = SplitMix64::new(SplitMix64::cell_seed("curve", root, &label, 0));
    let (a, b, r, j) = loop {
        let a = curve_rng.in_range_nonzero(p);
        let b = curve_rng.in_range_nonzero(p);
        let j = match j_invariant(p, a, b) {
            Some(j) => j,
            None => continue,
        };
        if j == 0 || j == 1728 % p {
            continue;
        }
        let order = table.curve_order(a, b);
        if is_prime(order) {
            break (a, b, order, j);
        }
    };
    let mut g_rng = SplitMix64::new(SplitMix64::cell_seed("factor_base", root, &label, 0));
    let mut probe = Curve {
        p,
        a,
        b,
        r,
        g: (0, 0),
    };
    let g = loop {
        let x = g_rng.below(p);
        if let Some((y, _)) = probe.lift_x_uncharged(x) {
            if !(x == 0 && y == 0 && probe.rhs_uncharged(0) == 0) {
                break (x, y);
            }
        }
    };
    probe.g = g;
    assert!(probe.on_curve(probe.gen()), "derived generator is off the curve");
    assert_eq!(
        probe.mul(r, probe.gen()),
        None,
        "the derived generator does not have order r"
    );
    let mut t_rng = SplitMix64::new(SplitMix64::cell_seed("targets", root, &label, 0));
    let d = t_rng.in_range_nonzero(r);
    let q = probe
        .mul(d, probe.gen())
        .expect("[d]G is not the identity for 0 < d < r");
    assert!(probe.on_curve(Some(q)), "derived target is off the curve");
    Instance {
        label,
        curve: probe,
        q,
        d,
        j,
    }
}

/// Derive the lead's frozen L9 instance for a target bit size.
///
/// The lead's frozen protocol fixes the family: ordinary non-special
/// prime-order `y^2 = x^3 + 3 x + b`, the smallest `b >= 1` whose curve has
/// prime order `r != p`, at `p` in {65537, 262147, a prime near 2^20}. With
/// `a = 3` the `j`-invariant is `1728 * 108 / (108 + 27 b^2)`, which is `0`
/// for no `b` and `1728` only at `b = 0`, so every accepted `b >= 1` is
/// automatically ordinary and non-special. Nothing here is seeded: the
/// instance is a deterministic function of `bits` alone, which is stronger
/// than a seeded search and is why the curve stream of `SEEDS.json` does not
/// enter it.
///
/// `p` for the 20-bit rung: the lead names "1047297 or the nearest prime
/// giving a prime-order curve near 2^20". 1047297 is not prime
/// (`3 * 349099`), so the rule used is the smallest prime `p >= 2^20` for
/// which some `b >= 1` gives prime order.
pub fn derive_l9_instance(bits: u32, root: &[u8]) -> Instance {
    let label = format!("p{bits}");
    let mut p = match bits {
        16 => 65_537,
        18 => 262_147,
        _ => next_prime(1u64 << bits),
    };
    let (a, b, r, j) = loop {
        assert!(is_prime(p), "p must be prime");
        let table = ResidueTable::new(p);
        let mut found = None;
        for b in 1..p {
            let Some(j) = j_invariant(p, 3 % p, b) else {
                continue;
            };
            if j == 0 || j == 1728 % p {
                continue;
            }
            let order = table.curve_order(3 % p, b);
            if order != p && is_prime(order) {
                found = Some((3 % p, b, order, j));
                break;
            }
        }
        if let Some(v) = found {
            break v;
        }
        // No admissible b at this p: step to the next prime. Recorded in the
        // report if it ever fires.
        p = next_prime(p + 1);
    };
    let mut probe = Curve {
        p,
        a,
        b,
        r,
        g: (0, 0),
    };
    // The generator is the point at the smallest abscissa that lifts and is
    // not 2-torsion; deterministic, so the instance needs no seed.
    let g = (0..p)
        .find_map(|x| {
            probe.lift_x_uncharged(x).and_then(|(y, _)| {
                if y == 0 {
                    None
                } else {
                    Some((x, y))
                }
            })
        })
        .expect("a curve of prime order has a point with nonzero ordinate");
    probe.g = g;
    assert!(probe.on_curve(probe.gen()));
    assert_eq!(probe.mul(r, probe.gen()), None, "G does not have order r");
    // The target scalar stays in evaluator custody: derived from the frozen
    // `targets` stream, used only to build Q and to check a recovered answer.
    let mut t_rng = SplitMix64::new(SplitMix64::cell_seed("targets", root, &label, 0));
    let d = t_rng.in_range_nonzero(r);
    let q = probe.mul(d, probe.gen()).expect("[d]G is not the identity");
    assert!(probe.on_curve(Some(q)));
    Instance {
        label,
        curve: probe,
        q,
        d,
        j,
    }
}

/// The lead's frozen factor-base width: `round((r/2)^(1/3))` abscissae.
pub fn l9_base_width(r: u64) -> u64 {
    let v = (r as f64 / 2.0).cbrt();
    let w = (v + 0.5).floor() as u64;
    w.max(4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn residue_table_agrees_with_euler() {
        for p in [97u64, 101, 1009] {
            let t = ResidueTable::new(p);
            for v in 1..p {
                let euler = pow_uncharged(v, (p - 1) / 2, p) == 1;
                assert_eq!(t.is_square(v), euler, "p = {p}, v = {v}");
            }
        }
    }

    #[test]
    fn curve_order_matches_brute_force_point_count() {
        for p in [97u64, 101, 1009] {
            let t = ResidueTable::new(p);
            for (a, b) in [(2u64, 3u64), (1, 1), (5, 7)] {
                if j_invariant(p, a, b).is_none() {
                    continue;
                }
                let mut brute = 1u64; // the point at infinity
                let c = Curve {
                    p,
                    a,
                    b,
                    r: 1,
                    g: (0, 0),
                };
                for x in 0..p {
                    let v = c.rhs_uncharged(x);
                    if v == 0 {
                        brute += 1;
                    } else if t.is_square(v) {
                        brute += 2;
                    }
                }
                assert_eq!(t.curve_order(a, b), brute, "p={p} a={a} b={b}");
            }
        }
        // The textbook y^2 = x^3 + 2x + 3 over F_97 has exactly 100 points.
        assert_eq!(ResidueTable::new(97).curve_order(2, 3), 100);
    }

    #[test]
    fn l9_instances_match_the_frozen_family() {
        let root = [3u8; 32];
        for bits in [16u32, 18] {
            let inst = derive_l9_instance(bits, &root);
            let c = &inst.curve;
            assert_eq!(c.a, 3, "the frozen family is y^2 = x^3 + 3x + b");
            assert!(c.b >= 1);
            assert!(is_prime(c.p));
            assert!(is_prime(c.r));
            assert_ne!(c.r, c.p, "anomalous curve must be rejected");
            assert_ne!(inst.j, 0);
            assert_ne!(inst.j, 1728 % c.p);
            assert_eq!(c.mul(c.r, c.gen()), None);
            assert_eq!(c.mul(inst.d, c.gen()), Some(inst.q));
            // b really is the smallest admissible one.
            let table = ResidueTable::new(c.p);
            for b in 1..c.b {
                let order = table.curve_order(3, b);
                let admissible = j_invariant(c.p, 3, b)
                    .is_some_and(|j| j != 0 && j != 1728 % c.p)
                    && order != c.p
                    && is_prime(order);
                assert!(!admissible, "a smaller b = {b} was admissible at p = {}", c.p);
            }
            // Determinism: no seed enters the curve.
            let again = derive_l9_instance(bits, &[200u8; 32]);
            assert_eq!(again.curve.p, c.p);
            assert_eq!(again.curve.b, c.b);
            assert_eq!(again.curve.g, c.g);
        }
    }

    #[test]
    fn l9_base_width_is_the_frozen_cube_root() {
        assert_eq!(l9_base_width(2), 4);
        assert_eq!(l9_base_width(65_963), (65_963f64 / 2.0).cbrt().round() as u64);
        assert_eq!(l9_base_width(1_048_387), 81);
    }

    #[test]
    fn derived_instance_is_consistent() {
        let root = [3u8; 32];
        let inst = derive_instance(12, &root);
        let c = &inst.curve;
        assert!(is_prime(c.p));
        assert!(is_prime(c.r));
        assert_ne!(inst.j, 0);
        assert_ne!(inst.j, 1728 % c.p);
        assert!(c.on_curve(c.gen()));
        assert!(c.on_curve(Some(inst.q)));
        // r is the group order: [r]G is the identity, and Q = [d]G.
        assert_eq!(c.mul(c.r, c.gen()), None);
        assert_eq!(c.mul(inst.d, c.gen()), Some(inst.q));
        // Determinism.
        let again = derive_instance(12, &root);
        assert_eq!(again.curve, inst.curve);
        assert_eq!(again.q, inst.q);
        assert_eq!(again.d, inst.d);
    }
}
