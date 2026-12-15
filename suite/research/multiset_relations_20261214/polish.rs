//! Coordinate descent by sparse elementary row additions, without rescaling heads.
use std::io::{self, Read, Write};

fn main() {
    let mut data = Vec::new();
    io::stdin().read_to_end(&mut data).unwrap();
    let width = u16::from_le_bytes([data[0], data[1]]) as usize;
    assert!(width > 0 && (data.len() - 2) % width == 0);
    let mut rows: Vec<_> = data[2..].chunks_exact(width).map(|x| x.to_vec()).collect();
    let support = |r: &Vec<u8>| {
        r.iter()
            .enumerate()
            .filter(|(_, x)| **x != 0)
            .map(|(i, x)| (i, *x))
            .collect::<Vec<_>>()
    };
    let mut sparse: Vec<_> = rows.iter().map(support).collect();
    let inv: [u8; 13] = [0, 1, 7, 9, 10, 8, 11, 2, 5, 3, 4, 6, 12];
    loop {
        let mut changed = false;
        for i in 0..rows.len() {
            if sparse[i].len() <= 4 {
                continue;
            }
            let mut best = (0, 0, 0);
            for (j, source) in sparse.iter().enumerate() {
                if i == j {
                    continue;
                }
                let mut counts = [0usize; 13];
                for &(k, c) in source {
                    counts[(rows[i][k] * inv[c as usize] % 13) as usize] += 1;
                }
                // In target - a*source, zero target entries become nonzero.
                // Entries at ratio a cancel. All other support is unchanged.
                for a in 1..13 {
                    if counts[a] > counts[0] + best.0 {
                        best = (counts[a] - counts[0], j, a as u8);
                    }
                }
            }
            let (gain, j, a) = best;
            if gain != 0 {
                let old = sparse[i].len();
                for &(k, c) in &sparse[j] {
                    rows[i][k] = (rows[i][k] + (13 - a) * c) % 13;
                }
                sparse[i] = support(&rows[i]);
                assert_eq!(sparse[i].len() + gain, old);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    for r in rows {
        out.write_all(&r).unwrap();
    }
}
