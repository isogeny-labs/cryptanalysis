//! Independent finite-field checks of the local square-zero dimension criterion.
//! Index each square-free monomial by its four-bit subset.
type Coeff = [u32; 16];

fn quotient_dimension(g: &Coeff, p: u32) -> usize {
    let mut rows = [[0; 16]; 16];
    for (i, row) in rows.iter_mut().enumerate() {
        for (j, entry) in row.iter_mut().enumerate() {
            if i & j == j {
                *entry = g[i ^ j];
            }
        }
    }
    let mut rank = 0;
    for col in 0..16 {
        let Some(pivot) = (rank..16).find(|&r| rows[r][col] != 0) else {
            continue;
        };
        rows.swap(rank, pivot);
        let scale = (1..p).find(|s| s * rows[rank][col] % p == 1).unwrap();
        let basis = rows[rank].map(|a| a * scale % p);
        for row in &mut rows[rank + 1..] {
            let c = row[col];
            for (a, b) in row.iter_mut().zip(basis) {
                *a = (*a + c * (p - b)) % p;
            }
        }
        rank += 1;
    }
    16 - rank
}

fn nonlinear_parts(p: u32) -> Vec<Coeff> {
    let mut parts = vec![[0; 16]];
    for i in 1usize..16 {
        if i.count_ones() >= 2 {
            let mut one = [0; 16];
            one[i] = 1;
            parts.push(one);
        }
    }
    for seed in 0..p - 1 {
        parts.push(std::array::from_fn(|i| {
            if i.count_ones() < 2 {
                0
            } else {
                1 + (i as u32 + seed) % (p - 1)
            }
        }));
    }
    parts
}

fn main() {
    for p in [3u32, 5, 7] {
        let mut counts = [0usize; 16];
        let mut sizes = [0usize; 17];
        let parts = nonlinear_parts(p);
        for n in 0..p.pow(4) {
            for mut g in parts.iter().copied() {
                let mut support = 0usize;
                for i in 0..4 {
                    let c = (n / p.pow(i)) % p;
                    g[1 << i] = c;
                    if c != 0 {
                        support |= 1 << i;
                    }
                }
                let d = quotient_dimension(&g, p);
                assert!(d >= 6, "p={p} g={g:?} d={d}");
                assert_eq!(d == 6, support.count_ones() >= 3, "p={p} g={g:?} d={d}");
                counts[support] += 1;
                sizes[d] += 1;
            }
        }
        for (mask, count) in counts.iter().enumerate() {
            assert_eq!(
                *count,
                parts.len() * (p - 1).pow(mask.count_ones()) as usize
            );
        }
        println!(
            "F{p} total={} dimensions 6..16 {:?}",
            counts.iter().sum::<usize>(),
            &sizes[6..]
        );
    }
    for (terms, expected) in [(&[1, 2, 4, 8, 3][..], 6), (&[1, 2, 12][..], 7)] {
        let mut g = [0; 16];
        for &i in terms {
            g[i] = 1;
        }
        assert_eq!(quotient_dimension(&g, 7), expected);
    }
}
