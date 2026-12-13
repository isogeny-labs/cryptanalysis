//! Keep the arithmetic and loop order of the pinned evaluation::filter.
//! Count a selected multiset once at each of its distinct nodes.
use super::*;
pub struct Scan {
    pub points: Vec<Point>,
    pub marked: Vec<u64>,
    pub residual: Vec<Point>,
}
impl Scan {
    pub fn maximal(&self, w: usize) -> bool {
        self.points.len() == 2 * w * w - 4 * w + 4
    }
    pub fn can_peel(&self, w: usize) -> bool {
        !self.maximal(w) && !self.marked.is_empty()
    }
    pub fn choose(&self, w: usize) -> bool {
        self.can_peel(w) && self.residual.len() <= 5 * w
    }
}
pub fn filter(domain: &[u64], q: &Poly, p: u64) -> Scan {
    let mut keep = Vec::new();
    let mut roots = Vec::new();
    let mut hits = vec![0usize; domain.len()];
    for (i, &x) in domain.iter().enumerate() {
        for (j, &y) in domain.iter().enumerate().skip(i) {
            let sum = addmod(x, y, p);
            let xy = mulmod(x, y, p);
            for (k, &z) in domain.iter().enumerate().skip(j) {
                let e = [
                    addmod(sum, z, p),
                    addmod(xy, mulmod(sum, z, p), p),
                    mulmod(xy, z, p),
                ];
                let mut powers = [[1; 5]; 3];
                for k in 0..3 {
                    powers[k][1] = e[k];
                    for l in 2..5 {
                        powers[k][l] = mulmod(powers[k][l - 1], e[k], p);
                    }
                }
                let mut value = 0;
                for (a, c) in q {
                    let mut f = *c;
                    for k in 0..3 {
                        if a[k] > 0 {
                            f = mulmod(f, powers[k][a[k] as usize], p);
                        }
                    }
                    value = addmod(value, f, p);
                }
                if value == 0 {
                    keep.push(e);
                    roots.push([i, j, k]);
                    hits[i] += 1;
                    if i != j {
                        hits[j] += 1
                    }
                    if j != k {
                        hits[k] += 1
                    }
                }
            }
        }
    }
    let w = domain.len();
    let full = hits
        .into_iter()
        .map(|h| h == w * (w + 1) / 2)
        .collect::<Vec<_>>();
    let marked = domain
        .iter()
        .zip(&full)
        .filter_map(|(&d, &yes)| yes.then_some(d))
        .collect::<Vec<_>>();
    let residual = keep
        .iter()
        .zip(roots)
        .filter_map(|(&e, r)| r.iter().all(|&i| !full[i]).then_some(e))
        .collect::<Vec<_>>();
    let size = |n: usize| n * (n + 1) * (n + 2) / 6;
    assert!(marked.len() <= 4);
    assert_eq!(
        keep.len() - residual.len(),
        size(w) - size(w - marked.len())
    );
    Scan {
        points: keep,
        marked,
        residual,
    }
}
