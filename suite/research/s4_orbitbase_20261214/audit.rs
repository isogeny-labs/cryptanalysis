// Independent field arithmetic by Horner multiplication and reduction by T.
// No survivor list is passed to the constructor.
struct Check {
    a: M,
    m: M,
    neg: V,
    inv: V,
}
impl Check {
    fn new(f: &Field, p: usize, h: &[usize]) -> Self {
        let q = f.q;
        let mut a = vec![vec![0; q]; q];
        let mut m = a.clone();
        let high = q / p;
        for x in 0..q {
            for y in 0..q {
                let mut place = 1;
                for _ in h {
                    a[x][y] += (((x / place + y / place) % p) * place) as u8;
                    place *= p
                }
            }
        }
        for x in 0..q {
            for y in 0..q {
                let mut v = 0usize;
                for j in (0..h.len()).rev() {
                    let top = v / high;
                    v = v % high * p;
                    for (k, &c) in h.iter().enumerate() {
                        let z = (p - top * c % p) % p * p.pow(k as u32);
                        v = a[v][z] as usize
                    }
                    for _ in 0..(y / p.pow(j as u32)) % p {
                        v = a[v][x] as usize
                    }
                }
                m[x][y] = v as u8;
            }
        }
        assert_eq!(a, f.add);
        assert_eq!(m, f.mul);
        let neg = a
            .iter()
            .map(|r| r.iter().position(|&v| v == 0).unwrap() as u8)
            .collect();
        let inv = m
            .iter()
            .map(|r| r.iter().position(|&v| v == 1).unwrap_or(0) as u8)
            .collect();
        Self { a, m, neg, inv }
    }
    fn add(&self, x: u8, y: u8) -> u8 {
        self.a[x as usize][y as usize]
    }
    fn mul(&self, x: u8, y: u8) -> u8 {
        self.m[x as usize][y as usize]
    }
    fn sub(&self, x: u8, y: u8) -> u8 {
        self.add(x, self.neg[y as usize])
    }
    fn coordinates(&self, x: u8, y: u8, z: u8) -> [u8; 3] {
        [
            self.add(self.add(x, y), z),
            self.add(self.mul(x, y), self.mul(z, self.add(x, y))),
            self.mul(self.mul(x, y), z),
        ]
    }
    fn rank(&self, mut rows: M) -> usize {
        if rows.is_empty() {
            return 0;
        }
        let mut k = 0;
        for j in (0..rows[0].len()).rev() {
            if let Some(i) = (k..rows.len()).find(|&i| rows[i][j] != 0) {
                rows.swap(k, i);
                let (head, tail) = rows.split_at_mut(k + 1);
                let pivot = &head[k];
                let c = self.inv[pivot[j] as usize];
                for r in tail {
                    let scale = self.mul(c, r[j]);
                    if scale == 0 {
                        continue;
                    }
                    for u in 0..=j {
                        r[u] = self.sub(r[u], self.mul(scale, pivot[u]))
                    }
                }
                k += 1;
            }
        }
        k
    }
    fn combine(&self, rows: &M, coef: &V) -> V {
        assert_eq!(rows.len(), coef.len());
        let mut v = vec![0; rows[0].len()];
        for (r, &c) in rows.iter().zip(coef) {
            if c == 0 {
                continue;
            }
            let m = &self.m[c as usize];
            for (x, &y) in v.iter_mut().zip(r) {
                *x = self.add(*x, m[y as usize])
            }
        }
        v
    }
    fn verify(&self, out: &Table, pts: &[[u8; 3]]) -> usize {
        let n = pts.len();
        let mut original = vec![vec![1; n]];
        for j in 0..3 {
            original.push(pts.iter().map(|x| x[j]).collect())
        }
        let k = self.rank(original.clone());
        let s = 4 + n - k;
        assert_eq!(
            (out.n, out.k, out.map.len(), out.rhs.len(), out.basis.len()),
            (n, k, s, s * (s - 1) / 2, n)
        );
        assert!(out.map.iter().chain(&out.rhs).all(|v| v.len() == s));
        assert_eq!(out.map[0], unit(s, 0));
        assert_eq!(self.rank(out.map.clone()), s);
        let mut vals = M::new();
        for &e in &out.basis {
            vals.push(
                pts.iter()
                    .map(|p| {
                        let mut y = 1;
                        for j in 0..3 {
                            for _ in 0..e[j] {
                                y = self.mul(y, p[j])
                            }
                        }
                        y
                    })
                    .collect(),
            )
        }
        assert_eq!(self.rank(vals.clone()), n);
        original.extend_from_slice(&vals[k..]);
        vals.resize(s, vec![0; n]);
        for (r, v) in out.map.iter().zip(original) {
            assert_eq!(self.combine(&vals, r), v)
        }
        let index = |i: usize, j: usize| {
            let (i, j) = (i.min(j), i.max(j));
            (i - 1) * (2 * s - i) / 2 + j - i
        };
        for i in 1..s {
            for j in i..s {
                let got = self.combine(&vals, &out.rhs[index(i, j)]);
                for b in 0..n {
                    assert_eq!(got[b], self.mul(vals[i][b], vals[j][b]))
                }
            }
        }
        // The reduction difference for X_i^2 X_j must equal each missing unit vector.
        let times = |row: &V, j: usize| {
            let mut v = vec![0; s];
            v[j] = row[0];
            for i in 1..s {
                if row[i] == 0 {
                    continue;
                }
                for (z, &x) in v.iter_mut().zip(&out.rhs[index(i, j)]) {
                    *z = self.add(*z, self.mul(row[i], x))
                }
            }
            v
        };
        let witness = |i, j, target| {
            let a = times(&out.rhs[index(i, i)], j);
            let b = times(&out.rhs[index(i, j)], i);
            let diff: V = a.iter().zip(b).map(|(&x, y)| self.sub(x, y)).collect();
            assert_eq!(diff, unit(s, target))
        };
        if n == 0 {
            witness(1, 2, 0);
            for j in 1..s {
                witness(if j == 2 { 3 } else { 2 }, j, j)
            }
        } else if s - n == 1 {
            witness(1, n, n)
        } else if s > n {
            let next = |i| if i + 1 == s { n } else { i + 1 };
            for i in n..s {
                witness(i, next(i), next(next(i)))
            }
        }
        k
    }
}
