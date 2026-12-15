// Input is the digest-pinned #2816 stream. No survivor coordinates.
use std::collections::{BTreeMap, BTreeSet};
type Mon = Vec<usize>;
fn num(x: &str) -> usize {
    x.parse().unwrap()
}
fn term(t: &str) -> (Mon, i32) {
    let mut it = t.split(',').map(num);
    let c = it.next().unwrap();
    let mut word = vec![];
    for i in 0..10 {
        word.extend(std::iter::repeat(i).take(it.next().unwrap()));
    }
    assert!(it.next().is_none() && (1..13).contains(&c));
    (word, c as i32)
}

#[derive(Default)]
struct Echelon {
    rows: BTreeMap<Mon, Vec<(Mon, i32)>>,
    mul: usize,
    add: usize,
    inv: usize,
}
impl Echelon {
    // High pivots. A missing pivot gives a unit vector in the complement.
    // At fixed degree the least sorted index word has the largest exponent tuple.
    fn insert(&mut self, mut v: BTreeMap<Mon, i32>) {
        while let Some((key, &t)) = v.first_key_value() {
            if let Some(p) = self.rows.get(key) {
                for (m, a) in p {
                    let z = (v.get(m).copied().unwrap_or(0) - t * a).rem_euclid(13);
                    self.mul += 1;
                    self.add += 1;
                    if z == 0 {
                        v.remove(m);
                    } else {
                        v.insert(m.clone(), z);
                    }
                }
            } else {
                let lead = key.clone();
                if t != 1 {
                    self.inv += 1;
                    let inv = (1..13).find(|s| s * t % 13 == 1).unwrap();
                    for a in v.values_mut() {
                        *a = *a * inv % 13;
                        self.mul += 1;
                    }
                }
                self.rows.insert(lead, v.into_iter().collect());
                return;
            }
        }
    }
}

fn reduce(data: &str) {
    println!("mask,t,vars,free,linear,quadratic,products,rank,syz,cubic_space,cubic,old_cubic,rows,dreg,mul,add,inv");
    let mut lines = data.lines().skip(1);
    let mut total = 0;
    while let Some(line) = lines.next() {
        let f: Vec<_> = line.split(',').collect();
        let vars = 3 + num(f[6]);
        let mut free: BTreeSet<_> = (0..vars).collect();
        let mut small = vec![];
        let mut quads = vec![];
        let mut cubics = BTreeMap::new();
        for _ in 0..num(f[9]) {
            let row = lines.next().unwrap();
            let terms: Vec<_> = row
                .strip_prefix("R ")
                .unwrap()
                .split_whitespace()
                .map(term)
                .collect();
            let (lead, c) = &terms[0];
            assert_eq!(*c, 1);
            match lead.len() {
                1 => {
                    assert!(free.remove(&lead[0]));
                    small.push(row);
                }
                2 => {
                    quads.push(
                        terms
                            .into_iter()
                            .filter(|(e, _)| e.len() == 2)
                            .collect::<Vec<_>>(),
                    );
                    small.push(row);
                }
                3 => {
                    assert!(terms[1..].iter().all(|(e, _)| e.len() < 3));
                    assert!(cubics.insert(lead.clone(), row).is_none());
                }
                _ => panic!("degree"),
            }
        }
        let r = free.len();
        let q = quads.len();
        let mut matrix = Echelon::default();
        for h in quads {
            assert!(h.iter().all(|(e, _)| e.iter().all(|a| free.contains(a))));
            for &i in &free {
                let mut row = BTreeMap::new();
                for (e, c) in &h {
                    let mut key = e.clone();
                    key.push(i);
                    key.sort();
                    assert!(row.insert(key, *c).is_none());
                }
                matrix.insert(row);
            }
        }
        let rank = matrix.rows.len();
        let dim = r * (r + 1) * (r + 2) / 6;
        let missing = dim - rank;
        let mut keep = vec![];
        for &i in &free {
            for &j in free.range(i..) {
                for &k in free.range(j..) {
                    let key = vec![i, j, k];
                    if !matrix.rows.contains_key(&key) {
                        keep.push(cubics[&key]);
                    }
                }
            }
        }
        assert_eq!(missing, keep.len());
        // Linear and quadratic heads already fill degree two iff
        // the independent quadratics fill the eliminated ring there.
        let dreg = if q == r * (r + 1) / 2 { 2 } else { 3 };
        println!(
            "{},{},{vars},{r},{},{q},{},{rank},{},{dim},{missing},{},{},{dreg},{},{},{}",
            f[0],
            f[1],
            vars - r,
            q * r,
            q * r - rank,
            cubics.len(),
            small.len() + missing,
            matrix.mul,
            matrix.add,
            matrix.inv
        );
        for row in small.into_iter().chain(keep) {
            println!("{row}");
        }
        total += 1;
    }
    assert_eq!(total, 891);
}
#[cfg(not(test))]
fn main() {
    reduce(&std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap());
}
#[test]
fn minimal_systems() {
    reduce(&std::fs::read_to_string(std::env::var("FRONTIER_BASES").unwrap()).unwrap());
}
