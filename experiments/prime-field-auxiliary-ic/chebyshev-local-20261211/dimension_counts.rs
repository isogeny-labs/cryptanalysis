//! Direct multiplication on the sixteen square-free monomials.
//! A monomial has bit mask 0..15. The constant coefficient is fixed at zero.
const EXPECTED: [usize; 9] = [6, 7, 8, 10, 11, 12, 14, 15, 16];

fn predicted(q: usize) -> [usize; 17] {
    let t = q - 1;
    let n2 = 6 * t + 12 * t * t + 7 * t.pow(3);
    let n3 = t.pow(3) * q * (q + 3);
    let n4 = q.pow(6) - 1 - n2 - n3;
    let mut h = [0; 17];
    h[6] = (4 * t.pow(3) + t.pow(4)) * q.pow(11);
    h[7] = 6 * t.pow(3) * q.pow(10);
    h[8] = 4 * t * q.pow(11) + 6 * t * t * q.pow(10);
    h[10] = n4 * q.pow(5);
    h[11] = n3 * q.pow(5);
    h[12] = n2 * q.pow(5);
    h[14] = (q.pow(4) - 1) * q;
    h[15] = t;
    h[16] = 1;
    h
}

// One bit per column in each of the two disjoint masks for +1 and -1.
#[derive(Clone, Copy, Default)]
struct Row(u16, u16);

impl Row {
    fn neg(self) -> Self {
        Self(self.1, self.0)
    }

    fn add(self, other: Self) -> Self {
        let Self(a, b) = self;
        let Self(c, d) = other;
        let zero = !(a | b);
        let other_zero = !(c | d);
        Self(
            (a & other_zero) | (zero & c) | (b & d),
            (b & other_zero) | (zero & d) | (a & c),
        )
    }
}

fn nullity3(coeff: &[u8; 16]) -> usize {
    let mut pivots = [Row::default(); 16];
    let mut nullity = 16;
    for output in 1..16 {
        // For each nonempty submask m the input mask is output minus m.
        let mut m = output;
        let mut row = Row::default();
        while m != 0 {
            let bit = 1 << (output ^ m);
            match coeff[m] {
                1 => row.0 |= bit,
                2 => row.1 |= bit,
                _ => {}
            }
            m = (m - 1) & output;
        }
        while row.0 | row.1 != 0 {
            let col = (row.0 | row.1).trailing_zeros() as usize;
            if row.1 & (1 << col) != 0 {
                row = row.neg();
            }
            let pivot = &mut pivots[col];
            if pivot.0 == 0 {
                *pivot = row;
                nullity -= 1;
                break;
            }
            row = row.add(pivot.neg());
        }
    }
    nullity
}

fn exhaustive() -> [usize; 17] {
    let mut h = [0; 17];
    let mut coeff = [0; 16];
    for _ in 0..3usize.pow(15) {
        h[nullity3(&coeff)] += 1;
        for x in &mut coeff[1..] {
            *x += 1;
            if *x != 3 {
                break;
            }
            *x = 0;
        }
    }
    assert_eq!(coeff, [0; 16]);
    h
}

// F9 = F3[i] with i^2 = -1, encoded as a + 3*b for a + b*i.
fn mul(x: usize, y: usize) -> usize {
    let (a, b, c, d) = (x % 3, x / 3, y % 3, y / 3);
    (a * c + 9 - b * d) % 3 + 3 * ((a * d + b * c) % 3)
}

fn sub(x: usize, y: usize) -> usize {
    (x % 3 + 3 - y % 3) % 3 + 3 * ((x / 3 + 3 - y / 3) % 3)
}

fn nullity9(coeff: &[usize; 16]) -> usize {
    let mut matrix = [[0; 16]; 16];
    for (mask, &value) in coeff.iter().enumerate() {
        for input in 0..16 {
            if mask & input == 0 {
                matrix[mask | input][input] = value;
            }
        }
    }
    let mut rank = 0;
    for col in 0..16 {
        let Some(i) = (rank..16).find(|&i| matrix[i][col] != 0) else {
            continue;
        };
        matrix.swap(rank, i);
        let pivot = matrix[rank];
        for row in &mut matrix[rank + 1..] {
            let b = row[col];
            if b != 0 {
                for j in col..16 {
                    row[j] = sub(mul(pivot[col], row[j]), mul(b, pivot[j]));
                }
            }
        }
        rank += 1;
    }
    16 - rank
}

fn extension() -> [usize; 17] {
    // Test all supports after rescaling Y_j by four nonzero elements
    // and the whole polynomial by 1+i. These operations preserve nullity.
    let scales = [3, 4, 5, 7];
    let mut h = [0; 17];
    for support in 0..(1usize << 15) {
        let mut base = [0; 16];
        let mut lifted = [0; 16];
        for m in 1..16 {
            if support & (1 << (m - 1)) == 0 {
                continue;
            }
            base[m] = 1;
            lifted[m] = 4;
            for (j, &factor) in scales.iter().enumerate() {
                if m & (1 << j) != 0 {
                    lifted[m] = mul(lifted[m], factor);
                }
            }
        }
        let dim = nullity9(&lifted);
        assert_eq!(dim, nullity3(&base), "support {support}");
        h[dim] += 1;
    }
    for (n, &count) in h.iter().enumerate() {
        assert_eq!(count != 0, EXPECTED.contains(&n));
    }
    h
}

fn main() {
    let h = exhaustive();
    println!("F3 inputs={} histogram={h:?}", h.iter().sum::<usize>());
    assert_eq!(h, predicted(3));
    let e = extension();
    println!("F9 supports={} histogram={e:?}", e.iter().sum::<usize>());
}
