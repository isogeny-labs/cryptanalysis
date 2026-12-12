//! Direct matrix checks in the square-zero algebra on four generators.
//! Rows and columns of the full operator are indexed by monomial bit masks.
type Matrix = [[usize; 16]; 16];
const PAIRS: [usize; 6] = [3, 5, 9, 6, 10, 12];

struct Field<const Q: usize> {
    mul: [[usize; Q]; Q],
    add: [[usize; Q]; Q],
    neg: [usize; Q],
}

impl<const Q: usize> Field<Q> {
    fn new() -> Self {
        assert!(matches!(Q, 3 | 5 | 7 | 9 | 11));
        // a + b*i is a + p*b. For F9 use i^2 = -1. Else b = 0.
        let p = if Q == 9 { 3 } else { Q };
        let mut mul = [[0; Q]; Q];
        let mut add = [[0; Q]; Q];
        let mut neg = [0; Q];
        for x in 0..Q {
            let (a, b) = (x % p, x / p);
            neg[x] = (p - a) % p + p * ((p - b) % p);
            for y in 0..Q {
                let (c, d) = (y % p, y / p);
                mul[x][y] = (a * c + p * p - b * d) % p + p * ((a * d + b * c) % p);
                add[x][y] = (a + c) % p + p * ((b + d) % p);
            }
            assert_eq!(add[x][neg[x]], 0);
            assert!(x == 0 || mul[x].contains(&1));
        }
        Self { mul, add, neg }
    }

    fn middle_rank(&self, op: &Matrix) -> usize {
        let mut m = [[0; 4]; 4];
        for (i, row) in m.iter_mut().enumerate() {
            for (j, x) in row.iter_mut().enumerate() {
                *x = op[15 ^ (1 << i)][1 << j];
            }
        }
        let mut rank = 0;
        for col in 0..4 {
            let Some(k) = (rank..4).find(|&i| m[i][col] != 0) else {
                continue;
            };
            m.swap(k, rank);
            let pivot = m[rank];
            for row in &mut m[rank + 1..] {
                let c = self.neg[row[col]];
                for j in col..4 {
                    row[j] = self.add[self.mul[pivot[col]][row[j]]][self.mul[c][pivot[j]]];
                }
            }
            rank += 1;
        }
        rank
    }

    fn product(&self, a: &Matrix, b: &Matrix) -> Matrix {
        let mut out = [[0; 16]; 16];
        for (row, result) in a.iter().zip(out.iter_mut()) {
            for (&x, other) in row.iter().zip(b) {
                if x == 0 {
                    continue;
                }
                for (z, &y) in result.iter_mut().zip(other) {
                    *z = self.add[*z][self.mul[x][y]];
                }
            }
        }
        out
    }
}

fn operator(mut code: usize, q: usize) -> Matrix {
    let mut m = [[0; 16]; 16];
    for mask in PAIRS {
        let value = code % q;
        code /= q;
        for col in 0..16 {
            if mask & col == 0 {
                m[mask | col][col] = value;
            }
        }
    }
    // Fixed cubic and quartic coefficients, including extension elements in F9.
    for j in 0..4 {
        let value = (j + 1) % q;
        m[15 ^ (1 << j)][0] = value;
        m[15][1 << j] = value;
    }
    m[15][0] = q - 1;
    m
}

fn check<const Q: usize>() {
    let f = Field::<Q>::new();
    let mut square_zero = [0usize; 5];
    let mut others = [0usize; 5];
    for code in 0..Q.pow(6) {
        let m = operator(code, Q);
        let r = f.middle_rank(&m);
        let square = f.product(&m, &m);
        assert_eq!(f.product(&square, &m), [[0; 16]; 16]);
        if square == [[0; 16]; 16] {
            square_zero[r] += 1;
        } else {
            others[r] += 1;
        }
    }
    let t = Q - 1;
    let z = 1 + 2 * t;
    let k = match Q % 3 {
        0 => 1,
        1 => 2,
        _ => 0,
    };
    let roots = (0..Q)
        .filter(|&r| f.add[f.add[f.mul[r][r]][r]][1] == 0)
        .count();
    assert_eq!(roots, k);
    let t3 = t.pow(3);
    let t4 = t.pow(4);
    let expected = [
        1,
        0,
        z.pow(3) - 4 * t3 - 1,
        4 * t3 + k * t4,
        3 * z * t3 + t4 * (Q - 2 - k),
    ];
    println!("F{Q} k={k} square_zero={square_zero:?} other={others:?}");
    assert_eq!(square_zero, expected);
    let n2 = 6 * t + 12 * t * t + 7 * t3;
    let n3 = t3 * Q * (Q + 3);
    let ranks = [1, 0, n2, n3, Q.pow(6) - 1 - n2 - n3];
    for r in 0..5 {
        assert_eq!(ranks[r], square_zero[r] + others[r]);
    }
    assert_eq!(square_zero.iter().sum::<usize>(), ranks[..4].iter().sum());
}

fn main() {
    check::<3>();
    check::<5>();
    check::<7>();
    check::<9>();
    check::<11>();
}
