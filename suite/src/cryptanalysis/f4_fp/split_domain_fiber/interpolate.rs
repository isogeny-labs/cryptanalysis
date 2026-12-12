//! Descending interpolation for the grid zeros of a specialized S4.
//! Zero coefficients retain the staircase even for the zero function.
use super::{Field, Point, Poly};
use std::collections::{BTreeMap, BTreeSet};

type Exp = [u32; 3];
type Dense = Vec<(Exp, u64)>;

impl Field {
    fn pow(&self, mut x: u64, mut n: u32) -> u64 {
        let mut v = 1;
        while n != 0 {
            if n & 1 != 0 {
                v = self.mul(v, x);
            }
            x = self.mul(x, x);
            n >>= 1;
        }
        v
    }
    fn at(&self, coeffs: &[u64], x: u64) -> u64 {
        coeffs
            .iter()
            .rev()
            .fold(0, |a, c| self.add(self.mul(a, x), *c))
    }

    // Newton interpolation in the power basis. Before each sample, q is
    // the monic product of the preceding linear factors.
    fn line(&self, data: &[(u64, u64)]) -> Result<Vec<u64>, &'static str> {
        let mut q = vec![1];
        let mut f = Vec::with_capacity(data.len());
        for &(x, target) in data {
            let error = self.sub(target, self.at(&f, x));
            let inv = self.inverse(self.at(&q, x))?;
            let scale = self.mul(error, inv);
            f.push(0);
            for (v, &c) in f.iter_mut().zip(&q) {
                *v = self.add(*v, self.mul(scale, c));
            }
            q.push(0);
            for j in (1..q.len()).rev() {
                q[j] = self.sub(q[j - 1], self.mul(x, q[j]));
            }
            q[0] = self.sub(0, self.mul(x, q[0]));
        }
        Ok(f)
    }

    // Evaluate g(y,z) at all requested suffixes. Reuse g(y,z0) for every
    // suffix with the same z0. A z-only coefficient has just one row.
    fn eval_suffixes(&self, g: &Dense, groups: &mut [Fiber], j: usize) {
        let mut rows: Vec<Vec<u64>> = Vec::new();
        for &([_, y, z], c) in g {
            let (y, z) = (y as usize, z as usize);
            if rows.len() <= y {
                rows.resize_with(y + 1, Vec::new);
            }
            if rows[y].len() <= z {
                rows[y].resize(z + 1, 0);
            }
            rows[y][z] = c;
        }
        let mut cache = BTreeMap::new();
        for group in groups.iter_mut().filter(|s| s.data.len() <= j) {
            let [_, y, z] = group.suffix;
            let coeffs = cache
                .entry(z)
                .or_insert_with(|| rows.iter().map(|row| self.at(row, z)).collect::<Vec<_>>());
            let value = self.at(coeffs, y);
            // Before activation, this is Horner evaluation of the known
            // higher coefficients, shifted down by the current exponent j.
            for ((u, _), tail) in group.data.iter().zip(&mut group.tail) {
                *tail = self.add(self.mul(*tail, *u), value);
            }
        }
    }

    fn interpolate(&self, data: Vec<(Point, u64)>, axis: usize) -> Result<Dense, &'static str> {
        if axis == 2 {
            let line: Vec<_> = data.into_iter().map(|(s, v)| (s[2], v)).collect();
            return Ok(self
                .line(&line)?
                .into_iter()
                .enumerate()
                .rev()
                .map(|(j, c)| ([0, 0, j as u32], c))
                .collect());
        }
        let mut map = BTreeMap::<Point, Vec<(u64, u64)>>::new();
        for (mut s, v) in data {
            let u = s[axis];
            s[axis] = 0;
            map.entry(s).or_default().push((u, v));
        }
        let mut groups: Vec<_> = map
            .into_iter()
            .map(|(suffix, data)| Fiber {
                suffix,
                tail: vec![0; data.len()],
                data,
                local: Vec::new(),
            })
            .collect();
        let height = groups.iter().map(|s| s.data.len()).max().unwrap_or(0);
        if axis == 0 && height > 4 {
            return Err("more than four distinct x roots over a pair");
        }
        let mut out = Vec::new();
        for j in (0..height).rev() {
            let mut samples = Vec::new();
            for group in &mut groups {
                let m = group.data.len();
                if m == j + 1 {
                    // The tail now starts at degree m. Subtract it once,
                    // before using any coefficient supplied by this fiber.
                    let residual: Vec<_> = group
                        .data
                        .iter()
                        .zip(&group.tail)
                        .map(|(&(u, v), &tail)| {
                            (u, self.sub(v, self.mul(self.pow(u, m as u32), tail)))
                        })
                        .collect();
                    group.local = self.line(&residual)?;
                }
                if m > j {
                    samples.push((group.suffix, group.local[j]));
                }
            }
            let g = self.interpolate(samples, axis + 1)?;
            if j > 0 {
                self.eval_suffixes(&g, &mut groups, j);
            }
            for (mut e, c) in g {
                e[axis] = j as u32;
                out.push((e, c));
            }
        }
        Ok(out)
    }
}

struct Fiber {
    suffix: Point,
    data: Vec<(u64, u64)>,
    tail: Vec<u64>,
    local: Vec<u64>,
}

fn corners(standard: &BTreeSet<Exp>) -> BTreeSet<Exp> {
    let mut out = BTreeSet::new();
    for &a in standard {
        for i in 0..3 {
            let mut b = a;
            b[i] += 1;
            if !standard.contains(&b)
                && (0..3).all(|k| {
                    let mut prev = b;
                    if prev[k] == 0 {
                        return true;
                    }
                    prev[k] -= 1;
                    standard.contains(&prev)
                })
            {
                out.insert(b);
            }
        }
    }
    out
}

pub(super) fn reconstruct(field: &Field, points: &[Point]) -> Result<Vec<Poly>, &'static str> {
    if points.is_empty() {
        return Ok(vec![vec![(vec![0; 3], 1)]]);
    }
    let zeros = points.iter().map(|&pt| (pt, 0)).collect();
    let standard: BTreeSet<_> = field
        .interpolate(zeros, 0)?
        .into_iter()
        .map(|(e, _)| e)
        .collect();
    if standard.len() != points.len() {
        return Err("invalid interpolation dimension");
    }
    let mut result = Vec::new();
    for lead in corners(&standard) {
        let samples = points
            .iter()
            .map(|&pt| {
                let v = (0..3).fold(1, |v, i| field.mul(v, field.pow(pt[i], lead[i])));
                (pt, v)
            })
            .collect();
        let mut poly = vec![(lead.to_vec(), 1)];
        for (e, c) in field.interpolate(samples, 0)? {
            if c != 0 {
                if e >= lead {
                    return Err("invalid lexicographic tail");
                }
                poly.push((e.to_vec(), field.sub(0, c)));
            }
        }
        result.push(poly);
    }
    Ok(result)
}
