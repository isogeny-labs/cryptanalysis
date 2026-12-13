//! Restriction of translated cubed theta sections to pairs of points.
use super::{basis, geometry, kernel, reduce, z, Curve, Row, Space, N};
use sha2::{Digest, Sha256};
pub(super) fn families(p: &N) -> Vec<Space> {
    let data = include_str!("../../../../research/p224_contact_20261213/expected.txt");
    assert_eq!(
        format!("{:x}", Sha256::digest(data)),
        "a134fde3b3267b6fb38a587805b8623345ff62fe0585245208aab305eb478e35"
    );
    let mut out = vec![];
    for line in data.lines().filter(|s| s.starts_with("index=")) {
        let (id, values) = line.split_once(" sections=").unwrap();
        assert_eq!(id, format!("index={}", out.len() + 1));
        let u: Space = values
            .trim_matches(&['[', ']'][..])
            .split("], [")
            .map(|v| v.split(", ").map(|s| s.parse::<N>().unwrap()).collect())
            .collect();
        assert_eq!(u.len(), 4);
        assert!(u.iter().all(|v| v.len() == 10 && v.iter().all(|x| x < p)));
        out.push(u);
    }
    assert_eq!(out.len(), 26);
    out
}
fn tensor(u: &Space, p: &N) -> Space {
    let mut a = vec![vec![z(); 10]; 10];
    for (i, r) in a.iter_mut().enumerate() {
        for (j, x) in r.iter_mut().enumerate() {
            *x = (&u[0][i] * &u[3][j]
                + (p - &u[1][i]) * &u[2][j] * 3u8
                + &u[2][i] * &u[1][j] * 3u8
                + (p - &u[3][i]) * &u[0][j])
                % p;
        }
    }
    a
}
fn pairs() -> Vec<(usize, usize)> {
    (0..10)
        .flat_map(|i| (i + 1..10).map(move |j| (i, j)))
        .collect()
}
// Tangent derivative in the second variable along (F_y,-F_x).
fn gaussian(c: &Curve) -> Space {
    let mons = basis(3);
    pairs()
        .iter()
        .map(|&(i, j)| {
            let (a, b) = mons[i];
            let (d, e) = mons[j];
            let mut row = vec![z(); 46];
            for (x, y, k) in &c.terms {
                let s = (d as i32 - a as i32) * (*y as i32) - (e as i32 - b as i32) * (*x as i32);
                if s == 0 {
                    continue;
                }
                let weight = if s < 0 {
                    &c.p - s.unsigned_abs()
                } else {
                    N::from(s.unsigned_abs())
                };
                for (l, v) in c.monomial(a + d + x - 1, b + e + y - 1) {
                    row[l] += k * &weight * v;
                }
            }
            for x in &mut row {
                *x %= &c.p;
            }
            row
        })
        .collect()
}
fn annihilates(x: &Row, rows: &Space, p: &N) -> bool {
    assert_eq!(x.len(), rows.len());
    (0..rows[0].len()).all(|i| x.iter().zip(rows).map(|(a, r)| a * &r[i]).sum::<N>() % p == z())
}
/// Compute the exact translated-section restriction space.
///
/// # Panics
/// On input mismatch, failed diagonal checks or rank outside the geometric bound.
pub fn replay() {
    let (c, _) = geometry(false);
    let p = &c.p;
    let g = gaussian(&c);
    let gr = reduce(g.clone(), p).1.len();
    let mut rows = vec![vec![z(); 45]];
    let mut seen = std::collections::BTreeSet::new();
    for u in families(p) {
        let a = tensor(&u, p);
        assert!((0..10).all(|i| (0..10).all(|j| (&a[i][j] + &a[j][i]) % p == z())));
        assert_eq!(reduce(a.clone(), p).1.len(), 4);
        let v: Row = pairs().iter().map(|&(i, j)| a[i][j].clone()).collect();
        assert!(annihilates(&v, &g, p));
        assert!(seen.insert(reduce(vec![v.clone()], p).0));
        rows.push(v);
    }
    let trans: Space = (0..45)
        .map(|j| rows.iter().map(|r| r[j].clone()).collect())
        .collect();
    let piv = reduce(trans.clone(), p).1;
    let rel = kernel(trans, p);
    println!(
        "gaussian_rank={gr} dimension={} span={} relations={} independent={piv:?}",
        45 - gr,
        piv.len(),
        rel.len()
    );
    assert!(piv.len() <= 19 && piv.len() + gr <= 45);
    assert_eq!(piv.len() + rel.len(), 27);
    for r in rel {
        assert!(annihilates(&r, &rows, p));
        println!("relation={r:?}");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn perturb_alternating_tensor() {
        let (c, _) = geometry(false);
        let g = gaussian(&c);
        let a = tensor(&families(&c.p)[0], &c.p);
        let mut v: Row = pairs().iter().map(|&(i, j)| a[i][j].clone()).collect();
        assert!(annihilates(&v, &g, &c.p));
        v[0] += super::super::one();
        assert!(!annihilates(&v, &g, &c.p));
    }
}
