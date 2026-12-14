//! Fixed-schedule border elimination, with and without scaled-row reuse.
use std::collections::BTreeMap;
use std::io::{BufWriter, Write};
include!("input.inc");

#[derive(Default, Clone, Copy)]
struct Cost {
    mul: u64,
    add: u64,
    inv: u64,
}
impl Cost {
    fn csv(self) -> String {
        format!("{},{},{}", self.mul, self.add, self.inv)
    }
}
struct Pivot {
    tail: Row,
    // Each scalar residue 2..6 is materialized only when first used.
    scaled: [Option<Row>; 5],
}
impl Pivot {
    fn new(tail: Row) -> Self {
        Self {
            tail,
            scaled: Default::default(),
        }
    }
    fn apply<const CACHE: bool>(&mut self, c: u8, v: &mut [u8], cost: &mut Cost) {
        assert!((1..13).contains(&c));
        cost.add += self.tail.len() as u64;
        if !CACHE {
            cost.mul += self.tail.len() as u64;
            for &(j, b) in &self.tail {
                v[j] = (v[j] + (13 - c) * b) % 13;
            }
            return;
        }
        let factor = c.min(13 - c);
        let row = if factor == 1 {
            &self.tail
        } else {
            self.scaled[factor as usize - 2].get_or_insert_with(|| {
                cost.mul += self.tail.len() as u64;
                self.tail
                    .iter()
                    .map(|&(j, b)| (j, factor * b % 13))
                    .collect()
            })
        };
        for &(j, b) in row.iter() {
            v[j] = if c <= 6 {
                (v[j] + 13 - b) % 13
            } else {
                (v[j] + b) % 13
            };
        }
    }
}
fn sparse(v: &[u8]) -> Row {
    v.iter()
        .enumerate()
        .filter_map(|(j, &c)| (c != 0).then_some((j, c)))
        .collect()
}

struct Table<const CACHE: bool> {
    piv: Vec<Option<Pivot>>,
    cost: Cost,
}
impl<const CACHE: bool> Table<CACHE> {
    fn new() -> Self {
        Self {
            piv: (0..364).map(|_| None).collect(),
            cost: Cost::default(),
        }
    }
    fn insert(&mut self, row: &Row, divisors: &[usize]) -> Option<usize> {
        let mut v = [0; 364];
        for &(j, b) in row {
            assert_eq!(v[j], 0);
            v[j] = b;
        }
        // The first pass is polynomial division by the degree-four relation.
        for &i in divisors {
            if v[i] != 0 {
                self.piv[i]
                    .as_mut()
                    .unwrap()
                    .apply::<CACHE>(v[i], &mut v, &mut self.cost);
                v[i] = 0;
            }
        }
        for i in (0..364).rev() {
            let a = v[i];
            if a == 0 {
                continue;
            }
            if let Some(p) = &mut self.piv[i] {
                p.apply::<CACHE>(a, &mut v, &mut self.cost);
                continue;
            }
            let mut tail = sparse(&v[..i]);
            if a != 1 {
                self.cost.inv += 1;
                self.cost.mul += tail.len() as u64;
                let inv = [0, 1, 7, 9, 10, 8, 11, 2, 5, 3, 4, 6, 12][a as usize];
                for (_, b) in &mut tail {
                    *b = *b * inv % 13
                }
            }
            self.piv[i] = Some(Pivot::new(tail));
            return Some(i);
        }
        None
    }
    fn forms(&mut self, input: &Input, short: bool) -> (Vec<usize>, Vec<Vec<u8>>) {
        let free: Vec<_> = (0..364).filter(|&i| self.piv[i].is_none()).collect();
        let n = free.len();
        let mut nf: Vec<Vec<u8>> = Vec::new();
        let mut basis: Vec<Pivot> = Vec::new();
        let mut k = 0;
        // Back substitute only through the last coordinate product of a free monomial.
        let stop = if short {
            1 + free.iter().flat_map(|&i| input.shift[i]).max().unwrap()
        } else {
            364
        };
        for p in &self.piv[..stop] {
            let mut f = vec![0; n];
            if let Some(p) = p {
                for &(j, a) in &p.tail {
                    basis[j].apply::<CACHE>(a, &mut f, &mut self.cost)
                }
            } else {
                f[k] = 1;
                k += 1;
            }
            basis.push(Pivot::new(sparse(&f)));
            nf.push(f);
        }
        for i in stop..680 {
            let (p, a) = input.parent[i - 1];
            let mut f = vec![0; n];
            for (&c, &j) in nf[p].iter().zip(&free) {
                if c != 0 {
                    basis[input.shift[j][a]].apply::<CACHE>(13 - c, &mut f, &mut self.cost);
                }
            }
            nf.push(f);
        }
        (free, nf)
    }
}

#[derive(PartialEq)]
struct Output {
    free: Vec<usize>,
    nf: Vec<Vec<u8>>,
    visits: [usize; 3],
}
fn reduce<const CACHE: bool>(
    input: &Input,
    mask: usize,
    t: usize,
    divide: bool,
    short: bool,
) -> (Output, Cost, Cost) {
    let mut table = Table::<CACHE>::new();
    let q = &input.quartic[&t];
    let mon = mons();
    let lead = q[0].iter().map(|p| p.0).max().unwrap();
    assert_eq!(degree(mon[lead]), 4);
    let mut divisors = vec![];
    for (i, r) in q[..84].iter().enumerate() {
        let k = table.insert(r, &[]).unwrap();
        assert_eq!(mon[k], plus(mon[lead], mon[i]));
        divisors.push(k);
    }
    divisors.reverse();
    assert!(divisors.windows(2).all(|p| p[0] > p[1]));
    if !divide {
        divisors.clear();
    }
    for g in input.grid[&mask]
        .iter()
        .filter(|r| r.iter().all(|&(j, _)| j < 364))
    {
        assert!(table.insert(g, &divisors).unwrap() >= 286);
    }
    assert!(table.piv[286..].iter().all(Option::is_some));
    let mut pending = vec![];
    // Degree-seven multipliers are already ordered by descending first nonzero axis.
    for i in 84..120 {
        let k = table.insert(&q[i], &divisors).unwrap();
        assert!(k < 286);
        let tag = mon[i].iter().position(|&v| v != 0).unwrap();
        pending.push((k, tag));
    }
    let setup = table.cost;
    let mut visits = [0; 3];
    for count in &mut visits {
        let mut next = vec![];
        for axis in (0..3).rev() {
            for &(i, tag) in &pending {
                if axis > tag {
                    continue;
                }
                *count += 1;
                let tail = &table.piv[i].as_ref().unwrap().tail;
                let mut row: Row = tail
                    .iter()
                    .map(|&(j, b)| (input.shift[j][axis], b))
                    .collect();
                row.push((input.shift[i][axis], 1));
                if let Some(k) = table.insert(&row, &divisors) {
                    assert!(k < 286);
                    next.push((k, axis));
                }
            }
        }
        pending = next;
    }
    let (free, nf) = table.forms(input, short);
    (Output { free, nf, visits }, setup, table.cost)
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let input = Input::read(&a[1]);
    assert_eq!(input.literal.len(), 805);
    let mut f = BufWriter::new(std::fs::File::create_new(&a[2]).unwrap());
    for &(i, j) in &input.pairs {
        f.write_all(&[i as u8, j as u8]).unwrap();
    }
    let compare = a.get(3).is_some_and(|s| s == "compare");
    if compare {
        println!("mask,t,n,d8,d9,d10,setup_mul,setup_add,setup_inv,cached_mul,cached_add,cached_inv,plain_mul,plain_add,plain_inv,lazy_mul,lazy_add,lazy_inv,full_mul,full_add,full_inv,plain_setup_mul,plain_setup_add,plain_setup_inv,lazy_setup_mul,lazy_setup_add,lazy_setup_inv");
    }
    for case in include_str!("cases.csv").lines() {
        let (m, t) = case.split_once(',').unwrap();
        let (m, t) = (num(m), num(t));
        let (out, setup, cost) = reduce::<true>(&input, m, t, true, true);
        let n = out.free.len();
        f.write_all(&[u8::try_from(n).unwrap()]).unwrap();
        for &j in &out.free {
            f.write_all(&(j as u16).to_le_bytes()).unwrap();
        }
        for &i in &input.map {
            f.write_all(&out.nf[i]).unwrap();
        }
        if compare {
            let (plain, plain_setup, p) = reduce::<false>(&input, m, t, true, true);
            let (lazy, lazy_setup, l) = reduce::<false>(&input, m, t, false, true);
            let (full, _, b) = reduce::<false>(&input, m, t, true, false);
            assert!(out == full && out == plain && plain == lazy, "{case}");
            let [x, y, z] = out.visits;
            println!(
                "{case},{n},{x},{y},{z},{},{},{},{},{},{},{}",
                setup.csv(),
                cost.csv(),
                p.csv(),
                l.csv(),
                b.csv(),
                plain_setup.csv(),
                lazy_setup.csv()
            );
        }
    }
    f.flush().unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn division_clears_leading_term() {
        let mut s = Table::<true>::new();
        let row = vec![(1, 1), (0, 2)];
        assert_eq!(s.insert(&row, &[]), Some(1));
        assert_eq!(s.insert(&row, &[1]), None);
        assert!(s.piv[0].is_none());
        assert_eq!((s.cost.mul, s.cost.add), (0, 1));
    }

    #[test]
    fn signed_cache_charges_once() {
        let mut p = Pivot::new((0..12).map(|j| (j, j as u8 + 1)).collect());
        let mut cost = Cost::default();
        for c in 1..13 {
            let mut x = [7; 12];
            p.apply::<true>(c, &mut x, &mut cost);
            for (i, b) in x.iter().enumerate() {
                assert_eq!(*b, (7 + (13 - c) * (i as u8 + 1)) % 13);
            }
        }
        assert_eq!((cost.mul, cost.add), (5 * 12, 12 * 12));
    }
}
