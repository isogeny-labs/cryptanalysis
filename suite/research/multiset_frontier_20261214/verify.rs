//! Direct evaluation oracle. No action matrices or quotient-basis data.
use std::{collections::BTreeSet, env, fs};

const P: u16 = 13;
const INV: [u16; 13] = [0, 1, 7, 9, 10, 8, 11, 2, 5, 3, 4, 6, 12];
type Point = [u16; 3];

fn sites(t: i64) -> Vec<Point> {
    let triple = |x: i64, y: i64| {
        [
            (x - y).pow(2),
            -2 * (x + y) * (x * y + 1) - 4,
            (x * y - 1).pow(2) - 4 * (x + y),
        ]
    };
    let mut pts = vec![];
    for x in 0..13 {
        for y in x..13 {
            let [a, b, c] = triple(x, y);
            for z in y..13 {
                let [d, e, f] = triple(z, t);
                if ((a * f - c * d).pow(2) - (a * e - b * d) * (b * f - c * e)) % 13 == 0 {
                    pts.push(
                        [
                            (x + y + z) % 13,
                            (x * y + y * z + x * z) % 13,
                            (x * y * z) % 13,
                        ]
                        .map(|i| i as u16),
                    )
                }
            }
        }
    }
    assert_eq!(pts.iter().collect::<BTreeSet<_>>().len(), pts.len());
    pts
}

fn eval(w: &str, x: Point) -> u16 {
    w.bytes().fold(1, |acc, j| acc * x[(j - b'0') as usize] % P)
}

fn insert(rows: &mut [Vec<u16>], mut v: Vec<u16>) -> bool {
    for j in (0..v.len()).rev() {
        if v[j] == 0 {
            continue;
        }
        if rows[j].is_empty() {
            let a = INV[v[j] as usize];
            for b in &mut v[..=j] {
                *b = *b * a % P
            }
            rows[j] = v;
            return true;
        }
        let m = P - v[j];
        for (x, y) in v[..=j].iter_mut().zip(&rows[j]) {
            *x = (*x + m * y) % P
        }
    }
    false
}

// Generate all sorted degree L products including repetitions of 1.
fn layer(piv: &mut [Vec<u16>], cols: &[Vec<u16>], v: Vec<u16>, l: usize) -> usize {
    if l == 0 {
        return usize::from(insert(piv, v));
    }
    let mut rank = 0;
    for (i, c) in cols.iter().enumerate() {
        let col = v.iter().zip(c).map(|(x, y)| x * y % P).collect();
        rank += layer(piv, &cols[i..], col, l - 1);
    }
    rank
}

fn main() {
    let grids: Vec<_> = (0..13).map(sites).collect();
    let data = fs::read_to_string(env::args().nth(1).unwrap()).unwrap();
    let mut seen = BTreeSet::new();
    let mut tested = 0;
    for row in data.lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        let seq = &fields[1..8];
        assert!(seen.insert(seq.to_vec()));
        for w in seq {
            assert!(
                (2..=4).contains(&w.len())
                    && w.bytes().all(|x| (b'0'..=b'2').contains(&x))
                    && w.as_bytes().windows(2).all(|x| x[0] <= x[1])
            );
        }
        for pts in &grids {
            let n = pts.len();
            let cols: Vec<Vec<u16>> = ["", "0", "1", "2"]
                .into_iter()
                .chain(seq.iter().copied())
                .map(|w| pts.iter().map(|&x| eval(w, x)).collect())
                .collect();
            let mut prev = usize::MAX;
            for a in 1..=7 {
                let mut l = 0;
                let mut size = 1;
                while size < n {
                    l += 1;
                    size = size * (3 + a + l) / l;
                }
                // Once full, the old columns are still present at the same degree.
                if l < prev {
                    assert_eq!(
                        layer(&mut vec![vec![]; n], &cols[..4 + a], vec![1; n], l),
                        n
                    );
                    tested += 1;
                }
                prev = l;
            }
        }
    }
    assert_eq!(seen.len(), 1818);
    println!(
        "checked {} ordered starts and {tested} saturation tests",
        seen.len()
    );
}
