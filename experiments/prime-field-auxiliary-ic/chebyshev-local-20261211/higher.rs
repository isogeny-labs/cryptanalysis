//! Compare the full square-zero multiplication operator and a degree-one to
//! degree-three operator independently assembled from the six pair weights.
const PAIRS: [usize; 6] = [3, 5, 9, 6, 10, 12];
const TAIL: [usize; 5] = [14, 13, 11, 7, 15];

fn digits<const N: usize>(mut n: u32, p: u32) -> [u32; N] {
    std::array::from_fn(|_| {
        let v = n % p;
        n /= p;
        v
    })
}

// Full map by multiplication of bit masks. A repeated factor kills the term.
fn dimension(g: &[u32; 16], p: u32) -> usize {
    let mut a = [[0; 16]; 16];
    for (mask, row) in a.iter_mut().enumerate() {
        for (i, &c) in g.iter().enumerate() {
            if i & mask == 0 {
                row[i | mask] = c;
            }
        }
    }
    let mut r = 0;
    for col in 0..16 {
        let Some(k) = (r..16).find(|&i| a[i][col] != 0) else {
            continue;
        };
        a.swap(r, k);
        let pivot = a[r];
        for row in &mut a[r + 1..] {
            let factor = row[col];
            if factor != 0 {
                for j in col..16 {
                    row[j] = (row[j] * pivot[col] + p * p - factor * pivot[j]) % p;
                }
            }
        }
        r += 1;
    }
    16 - r
}

// Columns mapped to cubics, indexed by their missing variable.
// Incremental basis with normalized pivots, separate from full elimination.
fn middle_rank([a, b, c, d, e, f]: [u32; 6], p: u32) -> usize {
    let mut basis = [[0; 4]; 4];
    let mut r = 0;
    for mut x in [[0, f, e, d], [f, 0, c, b], [e, c, 0, a], [d, b, a, 0]] {
        for i in 0..4 {
            let lead = x[i];
            if lead == 0 {
                continue;
            }
            if basis[i][i] == 0 {
                let inv = (1..p).find(|t| lead * t % p == 1).unwrap();
                basis[i] = x.map(|v| v * inv % p);
                r += 1;
                break;
            }
            for (v, &z) in x.iter_mut().zip(&basis[i]) {
                *v = (*v + (p - lead) * z) % p;
            }
        }
    }
    r
}

fn main() {
    for p in [3u32, 5, 7] {
        let mut count = [0usize; 17];
        for i in 0..p.pow(6) {
            let q = digits::<6>(i, p);
            let r = middle_rank(q, p);
            let all = p == 3 || i == 0;
            let variants = if all { p.pow(5) } else { 3 };
            for j in 0..variants {
                let t = if all {
                    digits::<5>(j, p)
                } else {
                    match j {
                        0 => [0; 5],
                        1 => [1; 5],
                        _ => std::array::from_fn(|k| p - 1 - (k as u32 % p)),
                    }
                };
                let mut g = [0; 16];
                for (k, v) in PAIRS.into_iter().zip(q).chain(TAIL.into_iter().zip(t)) {
                    g[k] = v;
                }
                let expected = if i != 0 {
                    14 - r
                } else if t[..4] != [0; 4] {
                    14
                } else if t[4] != 0 {
                    15
                } else {
                    16
                };
                let actual = dimension(&g, p);
                assert_eq!(actual, expected, "p={p} q={q:?} t={t:?}");
                count[actual] += 1;
            }
        }
        let total = count.iter().sum::<usize>();
        let expected = if p == 3 {
            p.pow(11)
        } else {
            p.pow(5) + 3 * (p.pow(6) - 1)
        };
        assert_eq!(total, expected as usize);
        println!("F{p} total={total} dimensions 10..16 {:?}", &count[10..]);
    }
}
