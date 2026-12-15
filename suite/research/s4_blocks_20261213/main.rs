// Only the fixed grid and quartic coefficient adapter, block and identifiers.
include!("input.inc");
use std::collections::BTreeSet;
use std::io::{BufWriter, Write};
fn plus(x: E, y: E) -> E {
    std::array::from_fn(|i| x[i] + y[i])
}
fn weight(x: E) -> usize {
    x.iter().sum()
}
fn main() {
    let b: Vec<E> = include_str!("block.txt")
        .lines()
        .map(|s| {
            let t = s.as_bytes();
            [t[0], t[1], t[2], 48].map(|v| (v - 48) as usize)
        })
        .collect();
    let mut out = BufWriter::new(std::io::stdout().lock());
    writeln!(
        out,
        "B {}",
        include_str!("block.txt")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    )
    .unwrap();
    let mut reps = BTreeMap::new();
    for (i, &x) in b.iter().enumerate() {
        for (j, &y) in b.iter().enumerate().skip(i) {
            let &mut (k, l) = reps.entry(plus(x, y)).or_insert((i, j));
            if (i, j) != (k, l) {
                writeln!(out, "C {i} {j} {k} {l}").unwrap();
            }
        }
    }
    assert_eq!(reps.len(), 455);
    let mut todo: BTreeSet<_> = reps.keys().copied().filter(|&e| weight(e) <= 10).collect();
    let mut shifts = vec![];
    while !todo.is_empty() {
        let j = (0..b.len())
            .max_by_key(|&i| b.iter().filter(|&&y| todo.contains(&plus(b[i], y))).count())
            .unwrap();
        let old = todo.len();
        for &y in &b {
            todo.remove(&plus(b[j], y));
        }
        assert!(todo.len() < old);
        shifts.push(j);
    }
    for i in (0..shifts.len()).rev() {
        let mut hit = BTreeSet::new();
        for (j, &a) in shifts.iter().enumerate() {
            if i != j {
                for &x in &b {
                    hit.insert(plus(b[a], x));
                }
            }
        }
        if reps.keys().all(|&x| weight(x) > 10 || hit.contains(&x)) {
            shifts.remove(i);
        }
    }
    shifts.sort();
    if !cfg!(initial) && !cfg!(greedy) {
        shifts = vec![0, 1, 2, 5, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17];
    }
    assert_eq!(shifts[0], 0);
    let mut emit = |tag: &str, key: usize, id: usize, s: usize, f: &Poly| {
        write!(out, "{tag} {key} {id} {s}").unwrap();
        for (&e, c) in f {
            let (i, j) = reps[&plus(e, b[s])];
            write!(out, " {c},{i},{j}").unwrap();
        }
        writeln!(out).unwrap();
    };
    let mut masks = BTreeSet::new();
    let mut ts = BTreeSet::new();
    for l in include_str!("cases.csv").lines() {
        let (x, y) = l.split_once(',').unwrap();
        masks.insert(x.parse::<usize>().unwrap());
        ts.insert(y.parse::<usize>().unwrap());
    }
    for mask in masks {
        let xs: Vec<_> = (0..13).filter(|i| mask & (1 << i) != 0).collect();
        for (id, f) in input::on(&xs).iter().enumerate() {
            let unmodified = id == 77;
            let one_or_none = (0..12).any(|i| id == (i + 1) * (24 - i) / 2 - 1);
            for s in 0..4 {
                if cfg!(initial)
                    || s == 0
                    || s == 3
                    || (s == 2 && one_or_none)
                    || (s == 1 && unmodified)
                {
                    emit("G", mask, id, s, f);
                }
            }
        }
    }
    for t in ts {
        let q = input::quartic(t as i32);
        for &s in &shifts {
            emit("Q", t, 0, s, &q);
        }
    }
}
