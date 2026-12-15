//! Ambient construction. No summation input or site data.
#![allow(dead_code)]
include!("../s4_orbitbase_20261214/algebra.rs");
use std::{env, fs, path::Path};

struct Generator(u64);
impl Generator {
    fn next(&mut self) -> u8 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((x ^ (x >> 31)) % 13) as u8
    }
}
fn words(n: usize, d: usize) -> Vec<Vec<usize>> {
    let mut w = vec![vec![]];
    let mut i = 0;
    while w[i].len() < d {
        for j in w[i].last().copied().unwrap_or(0)..n {
            let mut u = w[i].clone();
            u.push(j);
            w.push(u);
        }
        i += 1;
    }
    w
}
fn multiply(f: &Field, a: &Poly, b: &Poly) -> Poly {
    let mut p = Poly::new();
    for (&u, &x) in a {
        for (&v, &y) in b {
            let z = p.entry(plus(u, v)).or_default();
            *z = f.a(*z, f.m(x, y));
        }
    }
    p.retain(|_, v| *v != 0);
    p
}
fn orbit(e: E) -> Poly {
    PERMS.iter().map(|p| (p.map(|i| e[i]), 1)).collect()
}
fn main() {
    let dest = env::args().nth(1).unwrap();
    let dest = Path::new(&dest);
    let f = Field::new(13, &[0]);
    let groups: Vec<V> = (0..6)
        .map(|i| (2 * i..if i == 5 { 13 } else { 2 * i + 2 }).collect())
        .collect();
    let mut blocks = vec![];
    for i in 0..6 {
        for j in i..6 {
            for k in j..6 {
                blocks.push(Tensor::new(&f, &[i, j, k].map(|x| groups[x].clone())));
            }
        }
    }
    let n: usize = blocks.iter().map(|t| t.orbits.len()).sum();
    assert_eq!(n, 455);
    let global = elementary();
    let pool: Vec<_> = words(3, 6)
        .iter()
        .filter(|w| w.len() >= 2)
        .map(|w| {
            w.iter()
                .fold(Poly::from([(ONE, 1)]), |a, &j| multiply(&f, &a, &global[j]))
        })
        .collect();
    assert_eq!(pool.len(), 80);
    let mut old = Generator(764);
    let first: M = (0..9)
        .map(|_| (0..52).map(|_| old.next()).collect())
        .collect();
    let mut rng = Generator(767);
    let mut ranks = vec![];
    let all = words(29, 3);
    let idx: BTreeMap<_, _> = all
        .iter()
        .enumerate()
        .map(|(i, w)| (w.clone(), i))
        .collect();
    let parents: Vec<_> = all
        .iter()
        .skip(1)
        .map(|w| (idx[&w[..w.len() - 1]], *w.last().unwrap()))
        .collect();
    assert_eq!(all.len(), 4960);
    for _ in 0..32 {
        let mut forms = first.clone();
        forms.extend((0..17).map(|_| (0..80).map(|_| rng.next()).collect::<V>()));
        let mut vars = global.to_vec();
        for coeffs in &forms {
            let mut a = Poly::new();
            for (&c, p) in coeffs.iter().zip(&pool) {
                for (&e, &x) in p {
                    let z = a.entry(e).or_default();
                    *z = f.a(*z, f.m(c, x));
                }
            }
            a.retain(|_, v| *v != 0);
            vars.push(a);
        }
        let actions: Vec<Vec<M>> = blocks
            .iter()
            .map(|b| {
                vars.iter()
                    .map(|p| {
                        let r = b.rem(p.clone());
                        (0..b.orbits.len()).map(|i| b.row(i, &r)).collect()
                    })
                    .collect()
            })
            .collect();
        let one = blocks
            .iter()
            .flat_map(|b| unit(b.orbits.len(), 0))
            .collect::<V>();
        let mut values = vec![one];
        let extend = |values: &mut M, i: usize| {
            let (prev, j) = parents[i - 1];
            let mut v = vec![];
            for matrices in &actions {
                let a = &matrices[j];
                let off = v.len();
                v.extend(f.apply(&values[prev][off..off + a.len()], a));
            }
            values.push(v);
        };
        for i in 1..465 {
            extend(&mut values, i);
        }
        let mut span = Span {
            f: &f,
            piv: vec![None; n],
        };
        let mut rank = 0;
        let mut omitted = vec![];
        for (i, v) in values.iter().enumerate() {
            if span.insert(v.clone(), rank) {
                rank += 1;
            } else {
                omitted.push(i);
            }
        }
        ranks.push(rank);
        println!("trial {} rank {}", ranks.len(), rank);
        if rank < n {
            continue;
        }
        assert!(omitted.len() == 10 && omitted[0] >= 30);
        println!("omitted {omitted:?}");
        let mut rules: M = omitted
            .iter()
            .map(|&i| span.convert(values[i].clone()))
            .collect();
        println!(
            "dependency tails {}",
            rules.iter().flatten().filter(|&&x| x != 0).count()
        );
        for i in 465..all.len() {
            extend(&mut values, i);
            rules.push(span.convert(values[i].clone()));
        }
        let mut map = vec![];
        for i in 0..=4 {
            for j in i..=4 {
                for k in j..=4 {
                    let p = orbit([i, j, k]);
                    let v = blocks
                        .iter()
                        .flat_map(|b| b.row(0, &b.rem(p.clone())))
                        .collect();
                    map.push(span.convert(v));
                }
            }
        }
        let nnz = |m: &M| m.iter().flatten().filter(|&&x| x != 0).count();
        println!(
            "setup {} {} {} {} {} {}",
            nnz(&forms),
            rules.len(),
            nnz(&rules),
            map.len(),
            nnz(&map),
            blocks.iter().map(|b| b.orbits.len().pow(2)).sum::<usize>()
        );
        fs::write(
            dest.join("ambient.json"),
            format!(
                r#"{{"ranks":{ranks:?},"forms":{forms:?},"omitted":{omitted:?},"rules":{rules:?}}}"#
            ) + "\n",
        )
        .unwrap();
        fs::write(dest.join("map.bin"), map.concat()).unwrap();
        return;
    }
    panic!("no quadratic basis in frozen prefix");
}
