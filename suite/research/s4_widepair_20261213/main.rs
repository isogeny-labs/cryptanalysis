//! Cold input only. No reference dimensions or evaluation sets.
include!("input.inc");
use std::io::{BufWriter, Write};
type Row = Vec<(usize, u8)>;
fn mons() -> Vec<E> {
    (0..=16)
        .flat_map(|d| (0..=d).flat_map(move |a| (0..=d - a).map(move |b| [a, b, d - a - b, 0])))
        .collect()
}
fn size(d: usize) -> usize {
    (d + 1) * (d + 2) * (d + 3) / 6
}
fn plus(x: E, y: E) -> E {
    std::array::from_fn(|i| x[i] + y[i])
}
fn shifted(r: &Poly, h: E, id: &BTreeMap<E, usize>) -> Row {
    r.iter()
        .map(|(&e, &c)| (id[&plus(e, h)], c as u8))
        .collect()
}
fn emit(out: &mut impl Write, tag: &str, key: usize, g: usize, m: usize, row: &Row) {
    write!(out, "{tag} {key} {g} {m}").unwrap();
    for &(i, c) in row {
        write!(out, " {i},{c}").unwrap();
    }
    writeln!(out).unwrap();
}
struct Table {
    piv: Vec<Option<Row>>,
    mul: u64,
    add: u64,
    inv: u64,
}
impl Table {
    fn insert(&mut self, row: Row) -> Option<usize> {
        let mut v = vec![0; self.piv.len()];
        for (j, b) in row {
            assert_eq!(v[j], 0);
            v[j] = b
        }
        for i in (0..v.len()).rev() {
            let a = v[i];
            if a == 0 {
                continue;
            }
            if let Some(p) = &self.piv[i] {
                self.mul += p.len() as u64;
                self.add += p.len() as u64;
                for &(j, b) in p {
                    v[j] = (v[j] + (13 - a) * b) % 13
                }
            } else {
                let mut p: Row = (0..i).filter(|&j| v[j] != 0).map(|j| (j, v[j])).collect();
                if a != 1 {
                    self.inv += 1;
                    self.mul += p.len() as u64;
                    let inv = [0, 1, 7, 9, 10, 8, 11, 2, 5, 3, 4, 6, 12][a as usize];
                    for (_, x) in &mut p {
                        *x = *x * inv % 13
                    }
                }
                self.piv[i] = Some(p);
                return Some(i);
            }
        }
        None
    }
    fn apply(&mut self, row: &Row, nf: &[Vec<u8>], n: usize) -> Vec<u8> {
        let mut f = vec![0; n];
        for &(j, c) in row {
            for (v, &x) in f.iter_mut().zip(&nf[j]) {
                if x != 0 {
                    *v = (*v + c * x) % 13;
                    self.mul += 1;
                    self.add += 1
                }
            }
        }
        f
    }
}
struct Layout {
    mon: Vec<E>,
    id: BTreeMap<E, usize>,
    shift: Vec<[usize; 3]>,
    parent: Vec<(usize, usize)>,
    products: Vec<Row>,
}
impl Layout {
    fn new() -> Self {
        let mon = mons();
        let id: BTreeMap<_, _> = mon.iter().enumerate().map(|(i, &e)| (e, i)).collect();
        let shift = mon[..size(12)]
            .iter()
            .map(|&e| {
                std::array::from_fn(|j| {
                    let mut a = e;
                    a[j] += 1;
                    id[&a]
                })
            })
            .collect();
        let parent = mon
            .iter()
            .skip(1)
            .map(|&e| {
                let j = e.iter().position(|&x| x != 0).unwrap();
                let mut b = e;
                b[j] -= 1;
                (id[&b], j)
            })
            .collect();
        let slots: Vec<Poly> = include_str!("block.txt")
            .lines()
            .map(|s| {
                s.split_whitespace()
                    .map(|t| {
                        let (a, b) = t.split_once(':').unwrap();
                        let x = a.as_bytes();
                        (
                            [x[0], x[1], x[2], 48].map(|v| (v - 48) as usize),
                            b.parse::<i32>().unwrap(),
                        )
                    })
                    .collect()
            })
            .collect();
        let mut products = vec![];
        for (i, x) in slots.iter().enumerate() {
            for y in &slots[i..] {
                let mut r = BTreeMap::new();
                for (&e, &c) in x {
                    for (&f, &d) in y {
                        let v = r.entry(id[&plus(e, f)]).or_insert(0);
                        *v = (*v + c * d) % 13;
                    }
                }
                products.push(
                    r.into_iter()
                        .filter(|x| x.1 != 0)
                        .map(|(j, c)| (j, c as u8))
                        .collect(),
                );
            }
        }
        assert_eq!(products.len(), 1653);
        Self {
            mon,
            id,
            shift,
            parent,
            products,
        }
    }
    fn solve(&self, g: &[Poly], q: &Poly, w: usize, key: usize, t: usize, out: &mut impl Write) {
        let mut sys = Table {
            piv: vec![None; size(w)],
            mul: 0,
            add: 0,
            inv: 0,
        };
        let low = size(w - 1);
        for &h in &self.mon[..size(w - 5)] {
            assert!(sys.insert(shifted(q, h, &self.id)).unwrap() < low);
        }
        for r in g {
            assert!(sys.insert(shifted(r, [0; 4], &self.id)).unwrap() >= low);
        }
        assert!(sys.piv[low..].iter().all(Option::is_some));
        let mut pending = vec![];
        for &h in &self.mon[size(w - 5)..size(w - 4)] {
            let tag = h.iter().position(|&v| v != 0).unwrap();
            if let Some(k) = sys.insert(shifted(q, h, &self.id)) {
                pending.push((k, tag));
            }
        }
        let seeds = pending.len();
        let initial = (sys.mul, sys.add, sys.inv);
        let mut visits = [0; 3];
        let mut added = [0; 3];
        for step in 0..3 {
            let mut next = vec![];
            for axis in (0..3).rev() {
                for &(k, tag) in &pending {
                    if tag < axis {
                        continue;
                    }
                    visits[step] += 1;
                    let mut r: Row = sys.piv[k]
                        .as_ref()
                        .unwrap()
                        .iter()
                        .map(|&(i, c)| (self.shift[i][axis], c))
                        .collect();
                    r.push((self.shift[k][axis], 1));
                    if let Some(i) = sys.insert(r) {
                        assert!(i < low);
                        next.push((i, axis));
                    }
                }
            }
            pending = next;
            added[step] = pending.len();
        }
        let free: Vec<_> = (0..low).filter(|&i| sys.piv[i].is_none()).collect();
        let n = free.len();
        let end = free
            .iter()
            .flat_map(|&i| self.shift[i])
            .max()
            .map_or(0, |x| x + 1);
        let mut nf = vec![];
        let mut k = 0;
        for i in 0..end {
            let r = sys.piv[i]
                .as_ref()
                .map(|p| p.iter().map(|&(j, c)| (j, 13 - c)).collect::<Row>());
            let f = if let Some(row) = r {
                sys.apply(&row, &nf, n)
            } else {
                let mut v = vec![0; n];
                v[k] = 1;
                k += 1;
                v
            };
            nf.push(f)
        }
        for i in end..self.mon.len() {
            if n == 0 {
                nf.push(vec![]);
                continue;
            }
            let (p, a) = self.parent[i - 1];
            let row: Row = free
                .iter()
                .zip(&nf[p])
                .filter_map(|(&j, &c)| (c != 0).then_some((self.shift[j][a], c)))
                .collect();
            nf.push(sys.apply(&row, &nf, n));
        }
        out.write_all(&[u8::try_from(n).unwrap()]).unwrap();
        for &i in &free {
            out.write_all(&(i as u16).to_le_bytes()).unwrap()
        }
        for f in &nf {
            out.write_all(f).unwrap()
        }
        for r in &self.products {
            out.write_all(&sys.apply(r, &nf, n)).unwrap();
        }
        println!(
            "{w},{key},{t},{n},{seeds},{},{},{},{},{},{},{end},{},{},{},{},{},{}",
            visits[0],
            visits[1],
            visits[2],
            added[0],
            added[1],
            added[2],
            initial.0,
            initial.1,
            initial.2,
            sys.mul,
            sys.add,
            sys.inv
        );
    }
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let mut rows = BufWriter::new(std::fs::File::create_new(&a[1]).unwrap());
    let mut forms = BufWriter::new(std::fs::File::create_new(&a[2]).unwrap());
    let b = Layout::new();
    println!(
        "width,mask,t,n,seeds,v1,v2,v3,p1,p2,p3,stop,setup_mul,setup_add,setup_inv,mul,add,inv"
    );
    let qs: Vec<_> = (0..13).map(input::quartic).collect();
    for (t, q) in qs.iter().enumerate() {
        assert_eq!(q.keys().map(|e| e.iter().sum::<usize>()).max(), Some(4));
        for (m, &h) in b.mon[..size(12)].iter().enumerate() {
            emit(&mut rows, "Q", t, 0, m, &shifted(q, h, &b.id))
        }
    }
    for mask in (0usize..8192).filter(|m| m.count_ones() >= 12) {
        let xs: Vec<_> = (0..13).filter(|i| mask & (1 << i) != 0).collect();
        let w = xs.len();
        let g = input::on(&xs);
        for (i, f) in g.iter().enumerate() {
            let single = (0..=w).any(|k| i + 1 == (k + 1) * (2 * w + 2 - k) / 2);
            for (m, &h) in b.mon[..size(16 - w)].iter().enumerate() {
                if (h[1] == 0 && h[2] == 0) || (h[2] == 0 && single) || i + 1 == g.len() {
                    emit(&mut rows, "G", mask, i, m, &shifted(f, h, &b.id));
                }
            }
        }
        for (t, q) in qs.iter().enumerate() {
            b.solve(&g, q, w, mask, t, &mut forms)
        }
    }
    rows.flush().unwrap();
    forms.flush().unwrap();
}
