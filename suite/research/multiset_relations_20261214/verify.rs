//! Independent incidence audit. Sort full evaluation vectors normalized at
//! the LAST nonzero entry. Singletons sort before pairs within each run.
use std::io::{self, Read, Write};
fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    let n = buf[0] as usize;
    assert!((1..=57).contains(&n) && (buf.len() - 1) % n == 0);
    let pts: Vec<_> = buf[1..].chunks_exact(n).collect();
    let mut all = Vec::with_capacity(pts.len() + 6 * pts.len() * (pts.len() - 1));
    for j in 0..pts.len() {
        for i in 0..=j {
            let weights = if i == j { 0..1 } else { 1..13 };
            for b in weights {
                let mut v = [0u8; 57];
                for k in 0..n {
                    v[k] = (pts[i][k] + b * pts[j][k]) % 13;
                }
                let top = *v.iter().rev().find(|&&x| x != 0).unwrap();
                let a = (1..13).find(|&w| (w * top) % 13 == 1).unwrap();
                for x in &mut v[..n] {
                    *x = (*x * a) % 13;
                }
                all.push((v, i != j, i, j, a, a * b % 13));
            }
        }
    }
    all.sort_unstable();
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut prev = 0;
    for pos in 1..all.len() {
        if all[pos].0 != all[prev].0 {
            prev = pos;
            continue;
        }
        let (_, _, i, j, x, y) = all[prev];
        let (_, _, u, v, r, s) = all[pos];
        writeln!(out, "{i} {x} {j} {y} {u} {} {v} {}", 13 - r, (13 - s) % 13).unwrap();
    }
}
