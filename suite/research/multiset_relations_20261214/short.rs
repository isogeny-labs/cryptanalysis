//! Exact collisions among projective images of words of weight one or two.
use std::collections::HashMap;
use std::io::{self, Read, Write};
const INV: [u8; 13] = [0, 1, 7, 9, 10, 8, 11, 2, 5, 3, 4, 6, 12];

fn main() {
    let mut bytes = Vec::new();
    io::stdin().read_to_end(&mut bytes).unwrap();
    let n = bytes[0] as usize;
    assert!((1..=57).contains(&n) && (bytes.len() - 1) % n == 0);
    let columns: Vec<_> = bytes[1..].chunks_exact(n).collect();
    assert!(bytes[1..].iter().all(|&x| x < 13));
    let mut seen = HashMap::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for (i, a) in columns.iter().enumerate() {
        let inv = INV[*a.iter().find(|&&x| x != 0).unwrap() as usize];
        let mut key = [0u8; 57];
        for k in 0..n {
            key[k] = a[k] * inv % 13;
        }
        assert!(seen.insert(key, (i, inv, i, 0)).is_none());
    }
    for (i, a) in columns.iter().enumerate() {
        for (j, b) in columns[..i].iter().enumerate() {
            for c in 1..13u8 {
                let mut key = [0u8; 57];
                for k in 0..n {
                    key[k] = (a[k] + b[k] * c) % 13;
                }
                let inv = INV[*key.iter().find(|&&x| x != 0).unwrap() as usize];
                for v in &mut key[..n] {
                    *v = *v * inv % 13;
                }
                let d = inv * c % 13;
                let (u, x, v, y) = *seen.entry(key).or_insert((i, inv, j, d));
                if i != u || j != v || inv != x || d != y {
                    writeln!(
                        out,
                        "{i} {inv} {j} {d} {u} {} {v} {}",
                        13 - x,
                        (13 - y) % 13
                    )
                    .unwrap();
                }
            }
        }
    }
}
