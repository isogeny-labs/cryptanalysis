//! Exact elimination over F13. Coefficients are canonical residues.
use std::collections::BTreeMap;
use std::io::{BufWriter, Write};
type Row = Vec<(usize, u8)>;
type E = [usize; 3];
fn num(s: &str) -> usize {
    s.parse().unwrap()
}
fn degree<const N: usize>(e: [usize; N]) -> usize {
    e.iter().sum()
}
fn plus<const N: usize>(a: [usize; N], b: [usize; N]) -> [usize; N] {
    std::array::from_fn(|i| a[i] + b[i])
}
fn mons() -> Vec<E> {
    (0..=14)
        .flat_map(|d| (0..=d).flat_map(move |a| (0..=d - a).map(move |b| [a, b, d - a - b])))
        .collect()
}
#[derive(Default, Clone, Copy)]
struct Cost {
    mul: u64,
    add: u64,
    inv: u64,
}
impl Cost {
    fn print(self) -> String {
        format!("{},{},{}", self.mul, self.add, self.inv)
    }
    fn axpy(&mut self, x: &mut [u8], row: &Row, c: u8) {
        // Target -= c * row. Include unit factors and zero destinations.
        self.mul += row.len() as u64;
        self.add += row.len() as u64;
        for &(j, b) in row {
            x[j] = (x[j] + (13 - c) * b) % 13;
        }
    }
}
struct System {
    p: Vec<Option<Row>>,
    cost: Cost,
}
impl System {
    fn new(w: usize) -> Self {
        Self {
            p: vec![None; w],
            cost: Cost::default(),
        }
    }
    fn insert(&mut self, r: &Row) -> Option<usize> {
        let mut v = vec![0; self.p.len()];
        for &(i, b) in r {
            assert_eq!(v[i], 0);
            v[i] = b;
        }
        for i in (0..v.len()).rev() {
            let a = v[i];
            if a == 0 {
                continue;
            }
            if let Some(row) = &self.p[i] {
                self.cost.axpy(&mut v, row, a);
                continue;
            }
            let mut row: Row = (0..i).filter(|&j| v[j] != 0).map(|j| (j, v[j])).collect();
            if a != 1 {
                let inv = [0, 1, 7, 9, 10, 8, 11, 2, 5, 3, 4, 6, 12][a as usize];
                self.cost.inv += 1;
                self.cost.mul += row.len() as u64;
                for (_, b) in &mut row {
                    *b = *b * inv % 13;
                }
            }
            self.p[i] = Some(row);
            return Some(i);
        }
        None
    }
    fn free(&self) -> Vec<usize> {
        (0..self.p.len()).filter(|&i| self.p[i].is_none()).collect()
    }
    fn solve(&mut self) -> Vec<Vec<u8>> {
        let n = self.free().len();
        let mut forms: Vec<Vec<u8>> = vec![];
        let mut k = 0;
        for r in &self.p {
            let mut f = vec![0; n];
            if let Some(row) = r {
                for &(j, a) in row {
                    for (v, &b) in f.iter_mut().zip(&forms[j]) {
                        if b != 0 {
                            *v = (*v + (13 - a) * b) % 13;
                            self.cost.mul += 1;
                            self.cost.add += 1;
                        }
                    }
                }
            } else {
                f[k] = 1;
                k += 1
            }
            forms.push(f)
        }
        forms
    }
}
struct Input {
    literal: Vec<Row>,
    map: Vec<usize>,
    grid: BTreeMap<usize, Vec<Row>>,
    quartic: BTreeMap<usize, Vec<Row>>,
    shift: Vec<[usize; 3]>,
    parent: Vec<(usize, usize)>,
    pairs: Vec<(usize, usize)>,
}
impl Input {
    fn read(path: &str) -> Self {
        let raw = std::fs::read_to_string(path).unwrap();
        let mut lines = raw.lines();
        let slots: Vec<E> = lines
            .next()
            .unwrap()
            .split_whitespace()
            .skip(1)
            .map(|s| {
                s.as_bytes()
                    .iter()
                    .map(|b| (b - b'0') as usize)
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap()
            })
            .collect();
        let mon = mons();
        let id: BTreeMap<_, _> = mon.iter().enumerate().map(|(i, &e)| (e, i)).collect();
        let mut map: Vec<usize> = (0..680).collect();
        let mut idx = [[usize::MAX; 54]; 54];
        let mut pairs = vec![(0, 0); 680];
        let mut seen = [false; 680];
        for i in 0..54 {
            for j in i..54 {
                let k = id[&plus(slots[i], slots[j])];
                idx[i][j] = if seen[k] {
                    map.push(k);
                    pairs.push((i, j));
                    map.len() - 1
                } else {
                    seen[k] = true;
                    pairs[k] = (i, j);
                    k
                };
            }
        }
        assert!(seen.into_iter().all(|x| x));
        let mut literal = vec![];
        let mut grid = BTreeMap::<usize, Vec<Row>>::new();
        let mut quartic = BTreeMap::<usize, Vec<Row>>::new();
        for line in lines {
            let mut f = line.split_whitespace();
            let tag = f.next().unwrap();
            if tag == "C" {
                let a: Vec<_> = f.map(num).collect();
                let i = idx[a[0]][a[1]];
                let j = idx[a[2]][a[3]];
                assert_eq!(map[i], j);
                assert!(i >= 680);
                literal.push(vec![(i, 1), (j, 12)]);
            } else {
                let key = num(f.next().unwrap());
                let target = if tag == "G" {
                    &mut grid
                } else {
                    assert_eq!(tag, "Q");
                    &mut quartic
                };
                let r = f
                    .skip(2)
                    .map(|t| {
                        let mut a = t.split(',').map(num);
                        let c = a.next().unwrap();
                        let k = idx[a.next().unwrap()][a.next().unwrap()];
                        assert!(k < 680 && (1..13).contains(&c));
                        (k, c as u8)
                    })
                    .collect();
                target.entry(key).or_default().push(r);
            }
        }
        assert_eq!(literal.len(), 805);
        let shift: Vec<[usize; 3]> = mon[..560]
            .iter()
            .map(|&e| {
                std::array::from_fn(|j| {
                    let mut b = e;
                    b[j] += 1;
                    id[&b]
                })
            })
            .collect();
        let parent = mon
            .iter()
            .skip(1)
            .map(|&e| {
                let j = e.iter().position(|&a| a != 0).unwrap();
                let mut b = e;
                b[j] -= 1;
                (id[&b], j)
            })
            .collect();
        Self {
            literal,
            map,
            grid,
            quartic,
            shift,
            parent,
            pairs,
        }
    }
    fn direct(&self, g: &[Row], q: &[Row]) -> (Vec<usize>, Vec<Vec<u8>>, Cost) {
        let mut sys = System::new(1485);
        for r in self.literal.iter().chain(g).chain(q) {
            sys.insert(r);
        }
        let free = sys.free();
        let nf = sys.solve();
        (free, nf, sys.cost)
    }
    // Filtered closure. Every pivot with degree <=10 is shifted at most once per axis.
    fn compact(
        &self,
        g: &[Row],
        q: &[Row],
        ordered: bool,
    ) -> (Vec<usize>, Vec<Vec<u8>>, Cost, usize, String) {
        let mut sys = System::new(364);
        let mut pending = vec![];
        for r in q
            .iter()
            .chain(g)
            .filter(|r| r.iter().all(|&(j, _)| j < 364))
        {
            if let Some(i) = sys.insert(r) {
                if i < 286 {
                    pending.push((i, 0))
                }
            }
        }
        assert!(sys.p[286..].iter().all(Option::is_some));
        // The first 84 low pivots are quartic multiples with multiplier degree <=6.
        // All their coordinate multiples are already in the initial space.
        assert_eq!(pending.len(), 120);
        if ordered {
            pending.drain(..84);
        }
        let mut profile = vec![sys.free().len()];
        while !pending.is_empty() && (!ordered || profile.len() <= 3) {
            let mut next = vec![];
            let mut visits = vec![];
            if ordered {
                for axis in 0..3 {
                    for &(i, start) in &pending {
                        if axis >= start {
                            visits.push((i, axis));
                        }
                    }
                }
            } else {
                for &(i, _) in &pending {
                    for axis in 0..3 {
                        visits.push((i, axis));
                    }
                }
            }
            for (i, axis) in visits {
                let mut row: Row = sys.p[i]
                    .as_ref()
                    .unwrap()
                    .iter()
                    .map(|&(j, b)| (self.shift[j][axis], b))
                    .collect();
                row.push((self.shift[i][axis], 1));
                if let Some(k) = sys.insert(&row) {
                    assert!(k < 286);
                    next.push((k, if ordered { axis } else { 0 }))
                }
            }
            pending = next;
            profile.push(sys.free().len());
        }
        let free = sys.free();
        let mut nf = sys.solve();
        let initial = sys.cost.mul;
        for i in 364..680 {
            let (p, a) = self.parent[i - 1];
            let mut f = vec![0; free.len()];
            for (&c, &j) in nf[p].iter().zip(&free) {
                if c == 0 {
                    continue;
                }
                for (b, &x) in f.iter_mut().zip(&nf[self.shift[j][a]]) {
                    if x != 0 {
                        *b = (*b + c * x) % 13;
                        sys.cost.mul += 1;
                        sys.cost.add += 1;
                    }
                }
            }
            nf.push(f);
        }
        (
            free,
            self.map.iter().map(|&i| nf[i].clone()).collect(),
            sys.cost,
            initial as usize,
            profile
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(":"),
        )
    }
}
// Direct #2824 cubic closure. Include all monomials up through degree three.
type A = [usize; 12];
fn affine(lines: &mut std::str::Lines, mask: usize, t: usize) -> (Cost, Cost, usize) {
    let f: Vec<_> = lines.next().unwrap().split(',').collect();
    let get = |i: usize| num(f[i]);
    assert_eq!((get(0), get(1)), (mask, t));
    let setup = Cost {
        mul: (get(3) + get(13)) as u64,
        add: (get(4) + get(14)) as u64,
        inv: (get(5) + get(15)) as u64,
    };
    let v = 3 + get(8);
    let mut mon: Vec<A> = vec![[0; 12]];
    for d in 1..=3 {
        let mut layer = std::collections::BTreeSet::new();
        for &e in &mon {
            if degree(e) == d - 1 {
                for j in 0..v {
                    let mut a = e;
                    a[j] += 1;
                    layer.insert(a);
                }
            }
        }
        mon.extend(layer);
    }
    let id: BTreeMap<_, _> = mon.iter().enumerate().map(|(i, &e)| (e, i)).collect();
    let mut s = System::new(mon.len());
    for _ in 0..get(10) {
        let poly: Vec<(A, u8)> = lines
            .next()
            .unwrap()
            .split_whitespace()
            .skip(1)
            .map(|term| {
                let a: Vec<_> = term.split(',').map(num).collect();
                (a[1..].try_into().unwrap(), a[0] as u8)
            })
            .collect();
        let d = poly.iter().map(|p| degree(p.0)).max().unwrap();
        for &e in mon.iter().take_while(|&&e| degree(e) + d <= 3) {
            s.insert(&poly.iter().map(|&(a, x)| (id[&plus(a, e)], x)).collect());
        }
    }
    assert!(s.free().iter().all(|&i| degree(mon[i]) <= 2));
    let n = s.free().len();
    s.solve();
    (setup, s.cost, n)
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let input = Input::read(&a[1]);
    // The two-argument mode has no reference or baseline input.
    let mut out = BufWriter::new(std::fs::File::create_new(&a[2]).unwrap());
    for &(i, j) in &input.pairs {
        out.write_all(&[i as u8, j as u8]).unwrap()
    }
    let data = a.get(3).map(|path| std::fs::read_to_string(path).unwrap());
    let mut lines = data.as_deref().unwrap_or("").lines();
    let mut closure = a
        .get(4)
        .map(|path| BufWriter::new(std::fs::File::create_new(path).unwrap()));
    if data.is_some() {
        lines.next();
        let header="mask,t,n,compact_mul,compact_add,compact_inv,low_mul,profile,literal_mul,literal_add,literal_inv,setup_mul,setup_add,setup_inv,cubic_mul,cubic_add,cubic_inv";
        println!("{header}");
        writeln!(closure.as_mut().unwrap(), "{header}").unwrap();
    }
    for case in include_str!("../s4_symbolic_20261213/cases.csv").lines() {
        let (m, u) = case.split_once(',').unwrap();
        let (mask, t) = (num(m), num(u));
        let (g, q) = (&input.grid[&mask], &input.quartic[&t]);
        assert_eq!((g.len(), q.len()), (394, 283));
        let (free, nf, cost, low, profile) = input.compact(g, q, true);
        let n = free.len();
        out.write_all(&[u8::try_from(n).unwrap()]).unwrap();
        for &j in &free {
            out.write_all(&(j as u16).to_le_bytes()).unwrap()
        }
        for row in &nf {
            out.write_all(row).unwrap()
        }
        if let Some(log) = &mut closure {
            let (basis, full, literal) = input.direct(g, q);
            assert_eq!(basis, free, "{case} {profile}");
            assert!(nf == full, "{case}");
            let (setup, cubic, dimension) = affine(&mut lines, mask, t);
            assert_eq!(n, dimension);
            let tail = format!("{},{},{}", literal.print(), setup.print(), cubic.print());
            println!("{case},{n},{},{low},{profile},{tail}", cost.print());
            let (old_basis, old_nf, old, initial, rounds) = input.compact(g, q, false);
            assert!(free == old_basis && nf == old_nf);
            writeln!(log, "{case},{n},{},{initial},{rounds},{tail}", old.print()).unwrap();
        }
    }
    if let Some(log) = &mut closure {
        log.flush().unwrap();
    }
    out.flush().unwrap();
    assert!(lines.next().is_none());
}
