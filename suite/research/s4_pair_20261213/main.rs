// Only the fixed grid and quartic coefficient adapter, block and identifiers.
include!("input.inc");
use std::collections::BTreeSet;
use std::io::{BufWriter, Write};
fn plus(x: E, y: E) -> E {
    std::array::from_fn(|i| x[i] + y[i])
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
    assert_eq!(reps.len(), 680);
    // Shift identifiers enumerate plain monomials through degree ten.
    let shifts: Vec<E> = (0..=10)
        .flat_map(|d| (0..=d).flat_map(move |a| (0..=d - a).map(move |v| [a, v, d - a - v, 0])))
        .collect();
    let mut emit = |tag: &str, key: usize, id: usize, s: usize, f: &Poly| {
        write!(out, "{tag} {key} {id} {s}").unwrap();
        for (&e, c) in f {
            let (i, j) = reps[&plus(e, shifts[s])];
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
            for (s, &[_, v, r, _]) in shifts[..20].iter().enumerate() {
                if (v == 0 && r == 0) || (r == 0 && one_or_none) || unmodified {
                    emit("G", mask, id, s, f);
                }
            }
        }
    }
    for t in ts {
        let q = input::quartic(t as i32);
        for s in 0..shifts.len() {
            if !cfg!(full) && (220..223).contains(&s) {
                continue;
            }
            emit("Q", t, 0, s, &q);
        }
    }
}
