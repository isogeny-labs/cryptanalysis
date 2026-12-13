//! Exact small primary subgroup constraints on the residual Weil polynomial.
use super::{
    geometry, one, params,
    rank::{independent, sample, Point},
    reduce, z, Curve, Row, Space, N,
};
use sha2::{Digest, Sha256};
fn add(c: &Curve, a: &Space, b: &Space) -> Space {
    c.flip_sum(&c.flip_sum(a, b), &c.zero())
}
pub(super) fn combine(c: &Curve, v: &[Space], w: &Row) -> Space {
    assert_eq!(v.len(), w.len());
    let mut sum = c.zero();
    for (d, x) in v.iter().zip(w) {
        if x != &z() {
            sum = add(c, &sum, &c.multiple(d, x));
        }
    }
    sum
}
// Each projective vector has first nonzero coordinate one.
// Test the suffix sum against the negative leading term.
fn relations(c: &Curve, v: &[Space], l: u32) -> Vec<Row> {
    let p = N::from(l);
    assert!(v.iter().all(|x| c.principal(x, &p)));
    let mut rel = vec![];
    let mut tails = vec![(vec![], c.zero())];
    for (i, d) in v.iter().enumerate().rev() {
        for (w, a) in &tails {
            if c.trivial(&c.flip_sum(d, a)) {
                let mut row = vec![z(); i];
                row.push(one());
                row.extend(w.clone());
                rel.push(row);
            }
        }
        if i > 0 {
            let mut next = vec![];
            for (w, mut a) in tails {
                for j in 0..l {
                    let mut row = vec![N::from(j)];
                    row.extend(w.clone());
                    next.push((row, a.clone()));
                    if j + 1 < l {
                        a = add(c, &a, d);
                    }
                }
            }
            tails = next;
        }
    }
    if rel.is_empty() {
        return rel;
    }
    let count = rel.len();
    let b = reduce(rel, &p).0;
    assert_eq!(
        count,
        (l as usize).pow(b.len() as u32).saturating_sub(1) / (l as usize - 1)
    );
    b
}
fn nine(c: &Curve, v: &[Space]) -> (usize, usize) {
    let triples: Vec<_> = v.iter().map(|d| c.multiple(d, &3u8.into())).collect();
    let k = relations(c, &triples, 3);
    println!("relations_on_triples={k:?}");
    let r = v.len() - k.len();
    let mut torsion = triples;
    torsion.extend(k.iter().map(|row| combine(c, v, row)));
    let h = relations(c, &torsion, 3);
    println!("relations_on_lifts={h:?}");
    (r, torsion.len() - h.len())
}
pub(super) fn inputs224() -> (Curve, N, Vec<Space>) {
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
    assert_eq!(&m % 99u8, z());
    let mut inputs = vec![c.witness(z(), first, base.clone())];
    for group in 0..3 {
        let points: [Point; 3] = std::array::from_fn(|i| sample(&c, &base, streams[3 * group + i]));
        assert!(independent(&points[0], &points[1], &points[2], &c.p));
        let [a, b, d] = points.map(|(x, y)| c.witness(x, y, base.clone()));
        let sum = c.flip_sum(&c.flip_sum(&a, &b), &c.flip_sum(&d, &c.zero()));
        inputs.push(sum);
    }
    (c, m, inputs)
}
/// Check the three fixed sums at 47.
///
/// # Panics
/// On invalid inputs, unexpected field parameters or arithmetic failure.
pub fn replay47() {
    let (c, m, inputs) = inputs224();
    assert_eq!(&m % 2209u32, N::from(282u32));
    assert_eq!(&c.p % 47u8, N::from(21u8));
    let mut v = vec![];
    for (i, x) in inputs[1..].iter().enumerate() {
        let d = c.multiple(x, &(&m / 47u8));
        println!("sum={} zero={}", i + 1, c.trivial(&d));
        v.push(d);
    }
    assert_eq!(v.len(), 3);
    let k = relations(&c, &v, 47);
    println!(
        "directions={} rank={} relations={k:?}",
        1 + 47 + 47 * 47,
        3 - k.len()
    );
}
/// Replay the four fixed inputs and print exact primary subgroup sizes.
///
/// # Panics
/// On invalid input, wrong orders or failed dimension checks.
pub fn replay() {
    let (c, m, inputs) = inputs224();
    let mut projected = vec![];
    for (i, a) in inputs.iter().enumerate() {
        let d = c.multiple(a, &(&m / 99u8));
        assert!(c.principal(&d, &99u8.into()));
        projected.push(d);
        println!("input={i} projection checked");
    }
    let v: Vec<_> = projected
        .iter()
        .map(|x| c.multiple(x, &11u8.into()))
        .collect();
    let (r, s) = nine(&c, &v);
    assert!(r <= s && s <= 4);
    println!(
        "rank_3G={r} rank_G3={s} size_3={}",
        3usize.pow((r + s) as u32)
    );
    let w: Vec<_> = projected[..3]
        .iter()
        .map(|x| c.multiple(x, &9u8.into()))
        .collect();
    let k = relations(&c, &w, 11);
    println!(
        "eleven_relations={k:?} size_11={}",
        11usize.pow((3 - k.len()) as u32)
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn even_the_full_small_cofactor_allows_another_trace() {
        let (p, n) = params(false);
        let abs_t = &p + one() - &n;
        let m = &p + one() + &abs_t;
        let q = super::super::num("177594041488131583478651368420021457");
        let h = &m / &q;
        assert_eq!(&q * &h, m);
        assert_eq!(&h % 4653u32, z());
        assert_eq!(&h % 2u8, one());
        let delta = 2u8 * &h;
        assert!(delta < abs_t);
        let other = &abs_t - &delta;
        assert_ne!(abs_t, other);
        assert!(abs_t.pow(2) < 4u8 * &p && other.pow(2) < 4u8 * &p);
        let alt_m = &p + one() + &other;
        assert_eq!(&alt_m % &h, z());
        assert_ne!(&alt_m % &q, z());
        assert_eq!((&p + one() - &other) % &n, delta);
        assert_eq!(&abs_t % 2u8, &other % 2u8);
    }
    #[test]
    fn residual_constraints_admit_a_shift() {
        let (p, n) = params(false);
        let abs_t = &p + one() - n;
        let m = &p + one() + &abs_t;
        let shift = 2i64 * 9 * 11 * 47;
        let a = -2 * shift;
        let b = shift * shift;
        assert_eq!(a % (66 * 47), 0);
        assert_eq!(b % (13068 * 47 * 47), 0);
        assert_eq!((b + 36 * a) % 81, 0);
        assert_eq!(&m % 81u8, N::from(36u8));
        assert!(abs_t.pow(2) < 4u8 * &p);
        let alt = &abs_t - N::from(shift.unsigned_abs());
        assert!(alt != abs_t && alt.pow(2) < 4u8 * &p);
        assert_eq!((&m - N::from(shift.unsigned_abs())) % 4653u32, z());
        assert_ne!(39204 % 2209, 0);
    }
    #[test]
    fn duplicate_and_counted_order() {
        // #2754, F3 Fermat, L(1)=64. Two hyperflexes give a class
        // killed by four and not by two (a plane quartic has no g^1_2).
        let c = Curve::new(
            3u8.into(),
            vec![(4, 0, one()), (0, 4, one()), (0, 0, 2u8.into())],
        );
        let x = c.witness(one(), z(), one());
        assert!(c.principal(&x, &64u8.into()));
        let d = c.multiple(&x, &2u8.into());
        assert!(!c.trivial(&d));
        assert!(c.principal(&d, &2u8.into()));
        assert_eq!(relations(&c, &[d.clone(), d], 2), vec![vec![one(), one()]]);
        assert_eq!(nine(&c, &[c.zero(), c.zero()]), (0, 0));
        assert!(c.trivial(&add(&c, &x, &c.multiple(&x, &3u8.into()))));
    }
}
