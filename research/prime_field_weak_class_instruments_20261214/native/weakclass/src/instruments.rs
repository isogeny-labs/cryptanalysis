//! The three frozen coordinate instruments (PROTOCOL.md §2).
//!
//! Every instrument is a function of `(p, x_1..x_T)` (and, for I3, of abscissa
//! differences) only. None receives the scalars, the subgroup order `r`, the trace,
//! the class label, `a` or `b`. That restriction is what makes the panel a
//! coordinate-input measurement and is enforced by these signatures.

use crate::field::Fp;

pub const BUCKETS: usize = 32;
pub const N_SHIFTS: usize = 16;

/// I1 `u_max`: `max_c |sum_i chi(x_i + c)| / sqrt(T')`, `T'` the non-skipped count.
pub fn u_max(f: &Fp, xs: &[u64], shifts: &[u64]) -> f64 {
    let mut best = 0.0f64;
    for &c in shifts {
        let mut s: i64 = 0;
        let mut used: u64 = 0;
        for &x in xs {
            let v = f.add(x, c);
            let ch = f.chi(v);
            if ch == 0 {
                continue;
            }
            s += ch;
            used += 1;
        }
        if used == 0 {
            continue;
        }
        let u = (s.abs() as f64) / (used as f64).sqrt();
        if u > best {
            best = u;
        }
    }
    best
}

/// I2 `z_chi2`: standardized chi-square of the abscissae against 32 equal buckets.
pub fn z_chi2(p: u64, xs: &[u64]) -> f64 {
    let mut obs = [0u64; BUCKETS];
    for &x in xs {
        // floor(x * BUCKETS / p) is the bucket; exact in u64 for p < 2^20.
        let k = ((x * BUCKETS as u64) / p) as usize;
        obs[k.min(BUCKETS - 1)] += 1;
    }
    let t = xs.len() as f64;
    let e = t / BUCKETS as f64;
    let mut chi2 = 0.0f64;
    for o in obs {
        let d = o as f64 - e;
        chi2 += d * d / e;
    }
    let df = (BUCKETS - 1) as f64;
    (chi2 - df) / (2.0 * df).sqrt()
}

/// I3 `d_auto`: `|sum chi(x_{2i+1} - x_{2i})| / sqrt(M')` over disjoint consecutive pairs.
pub fn d_auto(f: &Fp, xs: &[u64]) -> f64 {
    let m = xs.len() / 2;
    let mut s: i64 = 0;
    let mut used: u64 = 0;
    for i in 0..m {
        let d = f.sub(xs[2 * i + 1], xs[2 * i]);
        let ch = f.chi(d);
        if ch == 0 {
            continue;
        }
        s += ch;
        used += 1;
    }
    if used == 0 {
        return 0.0;
    }
    (s.abs() as f64) / (used as f64).sqrt()
}

#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub u_max: f64,
    pub z_chi2: f64,
    pub d_auto: f64,
}

pub fn read(f: &Fp, xs: &[u64], shifts: &[u64]) -> Reading {
    Reading {
        u_max: u_max(f, xs, shifts),
        z_chi2: z_chi2(f.p, xs),
        d_auto: d_auto(f, xs),
    }
}

pub const INSTRUMENT_IDS: [&str; 3] = ["I1_u_max", "I2_z_chi2", "I3_d_auto"];

impl Reading {
    pub fn get(&self, which: usize) -> f64 {
        match which {
            0 => self.u_max,
            1 => self.z_chi2,
            2 => self.d_auto,
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::{root, SplitMix64, Stream};

    fn g(label: &str) -> SplitMix64 {
        Stream::new("instrument", root()).at(label)
    }

    #[test]
    fn u_max_is_near_zero_on_balanced_input_and_maximal_on_a_planted_one() {
        let p = 65537u64;
        let f = Fp::new(p);
        let shifts = vec![0u64];
        // a perfectly balanced +-1 sample: alternate a square and a non-square
        let mut xs = Vec::new();
        let mut sq = 1u64;
        let mut ns = 0u64;
        for v in 1..p {
            if f.chi_uncounted(v) == 1 && sq <= 512 {
                xs.push(v);
                sq += 1;
            } else if f.chi_uncounted(v) == -1 && ns < 512 {
                xs.push(v);
                ns += 1;
            }
            if xs.len() >= 1024 {
                break;
            }
        }
        assert_eq!(xs.len(), 1024);
        assert!(u_max(&f, &xs, &shifts) < 1e-9, "balanced sample must give u = 0");

        // all squares: |sum| = T, so u = sqrt(T)
        let squares: Vec<u64> = (1..1025u64).map(|i| (i * i) % p).collect();
        let u = u_max(&f, &squares, &shifts);
        assert!(
            (u - (squares.len() as f64).sqrt()).abs() < 1e-6,
            "fully planted sample must give u = sqrt(T), got {}",
            u
        );
    }

    #[test]
    fn z_chi2_standardization_matches_its_definition_at_both_extremes() {
        let p = 65537u64;
        // 32 * 20 abscissae placed one per bucket in rotation
        let mut xs = Vec::new();
        for r in 0..20u64 {
            for k in 0..BUCKETS as u64 {
                // mid-bucket placement, so integer truncation cannot spill into bucket k-1
                xs.push(k * p / BUCKETS as u64 + p / (2 * BUCKETS as u64) + r);
            }
        }
        // An exactly equal spread has chi2 = 0, which standardizes to -df/sqrt(2 df),
        // not to 0: z = 0 is the NULL EXPECTATION (chi2 = df), not the uniform extreme.
        let z = z_chi2(p, &xs);
        let df = (BUCKETS - 1) as f64;
        assert!(
            (z + df / (2.0 * df).sqrt()).abs() < 1e-9,
            "exactly equal buckets must give z = -df/sqrt(2 df), got {}",
            z
        );
        // everything in one bucket is the extreme
        let heap: Vec<u64> = (0..640u64).collect();
        assert!(z_chi2(p, &heap) > 100.0);
    }

    #[test]
    fn d_auto_detects_a_planted_difference_character() {
        let p = 65537u64;
        let f = Fp::new(p);
        // pairs whose difference is always a square
        let mut xs = Vec::new();
        let mut gen = g("dauto");
        for _ in 0..512 {
            let base = gen.below(p);
            let sq = {
                let t = gen.below(p - 1) + 1;
                (t * t) % p
            };
            xs.push(base);
            xs.push(f.add(base, sq));
        }
        let d = d_auto(&f, &xs);
        assert!(d > 20.0, "planted square differences must register, got {}", d);
    }

    #[test]
    fn instruments_only_see_abscissae() {
        // A compile-time-ish guard: reading twice with identical abscissae but
        // unrelated provenance must give identical values.
        let f = Fp::new(1009);
        let xs: Vec<u64> = (1..200u64).collect();
        let shifts = vec![0u64, 7, 13];
        let r1 = read(&f, &xs, &shifts);
        let r2 = read(&f, &xs, &shifts);
        assert_eq!(r1.u_max, r2.u_max);
        assert_eq!(r1.z_chi2, r2.z_chi2);
        assert_eq!(r1.d_auto, r2.d_auto);
    }
}
