// Exhaust the ordered grid using the unspecialized quadratic resultant.
// Signed 128-bit intermediates suffice for the fixed primes below 100.
use std::collections::BTreeSet;
const PRIMES: [i128; 15] = [5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59];

fn coeff(x: i128, y: i128) -> [i128; 3] {
    [
        (x - y).pow(2),
        -2 * (x + y) * (x * y - 1),
        (x * y + 1).pow(2),
    ]
}

fn enumerate(p: i128) -> (i128, i128, i128) {
    let squares: BTreeSet<_> = (1..p).map(|x| x * x % p).collect();
    let character = |x: i128| match x.rem_euclid(p) {
        0 => 0,
        a if squares.contains(&a) => 1,
        _ => -1,
    };
    let trace: i128 = (0..p).map(|x| character(x * x * x - x)).sum();
    let mut orbits = BTreeSet::new();
    let mut total = 0;
    let mut fixed_swap = 0;
    let mut diagonal = 0;
    for x in 0..p {
        for y in 0..p {
            let [a, b, c] = coeff(x, y);
            let mut roots = 0;
            for z in 0..p {
                let [d, e, l] = coeff(z, 0);
                let f = (a * l - d * c).pow(2) - (a * e - d * b) * (b * l - e * c);
                let (u, v, r) = ((x + y + z) % p, (x * y + x * z + y * z) % p, x * y * z % p);
                assert_eq!(f.rem_euclid(p), ((u + r).pow(2) - 4 * v).pow(2) % p);
                if f % p == 0 {
                    roots += 1;
                    orbits.insert((u, v, r));
                    fixed_swap += i128::from(x == y);
                    diagonal += i128::from(x == y && y == z);
                }
            }
            let expected =
                1 + character((x * x * x - x) * (y * y * y - y)) - i128::from((x * y + 1) % p == 0);
            assert_eq!(roots, expected);
            total += roots;
        }
    }
    let s = orbits.len() as i128;
    assert_eq!(total, p * p + trace * trace - p + 1);
    assert_eq!(6 * s, total + 3 * fixed_swap + 2 * diagonal);
    assert!(12 * s >= p * p);
    (trace, total, s)
}

fn choose(n: i128, k: i128) -> i128 {
    if n < k {
        return 0;
    }
    (1..=k).fold(1, |a, i| a * (n + 1 - i) / i)
}

fn main() {
    for p in PRIMES {
        let (trace, total, s) = enumerate(p);
        let lower = |k: i128| {
            (1..)
                .find(|&d| choose(d + 4, 5) - choose(d + 4 - k, 5) >= s)
                .unwrap()
        };
        println!(
            "| {p} | {trace} | {total} | {s} | {} | {} |",
            lower(4),
            lower(2)
        );
    }
}

#[test]
fn count_and_orbits() {
    for p in PRIMES {
        enumerate(p);
    }
}
