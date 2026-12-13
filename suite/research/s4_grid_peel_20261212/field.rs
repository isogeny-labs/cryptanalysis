use std::collections::BTreeMap;
type Exp = [u32; 3];
type Point = [u64; 3];
type Poly = Vec<(Vec<u32>, u64)>;
type P = BTreeMap<Exp, u64>;
fn degree(e: &[u32]) -> u32 {
    e.iter().sum()
}
mod gb {
    use std::cell::Cell;
    thread_local! { static COUNTERS:Cell<[u64;3]>=const{Cell::new([0;3])}; }
    fn charge(i: usize) {
        COUNTERS.with(|c| {
            let mut v = c.get();
            v[i] += 1;
            c.set(v)
        });
    }
    pub fn read() -> [u64; 3] {
        COUNTERS.with(|c| c.replace([0; 3]))
    }
    // The prime kernels express negation by passing p-c to addmod or
    // multiplying by p-1. For extensions use composite tags > 2q so the
    // signed inputs occupy a disjoint range. Outputs are always canonical.
    pub const fn tag(q: u64) -> u64 {
        match q {
            16 => 64,
            27 => 81,
            _ => q,
        }
    }
    pub const fn size(p: u64) -> u64 {
        match p {
            64 => 16,
            81 => 27,
            _ => p,
        }
    }
    pub const fn integer(k: u64, p: u64) -> u64 {
        k % match p {
            64 => 2,
            81 => 3,
            _ => p,
        }
    }
    struct Tables {
        sum: [[u8; 27]; 27],
        product: [[u8; 27]; 27],
        minus: [u8; 27],
    }
    const fn tables(prime: usize, k: usize, q: usize) -> Tables {
        let mut t = Tables {
            sum: [[0; 27]; 27],
            product: [[0; 27]; 27],
            minus: [0; 27],
        };
        let mut x = 0;
        while x < q {
            let mut y = 0;
            while y < q {
                let mut c = [0usize; 7];
                let mut i = 0;
                let mut s = 0;
                let mut v = 1;
                while i < k {
                    let a = x / v % prime;
                    s += v * ((a + y / v) % prime);
                    let mut j = 0;
                    let mut b = y;
                    while j < k {
                        c[i + j] += a * (b % prime);
                        b /= prime;
                        j += 1;
                    }
                    i += 1;
                    v *= prime;
                }
                // X^4 = X+1 in F16. X^3 = X-1 in F27.
                i = 2 * k - 1;
                while i > k {
                    i -= 1;
                    c[i - k] += (prime - 1) * c[i];
                    c[i - k + 1] += c[i];
                }
                let mut z = 0;
                while i > 0 {
                    i -= 1;
                    z = z * prime + c[i] % prime;
                }
                t.sum[x][y] = s as u8;
                t.product[x][y] = z as u8;
                if s == 0 {
                    t.minus[x] = y as u8;
                }
                y += 1;
            }
            x += 1;
        }
        t
    }
    static F16: Tables = tables(2, 4, 16);
    static F27: Tables = tables(3, 3, 27);
    fn ext(a: u64, b: u64, p: u64, product: bool) -> u64 {
        let t = if p == 64 { &F16 } else { &F27 };
        let label = |e: u64| {
            if e < size(p) {
                e as usize
            } else {
                assert!(e <= p && p - e < size(p));
                t.minus[(p - e) as usize] as usize
            }
        };
        (if product {
            t.product[label(a)][label(b)]
        } else {
            t.sum[label(a)][label(b)]
        }) as u64
    }
    pub fn sum(a: u64, b: u64, p: u64) -> u64 {
        if p == 64 || p == 81 {
            ext(a, b, p, false)
        } else {
            (a + b) % p
        }
    }
    pub fn product(a: u64, b: u64, p: u64) -> u64 {
        if p == 64 || p == 81 {
            ext(a, b, p, true)
        } else {
            a * b % p
        }
    }
    pub fn addmod(a: u64, b: u64, p: u64) -> u64 {
        charge(0);
        sum(a, b, p)
    }
    pub fn mulmod(a: u64, b: u64, p: u64) -> u64 {
        charge(1);
        product(a, b, p)
    }
    pub fn invmod(a: u64, p: u64) -> u64 {
        assert_ne!(a, 0);
        charge(2);
        let mut z = 1;
        let mut v = a;
        let mut n = size(p) - 2;
        while n != 0 {
            if n & 1 == 1 {
                z = mulmod(z, v, p);
            }
            n >>= 1;
            if n != 0 {
                v = mulmod(v, v, p);
            }
        }
        z
    }
}
use gb::{addmod, mulmod};
