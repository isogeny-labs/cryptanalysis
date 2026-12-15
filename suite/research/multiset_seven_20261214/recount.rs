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

// Evaluate every product of two elements of (1,u,v,r,y1,...,ya).
fn rank(pts: &[Point], seq: &[&str]) -> usize {
    let cols: Vec<Vec<u16>> = ["", "0", "1", "2"]
        .into_iter()
        .chain(seq.iter().copied())
        .map(|w| pts.iter().map(|&x| eval(w, x)).collect())
        .collect();
    let mut piv = vec![vec![]; pts.len()];
    let mut r = 0;
    for (i, u) in cols.iter().enumerate() {
        for v in &cols[i..] {
            let row = u.iter().zip(v).map(|(a, b)| a * b % P).collect();
            if insert(&mut piv, row) {
                r += 1;
            }
        }
    }
    r
}

fn main() {
    let grids: Vec<_> = (0..13).map(sites).collect();
    let mut pool = vec![];
    for d in 2..=4 {
        for i in 0..=d {
            for j in 0..=d - i {
                pool.push("0".repeat(i) + &"1".repeat(j) + &"2".repeat(d - i - j));
            }
        }
    }
    let source = fs::read_to_string(env::args().nth(1).unwrap()).unwrap();
    assert_eq!(source.lines().count(), 74);
    println!("index,square_sets,orders5,chains,min_total,min_quartics");
    for (id, line) in source.lines().skip(1).enumerate() {
        let row: Vec<_> = line.split(',').collect();
        let mut seq = row[..3].to_vec();
        let mut blocked = false;
        for (k, t) in [4, 8, 11, 7, 0, 1, 5, 10, 12].into_iter().enumerate() {
            let r = rank(&grids[t], &seq);
            assert_eq!(r, row[k + 3].parse().unwrap());
            if (k < 3 && r < 28) || (t == 7 && r < 25) || (k >= 4 && r + 38 < grids[t].len()) {
                blocked = true;
            }
        }
        assert_eq!(blocked, row[12].starts_with("blocked"));
        let mut sets = 0;
        let mut orders = 0;
        let mut chains = 0;
        let mut total = usize::MAX;
        let mut quartics = usize::MAX;
        if !blocked {
            let free: Vec<_> = pool
                .iter()
                .map(String::as_str)
                .filter(|w| w.len() >= 3 && !seq.contains(w))
                .collect();
            assert_eq!(free.len(), 22);
            for i in 0..free.len() {
                for j in 0..i {
                    for k in 0..j {
                        seq.truncate(3);
                        seq.extend([free[i], free[j], free[k]]);
                        if [4, 8, 11].into_iter().any(|t| rank(&grids[t], &seq) != 55) {
                            continue;
                        }
                        sets += 1;
                        let mut ways = 0;
                        for pos in 3..6 {
                            seq.swap(pos, 5);
                            if rank(&grids[7], &seq[..5]) == 42 {
                                ways += 2;
                            }
                            seq.swap(pos, 5);
                        }
                        orders += ways;
                        if ways == 0 {
                            continue;
                        }
                        for z in &pool {
                            if seq.contains(&z.as_str()) {
                                continue;
                            }
                            seq.push(z);
                            if [0, 1, 5, 10, 12]
                                .into_iter()
                                .all(|t| rank(&grids[t], &seq) == grids[t].len())
                            {
                                chains += ways;
                                total = total.min(seq.iter().map(|s| s.len()).sum());
                                quartics =
                                    quartics.min(seq.iter().filter(|s| s.len() == 4).count());
                            }
                            seq.pop();
                        }
                    }
                }
            }
        }
        assert_eq!(chains > 0, row[12] == "mono");
        if chains == 0 {
            total = 0;
            quartics = 0;
        }
        println!("{id},{sets},{orders},{chains},{total},{quartics}");
    }
}
