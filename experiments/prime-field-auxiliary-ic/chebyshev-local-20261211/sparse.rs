//! Direct basis reduction in the four-variable square-zero algebra.
type Poly = [u32; 16];

// Multiply by each basis monomial and count independent products.
// A bit shared by two masks creates a square, so that product vanishes.
fn dimension(g: &Poly, p: u32) -> usize {
    let mut pivots = [[0; 16]; 16];
    let mut d = 16;
    for mask in 0..16 {
        let mut x = [0; 16];
        for (i, &a) in g.iter().enumerate() {
            if i & mask == 0 {
                x[i | mask] = a;
            }
        }
        for i in 0..16 {
            let c = x[i];
            if c == 0 {
                continue;
            }
            if pivots[i][i] == 0 {
                pivots[i] = x;
                d -= 1;
                break;
            }
            let scale = pivots[i][i];
            for (a, &b) in x.iter_mut().zip(&pivots[i]) {
                *a = (scale * *a + p * p - c * b) % p;
            }
        }
    }
    d
}

fn main() {
    for p in [3u32, 5, 7] {
        let mut counts = [[0usize; 2]; 16];
        for n in 0..p.pow(4) {
            let mut g = [0; 16];
            let mut support = 0usize;
            for i in 0..4 {
                let a = (n / p.pow(i)) % p;
                g[1 << i] = a;
                if a != 0 {
                    support |= 1 << i;
                }
            }
            let size = support.count_ones();
            if !(1..=2).contains(&size) {
                continue;
            }
            for pair in 0usize..16 {
                if pair.count_ones() != 2 || pair & support != 0 {
                    continue;
                }
                for a in 0..p {
                    // A bare pair, then dense square-free quadratic, cubic and quartic terms.
                    for variant in 0..p {
                        for (mask, value) in g.iter_mut().enumerate() {
                            if mask.count_ones() >= 2 {
                                *value = if variant == 0 {
                                    0
                                } else {
                                    1 + (mask as u32 + variant - 1) % (p - 1)
                                };
                            }
                        }
                        g[pair] = a;
                        let expected = if size == 2 && a != 0 { 7 } else { 8 };
                        let got = dimension(&g, p);
                        assert_eq!(got, expected, "p={p} g={g:?}");
                        counts[support][got - 7] += 1;
                    }
                }
            }
        }
        for (mask, &row) in counts.iter().enumerate() {
            let q = p as usize;
            let m = q - 1;
            let want = match mask.count_ones() {
                1 => [0, 3 * m * q * q],
                2 => [m * m * m * q, m * m * q],
                _ => [0, 0],
            };
            assert_eq!(row, want);
        }
        let seven = counts.iter().map(|r| r[0]).sum::<usize>();
        let eight = counts.iter().map(|r| r[1]).sum::<usize>();
        println!("F{p} dim7={seven} dim8={eight} total={}", seven + eight);
    }
}
