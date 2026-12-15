//! Factor-base families, each returned as a sorted negation-closed list of logs in 1..N-1.
use crate::ec::*;
use crate::sha256::child_seed;
use std::collections::{BTreeSet, HashMap};

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    pub fn from_label(root: &str, label: &str) -> Rng {
        Rng(child_seed(root, label))
    }
}

pub fn finish(mut v: Vec<usize>) -> Vec<usize> {
    v.sort_unstable();
    v.dedup();
    v
}

/// Uniform negation-closed subset of {1..N-1} of exact even size.
pub fn random_neg_closed(n: usize, size: usize, rng: &mut Rng) -> Vec<usize> {
    let half = (n - 1) / 2;
    let pairs = size / 2;
    let mut pool: Vec<usize> = (1..=half).collect();
    for i in 0..pairs {
        let j = i + (rng.next() as usize) % (half - i);
        pool.swap(i, j);
    }
    let mut out = Vec::with_capacity(size);
    for &k in &pool[..pairs] {
        out.push(k);
        out.push(n - k);
    }
    finish(out)
}

pub fn planted_quad_bohr(n: usize, size: usize) -> Vec<usize> {
    let half = (n - 1) / 2;
    let mut scored: Vec<(usize, usize)> = (1..=half).map(|k| (17 * ((k * k) % n) % n, k)).collect();
    scored.sort_unstable();
    let mut out = vec![];
    for &(_, k) in &scored[..size / 2] {
        out.push(k);
        out.push(n - k);
    }
    finish(out)
}

pub fn x_interval(c: &Curve, size: usize) -> Vec<usize> {
    let mut out = vec![];
    for x in 0..c.p {
        if let Some(y) = sqrt_mod(c.f(x), c.p) {
            if y != 0 {
                if let Some(l) = c.signed_logs(x, y.min(c.p - y)) {
                    out.extend_from_slice(&l);
                    if out.len() >= size {
                        break;
                    }
                }
            }
        }
    }
    finish(out)
}

pub fn points_to_logs(c: &Curve, xs: &[u64]) -> Vec<usize> {
    let mut out = vec![];
    for &x in xs {
        if let Some(y) = sqrt_mod(c.f(x), c.p) {
            if y != 0 {
                if let Some(l) = c.signed_logs(x, y.min(c.p - y)) {
                    out.extend_from_slice(&l);
                }
            }
        }
    }
    finish(out)
}

/// Kummer coset base: x in s*mu_d, s in 1..200 chosen to maximise on-curve points.
pub fn kummer(c: &Curve, d: u64) -> Vec<usize> {
    let p = c.p;
    assert!((p - 1) % d == 0);
    let zeta = modpow(primitive_root(p), (p - 1) / d, p);
    let mut best = vec![];
    for s in 1..200u64 {
        let mut xs = BTreeSet::new();
        let mut x = s % p;
        for _ in 0..d {
            xs.insert(x);
            x = x * zeta % p;
        }
        let cur = points_to_logs(c, &xs.into_iter().collect::<Vec<_>>());
        if cur.len() > best.len() {
            best = cur;
        }
    }
    best
}

/// Dickson T_2 base: x with D_{2^t}(x) = c_top (iterate x -> x^2 - 2), c_top with exactly 2^t preimages and most on-curve points.
pub fn dickson(c: &Curve, t: u32) -> Vec<usize> {
    let p = c.p;
    let mut buckets: HashMap<u64, Vec<u64>> = HashMap::new();
    for x in 0..p {
        let mut v = x;
        for _ in 0..t {
            v = (v * v + p - 2) % p;
        }
        buckets.entry(v).or_default().push(x);
    }
    let mut keys: Vec<u64> = buckets.keys().copied().collect();
    keys.sort_unstable();
    let mut best = vec![];
    for k in keys {
        if buckets[&k].len() != 1usize << t {
            continue;
        }
        let cur = points_to_logs(c, &buckets[&k]);
        if cur.len() > best.len() {
            best = cur;
        }
    }
    best
}

fn eval_h(x: u64, xs: &[u64], dd: &[u64], deg: usize, p: u64) -> u64 {
    let mut q = dd[deg - 1];
    for i in (0..deg - 1).rev() {
        q = (q * ((x + p - xs[i]) % p) + dd[i]) % p;
    }
    (modpow(x, deg as u64, p) + q) % p
}

/// Split-graph base: monic degree-`deg` h through `deg` chosen curve points (Newton interpolation); accepted when
/// h^2 - f has exactly `deg` distinct roots (h != 0 there). Returns (logs, accepted_exactly, draws).
pub fn split_graph(c: &Curve, rng: &mut Rng, deg: usize, max_draws: usize) -> (Vec<usize>, bool, usize) {
    let p = c.p;
    let good: Vec<u64> = (0..p).filter(|&x| matches!(sqrt_mod(c.f(x), p), Some(y) if y != 0)).collect();
    let mut best: Option<(usize, Vec<usize>)> = None;
    for draw in 1..=max_draws {
        let mut xs: Vec<u64> = vec![];
        while xs.len() < deg {
            let x = good[(rng.next() as usize) % good.len()];
            if !xs.contains(&x) {
                xs.push(x);
            }
        }
        let ys: Vec<u64> = xs
            .iter()
            .map(|&x| {
                let y = sqrt_mod(c.f(x), p).unwrap();
                if rng.next() & 1 == 1 { y } else { p - y }
            })
            .collect();
        let mut dd: Vec<u64> = (0..deg).map(|i| (ys[i] + p - modpow(xs[i], deg as u64, p)) % p).collect();
        for j in 1..deg {
            for i in (j..deg).rev() {
                let num = (dd[i] + p - dd[i - 1]) % p;
                let den = (xs[i] + p - xs[i - j]) % p;
                dd[i] = num * modinv(den, p) % p;
            }
        }
        let mut logs = vec![];
        let mut nroots = 0usize;
        for x in 0..p {
            let h = eval_h(x, &xs, &dd, deg, p);
            if h != 0 && h * h % p == c.f(x) {
                nroots += 1;
                if let Some(l) = c.signed_logs(x, h.min(p - h)) {
                    logs.extend_from_slice(&l);
                }
            }
        }
        let logs = finish(logs);
        if nroots == deg && logs.len() == 2 * deg {
            return (logs, true, draw);
        }
        if best.as_ref().map_or(true, |b| nroots < b.0) && nroots >= deg {
            best = Some((nroots, logs));
        }
    }
    (best.map(|b| b.1).unwrap_or_default(), false, max_draws)
}

/// CM endomorphism of the control curve: j=0 -> (x,y) -> (beta x, y), beta^3 = 1; j=1728 -> (x,y) -> (-x, i y), i^2 = -1.
#[derive(Clone, Copy, Debug)]
pub enum Endo {
    J0 { beta: u64 },
    J1728 { i: u64 },
}
impl Endo {
    pub fn for_j0(p: u64) -> Endo {
        Endo::J0 { beta: (2..p).find(|&x| modpow(x, 3, p) == 1).expect("p = 1 mod 3") }
    }
    pub fn for_j1728(p: u64) -> Endo {
        Endo::J1728 { i: (2..p).find(|&x| x * x % p == p - 1).expect("p = 1 mod 4") }
    }
    pub fn apply(&self, x: u64, y: u64, p: u64) -> (u64, u64) {
        match *self {
            Endo::J0 { beta } => (beta * x % p, y),
            Endo::J1728 { i } => ((p - x) % p, i * y % p),
        }
    }
    /// eigenvalue lambda in Z/N with phi(G) = lambda G
    pub fn lambda(&self, c: &Curve) -> usize {
        let (x, y) = self.apply(c.g.0, c.g.1, c.p);
        c.log(x, y).expect("endomorphism preserves the subgroup")
    }
}

/// CM-orbit-closed base: whole orbits (both signs) in increasing x until >= min_size logs.
pub fn cm_orbit(c: &Curve, e: Endo, min_size: usize) -> Vec<usize> {
    let p = c.p;
    let mut set: BTreeSet<usize> = BTreeSet::new();
    for x in 1..p {
        if set.len() >= min_size {
            break;
        }
        let y = match sqrt_mod(c.f(x), p) {
            Some(y) if y != 0 => y,
            _ => continue,
        };
        if c.log(x, y).is_none() {
            continue;
        }
        let mut pts = vec![(x, y), (x, p - y)];
        let mut cur = (x, y);
        for _ in 0..5 {
            cur = e.apply(cur.0, cur.1, p);
            pts.push(cur);
            pts.push((cur.0, (p - cur.1) % p));
        }
        for (px, py) in pts {
            set.insert(c.log(px, py).expect("orbit leaves the subgroup"));
        }
    }
    set.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn null_sets_are_negation_closed_and_sized() {
        let mut r = Rng(1);
        let a = random_neg_closed(1999, 40, &mut r);
        assert_eq!(a.len(), 40);
        assert!(a.iter().all(|&k| a.contains(&(1999 - k)) && k != 0));
    }
    #[test]
    fn sha_seed_is_stable() {
        assert_eq!(child_seed("r", "a"), child_seed("r", "a"));
        assert_ne!(child_seed("r", "a"), child_seed("r", "b"));
    }
}
