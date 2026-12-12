//! Exhaust all six coefficients. Build the multiplication map by monomial
//! masks and compute rank without using the determinant or support criterion.
const PAIRS: [usize; 6] = [3, 5, 9, 6, 10, 12];

struct Field<const Q: usize> {
    mul: [[usize; Q]; Q],
    sub: [[usize; Q]; Q],
}

impl<const Q: usize> Field<Q> {
    fn new() -> Self {
        assert!(matches!(Q, 3 | 5 | 7 | 9 | 11));
        // Elements a + bi are encoded by a + p*b. Only F9 has b != 0.
        // X^2 + 1 is irreducible over F3 since -1 is not a square.
        let p = if Q == 9 { 3 } else { Q };
        let mut mul = [[0; Q]; Q];
        let mut sub = [[0; Q]; Q];
        for x in 0..Q {
            let (a, b) = (x % p, x / p);
            for y in 0..Q {
                let (c, d) = (y % p, y / p);
                mul[x][y] = (a * c + p * p - b * d) % p + p * ((a * d + b * c) % p);
                sub[x][y] = (a + p - c) % p + p * ((b + p - d) % p);
            }
            if x != 0 {
                assert!(mul[x].contains(&1));
            }
        }
        Self { mul, sub }
    }

    fn rank(&self, mut m: [[usize; 4]; 4]) -> usize {
        let mut r = 0;
        for col in 0..4 {
            let Some(k) = (r..4).find(|&i| m[i][col] != 0) else {
                continue;
            };
            m.swap(k, r);
            let pivot = m[r];
            for row in &mut m[r + 1..] {
                let c = row[col];
                for j in col..4 {
                    row[j] = self.sub[self.mul[pivot[col]][row[j]]][self.mul[c][pivot[j]]];
                }
            }
            r += 1;
        }
        r
    }
}

fn middle(q: [usize; 6]) -> [[usize; 4]; 4] {
    let mut m = [[0; 4]; 4];
    for (col, variable) in [1usize, 2, 4, 8].into_iter().enumerate() {
        for (mask, c) in PAIRS.into_iter().zip(q) {
            if variable & mask == 0 {
                let missing = 15 ^ (mask | variable);
                m[missing.trailing_zeros() as usize][col] = c;
            }
        }
    }
    m
}

fn check<const Q: usize>() {
    let field = Field::<Q>::new();
    let mut histogram = [0usize; 5];
    for mut code in 0..Q.pow(6) {
        let q = std::array::from_fn(|_| {
            let x = code % Q;
            code /= Q;
            x
        });
        histogram[field.rank(middle(q))] += 1;
    }
    let t = Q - 1;
    let two = 6 * t + 12 * t * t + 7 * t.pow(3);
    let three = t.pow(3) * Q * (Q + 3);
    let four = Q.pow(6) - 1 - two - three;
    println!("F{Q} vectors={} ranks={histogram:?}", Q.pow(6));
    assert_eq!(histogram, [1, 0, two, three, four]);
}

fn main() {
    check::<3>();
    check::<5>();
    check::<7>();
    check::<9>();
    check::<11>();
}
