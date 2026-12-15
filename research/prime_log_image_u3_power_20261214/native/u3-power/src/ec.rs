//! Toy short-Weierstrass curves y^2 = x^3 + a x + b over F_p (p < 2^16) with a complete log table of the prime-order subgroup.
use std::collections::HashMap;

pub fn modpow(mut b: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1u64;
    b %= m;
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % m;
        }
        b = b * b % m;
        e >>= 1;
    }
    r
}
pub fn modinv(a: u64, p: u64) -> u64 {
    modpow(a, p - 2, p)
}
pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}
pub fn sqrt_mod(a: u64, p: u64) -> Option<u64> {
    let a = a % p;
    if a == 0 {
        return Some(0);
    }
    if modpow(a, (p - 1) / 2, p) != 1 {
        return None;
    }
    if p % 4 == 3 {
        return Some(modpow(a, (p + 1) / 4, p));
    }
    let (mut q, mut s) = (p - 1, 0u32);
    while q % 2 == 0 {
        q /= 2;
        s += 1;
    }
    let mut z = 2u64;
    while modpow(z, (p - 1) / 2, p) != p - 1 {
        z += 1;
    }
    let (mut m, mut c, mut t, mut r) = (s, modpow(z, q, p), modpow(a, q, p), modpow(a, (q + 1) / 2, p));
    while t != 1 {
        let mut i = 1u32;
        let mut tmp = t * t % p;
        while tmp != 1 {
            tmp = tmp * tmp % p;
            i += 1;
        }
        let b = modpow(c, 1u64 << (m - i - 1), p);
        m = i;
        c = b * b % p;
        t = t * c % p;
        r = r * b % p;
    }
    Some(r)
}
/// A generator of F_p^*.
pub fn primitive_root(p: u64) -> u64 {
    let mut fac = vec![];
    let mut t = p - 1;
    let mut f = 2;
    while f * f <= t {
        if t % f == 0 {
            fac.push(f);
            while t % f == 0 {
                t /= f;
            }
        }
        f += 1;
    }
    if t > 1 {
        fac.push(t);
    }
    (2..p).find(|&g| fac.iter().all(|&q| modpow(g, (p - 1) / q, p) != 1)).unwrap()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pt {
    Inf,
    Aff(u64, u64),
}

pub fn add(p1: Pt, p2: Pt, a: u64, p: u64) -> Pt {
    match (p1, p2) {
        (Pt::Inf, q) | (q, Pt::Inf) => q,
        (Pt::Aff(x1, y1), Pt::Aff(x2, y2)) => {
            let lam = if x1 == x2 {
                if (y1 + y2) % p == 0 {
                    return Pt::Inf;
                }
                (3 * x1 % p * x1 + a) % p * modinv(2 * y1 % p, p) % p
            } else {
                (y2 + p - y1) % p * modinv((x2 + p - x1) % p, p) % p
            };
            let x3 = (lam * lam % p + 2 * p - x1 - x2) % p;
            let y3 = (lam * ((x1 + p - x3) % p) % p + p - y1) % p;
            Pt::Aff(x3, y3)
        }
    }
}
pub fn mul(k: u64, pt: Pt, a: u64, p: u64) -> Pt {
    let (mut r, mut q, mut k) = (Pt::Inf, pt, k);
    while k > 0 {
        if k & 1 == 1 {
            r = add(r, q, a, p);
        }
        q = add(q, q, a, p);
        k >>= 1;
    }
    r
}

pub fn rhs(x: u64, a: u64, b: u64, p: u64) -> u64 {
    (x * x % p * x + a * x + b) % p
}
/// #E(F_p) by Euler's criterion.
pub fn count_points(a: u64, b: u64, p: u64) -> u64 {
    let mut cnt = 1u64;
    for x in 0..p {
        let r = rhs(x, a, b, p);
        if r == 0 {
            cnt += 1;
        } else if modpow(r, (p - 1) / 2, p) == 1 {
            cnt += 2;
        }
    }
    cnt
}
/// j-invariant as an element of F_p; None when singular.
pub fn j_inv(a: u64, b: u64, p: u64) -> Option<u64> {
    let a3 = 4 * a % p * a % p * a % p;
    let den = (a3 + 27 * b % p * b) % p;
    if den == 0 {
        return None;
    }
    Some(1728 * a3 % p * modinv(den, p) % p)
}

pub struct Curve {
    pub p: u64,
    pub a: u64,
    pub b: u64,
    pub total: u64,
    pub cofactor: u64,
    /// prime order of the subgroup <G>
    pub n: u64,
    pub g: (u64, u64),
    logs: HashMap<u32, u32>,
}

impl Curve {
    /// `total = h * n` with n prime; G = [h] P0 for the first point P0 with y != 0 for which [h]P0 != O.
    pub fn new(p: u64, a: u64, b: u64, cofactor: u64) -> Option<Curve> {
        let total = count_points(a, b, p);
        if total % cofactor != 0 {
            return None;
        }
        let n = total / cofactor;
        if !is_prime(n) || n == p {
            return None;
        }
        let mut gpt = Pt::Inf;
        for x in 0..p {
            if let Some(y) = sqrt_mod(rhs(x, a, b, p), p) {
                if y == 0 {
                    continue;
                }
                let g = mul(cofactor, Pt::Aff(x, y.min(p - y)), a, p);
                if g != Pt::Inf {
                    gpt = g;
                    break;
                }
            }
        }
        let g = match gpt {
            Pt::Aff(x, y) => (x, y),
            Pt::Inf => return None,
        };
        let mut logs = HashMap::with_capacity(n as usize);
        let mut cur = Pt::Inf;
        for k in 0..n as u32 {
            if let Pt::Aff(x, y) = cur {
                logs.insert((x * p + y) as u32, k);
            }
            cur = add(cur, gpt, a, p);
        }
        assert_eq!(cur, Pt::Inf, "G does not have order n");
        Some(Curve { p, a, b, total, cofactor, n, g, logs })
    }
    pub fn log(&self, x: u64, y: u64) -> Option<usize> {
        self.logs.get(&((x * self.p + y) as u32)).map(|&k| k as usize)
    }
    pub fn f(&self, x: u64) -> u64 {
        rhs(x, self.a, self.b, self.p)
    }
    /// Both signs of (x, y) as logs, if the point lies in the subgroup.
    pub fn signed_logs(&self, x: u64, y: u64) -> Option<[usize; 2]> {
        let k = self.log(x, y)?;
        Some([k, self.n as usize - k])
    }
}
