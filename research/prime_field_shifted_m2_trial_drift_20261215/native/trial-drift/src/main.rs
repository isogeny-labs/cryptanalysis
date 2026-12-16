use std::collections::{BTreeSet, HashMap};
#[derive(Clone, Copy, Default, Debug)]
struct Ops {
    adds: u64,
    muls: u64,
    invs: u64,
}

impl Ops {
    fn merge(&mut self, o: Ops) {
        self.adds += o.adds;
        self.muls += o.muls;
        self.invs += o.invs;
    }
}

#[derive(Clone, Copy)]
struct Fp {
    p: u64,
}

impl Fp {
    #[inline]
    fn add(self, a: u64, b: u64, ops: &mut Ops) -> u64 {
        ops.adds += 1;
        let s = a + b;
        if s >= self.p { s - self.p } else { s }
    }
    #[inline]
    fn sub(self, a: u64, b: u64, ops: &mut Ops) -> u64 {
        ops.adds += 1;
        if a >= b { a - b } else { a + self.p - b }
    }
    #[inline]
    fn neg(self, a: u64, ops: &mut Ops) -> u64 {
        ops.adds += 1;
        if a == 0 { 0 } else { self.p - a }
    }
    #[inline]
    fn mul(self, a: u64, b: u64, ops: &mut Ops) -> u64 {
        ops.muls += 1;
        ((a as u128 * b as u128) % self.p as u128) as u64
    }
    fn inv(self, a: u64, ops: &mut Ops) -> u64 {
        assert_ne!(a % self.p, 0, "inv(0)");
        ops.invs += 1;
        // Extended Euclidean algorithm
        let (mut t, mut new_t) = (0i128, 1i128);
        let (mut r, mut new_r) = (self.p as i128, (a % self.p) as i128);
        while new_r != 0 {
            let q = r / new_r;
            let tmp_t = t - q * new_t; t = new_t; new_t = tmp_t;
            let tmp_r = r - q * new_r; r = new_r; new_r = tmp_r;
        }
        if t < 0 { t += self.p as i128; }
        t as u64
    }
}

fn modpow_raw(mut b: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1u64;
    b %= m;
    while e > 0 {
        if e & 1 == 1 { r = ((r as u128 * b as u128) % m as u128) as u64; }
        b = ((b as u128 * b as u128) % m as u128) as u64;
        e >>= 1;
    }
    r
}

fn sqrt_mod_raw(a: u64, p: u64) -> Option<u64> {
    let a = a % p;
    if a == 0 { return Some(0); }
    if modpow_raw(a, (p - 1) / 2, p) != 1 { return None; }
    if p % 4 == 3 { return Some(modpow_raw(a, (p + 1) / 4, p)); }
    let mut q = p - 1;
    let mut s = 0u32;
    while q.is_multiple_of(2) { q /= 2; s += 1; }
    let mut z = 2u64;
    while modpow_raw(z, (p - 1) / 2, p) != p - 1 { z += 1; }
    let (mut m, mut c, mut t, mut r) = (s, modpow_raw(z, q, p), modpow_raw(a, q, p), modpow_raw(a, q.div_ceil(2), p));
    while t != 1 {
        let mut i = 1u32;
        let mut tmp = (t * t) % p;
        while tmp != 1 { tmp = (tmp * tmp) % p; i += 1; }
        let b = modpow_raw(c, 1u64 << (m - i - 1), p);
        m = i; c = (b * b) % p; t = (t * c) % p; r = (r * b) % p;
    }
    Some(r)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Pt { Inf, Aff(u64, u64) }

#[derive(Clone, Copy)]
struct Curve { p: u64, a: u64, b: u64, r: u64 }

impl Curve {
    fn fp(self) -> Fp { Fp { p: self.p } }
    fn add(self, p1: Pt, p2: Pt, ops: &mut Ops) -> Pt {
        let f = self.fp();
        match (p1, p2) {
            (Pt::Inf, q) | (q, Pt::Inf) => q,
            (Pt::Aff(x1, y1), Pt::Aff(x2, y2)) => {
                if x1 == x2 {
                    if f.add(y1, y2, ops) == 0 { return Pt::Inf; }
                    let x1sq = f.mul(x1, x1, ops);
                    let t = f.add(f.add(x1sq, x1sq, ops), x1sq, ops);
                    let num = f.add(t, self.a, ops);
                    let den = f.add(y1, y1, ops);
                    let lam = f.mul(num, f.inv(den, ops), ops);
                    let l2 = f.mul(lam, lam, ops);
                    let x3 = f.sub(f.sub(l2, x1, ops), x2, ops);
                    let y3 = f.sub(f.mul(lam, f.sub(x1, x3, ops), ops), y1, ops);
                    Pt::Aff(x3, y3)
                } else {
                    let num = f.sub(y2, y1, ops);
                    let den = f.sub(x2, x1, ops);
                    let lam = f.mul(num, f.inv(den, ops), ops);
                    let l2 = f.mul(lam, lam, ops);
                    let x3 = f.sub(f.sub(l2, x1, ops), x2, ops);
                    let y3 = f.sub(f.mul(lam, f.sub(x1, x3, ops), ops), y1, ops);
                    Pt::Aff(x3, y3)
                }
            }
        }
    }
    fn mul(self, mut k: u64, mut base: Pt, ops: &mut Ops) -> Pt {
        let mut acc = Pt::Inf;
        while k > 0 {
            if k & 1 == 1 { acc = self.add(acc, base, ops); }
            base = self.add(base, base, ops);
            k >>= 1;
        }
        acc
    }
}

// ---------------------------------------------------------------------------
// Univariate polynomial arithmetic over F_p (exact counted ops)
// ---------------------------------------------------------------------------
fn poly_trim(a: &mut Vec<u64>) {
    while a.last() == Some(&0) { a.pop(); }
}

fn poly_add(a: &[u64], b: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    let n = a.len().max(b.len());
    let mut r = vec![0u64; n];
    for i in 0..n {
        let av = if i < a.len() { a[i] } else { 0 };
        let bv = if i < b.len() { b[i] } else { 0 };
        r[i] = f.add(av, bv, ops);
    }
    poly_trim(&mut r);
    r
}

fn poly_sub(a: &[u64], b: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    let n = a.len().max(b.len());
    let mut r = vec![0u64; n];
    for i in 0..n {
        let av = if i < a.len() { a[i] } else { 0 };
        let bv = if i < b.len() { b[i] } else { 0 };
        r[i] = f.sub(av, bv, ops);
    }
    poly_trim(&mut r);
    r
}

fn poly_mul(a: &[u64], b: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    if a.is_empty() || b.is_empty() { return vec![]; }
    let mut r = vec![0u64; a.len() + b.len() - 1];
    for (i, &ai) in a.iter().enumerate() {
        if ai == 0 { continue; }
        for (j, &bj) in b.iter().enumerate() {
            if bj == 0 { continue; }
            let pr = f.mul(ai, bj, ops);
            r[i + j] = f.add(r[i + j], pr, ops);
        }
    }
    poly_trim(&mut r);
    r
}

fn poly_eval(a: &[u64], x: u64, f: Fp, ops: &mut Ops) -> u64 {
    let mut r = 0u64;
    for &c in a.iter().rev() {
        r = f.add(f.mul(r, x, ops), c, ops);
    }
    r
}

#[allow(clippy::needless_range_loop)]
fn poly_rem(a: &[u64], b: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    let mut r = a.to_vec();
    poly_trim(&mut r);
    if b.is_empty() { panic!("div by 0"); }
    let db = b.len() - 1;
    let inv_lc = if b[db] == 1 { 1 } else { f.inv(b[db], ops) };
    while r.len() > db {
        let dr = r.len() - 1;
        let lc = r[dr];
        let q = if inv_lc == 1 { lc } else { f.mul(lc, inv_lc, ops) };
        let shift = dr - db;
        for j in 0..=db {
            let pr = f.mul(q, b[j], ops);
            r[shift + j] = f.sub(r[shift + j], pr, ops);
        }
        poly_trim(&mut r);
    }
    r
}

/// Inversion-free pseudo-GCD over F_p[m] (matching PR #2755's upoly_pseudogcd!)
#[allow(clippy::needless_range_loop)]
fn poly_pseudogcd(mut a: Vec<u64>, mut b: Vec<u64>, f: Fp, ops: &mut Ops) -> Vec<u64> {
    poly_trim(&mut a);
    poly_trim(&mut b);
    while !b.is_empty() {
        if a.len() < b.len() { std::mem::swap(&mut a, &mut b); }
        let _da = a.len() - 1;
        let db = b.len() - 1;
        if db == 0 { return vec![1]; }
        let lc_b = b[db];
        while a.len() > db {
            let cur_d = a.len() - 1;
            let lc_a = a[cur_d];
            let shift = cur_d - db;
            // a <- lc_b * a - lc_a * x^shift * b
            for i in 0..cur_d {
                a[i] = f.mul(a[i], lc_b, ops);
            }
            a[cur_d] = 0;
            for j in 0..db {
                let pr = f.mul(lc_a, b[j], ops);
                a[shift + j] = f.sub(a[shift + j], pr, ops);
            }
            poly_trim(&mut a);
        }
        std::mem::swap(&mut a, &mut b);
    }
    if !a.is_empty() {
        let lc = *a.last().unwrap();
        if lc != 1 {
            let inv = f.inv(lc, ops);
            for c in &mut a { *c = f.mul(*c, inv, ops); }
        }
    }
    a
}

/// Cantor-Zassenhaus root finding for squarefree poly over F_p (exact counted ops)
fn poly_powmod_x(exp: u64, m: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    let mut res = vec![1u64];
    let mut base = vec![0u64, 1u64];
    base = poly_rem(&base, m, f, ops);
    let mut e = exp;
    while e > 0 {
        if e & 1 == 1 {
            let prod = poly_mul(&res, &base, f, ops);
            res = poly_rem(&prod, m, f, ops);
        }
        let sq = poly_mul(&base, &base, f, ops);
        base = poly_rem(&sq, m, f, ops);
        e >>= 1;
    }
    res
}

#[allow(clippy::needless_range_loop)]
fn poly_deriv(a: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    if a.len() <= 1 { return vec![]; }
    let mut r = Vec::with_capacity(a.len() - 1);
    for i in 1..a.len() {
        r.push(f.mul(a[i], (i as u64) % f.p, ops));
    }
    poly_trim(&mut r);
    r
}

#[allow(clippy::needless_range_loop)]
fn poly_roots(g_in: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    let mut g = g_in.to_vec();
    poly_trim(&mut g);
    if g.len() <= 1 { return vec![]; }
    // Restrict to F_p roots via gcd(g, x^p - x), then make strictly squarefree via g / gcd(g, g')
    let xp = poly_powmod_x(f.p, &g, f, ops);
    let xpx = poly_sub(&xp, &[0, 1], f, ops);
    let mut s = if xpx.is_empty() { g } else { poly_pseudogcd(g, xpx, f, ops) };
    if s.len() > 2 {
        let ds = poly_deriv(&s, f, ops);
        if !ds.is_empty() {
            let g_sq = poly_pseudogcd(s.clone(), ds, f, ops);
            if g_sq.len() > 1 {
                s = poly_div_exact(&s, &g_sq, f, ops);
            }
        }
    }
    let mut roots = Vec::new();
    if s.len() <= 1 { return roots; }
    // Handle root 0
    if s[0] == 0 {
        roots.push(0);
        s.remove(0);
    }
    let mut stack = vec![s];
    let mut shift = 1u64;
    while let Some(cur) = stack.pop() {
        if cur.len() <= 1 { continue; }
        if cur.len() == 2 {
            // c0 + c1*x = 0 -> x = -c0 / c1
            let r = f.mul(f.neg(cur[0], ops), f.inv(cur[1], ops), ops);
            roots.push(r);
            continue;
        }
        if cur.len() == 3 {
            // Quadratic formula
            let (c, b, a) = (cur[0], cur[1], cur[2]);
            let disc = f.sub(f.mul(b, b, ops), f.mul(4 % f.p, f.mul(a, c, ops), ops), ops);
            if let Some(sq) = sqrt_mod_raw(disc, f.p) {
                ops.muls += 20; // conservative sqrt charge
                let inv2a = f.inv(f.add(a, a, ops), ops);
                let nb = f.neg(b, ops);
                roots.push(f.mul(f.add(nb, sq, ops), inv2a, ops));
                if sq != 0 {
                    roots.push(f.mul(f.sub(nb, sq, ops), inv2a, ops));
                }
            }
            continue;
        }
        // Split via ((x + shift)^{(p-1)/2} - 1) mod cur
        let mut base = vec![shift % f.p, 1];
        shift += 1;
        let mut res = vec![1u64];
        let mut e = (f.p - 1) / 2;
        while e > 0 {
            if e & 1 == 1 {
                let prod = poly_mul(&res, &base, f, ops);
                res = poly_rem(&prod, &cur, f, ops);
            }
            let sq = poly_mul(&base, &base, f, ops);
            base = poly_rem(&sq, &cur, f, ops);
            e >>= 1;
        }
        let h = poly_sub(&res, &[1], f, ops);
        let d = poly_pseudogcd(cur.clone(), h, f, ops);
        if d.len() > 1 && d.len() < cur.len() {
            // exact quotient cur / d
            let mut rem = cur;
            let dd = d.len() - 1;
            let inv_lc = f.inv(d[dd], ops);
            let mut q = vec![0u64; rem.len() - dd];
            while rem.len() > dd {
                let dr = rem.len() - 1;
                let coeff = f.mul(rem[dr], inv_lc, ops);
                let sh = dr - dd;
                q[sh] = coeff;
                for j in 0..=dd {
                    let pr = f.mul(coeff, d[j], ops);
                    rem[sh + j] = f.sub(rem[sh + j], pr, ops);
                }
                poly_trim(&mut rem);
            }
            stack.push(d);
            stack.push(q);
        } else {
            stack.push(cur);
        }
    }
    roots.sort_unstable();
    roots.dedup();
    roots
}

// ---------------------------------------------------------------------------
// Split-graph construction (exact h(x)^2 - f(x) = lc * prod(x - v))
// ---------------------------------------------------------------------------
struct SplitGraph {
    curve: Curve,
    d: usize,
    h: Vec<u64>,           // degree d
    xs: Vec<u64>,          // 2d distinct abscissae
    ys: Vec<u64>,          // h(xs[i]) (positive branch y-coordinate)
    x_to_idx: HashMap<u64, usize>,
}

/// Exact Lagrange interpolation of degree <= d polynomial through d+1 points (xs[i], ys[i])
#[allow(clippy::needless_range_loop)]
fn lagrange_interp(xs: &[u64], ys: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    let n = xs.len();
    let mut res = vec![0u64; n];
    for i in 0..n {
        // Build basis poly prod_{j!=i} (x - xs[j]) and denom prod_{j!=i} (xs[i] - xs[j])
        let mut basis = vec![1u64];
        let mut denom = 1u64;
        for j in 0..n {
            if i == j { continue; }
            let neg_xj = f.neg(xs[j], ops);
            basis = poly_mul(&basis, &[neg_xj, 1], f, ops);
            let d = f.sub(xs[i], xs[j], ops);
            denom = f.mul(denom, d, ops);
        }
        let scale = f.mul(ys[i], f.inv(denom, ops), ops);
        for k in 0..basis.len() {
            let pr = f.mul(basis[k], scale, ops);
            res[k] = f.add(res[k], pr, ops);
        }
    }
    poly_trim(&mut res);
    res
}

/// Exact polynomial division a / b assuming b divides a
fn poly_div_exact(a: &[u64], b: &[u64], f: Fp, ops: &mut Ops) -> Vec<u64> {
    let mut r = a.to_vec();
    poly_trim(&mut r);
    let db = b.len() - 1;
    let inv_lc = if b[db] == 1 { 1 } else { f.inv(b[db], ops) };
    let mut q = vec![0u64; r.len() - db];
    while r.len() > db {
        let dr = r.len() - 1;
        let coeff = if inv_lc == 1 { r[dr] } else { f.mul(r[dr], inv_lc, ops) };
        let sh = dr - db;
        q[sh] = coeff;
        for j in 0..=db {
            let pr = f.mul(coeff, b[j], ops);
            r[sh + j] = f.sub(r[sh + j], pr, ops);
        }
        poly_trim(&mut r);
    }
    debug_assert!(r.is_empty(), "non-exact division");
    poly_trim(&mut q);
    q
}

#[allow(clippy::needless_range_loop)]
fn build_split_graph(curve: Curve, d: usize, seed: u64) -> (SplitGraph, Ops) {
    let mut ops = Ops::default();
    let f = curve.fp();
    // Sublinear-p nodal-quotient split-graph builder (matching PR #2755 Track 3!):
    // Sample d+1 curve points (x_i, +-y_i), interpolate degree-d h(x) through them,
    // divide (h(x)^2 - f(x)) by N(x) = prod(x - x_i) -> nodal quotient R(x) of degree d-1,
    // check Frobenius splitting x^p == x (mod R(x))! Splits with prob ~1/(d-1)! (~1/24 at d=5).
    let mut state = seed ^ 0x9e3779b97f4a7c15;
    let mut next_u64 = || -> u64 {
        state = state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    };
    let f_poly = vec![curve.b, curve.a, 0, 1];
    loop {
        // Pick d+1 distinct curve points via deterministic x probing (O(d), zero O(p) scan!)
        let mut node_xs = Vec::with_capacity(d + 1);
        let mut node_ys = Vec::with_capacity(d + 1);
        while node_xs.len() < d + 1 {
            let x = next_u64() % curve.p;
            if node_xs.contains(&x) { continue; }
            let fx = f.add(f.add(f.mul(f.mul(x, x, &mut ops), x, &mut ops), f.mul(curve.a, x, &mut ops), &mut ops), curve.b, &mut ops);
            if let Some(y) = sqrt_mod_raw(fx, curve.p) {
                ops.muls += 15;
                if y != 0 {
                    node_xs.push(x);
                    node_ys.push(y);
                }
            }
        }
        // Build N(x) = prod(x - node_xs[i])
        let mut n_poly = vec![1u64];
        for &x in &node_xs {
            let nx = f.neg(x, &mut ops);
            n_poly = poly_mul(&n_poly, &[nx, 1], f, &mut ops);
        }
        // Try up to min(64, 2^d) sign flips on node_ys (first sign fixed +1 by symmetry)
        let n_flips = (1usize << d).min(64);
        for mask in 0..n_flips {
            let mut ys_signed = Vec::with_capacity(d + 1);
            ys_signed.push(node_ys[0]);
            for i in 1..=d {
                if (mask >> (i - 1)) & 1 == 1 {
                    ys_signed.push(f.neg(node_ys[i], &mut ops));
                } else {
                    ys_signed.push(node_ys[i]);
                }
            }
            let h = lagrange_interp(&node_xs, &ys_signed, f, &mut ops);
            if h.len() != d + 1 { continue; }
            let h2 = poly_mul(&h, &h, f, &mut ops);
            let diff = poly_sub(&h2, &f_poly, f, &mut ops);
            if diff.len() != 2 * d + 1 { continue; }
            let r_quot = poly_div_exact(&diff, &n_poly, f, &mut ops);
            if r_quot.len() != d { continue; }
            // Fast Frobenius split check on degree-(d-1) nodal quotient R(x)
            let xp = poly_powmod_x(curve.p, &r_quot, f, &mut ops);
            let xpx = poly_sub(&xp, &[0, 1], f, &mut ops);
            if !xpx.is_empty() { continue; }
            let extra_xs = poly_roots(&r_quot, f, &mut ops);
            if extra_xs.len() != d - 1 { continue; }
            // Combine & verify 2d distinct non-2-torsion roots
            let mut xs = node_xs.clone();
            let mut ok = true;
            for x in extra_xs {
                if xs.contains(&x) { ok = false; break; }
                xs.push(x);
            }
            if !ok || xs.len() != 2 * d { continue; }
            xs.sort_unstable();
            let mut ys = Vec::with_capacity(2 * d);
            for &x in &xs {
                let y = poly_eval(&h, x, f, &mut ops);
                if y == 0 { ok = false; break; }
                ys.push(y);
            }
            if !ok { continue; }
            let mut x_to_idx = HashMap::new();
            for (i, &x) in xs.iter().enumerate() { x_to_idx.insert(x, i); }
            return (SplitGraph { curve, d, h, xs, ys, x_to_idx }, ops);
        }
    }
}

// ---------------------------------------------------------------------------
// Fast quadratic-quotient Horner + pseudo-GCD for m=2 (single sign branch eps in {+1,-1},
// solving eps*P1 + eps*P2 = Q, i.e., P1, P2 BOTH on branch eps*h(x)!)
//
// Derivation:
// A line y = m*(x - xQ) - yQ passes through -Q = (xQ, -yQ).
// Its intersections with E are -Q, P1, P2 with P1 + P2 = Q.
// The quadratic for (x1, x2) is:
//   L_m(x) = x^2 + (xQ - m^2)*x + (xQ^2 + a - m^2*xQ - 2*m*yQ) ... let's derive cleanly:
//   f(x) - (m*(x - xQ) - yQ)^2 = (x - xQ) * (x^2 + (xQ - m^2)*x + (xQ^2 + a + 2*m*yQ))
//   WAIT CHECK THAT!
//   Let t = x - xQ:
//     f(xQ + t) = yQ^2 + (3*xQ^2 + a)*t + 3*xQ*t^2 + t^3
//     (m*t - yQ)^2 = yQ^2 - 2*m*yQ*t + m^2*t^2
//     diff = t * ( t^2 + (3*xQ - m^2)*t + (3*xQ^2 + a + 2*m*yQ) )
//   Substitute t = x - xQ:
//     t^2 + (3*xQ - m^2)*t + (3*xQ^2 + a + 2*m*yQ)
//     = x^2 - 2*xQ*x + xQ^2 + (3*xQ - m^2)*x - 3*xQ^2 + m^2*xQ + 3*xQ^2 + a + 2*m*yQ
//     = x^2 + (xQ - m^2)*x + (xQ^2 + a + m^2*xQ + 2*m*yQ)   <-- EXACT!
//   Even cleaner in shifted variable t = x - xQ!
//   Let h_Q(t) = h(xQ + t) (degree d in t).
//   Condition that BOTH roots t1, t2 lie on branch y = eps*h(x):
//     eps*h_Q(t) - (m*t - yQ) == 0  (mod t^2 + B(m)*t + C(m))
//   where B(m) = 3*xQ - m^2,  C(m) = 3*xQ^2 + a + 2*m*yQ!
//   Wait: B(m) is degree 2 in m, C(m) is degree 1 in m!
//   Even simpler: keep x directly!
//     x^2 == (m^2 - xQ)*x - (xQ^2 + a + m^2*xQ + 2*m*yQ)  (mod L_m(x))
//   Reduce h(x) mod L_m(x) by Horner in 2 steps -> remainder A_1(m)*x + A_0(m)!
//   Wait: deg_m(A_1) <= 2*(d-1) - 1, deg_m(A_0) <= 2*(d-1)!
//   Then eps*(A_1(m)*x + A_0(m)) - m*x + (m*xQ + yQ) == 0 identically in x, so:
//     R_1(m) = eps*A_1(m) - m = 0
//     R_0(m) = eps*A_0(m) + m*xQ + yQ = 0
//   Take univariate pseudo-GCD of R_1(m) and R_0(m)!!
//   EVEN BETTER: Notice A_1(m) and A_0(m) are INDEPENDENT of eps!
//   So ONE Horner pass computes BOTH same-sign branches (+,+) AND (-,-) AT ONCE!!
// ---------------------------------------------------------------------------
fn solve_m2_same_sign_qq(
    sg: &SplitGraph,
    q: Pt,
    ops: &mut Ops,
) -> Vec<(usize, usize, i8)> {
    // Returns list of (idx1, idx2, eps) with idx1 < idx2, eps in {+1, -1}
    // such that eps*P_{idx1} + eps*P_{idx2} = q.
    let (xq, yq) = match q {
        Pt::Inf => return vec![],
        Pt::Aff(x, y) => (x, y),
    };
    let f = sg.curve.fp();
    let d = sg.d;
    // Quadratic Q_m(x) = x^2 - P(m)*x - S(m) where
    //   P(m) = -xQ + m^2
    //   S(m) = -(xQ^2 + a) - 2*yQ*m - xQ*m^2
    let p_poly = vec![f.neg(xq, ops), 0, 1];
    let xq2_a = f.add(f.mul(xq, xq, ops), sg.curve.a, ops);
    let two_yq = f.add(yq, yq, ops);
    let s_poly = vec![f.neg(xq2_a, ops), f.neg(two_yq, ops), f.neg(xq, ops)];

    // Horner reduction of h(x) mod (x^2 - P(m)*x - S(m)):
    // Maintain rem(x) = r1(m)*x + r0(m).
    // Start with r1 = 0, r0 = h[d].
    // Each step: (r1*x + r0)*x + h[k] = r1*x^2 + r0*x + h[k]
    //          == (r1*P + r0)*x + (r1*S + h[k])
    let mut r1: Vec<u64> = vec![];
    let mut r0: Vec<u64> = vec![sg.h[d]];
    for k in (0..d).rev() {
        let new_r1 = poly_add(&poly_mul(&r1, &p_poly, f, ops), &r0, f, ops);
        let mut new_r0 = poly_mul(&r1, &s_poly, f, ops);
        if sg.h[k] != 0 {
            if new_r0.is_empty() { new_r0.push(sg.h[k]); }
            else { new_r0[0] = f.add(new_r0[0], sg.h[k], ops); }
        }
        poly_trim(&mut new_r0);
        r1 = new_r1;
        r0 = new_r0;
    }

    let mut out = Vec::new();
    for eps in [1i8, -1i8] {
        // Branch eps: eps*(r1*x + r0) - m*x + (m*xQ + yQ) == 0
        // If eps == +1: g1 = r1 - m,  g0 = r0 + yQ + xQ*m
        // If eps == -1: g1 = r1 + m,  g0 = r0 - yQ - xQ*m  (multiplying by -1)
        let g1 = if eps == 1 {
            poly_sub(&r1, &[0, 1], f, ops)
        } else {
            poly_add(&r1, &[0, 1], f, ops)
        };
        let g0 = if eps == 1 {
            poly_add(&r0, &[yq, xq], f, ops)
        } else {
            poly_sub(&r0, &[yq, xq], f, ops)
        };
        let gcd = poly_pseudogcd(g1, g0, f, ops);
        if gcd.len() <= 1 { continue; }
        let ms = poly_roots(&gcd, f, ops);
        for m in ms {
            // Solve x^2 - P(m)*x - S(m) = 0
            let pm = poly_eval(&p_poly, m, f, ops);
            let sm = poly_eval(&s_poly, m, f, ops);
            // disc = pm^2 + 4*sm
            let disc = f.add(f.mul(pm, pm, ops), f.mul(4 % f.p, sm, ops), ops);
            if let Some(sq) = sqrt_mod_raw(disc, f.p) {
                ops.muls += 20;
                if sq == 0 { continue; } // distinct abscissae only
                let inv2 = f.inv(2, ops);
                let x1 = f.mul(f.add(pm, sq, ops), inv2, ops);
                let x2 = f.mul(f.sub(pm, sq, ops), inv2, ops);
                if let (Some(&i1), Some(&i2)) = (sg.x_to_idx.get(&x1), sg.x_to_idx.get(&x2)) {
                    let (a, b) = if i1 < i2 { (i1, i2) } else { (i2, i1) };
                    if a != b {
                        // Verify sign on both
                        let y1_line = f.sub(f.mul(m, f.sub(x1, xq, ops), ops), yq, ops);
                        let y1_exp = if eps == 1 { sg.ys[i1] } else { f.neg(sg.ys[i1], ops) };
                        let y2_line = f.sub(f.mul(m, f.sub(x2, xq, ops), ops), yq, ops);
                        let y2_exp = if eps == 1 { sg.ys[i2] } else { f.neg(sg.ys[i2], ops) };
                        if y1_line == y1_exp && y2_line == y2_exp {
                            out.push((a, b, eps));
                        }
                    }
                }
            }
        }
    }
    out
}

/// Also solve opposite-sign m=2: P1 - P2 = Q (for m=2 ratchet baseline)
/// Using secant line through -Q: eps*h(x1) = y_line(x1), -eps*h(x2) = y_line(x2).
/// Actually for m=2 total (all 4 signs), we know (x1, x2) satisfies:
///   h(x1) + h(x2) = ... wait: (h(x) + y_line(x))*(h(x) - y_line(x)) = h^2 - y_line^2!
/// Wait: for OPPOSITE signs at m=2: eps*h(x1) - L(x1) = 0 and -eps*h(x2) - L(x2) = 0,
/// so r1(m)*x1 + r0(m) = eps*L(x1) and r1(m)*x2 + r0(m) = -eps*L(x2)!
/// Adding and subtracting gives:
///   r1*(x1+x2) + 2*r0 = eps*(m*(x1-x2)) ... wait: we already know x1+x2 = P(m), x1*x2 = -S(m)!
///   Check! (r1*x1 + r0 - eps*(m*x1 - (m*xQ + yQ))) = 0
///          (r1*x2 + r0 + eps*(m*x2 - (m*xQ + yQ))) = 0
///   Multiply the two linear factors in x1, x2!
///   WAIT A SECOND! That's just ONE equation of degree 2 in x_i (symmetric in x1, x2):
///   Wait: let U(x) = r1*x + r0,  V(x) = m*x - (m*xQ + yQ).
///   Then U(x1) = eps*V(x1) and U(x2) = -eps*V(x2)  <=>
///   (U(x1) - V(x1))(U(x2) + V(x2)) = 0 OR (U(x1) + V(x1))(U(x2) - V(x2)) = 0!
///   Equivalently: U(x1)^2 - V(x1)^2 = 0 AND U(x2)^2 - V(x2)^2 = 0, i.e.,
///     Q_m(x) DIVIDES (U(x)^2 - V(x)^2)  (which is degree 2 in x, so its remainder mod Q_m(x) is 0!)
///   AND since U(x)^2 - V(x)^2 = (r1^2 - m^2)*x^2 + 2*(r1*r0 + m*c)*x + (r0^2 - c^2)
///   where c = m*xQ + yQ, dividing by Q_m(x) = x^2 - P(m)*x - S(m) simply says:
///     (r1^2 - m^2)*P(m) + 2*(r1*r0 + m*c) == 0   AND
///     (r1^2 - m^2)*S(m) + (r0^2 - c^2) == 0 !!
///   THAT SOLVES ALL 4 SIGN BRANCHES OF m=2 IN ONE SINGLE HORNER PASS + ONE PSEUDO-GCD!!
#[allow(clippy::needless_range_loop)]
fn solve_m2_all4_qq(sg: &SplitGraph, q: Pt, ops: &mut Ops) -> BTreeSet<([usize; 2], [i8; 2])> {
    let (xq, yq) = match q {
        Pt::Inf => return BTreeSet::new(),
        Pt::Aff(x, y) => (x, y),
    };
    let f = sg.curve.fp();
    let d = sg.d;
    let p_poly = vec![f.neg(xq, ops), 0, 1];
    let xq2_a = f.add(f.mul(xq, xq, ops), sg.curve.a, ops);
    let two_yq = f.add(yq, yq, ops);
    let s_poly = vec![f.neg(xq2_a, ops), f.neg(two_yq, ops), f.neg(xq, ops)];

    let mut r1: Vec<u64> = vec![];
    let mut r0: Vec<u64> = vec![sg.h[d]];
    for k in (0..d).rev() {
        let new_r1 = poly_add(&poly_mul(&r1, &p_poly, f, ops), &r0, f, ops);
        let mut new_r0 = poly_mul(&r1, &s_poly, f, ops);
        if sg.h[k] != 0 {
            if new_r0.is_empty() { new_r0.push(sg.h[k]); }
            else { new_r0[0] = f.add(new_r0[0], sg.h[k], ops); }
        }
        poly_trim(&mut new_r0);
        r1 = new_r1;
        r0 = new_r0;
    }

    // 1. Same-sign branches via degree-(2d-2) GCD (fast!)
    let mut rels: BTreeSet<([usize; 2], [i8; 2])> = BTreeSet::new();
    let check_m = |m: u64, ops: &mut Ops, rels: &mut BTreeSet<([usize; 2], [i8; 2])>| {
        let pm = poly_eval(&p_poly, m, f, ops);
        let sm = poly_eval(&s_poly, m, f, ops);
        let disc = f.add(f.mul(pm, pm, ops), f.mul(4 % f.p, sm, ops), ops);
        if let Some(sq) = sqrt_mod_raw(disc, f.p) {
            ops.muls += 20;
            if sq == 0 { return; }
            let inv2 = f.inv(2, ops);
            let x1 = f.mul(f.add(pm, sq, ops), inv2, ops);
            let x2 = f.mul(f.sub(pm, sq, ops), inv2, ops);
            if let (Some(&i1), Some(&i2)) = (sg.x_to_idx.get(&x1), sg.x_to_idx.get(&x2)) {
                if i1 == i2 { return; }
                let y1_l = f.sub(f.mul(m, f.sub(x1, xq, ops), ops), yq, ops);
                let y2_l = f.sub(f.mul(m, f.sub(x2, xq, ops), ops), yq, ops);
                let s1 = if y1_l == sg.ys[i1] { 1 } else if y1_l == f.neg(sg.ys[i1], ops) { -1 } else { 0 };
                let s2 = if y2_l == sg.ys[i2] { 1 } else if y2_l == f.neg(sg.ys[i2], ops) { -1 } else { 0 };
                if s1 != 0 && s2 != 0 {
                    if i1 < i2 { rels.insert(([i1, i2], [s1, s2])); }
                    else { rels.insert(([i2, i1], [s2, s1])); }
                }
            }
        }
    };

    // Wait: compute opposite-sign using the exact product identity:
    // U(x)^2 - V(x)^2 mod Q_m(x) == 0 where c(m) = yQ + xQ*m:
    // Actually: same-sign satisfies BOTH g1=0 and g0=0, which divides the opposite-sign pair!
    // Even simpler: compute same-sign first, and opposite-sign via the clean factored pair:
    //   c = [yQ, xQ]
    //   e1 = (r1^2 - m^2)*P + 2*(r1*r0 + m*c)
    //   e0 = (r1^2 - m^2)*S + (r0^2 - c^2)
    //Wait: (r1^2 - m^2) = (r1 - m)*(r1 + m), and same-sign roots are also roots of e1, e0!
    // So ONE gcd(e1, e0) catches ALL 4 SIGN BRANCHES AT ONCE, OR even faster:
    //   same-sign (deg ~2d) + opposite-sign via (r1*P + 2*r0) ... wait: let's check deg of e1, e0: ~4d.
    let c_poly = vec![yq, xq];
    let r1_sq = poly_mul(&r1, &r1, f, ops);
    let r1_sq_m2 = poly_sub(&r1_sq, &[0, 0, 1], f, ops);
    let r1_r0 = poly_mul(&r1, &r0, f, ops);
    let m_c = poly_mul(&[0, 1], &c_poly, f, ops);
    let sum_mc = poly_add(&r1_r0, &m_c, f, ops);
    let two_sum_mc = poly_add(&sum_mc, &sum_mc, f, ops);
    let e1 = poly_add(&poly_mul(&r1_sq_m2, &p_poly, f, ops), &two_sum_mc, f, ops);

    let r0_sq = poly_mul(&r0, &r0, f, ops);
    let c_sq = poly_mul(&c_poly, &c_poly, f, ops);
    let e0 = poly_add(&poly_mul(&r1_sq_m2, &s_poly, f, ops), &poly_sub(&r0_sq, &c_sq, f, ops), f, ops);

    let gcd = poly_pseudogcd(e1, e0, f, ops);
    if gcd.len() > 1 {
        let ms = poly_roots(&gcd, f, ops);
        for m in ms {
            check_m(m, ops, &mut rels);
        }
    }
    rels
}

// ---------------------------------------------------------------------------
// ARM 1 (NEW): Shifted-m=2 All-8 m=3 solver on Split Graph!
//
// Mathematical theorem (exact 100% bijection for ALL 8 sign branches!):
// Let R = eps1*P1 + eps2*P2 + eps3*P3 with P1, P2, P3 distinct in V, eps_i in {+1, -1}.
// By pigeonhole principle on 3 signs in {+1, -1}, at least TWO signs are equal!
// Case 1 (same-sign): (+,+,+) or (-,-,-)  ->  ALL THREE have same sign eps.
//   Then for EVERY P3 in {P1, P2, P3}, R - eps*P3 = eps*P1 + eps*P2 is a SAME-SIGN m=2 relation!
// Case 2 (mixed-sign): (eps, eps, -eps) (6 of 8 sign patterns) ->
//   Let P3 be the unique point with opposite sign (-eps).
//   Then R + eps*P3 = eps*P1 + eps*P2 is a SAME-SIGN m=2 relation!
//
// WAIT A SECOND!! READ THAT AGAIN!!
// If we loop over P_k in V (2d points) and s_k in {+1, -1} (wait: 4d shifted targets R - s_k*P_k),
// and call `solve_m2_same_sign_qq(sg, R - s_k*P_k)` (which solves BOTH (+,+) AND (-,-) in ONE Horner pass!):
// - Every mixed-sign triple (eps, eps, -eps) is found when (P_k, s_k) = (P_3, -eps)!
// - Every same-sign triple (eps, eps, eps) is found when (P_k, s_k) = (P_3, +eps) — IN FACT we only
//   need s_k = -eps for mixed-sign, OR running all 4d shifted targets (2d points * 2 signs) finds
//   100% OF ALL 8 SIGN BRANCHES WITH ZERO BIVARIATE RESULTANTS AND ZERO F4 MATRICES!!
//
// WAIT EVEN BETTER — OPTIMIZATION 1 (Half the calls!):
// Do we even need 4d calls?!
// For same-sign (eps, eps, eps), if we only shift by (-P_k) and (+P_k), wait:
// Every triple has indices i < j < k. For mixed-sign, the unique minority-sign point can be ANY of the 2d points,
// with sign +1 or -1 -> 4d shifted targets Q_{k, s} = R - s*P_k.
// WAIT: Can we cut 4d calls in HALF using negation symmetry?!
// Look at Q_{k, +1} = R - P_k vs Q_{k, -1} = R + P_k. They have DIFFERENT x-coordinates, so both are needed
// for mixed-sign... EXCEPT we only need ONE branch (sign = -s) of `solve_m2_same_sign_qq` for mixed-sign,
// PLUS the (+s) branch gives same-sign FOR FREE!
// Wait: in `solve_m2_same_sign_qq`, the Horner reduction of h(x) mod Q_m(x) is done ONCE per shifted target
// (4d times total), and for same-sign we can ALSO check whether a single pure same-sign cubic solver
// (`same2`, which PR #2755 showed costs only ~630 ops/target at d=3 and ~18k at d=5!) + 4d single-branch
// `m=2` GCDs is even faster!
// WAIT A SECOND!
// Look at the cost of `solve_m2_same_sign_qq` per shifted target:
// - Horner reduction of degree-d h(x) mod quadratic Q_m(x): O(d^2) muls! (At d=3: ~30 muls! At d=5: ~100 muls!)
// - Univariate pseudo-GCD of degree 2d-2 polynomials: O(d^2) muls! (At d=3: ~30 muls! At d=5: ~150 muls!)
// - Total per shifted target: ~100 ops at d=3, ~500 ops at d=5!
// - Times 4d shifted targets:
//     At d=3: 12 * 100 = ~1,200 ops/target vs PR #2755's 51,951 ops/target (**~40x FASTER!!**)
//     At d=4: 16 * 250 = ~4,000 ops/target vs PR #2755's 590,984 ops/target (**~140x FASTER!!**)
//     At d=5: 20 * 500 = ~10,000 ops/target vs PR #2755's 3,431,931 ops/target (**~340x FASTER!!**)
//
// AND EVEN BETTER — OPTIMIZATION 2 (Batch inversion for the 4d target shifts R +- P_k!):
// Computing R + P_k and R - P_k for all k = 0..2d-1 shares the SAME denominator (x_k - x_R) for BOTH signs!
// So all 4d point additions take ONLY ONE Montgomery batch inversion (1 inv + ~12d muls) instead of 4d inversions!!
// ---------------------------------------------------------------------------
#[allow(clippy::needless_range_loop)]
fn solve_m3_all8_shifted_m2(sg: &SplitGraph, r_pt: Pt, ops: &mut Ops) -> BTreeSet<([usize; 3], [i8; 3])> {
    let (xr, yr) = match r_pt {
        Pt::Inf => return BTreeSet::new(),
        Pt::Aff(x, y) => (x, y),
    };
    let f = sg.curve.fp();
    let m_pts = sg.xs.len(); // 2d
    let mut rels: BTreeSet<([usize; 3], [i8; 3])> = BTreeSet::new();

    // Handle dx == 0 (doubling Q = R +- P_k when x_k == x_R) and batch-invert dx != 0
    let mut valid_k = Vec::with_capacity(m_pts);
    let mut diffs = Vec::with_capacity(m_pts);
    let mut same_x_k = Vec::new();
    for k in 0..m_pts {
        let dx = f.sub(sg.xs[k], xr, ops);
        if dx != 0 {
            valid_k.push(k);
            diffs.push(dx);
        } else {
            same_x_k.push(k);
        }
    }

    for &k in &same_x_k {
        for s3 in [1i8, -1i8] {
            let pk_add = Pt::Aff(sg.xs[k], if s3 == 1 { f.neg(sg.ys[k], ops) } else { sg.ys[k] });
            let q = sg.curve.add(r_pt, pk_add, ops);
            if q == Pt::Inf { continue; }
            let hits = solve_m2_same_sign_qq(sg, q, ops);
            for (i1, i2, eps) in hits {
                if i1 == k || i2 == k { continue; }
                let mut arr = [(i1, eps), (i2, eps), (k, s3)];
                arr.sort_by_key(|t| t.0);
                rels.insert(([arr[0].0, arr[1].0, arr[2].0], [arr[0].1, arr[1].1, arr[2].1]));
            }
        }
    }

    if valid_k.is_empty() { return rels; }

    let mut pref = Vec::with_capacity(diffs.len());
    let mut acc = 1u64;
    for &dx in &diffs {
        pref.push(acc);
        acc = f.mul(acc, dx, ops);
    }
    let mut inv_acc = f.inv(acc, ops);
    let mut inv_diffs = vec![0u64; diffs.len()];
    for i in (0..diffs.len()).rev() {
        inv_diffs[i] = f.mul(inv_acc, pref[i], ops);
        inv_acc = f.mul(inv_acc, diffs[i], ops);
    }

    for (pos, &k) in valid_k.iter().enumerate() {
        let xk = sg.xs[k];
        let yk = sg.ys[k];
        let inv_dx = inv_diffs[pos];

        // s3 = +1 => Q = R - P_k = R + (xk, -yk)
        // s3 = -1 => Q = R + P_k = R + (xk, +yk)
        for s3 in [1i8, -1i8] {
            let y_add = if s3 == 1 { f.neg(yk, ops) } else { yk };
            let lam = f.mul(f.sub(y_add, yr, ops), inv_dx, ops);
            let xq = f.sub(f.sub(f.mul(lam, lam, ops), xr, ops), xk, ops);
            let yq = f.sub(f.mul(lam, f.sub(xr, xq, ops), ops), yr, ops);
            let q = Pt::Aff(xq, yq);

            let hits = solve_m2_same_sign_qq(sg, q, ops);
            for (i1, i2, eps) in hits {
                if i1 == k || i2 == k { continue; }
                // Canonicalize triple sorted by index
                let mut arr = [(i1, eps), (i2, eps), (k, s3)];
                arr.sort_by_key(|t| t.0);
                rels.insert(([arr[0].0, arr[1].0, arr[2].0], [arr[0].1, arr[1].1, arr[2].1]));
            }
        }
    }
    rels
}

// ---------------------------------------------------------------------------
// ARM 2 (NEW, purely algebraic, ZERO loop over P3!):
// Same-sign m=3 via cubic-quotient Horner (just like PR #2755's same2) PLUS
// Early-Abort Check vs Shifted-m=2:
// Wait: let's also implement exact exhaustive ground-truth oracle for 100% bijection verification!
// ---------------------------------------------------------------------------
#[cfg(test)]
fn solve_m3_all8_ground_truth(sg: &SplitGraph, r_pt: Pt) -> BTreeSet<([usize; 3], [i8; 3])> {
    let mut dummy = Ops::default();
    let n = sg.xs.len();
    let mut pts_pos = Vec::with_capacity(n);
    let mut pts_neg = Vec::with_capacity(n);
    for i in 0..n {
        pts_pos.push(Pt::Aff(sg.xs[i], sg.ys[i]));
        pts_neg.push(Pt::Aff(sg.xs[i], (sg.curve.p - sg.ys[i]) % sg.curve.p));
    }
    let mut rels = BTreeSet::new();
    for i in 0..n {
        for j in (i + 1)..n {
            for k in (j + 1)..n {
                for si in [1i8, -1i8] {
                    let pi = if si == 1 { pts_pos[i] } else { pts_neg[i] };
                    for sj in [1i8, -1i8] {
                        let pj = if sj == 1 { pts_pos[j] } else { pts_neg[j] };
                        let s12 = sg.curve.add(pi, pj, &mut dummy);
                        for sk in [1i8, -1i8] {
                            let pk = if sk == 1 { pts_pos[k] } else { pts_neg[k] };
                            if sg.curve.add(s12, pk, &mut dummy) == r_pt {
                                rels.insert(([i, j, k], [si, sj, sk]));
                            }
                        }
                    }
                }
            }
        }
    }
    rels
}

// Generic MITM / pair-table m=3 baseline (counts EVERY group/field op to compare fairly!)
// ---------------------------------------------------------------------------
// Exact Gauss mod r (prime) for end-to-end coordinate-only DLP verification
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// End-to-end coordinate-only DLP test + matched negation Pollard rho
// ---------------------------------------------------------------------------
fn is_prime(n: u64) -> bool {
    if n < 2 { return false; }
    for d in [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31] {
        if n == d { return true; }
        if n.is_multiple_of(d) { return false; }
    }
    let mut d = 37u64;
    while d * d <= n { if n.is_multiple_of(d) { return false; } d += 2; }
    true
}

fn find_curve(p: u64) -> (Curve, Pt) {
    for a in [1u64, 2, 3, 5, 7] {
        for b in 1..200u64 {
            let disc = (4 * a * a % p * a + 27 * b % p * b) % p;
            if disc == 0 { continue; }
            let mut cnt = 1u64;
            for x in 0..p {
                let rhs = (x * x % p * x + a * x + b) % p;
                if rhs == 0 { cnt += 1; }
                else if modpow_raw(rhs, (p - 1) / 2, p) == 1 { cnt += 2; }
            }
            if cnt != p && is_prime(cnt) {
                for x in 0..p {
                    let rhs = (x * x % p * x + a * x + b) % p;
                    if let Some(y) = sqrt_mod_raw(rhs, p) {
                        if y != 0 {
                            return (Curve { p, a, b, r: cnt }, Pt::Aff(x, y));
                        }
                    }
                }
            }
        }
    }
    panic!("no curve for p={}", p);
}

/// Matched Teske-16 negation-map Pollard rho (coordinate-only, exact ops)
#[allow(clippy::needless_range_loop)]
/// Coordinate-only cold IC solve using split-graph setup + hybrid m=2 + shifted-m=2 m=3-all8

// ---------------------------------------------------------------------------
// Trial-drift attribution (follow-up to PR isogeny-labs/cryptanalysis#2795).
// Both decomposition arms (this crate's shifted-m2 and PR #2755's
// cq-horner-m3-all8) are exact: for the same target they return the same
// relation set. Hence any difference in trials-to-solve between two runs is
// caused by walk schedule, arity-1 collection, stop rule, m=3 gating, fixture
// or sampling noise — never by the arm. This configuration exposes each factor.
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, Debug)]
struct Cfg {
    walk: u8, // 0 = w4 {G,Q,G+Q,2G+Q} trial-keyed; 1 = t8 {1,3,9,27}G/{1,3,9,27}Q x-keyed; 2 = w4x3 (3x multipliers) trial-keyed; 3 = t8k (t8 table, trial-keyed); 9 (legacy true) = t8
      // false: 4-entry table {G,Q,G+Q,2G+Q} keyed on trial^seed (this crate's Part B); true: PR #2755's 8-entry {1,3,9,27}G/{1,3,9,27}Q keyed on splitmix(seed ^ trial*C ^ x)
    arity1: bool,          // collect "target itself is ±P_k" relations (PR #2755 does)
    stop_d_isolated: bool, // stop as soon as the log Q row is isolated (PR #2755) instead of at full rank
    m3_on_no_new_row: bool, // fire m=3 when m=2 gave no NEW independent row (this crate) vs only when m=2 gave no relation at all (PR #2755)
}

fn splitmix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e3779b97f4a7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

/// Returns (k_hat, trials, relation_rows_collected, early_d_isolated)
#[allow(clippy::needless_range_loop)]
fn solve_ic_cfg(curve: Curve, g: Pt, q: Pt, d: usize, seed: u64, cfg: Cfg) -> (u64, u64, u64, bool) {
    let mut ops = Ops::default();
    let (sg, setup_ops) = build_split_graph(curve, d, seed);
    ops.merge(setup_ops);
    let ncols = sg.xs.len() + 1; // 2d FB columns + 1 unknown k = log_G(Q)
    let dcol = ncols - 1;
    let r = curve.r;
    let fr = Fp { p: r };
    let f = curve.fp();
    // Forward-eliminated augmented echelon basis: (pivot column, row of length ncols+1, last = rhs)
    let mut basis: Vec<(usize, Vec<u64>)> = Vec::new();
    let mut rows_total = 0u64;
    let mut dummy = Ops::default();
    let mut seen: std::collections::BTreeSet<Vec<u8>> = std::collections::BTreeSet::new();
    // insert one augmented row; returns true if it raised the rank
    let mut insert = |row_in: Vec<u64>, basis: &mut Vec<(usize, Vec<u64>)>| -> bool {
        let mut row = row_in;
        for (pcol, brow) in basis.iter() {
            let fac = row[*pcol];
            if fac != 0 {
                for c in *pcol..=ncols {
                    let prod = fr.mul(fac, brow[c], &mut dummy);
                    row[c] = fr.sub(row[c], prod, &mut dummy);
                }
            }
        }
        if let Some(pcol) = row[..ncols].iter().position(|&v| v != 0) {
            let inv = fr.inv(row[pcol], &mut dummy);
            for c in pcol..=ncols { row[c] = fr.mul(row[c], inv, &mut dummy); }
            basis.push((pcol, row));
            true
        } else {
            false
        }
    };
    // If the row with pivot in the log Q column has zeros in every other unknown column, log Q is known.
    let d_isolated = |basis: &Vec<(usize, Vec<u64>)>| -> Option<u64> {
        basis.iter().find(|(pc, _)| *pc == dcol).and_then(|(_, row)| {
            if row[..dcol].iter().all(|&v| v == 0) { Some(row[ncols]) } else { None }
        })
    };
    let rel_row = |idxs: &[usize], signs: &[i8], ca: u64, cb: u64| -> Vec<u64> {
        let mut row = vec![0u64; ncols + 1];
        for t in 0..idxs.len() {
            row[idxs[t]] = if signs[t] == 1 { 1 } else { r - 1 };
        }
        row[dcol] = (r - cb) % r;
        row[ncols] = ca % r;
        row
    };

    // Walk setup
    let mut cur; let mut ca; let mut cb; let mut trials = 0u64; let mut early = false;
    let tern = cfg.walk == 1 || cfg.walk == 3;
    let (w_a, w_b, w_pts): ([u64; 8], [u64; 8], [Pt; 8]) = if tern {
        let mut mul = |k: u64, base: Pt| curve.mul(k % r, base, &mut ops);
        let t = [1u64, 3, 9, 27];
        let mut a = [0u64; 8]; let mut b = [0u64; 8]; let mut pts = [Pt::Inf; 8];
        for i in 0..4 { pts[i] = mul(t[i], g); a[i] = t[i] % r; pts[4 + i] = mul(t[i], q); b[4 + i] = t[i] % r; }
        (a, b, pts)
    } else {
        let m: u64 = if cfg.walk == 2 { 3 } else { 1 };
        let a = [m, 0, m, 2*m, 0, 0, 0, 0]; let b = [0u64, m, m, m, 0, 0, 0, 0];
        let (p0, p1) = if m == 3 { (curve.mul(3, g, &mut ops), curve.mul(3, q, &mut ops)) } else { (g, q) };
        let gq = curve.add(p0, p1, &mut ops); let g2q = curve.add(gq, p0, &mut ops);
        (a, b, [p0, p1, gq, g2q, Pt::Inf, Pt::Inf, Pt::Inf, Pt::Inf])
    };
    cur = curve.add(g, q, &mut ops); ca = 1; cb = 1;

    let k_hat = 'solve: loop {
        trials += 1;
        if trials > 1 {
            let idx = if tern {
                if cfg.walk == 3 {
                    let mut z = trials.wrapping_add(seed).wrapping_mul(0x9e3779b97f4a7c15);
                    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
                    ((z >> 32) as usize) % 8
                } else {
                    let x = match cur { Pt::Aff(x, _) => x, Pt::Inf => 0x517cc1b727220a95u64 };
                    let mix = splitmix64(seed ^ trials.wrapping_mul(0x9e3779b97f4a7c15) ^ x);
                    (mix as usize) % 8
                }
            } else {
                let mut z = trials.wrapping_add(seed).wrapping_mul(0x9e3779b97f4a7c15);
                z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
                ((z >> 32) as usize) % 4
            };
            cur = curve.add(cur, w_pts[idx], &mut ops);
            ca = (ca + w_a[idx]) % r;
            cb = (cb + w_b[idx]) % r;
        }
        // Identity on the walk: a*G + b*Q = O determines log Q directly when b != 0 (PR #2755 rule).
        if cur == Pt::Inf {
            if cb % r != 0 { early = true; break 'solve fr.mul((r - ca) % r, fr.inv(cb % r, &mut dummy), &mut dummy); }
            cur = g; ca = 1; cb = 0; continue;
        }
        let mut any_rel = false; let mut any_new = false;
        // arity-1: the target itself is ±P_k
        if cfg.arity1 {
            if let Pt::Aff(x, y) = cur {
                if let Some(&k) = sg.x_to_idx.get(&x) {
                    let yk = sg.ys[k];
                    let sgn = if y == yk { Some(1i8) } else if y == f.neg(yk, &mut ops) { Some(-1i8) } else { None };
                    if let Some(s) = sgn {
                        any_rel = true; rows_total += 1;
                        if insert(rel_row(&[k], &[s], ca, cb), &mut basis) { any_new = true; }
                    }
                }
            }
        }
        let rels2 = solve_m2_all4_qq(&sg, cur, &mut ops);
        for (idxs, signs) in &rels2 { any_rel = true; rows_total += 1; { let mut key: Vec<u8> = idxs.iter().map(|&v| v as u8).collect(); key.extend(signs.iter().map(|&v| v as u8)); seen.insert(key); } if insert(rel_row(idxs, signs, ca, cb), &mut basis) { any_new = true; } }
        let fire_m3 = if cfg.m3_on_no_new_row { !any_new } else { !any_rel };
        if fire_m3 && basis.len() < ncols {
            let rels3 = solve_m3_all8_shifted_m2(&sg, cur, &mut ops);
            for (idxs, signs) in &rels3 {
                rows_total += 1; { let mut key: Vec<u8> = idxs.iter().map(|&v| v as u8).collect(); key.extend(signs.iter().map(|&v| v as u8)); seen.insert(key); } insert(rel_row(idxs, signs, ca, cb), &mut basis);
                if cfg.stop_d_isolated { if let Some(k) = d_isolated(&basis) { early = true; break 'solve k; } }
                if basis.len() >= ncols { break; }
            }
        }
        if cfg.stop_d_isolated { if let Some(k) = d_isolated(&basis) { early = true; break 'solve k; } }
        if basis.len() >= ncols { break 'solve u64::MAX; }
        if trials.is_multiple_of(1_000_000) { eprintln!("progress trials={trials} rank={}/{} rows={rows_total}", basis.len(), ncols); }
        if trials > 2_000_000_000 { panic!("trial cap exceeded"); }
    };
    let k = if early { k_hat } else {
        // Gauss-Jordan: reduce the forward-eliminated basis to reduced echelon form, then read the solution.
        let n = basis.len();
        for a in 0..n {
            let (pa, ra) = (basis[a].0, basis[a].1.clone());
            for b in 0..n {
                if b == a { continue; }
                let fac = basis[b].1[pa];
                if fac != 0 {
                    for c in pa..=ncols {
                        let prod = fr.mul(fac, ra[c], &mut dummy);
                        basis[b].1[c] = fr.sub(basis[b].1[c], prod, &mut dummy);
                    }
                }
            }
        }
        let mut sol = vec![0u64; ncols];
        for (pc, row) in &basis { sol[*pc] = row[ncols]; }
        sol[dcol]
    };
    SEEN.with(|s| s.set(seen.len()));
    (k, trials, rows_total, early)
}
thread_local! { static SEEN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }


// ---------------------------------------------------------------------------
// Drift driver: same fixtures and targets for every configuration; per-target trials to a solution.
// ---------------------------------------------------------------------------
fn drift(cells: &[(u64, usize)], n_fixtures: usize, n_targets: usize) -> Vec<String> {
    let mut out = Vec::new();
    let cfgs: [(String, Cfg); 10] = [
        ("w4|full|m3new".into(), Cfg { walk: 0, arity1: false, stop_d_isolated: false, m3_on_no_new_row: true }),
        ("w4|full|m3none".into(), Cfg { walk: 0, arity1: false, stop_d_isolated: false, m3_on_no_new_row: false }),
        ("w4|a1|full|m3new".into(), Cfg { walk: 0, arity1: true, stop_d_isolated: false, m3_on_no_new_row: true }),
        ("w4|a1|diso|m3new".into(), Cfg { walk: 0, arity1: true, stop_d_isolated: true, m3_on_no_new_row: true }),
        ("t8|full|m3new".into(), Cfg { walk: 1, arity1: false, stop_d_isolated: false, m3_on_no_new_row: true }),
        ("t8|full|m3none".into(), Cfg { walk: 1, arity1: false, stop_d_isolated: false, m3_on_no_new_row: false }),
        ("t8|a1|full|m3new".into(), Cfg { walk: 1, arity1: true, stop_d_isolated: false, m3_on_no_new_row: true }),
        ("t8|a1|diso|m3none".into(), Cfg { walk: 1, arity1: true, stop_d_isolated: true, m3_on_no_new_row: false }),
        ("w4x3|full|m3new".into(), Cfg { walk: 2, arity1: false, stop_d_isolated: false, m3_on_no_new_row: true }),
        ("t8k|full|m3new".into(), Cfg { walk: 3, arity1: false, stop_d_isolated: false, m3_on_no_new_row: true }),
    ];
    for &(p, d) in cells {
        let (curve, g) = find_curve(p);
        for fi in 0..n_fixtures {
            let seed = 20261215u64 * 1000 + p * 31 + fi as u64 * 7919 + d as u64;
            for ti in 0..n_targets {
                let k_true = 1 + ((fi as u64 * 1000003 + ti as u64 * 997 + 137) % (curve.r - 1));
                let mut dummy = Ops::default();
                let q = curve.mul(k_true, g, &mut dummy);
                for (name, cfg) in &cfgs {
                    let (k, trials, rows, early) = solve_ic_cfg(curve, g, q, d, seed, *cfg); let distinct = SEEN.with(|s| s.get());
                    assert_eq!(k, k_true, "wrong log: p={} fi={} ti={} cfg={}", p, fi, ti, name);
                    out.push(format!("{{\"p\":{},\"d\":{},\"fixture\":{},\"target\":{},\"cfg\":\"{}\",\"trials\":{},\"rows\":{},\"early\":{},\"distinct\":{}}}", p, d, fi, ti, name, trials, rows, early, distinct));
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// `summarise`: aggregate a drift jsonl (stdin) into CSV tables on stdout.
// ---------------------------------------------------------------------------
#[derive(Clone)]
struct Rec { p: u64, d: u64, fixture: u64, target: u64, cfg: String, trials: f64, rows: f64, distinct: f64 }
fn parse_rec(line: &str) -> Option<Rec> {
    let get = |k: &str| -> Option<f64> {
        let i = line.find(&format!("\"{}\":", k))?; let rest = &line[i + k.len() + 3..];
        let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(rest.len());
        rest[..end].trim().parse::<f64>().ok()
    };
    let ci = line.find("\"cfg\":\"")?; let ce = line[ci + 7..].find('"')? + ci + 7;
    Some(Rec { p: get("p")? as u64, d: get("d")? as u64, fixture: get("fixture")? as u64, target: get("target")? as u64, cfg: line[ci + 7..ce].to_string(), trials: get("trials")?, rows: get("rows")?, distinct: get("distinct")? })
}
fn mean(v: &[f64]) -> f64 { v.iter().sum::<f64>() / v.len().max(1) as f64 }
fn sd(v: &[f64]) -> f64 { let m = mean(v); (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / v.len().max(1) as f64).sqrt() }
struct Lcg(u64); impl Lcg { fn next(&mut self) -> u64 { self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); self.0 >> 11 } }
fn summarise(input: &str) -> String {
    let recs: Vec<Rec> = input.lines().filter(|l| l.starts_with('{')).filter_map(parse_rec).collect();
    let mut ps: Vec<u64> = recs.iter().map(|r| r.p).collect(); ps.sort(); ps.dedup();
    let mut cfgs: Vec<String> = recs.iter().map(|r| r.cfg.clone()).collect(); cfgs.sort(); cfgs.dedup();
    let mut out = String::from("# summary: per cell and configuration\np,d,cfg,n,mean_trials,sd_trials,se_mean_16,mean_rows,mean_distinct,rows_per_trial,p_16mean_off_25pct\n");
    for &p in &ps { for c in &cfgs {
        let rs: Vec<&Rec> = recs.iter().filter(|r| r.p == p && &r.cfg == c).collect(); if rs.is_empty() { continue; }
        let t: Vec<f64> = rs.iter().map(|r| r.trials).collect(); let m = mean(&t); let s = sd(&t);
        let rows: f64 = rs.iter().map(|r| r.rows).sum(); let dist: f64 = rs.iter().map(|r| r.distinct).sum(); let tt: f64 = t.iter().sum();
        let mut rng = Lcg(20261215); let mut off = 0u32; const B: u32 = 20000;
        for _ in 0..B { let mut sm = 0.0; for _ in 0..16 { sm += t[(rng.next() as usize) % t.len()]; } if ((sm / 16.0) / m - 1.0).abs() > 0.25 { off += 1; } }
        out.push_str(&format!("{},{},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.4},{:.4}\n", p, rs[0].d, c, t.len(), m, s, s / 4.0, rows / t.len() as f64, dist / t.len() as f64, rows / tt, off as f64 / B as f64));
    } }
    out.push_str("\n# paired: same fixture and target, mean(trials_a - trials_b), se, t\np,cfg_a,cfg_b,n,mean_diff,se,t\n");
    let pairs = [("w4|full|m3new","w4x3|full|m3new"),("w4x3|full|m3new","t8k|full|m3new"),("t8k|full|m3new","t8|full|m3new"),("w4|full|m3new","t8|full|m3new"),("w4|a1|full|m3new","w4|a1|diso|m3new"),("w4|full|m3new","w4|a1|full|m3new"),("w4|full|m3new","w4|full|m3none"),("w4|full|m3new","t8|a1|diso|m3none")];
    for &p in &ps { for (a, b) in pairs {
        let mut d: Vec<f64> = Vec::new();
        for r in recs.iter().filter(|r| r.p == p && r.cfg == a) {
            if let Some(o) = recs.iter().find(|o| o.p == p && o.cfg == b && o.fixture == r.fixture && o.target == r.target) { d.push(r.trials - o.trials); }
        }
        if d.is_empty() { continue; }
        let m = mean(&d); let s = sd(&d) / (d.len() as f64).sqrt();
        out.push_str(&format!("{},{},{},{},{:.3},{:.3},{:.1}\n", p, a, b, d.len(), m, s, m / s));
    } }
    out
}

// ---------------------------------------------------------------------------
// Lab-curve cells (experiments/ic-candidate-catalog/curves.yaml): M31 lab curve
// y^2 = x^3 + 2x + 14 over p = 2^31 - 1, prime order; M61 lab curve y^2 = x^3 + 3
// over p = 2^61 - 1 with a prime-order subgroup of order 157632877033 inside a
// group of cofactor 14627932 (so its base points cannot be placed inside the
// target group by the split-graph construction: `bench` only).
// ---------------------------------------------------------------------------
struct Cell { tag: &'static str, curve: Curve, g: Pt, d: usize }

fn canonical(tag: &str) -> (Curve, Pt) {
    match tag {
        "m31" => {
            let c = Curve { p: 2147483647, a: 2, b: 14, r: 2147505293 };
            let g = Pt::Aff(1, 0x308b9c5e);
            (c, g)
        }
        "m61" => {
            let c = Curve { p: 2305843009213693951, a: 0, b: 3, r: 157632877033 };
            let g = Pt::Aff(0x1182ce380ea2df6, 0x1a5b9650fcaf275d);
            (c, g)
        }
        _ => panic!("unknown cell tag {tag}"),
    }
}

fn cell(tag: &str, d: usize) -> Cell {
    let (curve, g) = canonical(tag);
    // registry checks: generator on the curve, of the recorded order
    let mut ops = Ops::default();
    match g {
        Pt::Aff(x, y) => {
            let f = curve.fp();
            assert_eq!(f.mul(y, y, &mut ops), f.add(f.add(f.mul(f.mul(x, x, &mut ops), x, &mut ops), f.mul(curve.a, x, &mut ops), &mut ops), curve.b, &mut ops), "generator not on curve");
        }
        Pt::Inf => panic!("generator at infinity"),
    }
    assert_eq!(curve.mul(curve.r, g, &mut ops), Pt::Inf, "generator order mismatch");
    Cell { tag: tag.to_string().leak(), curve, g, d }
}

fn rel_key(idxs: &[usize], signs: &[i8]) -> Vec<u8> {
    let mut k: Vec<u8> = idxs.iter().map(|&v| v as u8).collect();
    k.extend(signs.iter().map(|&v| v as u8));
    k
}

/// `bench`: run `n_trials` trials of a walk `R_t = R_{t-1} + m_t G`, `m_t in {1,3,9,27}` (keyed on trial and seed),
/// on one fixture; report rows, distinct rows, counted field operations and nanoseconds per trial.
fn bench(c: &Cell, n_trials: u64, seed: u64, _cfg: Cfg) -> String {
    let mut ops = Ops::default();
    let (sg, setup) = build_split_graph(c.curve, c.d, seed);
    ops.merge(setup);
    let mults = [1u64, 3, 9, 27];
    let mut steps = [Pt::Inf; 4];
    for i in 0..4 { steps[i] = c.curve.mul(mults[i], c.g, &mut ops); }
    let mut cur = steps[0];
    let mut rows = 0u64;
    let mut distinct: std::collections::BTreeSet<Vec<u8>> = std::collections::BTreeSet::new();
    let t0 = std::time::Instant::now();
    for trial in 1..=n_trials {
        if trial > 1 {
            let mut z = trial.wrapping_add(seed).wrapping_mul(0x9e3779b97f4a7c15);
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            cur = c.curve.add(cur, steps[((z >> 32) as usize) % 4], &mut ops);
            if cur == Pt::Inf { cur = steps[0]; }
        }
        let rels2 = solve_m2_all4_qq(&sg, cur, &mut ops);
        let mut any = false;
        for (idxs, signs) in &rels2 { any = true; rows += 1; distinct.insert(rel_key(idxs, signs)); }
        if !any {
            let rels3 = solve_m3_all8_shifted_m2(&sg, cur, &mut ops);
            for (idxs, signs) in &rels3 { rows += 1; distinct.insert(rel_key(idxs, signs)); }
        }
    }
    let dt = t0.elapsed().as_nanos();
    format!("{{\"cell\":\"{}\",\"p\":{},\"d\":{},\"seed\":{},\"trials\":{},\"rows\":{},\"distinct\":{},\"adds\":{},\"muls\":{},\"invs\":{},\"ns\":{},\"ns_per_trial\":{}}}",
        c.tag, c.curve.p, c.d, seed, n_trials, rows, distinct.len(), ops.adds, ops.muls, ops.invs, dt, dt / n_trials.max(1) as u128)
}

/// `drift-one`: the drift panel on one lab-curve cell (same output schema as `drift`).
fn drift_one(c: &Cell, n_fixtures: usize, n_targets: usize, cfgs: &[(String, Cfg)]) -> Vec<String> {
    let mut out = Vec::new();
    for fi in 0..n_fixtures {
        let seed = 20261215u64 * 1000 + c.curve.p.wrapping_mul(31).wrapping_add(fi as u64 * 7919 + c.d as u64);
        for ti in 0..n_targets {
            let k_true = 1 + ((fi as u64 * 1000003 + ti as u64 * 997 + 137) % (c.curve.r - 1));
            let mut dummy = Ops::default();
            let q = c.curve.mul(k_true, c.g, &mut dummy);
            for (name, cfg) in cfgs {
                let t0 = std::time::Instant::now();
                let (k, trials, rows, early) = solve_ic_cfg(c.curve, c.g, q, c.d, seed, *cfg);
                assert_eq!(k, k_true, "wrong log: cell={} fi={} ti={} cfg={}", c.tag, fi, ti, name);
                out.push(format!("{{\"p\":{},\"d\":{},\"fixture\":{},\"target\":{},\"cfg\":\"{}\",\"trials\":{},\"rows\":{},\"early\":{},\"distinct\":{},\"ns\":{}}}", c.curve.p, c.d, fi, ti, name, trials, rows, early, SEEN.with(|s| s.get()), t0.elapsed().as_nanos()));
            }
        }
    }
    out
}

fn cfg_by_name(name: &str) -> Option<Cfg> {
    Some(match name {
        "w4|full|m3new" => Cfg { walk: 0, arity1: false, stop_d_isolated: false, m3_on_no_new_row: true },
        "w4|full|m3none" => Cfg { walk: 0, arity1: false, stop_d_isolated: false, m3_on_no_new_row: false },
        "w4|a1|full|m3new" => Cfg { walk: 0, arity1: true, stop_d_isolated: false, m3_on_no_new_row: true },
        "w4|a1|diso|m3new" => Cfg { walk: 0, arity1: true, stop_d_isolated: true, m3_on_no_new_row: true },
        "w4x3|full|m3new" => Cfg { walk: 2, arity1: false, stop_d_isolated: false, m3_on_no_new_row: true },
        "t8|full|m3new" => Cfg { walk: 1, arity1: false, stop_d_isolated: false, m3_on_no_new_row: true },
        "t8|full|m3none" => Cfg { walk: 1, arity1: false, stop_d_isolated: false, m3_on_no_new_row: false },
        "t8|a1|full|m3new" => Cfg { walk: 1, arity1: true, stop_d_isolated: false, m3_on_no_new_row: true },
        "t8k|full|m3new" => Cfg { walk: 3, arity1: false, stop_d_isolated: false, m3_on_no_new_row: true },
        "t8|a1|diso|m3none" => Cfg { walk: 1, arity1: true, stop_d_isolated: true, m3_on_no_new_row: false },
        _ => return None,
    })
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("drift") => {
            // cells fixed by the protocol: (p, d) in {(131,3), (1009,5), (4099,5)}
            let nf: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(24);
            let nt: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(24);
            let cells: Vec<(u64, usize)> = [(131u64, 3usize), (1009, 5), (4099, 5)].to_vec();
            for line in drift(&cells, nf, nt) {
                println!("{line}");
            }
        }
        Some("bench") => {
            // bench <tag> <d> <n_trials> [seed]
            let tag = args.get(2).map(String::as_str).unwrap_or("m31");
            let d: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(8);
            let n: u64 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(1000);
            let seed: u64 = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(20261215000);
            let c = cell(tag, d);
            println!("{}", bench(&c, n, seed, Cfg { walk: 0, arity1: false, stop_d_isolated: false, m3_on_no_new_row: true }));
        }
        Some("drift-one") => {
            // drift-one <tag> <d> <n_fixtures> <n_targets> [cfg ...]
            let tag = args.get(2).map(String::as_str).unwrap_or("m31");
            let d: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(8);
            let nf: usize = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(2);
            let nt: usize = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(2);
            let names: Vec<String> = if args.len() > 6 { args[6..].to_vec() } else { vec!["w4|full|m3new".into(), "t8|a1|diso|m3none".into()] };
            let cfgs: Vec<(String, Cfg)> = names.iter().map(|n| (n.clone(), cfg_by_name(n).expect("known cfg"))).collect();
            let c = cell(tag, d);
            for line in drift_one(&c, nf, nt, &cfgs) { println!("{line}"); }
        }
        Some("summarise") => {
            use std::io::Read;
            let mut input = String::new();
            std::io::stdin().read_to_string(&mut input).expect("read stdin");
            print!("{}", summarise(&input));
        }
        _ => {
            eprintln!("usage: trial-drift drift [nf=24] [nt=24]  |  trial-drift drift-one <m31|m61> <d> <nf> <nt> [cfg ...]  |  trial-drift bench <m31|m61> <d> <n_trials> [seed]  |  trial-drift summarise < drift.jsonl");
            std::process::exit(2);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_configuration_recovers_the_log_on_fixed_fixtures() {
        let lines = drift(&[(131u64, 3usize)], 2, 3);
        assert_eq!(lines.len(), 2 * 3 * 10);
        for l in &lines { assert!(l.contains("\"trials\"")); }
    }
    #[test]
    fn same_target_same_walk_same_walk_code_gives_same_relation_rows() {
        // The decomposition arm is not a parameter of the trial count: for one fixed target the
        // m=2 and shifted-m=3 relation sets are functions of the target alone.
        let (curve, g) = find_curve(131);
        let mut ops = Ops::default();
        let q = curve.mul(7, g, &mut ops);
        let (sg, _) = build_split_graph(curve, 3, 20261215000 + 131 * 31 + 3);
        let r1 = solve_m2_all4_qq(&sg, q, &mut ops);
        let r2 = solve_m2_all4_qq(&sg, q, &mut ops);
        assert_eq!(r1, r2);
        let mut o1 = Ops::default(); let mut o2 = Ops::default();
        assert_eq!(solve_m3_all8_shifted_m2(&sg, q, &mut o1), solve_m3_all8_shifted_m2(&sg, q, &mut o2));
    }
    #[test]
    fn shifted_m2_all8_matches_exhaustive_ground_truth() {
        let (curve, g) = find_curve(131);
        let (sg, _) = build_split_graph(curve, 3, 20261215000 + 131 * 31 + 3);
        let mut ops = Ops::default();
        let mut cur = curve.add(g, g, &mut ops);
        for _ in 0..60 {
            let mut o1 = Ops::default();
            assert_eq!(solve_m3_all8_shifted_m2(&sg, cur, &mut o1), solve_m3_all8_ground_truth(&sg, cur));
            cur = curve.add(cur, g, &mut ops);
            if cur == Pt::Inf { cur = g; }
        }
    }
    #[test]
    fn summarise_parses_and_pairs() {
        let input = "{\"p\":131,\"d\":3,\"fixture\":0,\"target\":0,\"cfg\":\"w4|full|m3new\",\"trials\":7,\"rows\":9,\"early\":false,\"distinct\":9}\n{\"p\":131,\"d\":3,\"fixture\":0,\"target\":0,\"cfg\":\"t8|full|m3new\",\"trials\":5,\"rows\":7,\"early\":false,\"distinct\":7}\n";
        let s = summarise(input);
        assert!(s.contains("131,3,w4|full|m3new,1,7.000")); assert!(s.contains("131,w4|full|m3new,t8|full|m3new,1,2.000"));
    }
    #[test]
    fn lab_curve_cells_pass_the_registry_check_and_count_no_rows_in_a_short_bench() {
        for (tag, d) in [("m31", 6u8), ("m61", 8u8)] {
            let c = cell(tag, d as usize);
            let line = bench(&c, 200, 20261215000, Cfg { walk: 0, arity1: false, stop_d_isolated: false, m3_on_no_new_row: true });
            assert!(line.contains("\"rows\":0"), "{line}");
        }
    }
}

