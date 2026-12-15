//! F13 section construction and cold sparse emission. No points, dimensions or quotient inputs.
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};
type Row = Vec<(usize, u8)>;
type E = [usize; 3];
const N: usize = 969;
const P: usize = 1653;
fn file(path: &str) -> BufWriter<File> {
    BufWriter::new(File::create_new(path).unwrap())
}
fn num(s: &str) -> usize {
    s.parse().unwrap()
}
fn sparse(row: &[u8]) -> Row {
    row.iter()
        .enumerate()
        .filter_map(|(i, &c)| (c != 0).then_some((i, c)))
        .collect()
}
#[derive(Default)]
struct Cost {
    mul: u64,
    add: u64,
    inv: u64,
}
impl Cost {
    fn apply(&mut self, out: &mut [u8], r: &Row, a: u8) {
        self.mul += r.len() as u64;
        self.add += r.len() as u64;
        for &(j, b) in r {
            out[j] = (out[j] + a * b) % 13;
        }
    }
}
struct Template {
    basis: Vec<usize>,
    section: Vec<Row>,
    kernel: Vec<Vec<u8>>,
    correction: Row,
    setup: Cost,
}
impl Template {
    fn build(block: &str) -> Self {
        let mon: Vec<E> = (0..=16)
            .flat_map(|d| (0..=d).flat_map(move |a| (0..=d - a).map(move |b| [a, b, d - a - b])))
            .collect();
        let index: BTreeMap<_, _> = mon.iter().enumerate().map(|(i, &e)| (e, i)).collect();
        let slots: Vec<Vec<(E, u8)>> = block
            .lines()
            .map(|line| {
                line.split_whitespace()
                    .map(|term| {
                        let (e, c) = term.split_once(':').unwrap();
                        let b = e.as_bytes();
                        (
                            [b[0] - 48, b[1] - 48, b[2] - 48].map(usize::from),
                            c.parse::<u8>().unwrap(),
                        )
                    })
                    .collect()
            })
            .collect();
        assert_eq!(slots.len(), 57);
        let mut cost = Cost::default();
        let mut mat = vec![vec![0u8; P + N]; N];
        let mut col = 0;
        for (i, x) in slots.iter().enumerate() {
            for y in &slots[i..] {
                for &(u, c) in x {
                    for &(v, d) in y {
                        let e: E = std::array::from_fn(|k| u[k] + v[k]);
                        let a = &mut mat[index[&e]][col];
                        *a = (*a + c * d) % 13;
                        cost.mul += 1;
                        cost.add += 1;
                    }
                }
                col += 1;
            }
        }
        for i in 0..N {
            mat[i][P + i] = 1;
        }
        // Sparse Gauss-Jordan on [A^T | I] with the same pivot order as #2835.
        let mut basis = vec![];
        for j in 0..P {
            let i = basis.len();
            if i == N {
                break;
            }
            let Some(k) = (i..N).find(|&k| mat[k][j] != 0) else {
                continue;
            };
            mat.swap(i, k);
            let a = mat[i][j];
            if a != 1 {
                let inv = [0, 1, 7, 9, 10, 8, 11, 2, 5, 3, 4, 6, 12][a as usize];
                cost.inv += 1;
                for b in &mut mat[i] {
                    if *b != 0 {
                        *b = *b * inv % 13;
                        cost.mul += 1
                    }
                }
            }
            let pivot = sparse(&mat[i]);
            for (k, row) in mat.iter_mut().enumerate() {
                if k != i && row[j] != 0 {
                    let c = 13 - row[j];
                    cost.apply(row, &pivot, c)
                }
            }
            basis.push(j);
        }
        assert_eq!(basis.len(), N);
        assert!(basis.iter().take(57).copied().eq(0..57));
        let mut kernel = vec![];
        for j in 0..P {
            if basis.binary_search(&j).is_err() {
                let mut row = vec![0; P];
                row[j] = 1;
                for (k, &i) in basis.iter().enumerate() {
                    row[i] = (13 - mat[k][j]) % 13;
                }
                kernel.push(row)
            }
        }
        let section = (0..N)
            .map(|j| {
                basis
                    .iter()
                    .enumerate()
                    .filter_map(|(k, &i)| {
                        let b = mat[k][P + j];
                        (b != 0).then_some((i, b))
                    })
                    .collect()
            })
            .collect();
        let correction = sparse(&kernel[0]);
        Self {
            basis,
            section,
            kernel,
            correction,
            setup: cost,
        }
    }
    fn dump(&self, path: &str) {
        let mut f = file(path);
        for &j in &self.basis {
            f.write_all(&(j as u16).to_le_bytes()).unwrap();
        }
        for row in &self.section {
            let mut r = [0; P];
            for &(j, b) in row {
                r[j] = b
            }
            f.write_all(&r).unwrap();
        }
        for row in &self.kernel {
            f.write_all(row).unwrap();
        }
        f.flush().unwrap();
        let nnz: usize = self.section.iter().map(Vec::len).sum();
        let kn: usize = self.kernel.iter().flatten().filter(|&&b| b != 0).count();
        println!(
            "template,{},{},{},{nnz},{kn},{}",
            self.setup.mul,
            self.setup.add,
            self.setup.inv,
            self.correction.len()
        );
    }
    fn emit(&self, g: &[Row], q: &[Row], indices: &[usize], out: &mut impl Write) -> (Cost, usize) {
        assert_eq!(g.len() + indices.len(), 959);
        let mut cost = Cost::default();
        let mut nnz = 0;
        for r in &self.kernel {
            out.write_all(r).unwrap();
            nnz += r.iter().filter(|&&b| b != 0).count();
        }
        for r in g.iter().chain(indices.iter().map(|&i| &q[i])) {
            let mut v = [0; P];
            for &(j, c) in r {
                cost.apply(&mut v, &self.section[j], c)
            }
            for &(j, b) in &self.correction {
                v[j] = (v[j] + b) % 13;
            }
            cost.add += self.correction.len() as u64;
            out.write_all(&v).unwrap();
            nnz += v.iter().filter(|&&b| b != 0).count();
        }
        (cost, nnz)
    }
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    assert!(
        matches!(a.len(), 5 | 7),
        "emit BLOCK ROWS TEMPLATE MATRICES [mask t]"
    );
    let block = std::fs::read_to_string(&a[1]).unwrap();
    let template = Template::build(&block);
    template.dump(&a[3]);
    let mut groups = BTreeMap::<(bool, usize), Vec<Row>>::new();
    for l in BufReader::new(File::open(&a[2]).unwrap()).lines() {
        let line = l.unwrap();
        let mut f = line.split_whitespace();
        let tag = f.next().unwrap();
        assert!(matches!(tag, "G" | "Q"));
        let key = num(f.next().unwrap());
        let group = groups.entry((tag == "G", key)).or_default();
        f.next();
        let s = num(f.next().unwrap());
        if tag == "Q" {
            assert_eq!(s, group.len());
        }
        group.push(
            f.map(|term| {
                let (i, c) = term.split_once(',').unwrap();
                (num(i), c.parse::<u8>().unwrap())
            })
            .collect(),
        );
    }
    let mut selected = BTreeMap::new();
    for line in include_str!("omit.txt").lines() {
        let fields: Vec<_> = line.split_whitespace().map(num).collect();
        let w = fields[0];
        let indices: Vec<_> = (0..w * (w + 1) * (w + 2) / 6)
            .filter(|i| !fields[2..].contains(i))
            .collect();
        selected.insert(w, indices);
    }
    let mut out = file(&a[4]);
    let mut count = 0;
    println!("mask,t,mul,add,inv,nnz");
    for mask in (0usize..8192).filter(|m| m.count_ones() >= 12) {
        for t in 0..13 {
            if a.len() == 7 && (mask, t) != (num(&a[5]), num(&a[6])) {
                continue;
            }
            let (cost, nnz) = template.emit(
                &groups[&(true, mask)],
                &groups[&(false, t)],
                &selected[&(mask.count_ones() as usize)],
                &mut out,
            );
            println!("{mask},{t},{},{},{},{nnz}", cost.mul, cost.add, cost.inv);
            count += 1;
        }
    }
    assert_eq!(count, if a.len() == 7 { 1 } else { 182 });
    out.flush().unwrap();
}
