//! Check the rank criterion on all quadratic vectors, then check the nine
//! localized witnesses in the square-zero model at the origin over F3.
const PAIRS: [usize; 6] = [3, 5, 9, 6, 10, 12];

fn rank<const N: usize>(mut m: [[u32; N]; N], p: u32) -> usize {
    let mut r = 0;
    for col in 0..N {
        let Some(k) = (r..N).find(|&i| m[i][col] != 0) else {
            continue;
        };
        m.swap(k, r);
        let row = m[r];
        for other in &mut m[r + 1..] {
            let c = other[col];
            for j in col..N {
                other[j] = (row[col] * other[j] + p * p - c * row[j]) % p;
            }
        }
        r += 1;
    }
    r
}

fn middle(q: [u32; 6]) -> [[u32; 4]; 4] {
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

fn criterion(q: [u32; 6], p: u32) -> usize {
    if q == [0; 6] {
        return 0;
    }
    let [a, b, c, d, e, f] = q;
    let z = (f * a + 2 * p * p - e * b - d * c) % p;
    let determinant = (z * z + p - (4 * e * c * d * b) % p) % p;
    if determinant != 0 {
        return 4;
    }
    if f * e * c != 0 || f * d * b != 0 || e * d * a != 0 || c * b * a != 0 {
        3
    } else {
        2
    }
}

fn local_three() {
    // P_2(T)-1 = 8 T^4 - 8 T^2. Check the fiber and the unit factor at 0.
    let p = 3;
    let double = |x: u32| (2 * x * x + p - 1) % p;
    assert_eq!(double(double(0)), 1);
    assert_ne!((3 * p - 8) % p, 0);
    // Bit i denotes Y_i. The last witness Y_0^2 has zero image.
    let examples: [(usize, &[usize]); 9] = [
        (6, &[1, 2, 4]),
        (7, &[1, 2, 12]),
        (8, &[1]),
        (10, &[3, 12]),
        (11, &[9, 10, 12]),
        (12, &[12]),
        (14, &[14]),
        (15, &[15]),
        (16, &[]),
    ];
    for (length, terms) in examples {
        let mut m = [[0; 16]; 16];
        for j in 0..16 {
            for &mask in terms {
                if j & mask == 0 {
                    m[j | mask][j] += 1;
                }
            }
        }
        assert_eq!(16 - rank(m, p), length);
    }
    println!("F3 depth 2 origin: all nine witnesses passed");
}

fn main() {
    for p in [3u32, 5, 7, 11] {
        let mut counts = [0usize; 5];
        for mut n in 0..p.pow(6) {
            let q = std::array::from_fn(|_| {
                let x = n % p;
                n /= p;
                x
            });
            let r = rank(middle(q), p);
            assert_eq!(r, criterion(q, p), "p={p} q={q:?}");
            counts[r] += 1;
        }
        assert_eq!(counts.iter().sum::<usize>(), p.pow(6) as usize);
        assert_eq!(&counts[..2], &[1, 0]);
        println!("F{p} ranks 0..4 {counts:?}");
    }
    local_three();
}
