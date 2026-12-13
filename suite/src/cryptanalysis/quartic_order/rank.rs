//! Frozen, one-sided screen. Passing is statistical evidence only.
use super::{geometry, one, params, z, Curve, Row, N};
use sha2::{Digest, Sha256};
pub(super) type Point = (N, N);
fn trim(mut a: Row) -> Row {
    while a.last() == Some(&z()) {
        a.pop();
    }
    a
}
pub(super) fn div(mut a: Row, b: &Row, p: &N) -> (Row, Row) {
    let mut q = vec![z(); a.len()];
    let inv = b.last().unwrap().modinv(p).unwrap();
    while a.len() >= b.len() {
        let i = a.len() - b.len();
        let s = a.last().unwrap() * &inv % p;
        q[i] = s.clone();
        for (j, x) in b.iter().enumerate() {
            a[i + j] = (&a[i + j] + x * (p - &s)) % p;
        }
        a = trim(a);
    }
    (trim(q), a)
}
pub(super) fn gcd(mut a: Row, mut b: Row, p: &N) -> Row {
    while !b.is_empty() {
        let r = div(a, &b, p).1;
        a = b;
        b = r;
    }
    let k = a.last().unwrap().modinv(p).unwrap();
    a.into_iter().map(|x| x * &k % p).collect()
}
pub(super) fn power(base: Row, e: &N, f: &Row, p: &N) -> Row {
    let mul = |a: &Row, b: &Row| {
        let mut v = vec![z(); a.len() + b.len()];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                v[i + j] += x * y;
            }
        }
        div(trim(v.into_iter().map(|x| x % p).collect()), f, p).1
    };
    let mut h = vec![one()];
    for i in (0..e.bits()).rev() {
        h = mul(&h, &h);
        if e.bit(i) {
            h = mul(&h, &base);
        }
    }
    h
}
pub(super) fn minus(mut h: Row, i: usize, p: &N) -> Row {
    h.resize(h.len().max(i + 1), z());
    h[i] = (&h[i] + p - one()) % p;
    trim(h)
}
fn split(f: Row, p: &N) -> Row {
    if f.len() < 2 {
        return vec![];
    }
    if f.len() == 2 {
        return vec![(p - &f[0]) % p];
    }
    for b in 0u32..128 {
        let h = power(vec![N::from(b) % p, one()], &((p - one()) >> 1), &f, p);
        let g = gcd(f.clone(), minus(h, 0, p), p);
        if g.len() > 1 && g.len() < f.len() {
            let (q, r) = div(f, &g, p);
            assert!(r.is_empty());
            let mut roots = split(g, p);
            roots.extend(split(q, p));
            return roots;
        }
    }
    panic!("unresolved fiber")
}
pub(super) fn fiber(c: &Curve, y: &N) -> Row {
    let p = &c.p;
    let mut f = vec![z(); 5];
    for (i, j, a) in &c.terms {
        f[*i] = (&f[*i] + a * y.pow(*j as u32)) % p;
    }
    let fixed = minus(power(vec![z(), one()], p, &f, p), 1, p);
    let mut roots = split(gcd(f, fixed, p), p);
    roots.sort();
    assert!(roots.windows(2).all(|w| w[0] < w[1]));
    roots
}
pub(super) fn independent(a: &Point, b: &Point, c: &Point, p: &N) -> bool {
    let sub = |u: &N, v: &N| (p + u - v) % p;
    sub(&a.0, &c.0) * sub(&b.1, &c.1) % p != sub(&a.1, &c.1) * sub(&b.0, &c.0) % p
}
pub(super) fn sample(c: &Curve, q: &N, stream: &[u8]) -> Point {
    let width = c.p.bits().div_ceil(8) as usize;
    for (i, t) in stream.chunks_exact(width + 1).enumerate() {
        let y = N::from_bytes_be(&t[..width]);
        if y >= c.p || y == *q {
            continue;
        }
        let slot = usize::from(t[width] & 3);
        if let Some(x) = fiber(c, &y).get(slot) {
            println!("ticket={i} slot={slot} x={x} y={y}");
            return (x.clone(), y);
        }
    }
    panic!("stream exhausted")
}
/// Reproduce the committed sample and print the exact outcomes.
///
/// # Panics
/// On tape mismatch, sample degeneracy or failed arithmetic checks.
pub fn replay() {
    let tape = include_bytes!("../../../../research/quartic_rank_20261213/tape.bin");
    assert_eq!(tape.len(), 6336);
    assert_eq!(
        format!("{:x}", Sha256::digest(tape)),
        "a54b7646ca457f8b69f081eaf759aa12efc6660aca8953799f1508c738a122d4"
    );
    let streams: [&[u8]; 3] = std::array::from_fn(|i| &tape[2112 * i..2112 * (i + 1)]);
    assert!(streams[0] != streams[1] && streams[0] != streams[2] && streams[1] != streams[2]);
    let (c, [_, q]) = geometry(true);
    let (_, n) = params(true);
    let lower = &c.p + one() - (N::from(6u8) << 128usize) - N::from(8u8);
    let numerator = n.pow(2) * 6u8;
    assert!((&numerator << 253usize) < lower.pow(3));
    let points = streams.map(|s| sample(&c, &q, s));
    assert!(independent(&points[0], &points[1], &points[2], &c.p));
    let [a, b, d] = points.map(|(x, y)| c.witness(x, y, q.clone()));
    let ab = c.flip_sum(&a, &b);
    let neg = c.flip_sum(&d, &c.zero());
    let sum = c.flip_sum(&ab, &neg);
    let zero = c.trivial(&sum);
    let pass = c.principal(&sum, &n);
    let control = c.principal(&sum, &(&n + one()));
    println!("zero={zero} n_principal={pass} successor_principal={control}");
    if !pass {
        println!("cube_principal={}", c.principal(&sum, &n.pow(3)));
    }
    if pass {
        assert_eq!(control, zero);
    }
}

/// Replay the frozen P-224 panel.
///
/// # Panics
/// On malformed inputs, degenerate samples or inconsistent controls.
pub fn replay224() {
    let tape = include_bytes!("../../../../research/p224_rank_20261213/tape.bin");
    assert_eq!(tape.len(), 16704);
    assert_eq!(
        format!("{:x}", Sha256::digest(tape)),
        "99c9891a5b9a605794eef2a88fea7ff5da7dc5389d3a8c78bef2d6dd338af1f8"
    );
    let streams: [&[u8]; 9] = std::array::from_fn(|i| &tape[1856 * i..1856 * (i + 1)]);
    for (i, s) in streams.iter().enumerate() {
        assert!(!streams[..i].contains(s));
    }
    let (c, [first, base]) = geometry(false);
    let (_, n) = params(false);
    let m = (&c.p + one()) * 2u8 - n;
    let q = super::num("177594041488131583478651368420021457");
    assert_eq!(&m % &q, z());
    assert_ne!(&m % q.pow(2), z());
    let mut a = &m / 9u8;
    assert_eq!(&a * 9u8, m);
    let mut b = &c.p - one();
    while b != z() {
        (a, b) = (b.clone(), a % b);
    }
    assert_eq!(a, one());
    let lower = &c.p + one() - (N::from(6u8) << 112usize) - 8u8;
    let upper = N::from(27u8).pow(6) * 6u8 * (&m / 9u8).pow(3);
    assert!((upper << 95usize) < &q * lower.pow(3));
    let contact = c.witness(z(), first, base.clone());
    println!(
        "contact m={} m_over_q={}",
        c.principal(&contact, &m),
        c.principal(&contact, &(&m / &q))
    );
    let k = &m * 3u8;
    let mut accepted = true;
    for group in 0..3 {
        let points: [Point; 3] = std::array::from_fn(|i| sample(&c, &base, streams[3 * group + i]));
        assert!(independent(&points[0], &points[1], &points[2], &c.p));
        let [a, b, d] = points.map(|(x, y)| c.witness(x, y, base.clone()));
        let sum = c.flip_sum(&c.flip_sum(&a, &b), &c.flip_sum(&d, &c.zero()));
        let zero = c.trivial(&sum);
        let small = c.principal(&sum, &m);
        let pass = c.principal(&sum, &k);
        let control = c.principal(&sum, &(&k + one()));
        println!("zero={zero} m={small} triple_m={pass} successor={control}");
        assert!(!small || pass);
        assert!(!pass || control == zero);
        accepted &= !zero && pass && !control;
    }
    println!("accepted={accepted}");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn f5_tickets() {
        for (a, n) in [(3u8, 16usize), (4, 8)] {
            let c = Curve::new(
                5u8.into(),
                vec![(4, 0, one()), (0, 4, one()), (0, 0, a.into())],
            );
            let mut pts = vec![];
            for y in 0..5u8 {
                let roots = fiber(&c, &y.into());
                let brute: Row = (0..5u32)
                    .filter(|x| (x.pow(4) + u32::from(y).pow(4) + u32::from(a)) % 5 == 0)
                    .map(N::from)
                    .collect();
                assert_eq!(roots, brute);
                pts.extend(roots.into_iter().map(|x| (x, N::from(y))));
            }
            assert_eq!(pts.len(), n);
            let mut ordered = 0;
            let mut sets = std::collections::BTreeSet::new();
            for x in &pts {
                for y in &pts {
                    for z in &pts {
                        if independent(x, y, z, &c.p) {
                            ordered += 1;
                            let mut triple = [x, y, z];
                            triple.sort();
                            sets.insert(triple);
                        }
                    }
                }
            }
            assert!(ordered > 0);
            assert_eq!(ordered, 6 * sets.len());
        }
    }
}
