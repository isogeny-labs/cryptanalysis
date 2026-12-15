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

// Starting with one, multiply independent words by sorted variables.
// A rejected word has an earlier expansion, hence so does each extension.
fn degree(pts: &[Point], terms: &[(&str, u16)]) -> usize {
    let n = pts.len();
    let mut vars: Vec<Vec<u16>> = (0..3).map(|i| pts.iter().map(|x| x[i]).collect()).collect();
    vars.push(
        pts.iter()
            .map(|&x| terms.iter().map(|(w, c)| eval(w, x) * c).sum::<u16>() % P)
            .collect(),
    );
    let mut rows = vec![vec![]; n];
    let mut prev = vec![(0, vec![1; n])];
    assert!(insert(&mut rows, vec![1; n]));
    let mut count = 1;
    for layer in 1..=6 {
        let mut next = vec![];
        for (start, v) in prev {
            for (j, x) in vars.iter().enumerate().skip(start) {
                let w: Vec<u16> = v.iter().zip(x).map(|(a, b)| a * b % P).collect();
                if insert(&mut rows, w.clone()) {
                    count += 1;
                    if count == n {
                        return layer + 1;
                    }
                    next.push((j, w))
                }
            }
        }
        prev = next
    }
    panic!("grid not saturated")
}

fn main() {
    let src = fs::read_to_string(env::args().nth(1).unwrap()).unwrap();
    let grids: Vec<_> = (0..13).map(sites).collect();
    let mut seen = BTreeSet::new();
    let mut counts = [0; 3];
    for row in src.lines().skip(1) {
        let cols: Vec<_> = row.split(',').collect();
        assert_eq!(cols.len(), 16);
        let (a, b, c) = (cols[0], cols[1], cols[2].parse::<u16>().unwrap());
        let valid = |w: &str| {
            w.len() >= 2
                && w.bytes().all(|x| (b'0'..=b'2').contains(&x))
                && w.as_bytes().windows(2).all(|x| x[0] <= x[1])
                && (b'0'..=b'2').all(|x| w.bytes().filter(|&y| y == x).count() < 13)
        };
        assert!(valid(a) && seen.insert((a, b, c)));
        let mut terms = vec![(a, 1)];
        if b.is_empty() {
            assert_eq!(c, 0);
            counts[0] += 1;
        } else {
            assert!(valid(b) && (a.len(), a) < (b.len(), b) && b.len() <= 3 && (1..P).contains(&c));
            terms.push((b, c));
            counts[b.len() - 1] += 1;
        }
        for (t, pts) in grids.iter().enumerate() {
            assert_eq!(
                degree(pts, &terms),
                cols[t + 3].parse::<usize>().unwrap(),
                "{row} t={t}"
            );
        }
    }
    assert_eq!(counts, [2193, 180, 1260]);
    println!("checked {} individual ranks", seen.len() * grids.len())
}
