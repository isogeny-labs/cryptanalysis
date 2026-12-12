//! Compare an explicit involution with two tests made by matrix arithmetic.
type Six = [usize; 6];
const PAIRS: Six = [3, 5, 9, 6, 10, 12];

struct Field<const Q: usize> {
    add: [[usize; Q]; Q],
    mul: [[usize; Q]; Q],
    neg: [usize; Q],
    inv: [usize; Q],
}

impl<const Q: usize> Field<Q> {
    fn new() -> Self {
        assert!(matches!(Q, 3 | 5 | 7 | 9 | 11));
        // In F9, x=a+3b represents a+bi with i^2=-1. Else b=0.
        let p = if Q == 9 { 3 } else { Q };
        let mut add = [[0; Q]; Q];
        let mut mul = [[0; Q]; Q];
        let mut neg = [0; Q];
        let mut inv = [0; Q];
        for x in 0..Q {
            let (a, b) = (x % p, x / p);
            for y in 0..Q {
                let (c, d) = (y % p, y / p);
                mul[x][y] = (a * c + p * p - b * d) % p + p * ((a * d + b * c) % p);
                add[x][y] = (a + c) % p + p * ((b + d) % p);
            }
            neg[x] = add[x].iter().position(|&z| z == 0).unwrap();
            if x != 0 {
                inv[x] = mul[x].iter().position(|&z| z == 1).unwrap();
            }
        }
        Self { add, mul, neg, inv }
    }

    fn swap(&self, mut q: Six) -> Six {
        let m = |x: usize, y: usize| self.mul[x][y];
        let minus = |x: usize, y: usize| self.add[x][self.neg[y]];
        let sq = |x| m(x, x);
        let a = m(q[5], q[0]);
        let b = m(q[4], q[1]);
        let c = m(q[3], q[2]);
        let p = self.add[self.add[a][b]][c] == 0;
        let d = sq(minus(minus(a, b), c)) == m(sq(2), m(b, c));
        if p == d {
            return q;
        }
        let (u, v) = if b == 0 {
            (self.neg[a], c)
        } else if p {
            (m(sq(a), self.inv[b]), m(sq(c), self.inv[b]))
        } else {
            (
                m(minus(minus(c, b), a), self.inv[2]),
                m(minus(minus(a, b), c), self.inv[2]),
            )
        };
        if q[0] != 0 {
            q[5] = m(u, self.inv[q[0]]);
        }
        if q[2] != 0 {
            q[3] = m(v, self.inv[q[2]]);
        }
        q
    }

    // Neither test uses the products or the branches of swap.
    fn matrix_tests(&self, q: Six) -> (bool, bool) {
        let mut coeff = [0; 16];
        for (mask, x) in PAIRS.into_iter().zip(q) {
            coeff[mask] = x;
        }
        for j in 0..4 {
            coeff[15 ^ (1 << j)] = (j + 1) % Q;
        }
        coeff[15] = Q - 1;
        let mut op = [[0; 16]; 16];
        for (mask, &x) in coeff.iter().enumerate() {
            for col in 0..16 {
                if col & mask == 0 {
                    op[mask | col][col] = x;
                }
            }
        }
        let mut square_zero = true;
        for row in &op {
            let mut acc = [0; 16];
            for (&x, other) in row.iter().zip(&op) {
                if x == 0 {
                    continue;
                }
                for (z, &y) in acc.iter_mut().zip(other) {
                    *z = self.add[*z][self.mul[x][y]];
                }
            }
            square_zero &= acc == [0; 16];
        }
        let mut mid = [[0; 4]; 4];
        for (i, row) in mid.iter_mut().enumerate() {
            for (j, x) in row.iter_mut().enumerate() {
                *x = op[15 ^ (1 << i)][1 << j];
            }
        }
        let mut rank = 0;
        for col in 0..4 {
            let Some(k) = (rank..4).find(|&k| mid[k][col] != 0) else {
                continue;
            };
            mid.swap(k, rank);
            let pivot = mid[rank];
            for row in &mut mid[rank + 1..] {
                let factor = self.mul[self.neg[row[col]]][self.inv[pivot[col]]];
                for j in col..4 {
                    row[j] = self.add[row[j]][self.mul[factor][pivot[j]]];
                }
            }
            rank += 1;
        }
        (square_zero, rank < 4)
    }
}

fn support(q: Six) -> usize {
    q.into_iter()
        .enumerate()
        .fold(0, |s, (i, x)| s | (usize::from(x != 0) << i))
}

fn check<const Q: usize>() {
    let field = Field::<Q>::new();
    let mut counts = [[0usize; 2]; 64];
    let mut seen = [false; 64];
    let mut moved = 0;
    let mut intersection = 0;
    for mut n in 0..Q.pow(6) {
        let q = std::array::from_fn(|_| {
            let x = n % Q;
            n /= Q;
            x
        });
        let s = support(q);
        seen[s] = true;
        let y = field.swap(q);
        let (p, d) = field.matrix_tests(q);
        counts[s][0] += usize::from(p);
        counts[s][1] += usize::from(d);
        assert_eq!(field.swap(y), q);
        assert_eq!(support(y), s);
        assert_eq!((y[0], y[1], y[2], y[4]), (q[0], q[1], q[2], q[4]));
        assert_eq!(q == y, p == d);
        assert_eq!(field.matrix_tests(y), (d, p));
        moved += usize::from(q != y);
        intersection += usize::from(p && d);
        for a in 1..Q {
            let scale = |x: usize| field.mul[a][x];
            assert_eq!(field.swap(q.map(scale)), y.map(scale));
        }
    }
    assert!(seen.into_iter().all(|x| x));
    assert!(counts.iter().all(|&[p, d]| p == d));
    println!(
        "F{Q} vectors={} supports=64 intersection={intersection} moved={moved} pairs={}",
        Q.pow(6),
        moved / 2
    );
}

fn main() {
    check::<3>();
    check::<5>();
    check::<7>();
    check::<9>();
    check::<11>();
}
