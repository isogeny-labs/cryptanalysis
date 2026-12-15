// Audit and cost accounting only. This module is absent from the cold emitter.
impl Layout {
    // Extend an ordered set by its largest node. The sentinel records unused replacements.
    fn extend(&self, prev: &[Row], w: usize, x: i32) -> Vec<Row> {
        let factors = [
            [x * x * x, -x * x, x, -1],
            [3 * x * x, -2 * x, 1, 0],
            [3 * x, -1, 0, 0],
        ];
        let mut result = vec![];
        for i in 0..=w {
            for j in i..=w {
                let last = w - 1;
                let parent = &prev[pos(i.min(last), j.min(last), last)];
                let f = factors[usize::from(i == last) + usize::from(j == last)];
                let mut v = vec![0; count(w)];
                for &(e, b) in parent {
                    for (h, c) in [f[0], f[3], f[2], f[1]].into_iter().enumerate() {
                        let k = self.shift[e][h];
                        v[k] = (v[k] + b * c.rem_euclid(13) as u8) % 13;
                    }
                }
                result.push(sparse(&v));
            }
        }
        result
    }
    fn visit(&self, prev: &[Row], mask: usize, start: usize, grid: &mut impl Write) {
        let w = mask.count_ones() as usize + 1;
        for x in start..13 {
            let m = mask | (1 << x);
            let rows = self.extend(prev, w, x as i32);
            let mut direct = self.base(m);
            for r in &mut direct {
                r.sort_unstable();
            }
            assert!(rows == direct, "mask {m}");
            let lo = count(w - 1);
            let width = count(w) - lo;
            assert_eq!(rows.len(), width);
            let mut top = vec![vec![0; width]; width];
            for (i, r) in rows.iter().enumerate() {
                for &(j, b) in r {
                    if j >= lo {
                        top[i][j - lo] = b;
                    }
                }
            }
            nonsingular(top);
            let (mut g, mut terms, mut mul) = (0usize, 0usize, 0u64);
            self.grid_shifts(w, |i, h| {
                g += 1;
                terms += rows[i].len();
                for &(j, _) in &rows[i] {
                    mul += self.template.section[self.shift[j][h]].len() as u64;
                }
            });
            assert_eq!(g + lo, N);
            writeln!(grid, "{m},{w},{width},{g},{terms},{mul}").unwrap();
            self.visit(&rows, m, x + 1, grid);
        }
    }
    fn eval_q(&self, q: &Row, a: usize, b: usize, c: usize) -> usize {
        let e = [
            (a + b + c) % 13,
            (a * b + b * c + c * a) % 13,
            (a * b * c) % 13,
        ];
        q.iter()
            .map(|&(j, h)| {
                let mut v = h as usize;
                for (x, n) in e.into_iter().zip(self.mon[j]) {
                    for _ in 0..n {
                        v = v * x % 13;
                    }
                }
                v
            })
            .sum::<usize>()
            % 13
    }
    fn parameters(&self, prices: &mut impl Write, ranks: &mut impl Write) {
        for t in 0..13 {
            let q = self.q(t);
            let mut sums = [0usize; 8192];
            for a in 0..13 {
                for b in a..13 {
                    for c in b..13 {
                        if self.eval_q(&q, a, b, c) == 0 {
                            sums[(1 << a) | (1 << b) | (1 << c)] += 1;
                        }
                    }
                }
            }
            for i in 0..13 {
                for m in 0..8192 {
                    if m & (1 << i) != 0 {
                        sums[m] += sums[m ^ (1 << i)]
                    }
                }
            }
            for (m, n) in sums.iter().enumerate().skip(1) {
                writeln!(ranks, "{m},{t},{n}").unwrap();
            }
            for w in 1..=13 {
                let mut mul = 0u64;
                for h in 0..count(w - 1) {
                    for &(j, _) in &q {
                        mul += self.template.section[self.shift[j][h]].len() as u64;
                    }
                }
                writeln!(
                    prices,
                    "{w},{t},{},{},{mul}",
                    count(w - 1),
                    count(w - 1) * q.len()
                )
                .unwrap();
            }
        }
    }
}
fn nonsingular(mut a: Vec<Vec<u8>>) {
    for j in 0..a.len() {
        let k = (j..a.len()).find(|&i| a[i][j] != 0).unwrap();
        a.swap(k, j);
        let b = a[j][j];
        for i in j + 1..a.len() {
            let c = a[i][j];
            if c == 0 {
                continue;
            }
            for h in j..a.len() {
                a[i][h] =
                    ((a[i][h] as u16 * b as u16 + a[j][h] as u16 * (13 - c) as u16) % 13) as u8;
            }
        }
    }
}
fn main() {
    let l = Layout::new();
    l.template.dump("template");
    let mut g = file("grid.csv");
    writeln!(g, "mask,w,head,rows,terms,mul").unwrap();
    l.visit(&[vec![(0, 1)]], 0, 0, &mut g);
    g.flush().unwrap();
    let mut q = file("quartic.csv");
    let mut n = file("dims.csv");
    writeln!(q, "w,t,rows,terms,mul").unwrap();
    writeln!(n, "mask,t,n").unwrap();
    l.parameters(&mut q, &mut n);
    q.flush().unwrap();
    n.flush().unwrap();
}
