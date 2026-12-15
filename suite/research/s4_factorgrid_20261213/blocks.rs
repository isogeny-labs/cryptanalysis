// No evaluation data or rank input. The node list determines the factorization.
fn groups(mask: usize) -> Vec<usize> {
    let xs: Vec<usize> = (0..13).filter(|&i| mask & (1 << i) != 0).collect();
    let count = (xs.len() / 2).max(1);
    let mut out = vec![0; count];
    for (i, x) in xs.into_iter().enumerate() {
        out[(i / 2).min(count - 1)] |= 1 << x
    }
    out
}
struct Local<'a> {
    label: E,
    h: [&'a V; 3],
    basis: Vec<E>,
    id: BTreeMap<E, usize>,
}
impl<'a> Local<'a> {
    fn new(label: E, factors: &'a Matrix) -> Self {
        let h = label.map(|k| &factors[k]);
        let mut basis = vec![];
        for i in 0..h[0].len() {
            for j in 0..h[1].len() {
                for k in 0..h[2].len() {
                    if (label[0] != label[1] || i <= j) && (label[1] != label[2] || j <= k) {
                        basis.push([i, j, k])
                    }
                }
            }
        }
        assert!(!basis.is_empty() && basis.len() <= 12);
        basis.reverse();
        let id = basis.iter().enumerate().map(|(i, &e)| (e, i)).collect();
        Self {
            label,
            h,
            basis,
            id,
        }
    }
    // Preserve the ordered tensor here. Averaging before multiplying a
    // representative would require expanding the orbit again.
    fn remainder(&self, m: E, p: &Poly, c: &mut Cost) -> Poly {
        let mut terms: Poly = p.iter().map(|(&e, &v)| (plus(m, e), v)).collect();
        let mut out = Poly::new();
        while let Some((mut e, x)) = terms.pop_last() {
            if x == 0 {
                continue;
            }
            if let Some(i) = (0..3).find(|&i| e[i] >= self.h[i].len()) {
                let low = e[i] - self.h[i].len();
                for (j, &y) in self.h[i].iter().enumerate() {
                    if y != 0 {
                        e[i] = low + j;
                        let z = terms.entry(e).or_default();
                        let a = c.times(x, y);
                        *z = c.sub(*z, a)
                    }
                }
            } else {
                out.insert(e, x);
            }
        }
        out
    }
    fn row(&self, m: E, p: &Poly, c: &mut Cost) -> V {
        let mut v = vec![0; self.basis.len()];
        for (mut e, x) in self.remainder(m, p, c) {
            if self.label[0] == self.label[2] {
                e.sort_unstable()
            } else if self.label[0] == self.label[1] {
                e[..2].sort_unstable()
            } else if self.label[1] == self.label[2] {
                e[1..].sort_unstable()
            }
            let z = &mut v[self.id[&e]];
            *z = c.add(*z, x)
        }
        v
    }
    fn solve(
        &self,
        q: &Poly,
        cert: &mut impl Write,
        cost: &mut [Cost; 5],
    ) -> (usize, BTreeMap<E, V>) {
        let p = self.remainder(ONE, q, &mut cost[0]);
        let image: Matrix = self
            .basis
            .iter()
            .map(|&e| self.row(e, &p, &mut cost[1]))
            .collect();
        let (free, nf) = reduce(&image, &mut cost[2]);
        let n = free.len();
        let elementary = [
            Poly::from([(X, 1), (Y, 1), (Z, 1)]),
            Poly::from([(plus(X, Y), 1), (plus(X, Z), 1), (plus(Y, Z), 1)]),
            Poly::from([([1, 1, 1], 1)]),
        ];
        let act: Vec<Matrix> = elementary
            .iter()
            .map(|f| {
                free.iter()
                    .map(|&i| {
                        let row = self.row(self.basis[i], f, &mut cost[3]);
                        cost[3].apply(&row, &nf)
                    })
                    .collect()
            })
            .collect();
        cert.write_all(&[n as u8]).unwrap();
        for r in image.iter().chain(&nf).chain(act.iter().flatten()) {
            cert.write_all(r).unwrap()
        }
        let normal = if n == 0 {
            BTreeMap::new()
        } else {
            powers(nf.last().unwrap(), &act, &mut cost[4])
        };
        (n, normal)
    }
}

pub fn run() {
    let a: Vec<_> = env::args().collect();
    assert!(a.len() == 4 || a.len() == 5);
    let mask: usize = a[1].parse().unwrap();
    let t: u8 = a[2].parse().unwrap();
    assert!((1..8192).contains(&mask) && t < 13);
    let mut cert: Box<dyn Write> = if a.len() == 5 {
        Box::new(std::io::BufWriter::new(fs::File::create(&a[4]).unwrap()))
    } else {
        Box::new(std::io::sink())
    };
    let mut c = Cost::default();
    let masks = groups(mask);
    let mut factors = vec![];
    for &m in &masks {
        let h = c.node(m);
        cert.write_all(&h).unwrap();
        factors.push(h);
        c.stage(&format!("node-{m}"));
    }
    let q = c.quartic(t);
    c.stage("quartic");
    let mut power: BTreeMap<E, V> = BTreeMap::new();
    let mut n = 0;
    for i in 0..masks.len() {
        for j in i..masks.len() {
            for k in j..masks.len() {
                let g = Local::new([i, j, k], &factors);
                let mut charges: [Cost; 5] = Default::default();
                let (dim, norm) = g.solve(&q, &mut cert, &mut charges);
                for (e, v) in norm {
                    power.entry(e).or_default().extend(v)
                }
                n += dim;
                for (s, charge) in ["rem", "image", "reduce", "actions", "powers"]
                    .iter()
                    .zip(&mut charges)
                {
                    charge.stage(&format!("{s}-{}-{}-{}", masks[i], masks[j], masks[k]));
                }
            }
        }
    }
    cert.flush().unwrap();
    assert!(n <= 57);
    let mut table: Matrix = vec![];
    if n == 0 {
        for i in 0..57 {
            table.push(unit(57, i))
        }
        for i in 1..57 {
            for j in i..57 {
                table.push(if i != j {
                    vec![0; 57]
                } else {
                    unit(57, if i == 1 { 2 } else { 0 })
                })
            }
        }
        for s in ["basis", "emit"] {
            c.stage(s)
        }
    } else {
        let block = block();
        assert_eq!(block.len(), 57);
        let slots = block
            .iter()
            .map(|p| {
                let mut v = vec![0; n];
                for (e, &x) in p {
                    c.axpy(&mut v, x, &power[e], false)
                }
                v
            })
            .collect();
        let (sel, map, inv) = change(&slots, n, &mut c);
        c.stage("basis");
        table.extend(map);
        for i in 1..57 {
            for j in i..57 {
                let mut row = vec![0; 57];
                if j < n {
                    let mut v = vec![0; n];
                    for (&e, &x) in &block[sel[i]] {
                        for (&f, &y) in &block[sel[j]] {
                            let xy = c.times(x, y);
                            c.axpy(&mut v, xy, &power[&plus(e, f)], false)
                        }
                    }
                    row[..n].copy_from_slice(&c.apply(&v, &inv));
                    if n == 56 && i == 1 && j == 1 {
                        row[n] = c.sub(1, row[0])
                    }
                } else if i == j {
                    row[if i == 56 { n } else { i + 1 }] = 1
                }
                table.push(row);
            }
        }
        c.stage("emit");
    }
    println!("dimension,{n}");
    assert_eq!(table.len(), 1653);
    let mut out = std::io::BufWriter::new(fs::File::create(&a[3]).unwrap());
    for r in table {
        out.write_all(&r).unwrap()
    }
    out.flush().unwrap();
}
