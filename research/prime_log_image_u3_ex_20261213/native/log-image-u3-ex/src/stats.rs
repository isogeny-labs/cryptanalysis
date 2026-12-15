//! Exact Gowers U^2 / U^3 on Z/N (FFT), additive and multiplicative energy.
use std::f64::consts::PI;

pub struct Fft {
    pub m: usize,
    rev: Vec<u32>,
    tc: Vec<f64>,
    ts: Vec<f64>,
    pub butterflies: u64,
}

impl Fft {
    pub fn new(m: usize) -> Self {
        assert!(m.is_power_of_two() && m >= 2);
        let bits = m.trailing_zeros();
        let rev = (0..m as u32).map(|i| i.reverse_bits() >> (32 - bits)).collect();
        let tc = (0..m / 2).map(|k| (2.0 * PI * k as f64 / m as f64).cos()).collect();
        let ts = (0..m / 2).map(|k| (2.0 * PI * k as f64 / m as f64).sin()).collect();
        Fft { m, rev, tc, ts, butterflies: 0 }
    }
    pub fn transform(&mut self, re: &mut [f64], im: &mut [f64], inverse: bool) {
        let m = self.m;
        for i in 0..m {
            let j = self.rev[i] as usize;
            if i < j {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let sgn = if inverse { -1.0 } else { 1.0 };
        let mut len = 2;
        while len <= m {
            let half = len / 2;
            let step = m / len;
            for s in (0..m).step_by(len) {
                for k in 0..half {
                    let wr = self.tc[k * step];
                    let wi = sgn * self.ts[k * step];
                    let (a, b) = (s + k, s + k + half);
                    let tr = re[b] * wr - im[b] * wi;
                    let ti = re[b] * wi + im[b] * wr;
                    re[b] = re[a] - tr;
                    im[b] = im[a] - ti;
                    re[a] += tr;
                    im[a] += ti;
                }
            }
            len <<= 1;
        }
        self.butterflies += (m as u64 / 2) * m.trailing_zeros() as u64;
        if inverse {
            let inv = 1.0 / m as f64;
            for i in 0..m {
                re[i] *= inv;
                im[i] *= inv;
            }
        }
    }
}

pub struct Gowers {
    pub n: usize,
    fft: Fft,
    re: Vec<f64>,
    im: Vec<f64>,
    wr: Vec<f64>,
    wi: Vec<f64>,
}

impl Gowers {
    pub fn new(n: usize) -> Self {
        let m = (2 * n).next_power_of_two().max(2);
        Gowers { n, fft: Fft::new(m), re: vec![0.0; m], im: vec![0.0; m], wr: vec![0.0; m], wi: vec![0.0; m] }
    }
    pub fn butterflies(&self) -> u64 {
        self.fft.butterflies
    }
    /// Raw sums `sum_s (cyclic g_i*g_i)(s)^2` for two real signals g1, g2 of length n with one complex FFT pair.
    fn pair(&mut self, g1: &[f64], g2: &[f64]) -> (f64, f64) {
        let (n, m) = (self.n, self.fft.m);
        self.re[..n].copy_from_slice(g1);
        self.im[..n].copy_from_slice(g2);
        for i in n..m {
            self.re[i] = 0.0;
            self.im[i] = 0.0;
        }
        self.fft.transform(&mut self.re, &mut self.im, false);
        for k in 0..m {
            let j = (m - k) % m;
            let (ar, ai) = ((self.re[k] + self.re[j]) * 0.5, (self.im[k] - self.im[j]) * 0.5);
            let (br, bi) = ((self.im[k] + self.im[j]) * 0.5, -(self.re[k] - self.re[j]) * 0.5);
            let (s1r, s1i) = (ar * ar - ai * ai, 2.0 * ar * ai);
            let (s2r, s2i) = (br * br - bi * bi, 2.0 * br * bi);
            self.wr[k] = s1r - s2i;
            self.wi[k] = s1i + s2r;
        }
        self.fft.transform(&mut self.wr, &mut self.wi, true);
        let (mut t1, mut t2) = (0.0f64, 0.0f64);
        for s in 0..n {
            let c1 = self.wr[s] + self.wr[s + n];
            let c2 = self.wi[s] + self.wi[s + n];
            t1 += c1 * c1;
            t2 += c2 * c2;
        }
        (t1, t2)
    }

    fn indicator(&self, a: &[usize]) -> Vec<f64> {
        let alpha = a.len() as f64 / self.n as f64;
        let mut f = vec![-alpha; self.n];
        for &x in a {
            f[x] += 1.0;
        }
        f
    }

    /// `||1_A - alpha||_{U^2}^4`
    pub fn u2(&mut self, a: &[usize]) -> f64 {
        let f = self.indicator(a);
        let zero = vec![0.0; self.n];
        let (t, _) = self.pair(&f, &zero);
        t / (self.n as f64).powi(3)
    }

    /// `(U^2^4, U^3^8)` of `1_A - alpha`.
    pub fn u2_u3(&mut self, a: &[usize]) -> (f64, f64) {
        let n = self.n;
        let f = self.indicator(a);
        let zero = vec![0.0; n];
        let nf = n as f64;
        let (t, _) = self.pair(&f, &zero);
        let u2 = t / nf.powi(3);
        // U^3^8 = N^-4 sum_h raw(Delta_h f); raw(Delta_h)=raw(Delta_{-h}); h=0 has weight 1.
        let half = (n - 1) / 2;
        let mut hs: Vec<usize> = (0..=half).collect();
        let weight = |h: usize| if h == 0 { 1.0 } else { 2.0 };
        let mut acc = 0.0;
        let mut g1 = vec![0.0; n];
        let mut g2 = vec![0.0; n];
        while !hs.is_empty() {
            let h1 = hs.remove(0);
            let h2 = if hs.is_empty() { None } else { Some(hs.remove(0)) };
            for x in 0..n {
                g1[x] = f[x] * f[(x + h1) % n];
            }
            match h2 {
                Some(h2) => {
                    for x in 0..n {
                        g2[x] = f[x] * f[(x + h2) % n];
                    }
                }
                None => g2.iter_mut().for_each(|v| *v = 0.0),
            }
            let (r1, r2) = self.pair(&g1, &g2);
            acc += weight(h1) * r1;
            if let Some(h2) = h2 {
                acc += weight(h2) * r2;
            }
        }
        (u2, acc / nf.powi(4))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Energies {
    pub e_add: u64,
    pub e_mul: u64,
    pub sumset: usize,
    pub prodset: usize,
    pub pair_ops: u64,
}

/// Exact `E^+` over Z/N and `E^x` over F_N^* (N prime, A excludes 0), plus sumset/product-set sizes.
pub fn energies(a: &[usize], n: usize) -> Energies {
    let mut add = vec![0u32; n];
    let mut mul = vec![0u32; n];
    for &x in a {
        for &y in a {
            let s = if x + y < n { x + y } else { x + y - n };
            add[s] += 1;
            if x != 0 && y != 0 {
                mul[((x as u64 * y as u64) % n as u64) as usize] += 1;
            }
        }
    }
    let f = |v: &Vec<u32>| (v.iter().filter(|&&c| c > 0).count(), v.iter().map(|&c| c as u64 * c as u64).sum::<u64>());
    let (sumset, e_add) = f(&add);
    let (prodset, e_mul) = f(&mul);
    Energies { e_add, e_mul, sumset, prodset, pair_ops: 2 * (a.len() as u64).pow(2) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brute_u3(a: &[usize], n: usize) -> f64 {
        let alpha = a.len() as f64 / n as f64;
        let mut f = vec![-alpha; n];
        for &x in a {
            f[x] += 1.0;
        }
        let mut s = 0.0;
        for x in 0..n {
            for h1 in 0..n {
                for h2 in 0..n {
                    for h3 in 0..n {
                        s += f[x] * f[(x + h1) % n] * f[(x + h2) % n] * f[(x + h3) % n] * f[(x + h1 + h2) % n]
                            * f[(x + h1 + h3) % n] * f[(x + h2 + h3) % n] * f[(x + h1 + h2 + h3) % n];
                    }
                }
            }
        }
        s / (n as f64).powi(4)
    }
    fn brute_u2(a: &[usize], n: usize) -> f64 {
        let alpha = a.len() as f64 / n as f64;
        let mut f = vec![-alpha; n];
        for &x in a {
            f[x] += 1.0;
        }
        let mut s = 0.0;
        for x in 0..n {
            for h1 in 0..n {
                for h2 in 0..n {
                    s += f[x] * f[(x + h1) % n] * f[(x + h2) % n] * f[(x + h1 + h2) % n];
                }
            }
        }
        s / (n as f64).powi(3)
    }

    #[test]
    fn u2_u3_match_brute_force_n31() {
        let n = 31;
        for a in [vec![1usize, 4, 9, 22, 27, 30], vec![1, 30, 2, 29, 5, 26, 7, 24], vec![3, 4, 5, 6, 7]] {
            let mut g = Gowers::new(n);
            let (u2, u3) = g.u2_u3(&a);
            assert!((u3 - brute_u3(&a, n)).abs() < 1e-11, "u3 {} vs {}", u3, brute_u3(&a, n));
            assert!((u2 - brute_u2(&a, n)).abs() < 1e-11);
            assert!((g.u2(&a) - u2).abs() < 1e-15);
        }
    }

    #[test]
    fn dilation_invariance_and_energy_bounds() {
        let n = 101usize;
        let a: Vec<usize> = vec![1, 100, 5, 96, 17, 84, 33, 68, 40, 61];
        let mut g = Gowers::new(n);
        let (u2, u3) = g.u2_u3(&a);
        let e = energies(&a, n);
        for c in [2usize, 7, 50] {
            let b: Vec<usize> = a.iter().map(|&x| x * c % n).collect();
            let (v2, v3) = g.u2_u3(&b);
            assert!((u2 - v2).abs() < 1e-13 * u2.abs().max(1e-12) + 1e-15, "u2 dilation");
            assert!((u3 - v3).abs() < 1e-12 * u3.abs().max(1e-12) + 1e-15, "u3 dilation");
            let f = energies(&b, n);
            assert_eq!((e.e_add, e.e_mul, e.sumset, e.prodset), (f.e_add, f.e_mul, f.sumset, f.prodset));
        }
        let k = a.len() as u64;
        assert!(e.e_add * n as u64 >= k.pow(4));
        assert!(e.e_mul * (n as u64 - 1) >= k.pow(4));
        assert!(e.e_add >= k * k && e.e_mul >= k * k && e.e_add <= k.pow(3) && e.e_mul <= k.pow(3));
    }

    #[test]
    fn energy_of_subgroup_coset() {
        // N=31: mu_5 = {1,2,4,8,16}: A.A = A, so E^x = |A|^3
        let a = vec![1usize, 2, 4, 8, 16];
        let e = energies(&a, 31);
        assert_eq!(e.prodset, 5);
        assert_eq!(e.e_mul, 125);
    }
}
