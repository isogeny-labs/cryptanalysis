// Reuse the exact generator. Only the new test is selected in verify.sh.
#[allow(dead_code)]
mod source {
    include!("../s4_bucket_check_20261213/main.rs");
    pub(super) fn inputs(w: usize, t: i32) -> (Vec<Poly>, Vec<Poly>) {
        let (a, b, _) = build(w, t);
        (a, b)
    }
}

use std::collections::BTreeMap;
type E = [usize; 4];
type Poly = BTreeMap<E, i32>;
type Row = Vec<(usize, i32)>;
fn degree(x: &E) -> usize {
    x.iter().sum()
}
fn inv(x: i32) -> i32 {
    (1..13).find(|i| i * x % 13 == 1).unwrap()
}

struct Columns {
    exps: Vec<E>,
    ids: BTreeMap<E, usize>,
    starts: Vec<usize>,
}
impl Columns {
    fn new(n: usize, limit: usize) -> Self {
        let mut exps = Vec::new();
        let mut starts = Vec::new();
        for d in 0..=limit {
            starts.push(exps.len());
            for i in 0..=d {
                for j in 0..=d - i {
                    for k in 0..=d - i - j {
                        let e = [i, j, k, d - i - j - k];
                        if e[n..].iter().all(|&v| v == 0) {
                            exps.push(e);
                        }
                    }
                }
            }
        }
        starts.push(exps.len());
        let ids = exps.iter().enumerate().map(|(i, &e)| (e, i)).collect();
        Self { exps, ids, starts }
    }
    fn encode(&self, p: &Poly) -> Row {
        let mut row: Row = p.iter().map(|(e, &c)| (self.ids[e], c)).collect();
        row.sort_unstable();
        row
    }
    fn layer(&self, row: &Row) -> usize {
        degree(&self.exps[row.last().unwrap().0])
    }
}

#[derive(Default)]
struct Counts {
    mul: usize,
    sub: usize,
    inv: usize,
}
struct Basis {
    rows: Vec<Row>,
    counts: Counts,
}
impl Basis {
    fn new(width: usize) -> Self {
        Self {
            rows: vec![vec![]; width],
            counts: Counts::default(),
        }
    }
    // Trace records earlier pivot ids and coefficients. Each update is
    // invertible on the list including rows which eventually become zero.
    fn insert(&mut self, row: &Row, trace: Option<&mut Row>) -> Option<(usize, i32)> {
        let mut trace = trace;
        let last = row.last()?.0;
        let mut buf = vec![0; last + 1];
        for &(i, c) in row {
            buf[i] = c
        }
        for i in (0..=last).rev() {
            let c = buf[i].rem_euclid(13);
            if c == 0 {
                continue;
            }
            if self.rows[i].is_empty() {
                let scale = inv(c);
                self.counts.inv += 1;
                self.rows[i] = (0..=i)
                    .filter_map(|j| {
                        let a = buf[j].rem_euclid(13);
                        if a == 0 {
                            None
                        } else {
                            Some((j, a * scale % 13))
                        }
                    })
                    .collect();
                self.counts.mul += self.rows[i].len();
                return Some((i, scale));
            }
            if let Some(t) = trace.as_mut() {
                t.push((i, c));
            }
            self.counts.mul += self.rows[i].len();
            self.counts.sub += self.rows[i].len();
            for &(j, v) in &self.rows[i] {
                buf[j] -= v * c;
            }
        }
        None
    }
    fn nonzero(&self) -> Vec<Row> {
        self.rows
            .iter()
            .filter(|r| !r.is_empty())
            .cloned()
            .collect()
    }
}

fn filtered(rows: &[Row], width: usize) -> (Vec<Row>, Counts) {
    let mut b = Basis::new(width);
    for r in rows {
        let mut trace = vec![];
        let out = b.insert(r, Some(&mut trace));
        // Check the exact identity input = sum of eliminated multiples
        // plus the pivot divided by its normalization factor.
        let mut recovered = vec![0; width];
        if let Some((j, scale)) = out {
            trace.push((j, inv(scale)));
        }
        for (j, c) in trace {
            for &(k, x) in &b.rows[j] {
                recovered[k] = (recovered[k] + c * x) % 13;
            }
        }
        let check: Row = recovered
            .into_iter()
            .enumerate()
            .filter(|&(_, a)| a != 0)
            .collect();
        assert_eq!(&check, r);
    }
    let output = b.nonzero();
    let count = b.counts;
    b.counts = Counts::default();
    for r in rows {
        assert!(b.insert(r, None).is_none());
    }
    (output, count)
}

// Work one homogeneous piece at a time. Each row uses local column indices.
fn ranks(rows: &[Row], cols: &Columns, n: usize) -> Vec<usize> {
    let mut deficits = vec![];
    let mut prev: Vec<Row> = vec![];
    for d in 0..cols.starts.len() - 1 {
        let start = cols.starts[d];
        let size = cols.starts[d + 1] - start;
        let mut b = Basis::new(size);
        for r in rows.iter().filter(|r| cols.layer(r) == d) {
            let top: Row = r
                .iter()
                .filter(|p| p.0 >= start)
                .map(|&(i, c)| (i - start, c))
                .collect();
            b.insert(&top, None);
        }
        for r in &prev {
            for var in 0..n {
                let shift: Row = r
                    .iter()
                    .map(|&(j, c)| {
                        let mut e = cols.exps[cols.starts[d - 1] + j];
                        e[var] += 1;
                        (cols.ids[&e] - start, c)
                    })
                    .collect();
                b.insert(&shift, None);
            }
        }
        prev = b.nonzero();
        deficits.push(size - prev.len());
        if prev.len() == size {
            return deficits;
        }
    }
    panic!("the supplied degree cap was insufficient")
}

fn control() {
    let c = Columns::new(2, 4);
    let (x2, y, y3) = (
        c.ids[&[2, 0, 0, 0]],
        c.ids[&[0, 1, 0, 0]],
        c.ids[&[0, 3, 0, 0]],
    );
    let rows = vec![vec![(x2, 1)], vec![(y, 1), (x2, 1)], vec![(y3, 1)]];
    let (out, _) = filtered(&rows, c.exps.len());
    assert_eq!(ranks(&rows, &c, 2), [1, 2, 2, 1, 0]);
    assert_eq!(ranks(&out, &c, 2), [1, 1, 0]);
}

fn compare(rows: &[Poly], published: &[usize]) {
    let [w, t, n, _, old, num, terms, limit, slots] = *<&[usize; 9]>::try_from(published).unwrap();
    let c = Columns::new(n, limit);
    let input: Vec<_> = rows.iter().map(|r| c.encode(r)).collect();
    assert_eq!(input.len(), num);
    assert_eq!(input.iter().map(Row::len).sum::<usize>(), terms);
    assert_eq!(slots, num * c.exps.len());
    let orig = ranks(&input, &c, n);
    assert_eq!(orig.len() - 1, old);
    let (out, cost) = filtered(&input, c.exps.len());
    let opt = ranks(&out, &c, n);
    assert!(opt.len() <= orig.len());
    let (back, _) = filtered(&input.into_iter().rev().collect::<Vec<_>>(), c.exps.len());
    let profile = |rs: &[Row]| {
        rs.iter()
            .map(|r| (c.layer(r), r.last().unwrap().0))
            .collect::<Vec<_>>()
    };
    assert_eq!(profile(&out), profile(&back));
    assert_eq!(opt, ranks(&back, &c, n));
    assert_eq!(c.layer(out.last().unwrap()), limit);
    let after = out.iter().map(Row::len).sum::<usize>();
    let after_slots = out.len() * c.exps.len();
    let list = |v: &[usize]| v.iter().map(usize::to_string).collect::<Vec<_>>().join(":");
    println!("{w},{t},{n},{old},{},{num},{},{terms},{after},{limit},{slots},{after_slots},{},{},{},{},{}",
      opt.len()-1,out.len(),cost.mul,cost.sub,cost.inv,list(&orig),list(&opt));
}

fn run() {
    control();
    println!("width,t,n,original,optimal,rows,basis,terms,after,max_degree,slots,after_slots,mul,sub,inv,original_deficits,optimal_deficits");
    let reference: Vec<Vec<usize>> = include_str!("../s4_bucket_check_20261213/results.csv")
        .lines()
        .skip(1)
        .map(|l| l.split(',').map(|x| x.parse().unwrap()).collect())
        .collect();
    assert_eq!(reference.len(), 12);
    for pair in reference.chunks_exact(2) {
        assert_eq!(pair[0][..2], pair[1][..2]);
        assert_eq!((pair[0][2], pair[1][2]), (3, 4));
        let (base, bucket) = source::inputs(pair[0][0], pair[0][1] as i32);
        compare(&base, &pair[0]);
        compare(&bucket, &pair[1]);
    }
}
fn main() {
    run()
}
#[test]
fn filtered_pairs() {
    run()
}
