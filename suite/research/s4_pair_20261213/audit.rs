// Independent substitution, grid interpolation and scalar resultant checks.
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader};
type E = [usize; 3];
type Poly = BTreeMap<E, i32>;
fn num(s: &str) -> usize {
    s.parse().unwrap()
}
fn deg(x: E) -> usize {
    x.iter().sum()
}
fn layer(d: usize) -> Vec<E> {
    (0..=d)
        .flat_map(|i| (0..=d - i).map(move |j| [i, j, d - i - j]))
        .collect()
}
fn powers(x: i32, y: i32, z: i32) -> [[i32; 12]; 3] {
    [x + y + z, x * y + x * z + y * z, x * y * z].map(|a| {
        let mut r = [1; 12];
        for i in 1..12 {
            r[i] = r[i - 1] * a % 13;
        }
        r
    })
}
fn eval(f: &Poly, x: &[[i32; 12]; 3]) -> i32 {
    f.iter()
        .map(|(&[i, j, k], &c)| c * x[0][i] * x[1][j] * x[2][k])
        .sum::<i32>()
        % 13
}
fn resultant(x: i32, y: i32, z: i32, t: i32) -> i32 {
    let quad = |x: i32, y: i32| {
        [
            (x - y) * (x - y),
            -2 * (x + y) * (x * y + 1) - 4,
            (x * y - 1) * (x * y - 1) - 4 * x - 4 * y,
        ]
        .map(|a| a.rem_euclid(13))
    };
    let [a, b, c] = quad(x, y);
    let [d, e, f] = quad(t, z);
    ((a * f - c * d).pow(2) - (b * d - a * e) * (c * e - b * f)).rem_euclid(13)
}
fn rank(mut rows: Vec<Vec<i32>>) -> usize {
    let mut r = 0;
    for j in 0..rows[0].len() {
        if let Some(i) = (r..rows.len()).find(|&i| rows[i][j] != 0) {
            rows.swap(r, i);
            for k in r + 1..rows.len() {
                let c = rows[k][j];
                for u in j..rows[k].len() {
                    rows[k][u] = (rows[k][u] * rows[r][j] - rows[r][u] * c).rem_euclid(13);
                }
            }
            r += 1;
        }
    }
    r
}
// Solve V^T W = [e220,e221,e222] using the entire grid.
// Check the resulting coefficient functionals against every monomial.
fn functionals(grid: &[[[i32; 12]; 3]], exps: &[E]) -> Vec<Vec<i32>> {
    let n = grid.len();
    assert_eq!(n, 286);
    let mut a: Vec<Vec<i32>> = exps
        .iter()
        .enumerate()
        .map(|(j, &[u, v, r])| {
            grid.iter()
                .map(|x| x[0][u] * x[1][v] * x[2][r] % 13)
                .chain((220..223).map(|k| i32::from(k == j)))
                .collect()
        })
        .collect();
    let original = a.clone();
    for j in 0..n {
        let k = (j..n).find(|&i| a[i][j] != 0).unwrap();
        a.swap(j, k);
        let (above, tail) = a.split_at_mut(j);
        let (pivot, below) = tail.split_first_mut().unwrap();
        let inv = (1..13).find(|i| pivot[j] * i % 13 == 1).unwrap();
        for x in &mut pivot[j..] {
            *x = *x * inv % 13;
        }
        for row in above.iter_mut().chain(below.iter_mut()) {
            let c = row[j];
            if c == 0 {
                continue;
            }
            for (x, y) in row[j..].iter_mut().zip(&pivot[j..]) {
                *x = (*x + (13 - c) * y) % 13;
            }
        }
    }
    let dual: Vec<_> = a.iter().map(|r| r[n..].to_vec()).collect();
    for eq in original {
        for i in 0..3 {
            assert_eq!(
                eq.iter().zip(&dual).map(|(x, w)| x * w[i]).sum::<i32>() % 13,
                eq[n + i]
            );
        }
    }
    dual
}
fn main() {
    let mut lines = BufReader::new(std::fs::File::open(std::env::args().nth(1).unwrap()).unwrap())
        .lines()
        .map(Result::unwrap);
    let b: Vec<E> = lines
        .next()
        .unwrap()
        .split_whitespace()
        .skip(1)
        .map(|s| s.as_bytes().map_digits())
        .collect();
    let multipliers: Vec<_> = (0..=10).flat_map(layer).collect();
    assert_eq!(b.len(), 54);
    let mut grid = BTreeMap::new();
    let mut quartic = BTreeMap::new();
    let mut shifts = BTreeMap::<_, BTreeSet<usize>>::new();
    let mut counts = BTreeMap::<_, usize>::new();
    for line in lines {
        let mut words = line.split_whitespace();
        let tag = words.next().unwrap();
        if tag == "C" {
            continue;
        }
        let is_grid = tag == "G";
        assert!(is_grid || tag == "Q");
        let key = num(words.next().unwrap());
        let id = num(words.next().unwrap());
        let s = num(words.next().unwrap());
        assert!(shifts.entry((is_grid, key, id)).or_default().insert(s));
        let mut f = Poly::new();
        let mut quadratic = false;
        for w in words {
            let mut triple = w.split(',').map(num);
            let c = triple.next().unwrap();
            let i = triple.next().unwrap();
            let j = triple.next().unwrap();
            assert!(triple.next().is_none() && (1..13).contains(&c) && i <= j);
            quadratic |= i != 0;
            let e = std::array::from_fn(|a| b[i][a] + b[j][a] - multipliers[s][a]);
            assert!(f.insert(e, c as i32).is_none());
        }
        assert!(quadratic);
        *counts.entry((is_grid, key)).or_default() += f.len();
        if is_grid {
            assert!(id < 78 && f.keys().all(|&e| deg(e) <= 11));
            if s == 0 {
                assert!(grid.insert((key, id), f).is_none());
            } else {
                assert_eq!(grid[&(key, id)], f);
            }
        } else {
            assert!(id == 0 && f.keys().all(|&e| deg(e) <= 4));
            if s == 0 {
                assert!(quartic.insert(key, f).is_none());
            } else {
                assert_eq!(quartic[&key], f);
            }
        }
    }
    let cases: Vec<_> = include_str!("cases.csv")
        .lines()
        .map(|l| {
            let (a, b) = l.split_once(',').unwrap();
            (num(a), num(b))
        })
        .collect();
    let masks: BTreeSet<_> = cases.iter().map(|c| c.0).collect();
    assert_eq!(grid.len(), masks.len() * 78);
    let mut restrictions = BTreeMap::<_, Vec<Vec<i32>>>::new();
    let mut outputs = BTreeMap::<_, Vec<Vec<i32>>>::new();
    for &t in quartic.keys() {
        assert_eq!(
            shifts[&(false, t, 0)],
            (0..286).filter(|s| !(220..223).contains(s)).collect()
        );
    }
    for mask in masks {
        // Check every ordinary layer separately, without assuming the
        // fixed index formula in the constructor gives a basis.
        for d in 0..=3 {
            let cols = layer(11 + d);
            let mut matrix = vec![];
            for id in 0..78 {
                let selected = &shifts[&(true, mask, id)];
                assert!(selected.contains(&0) && selected.iter().all(|&j| j < 20));
                for &j in selected {
                    let shift = multipliers[j];
                    if deg(shift) != d {
                        continue;
                    }
                    let f = &grid[&(mask, id)];
                    matrix.push(
                        cols.iter()
                            .map(|e| {
                                if (0..3).any(|i| e[i] < shift[i]) {
                                    return 0;
                                }
                                let x = std::array::from_fn(|i| e[i] - shift[i]);
                                f.get(&x).copied().unwrap_or(0)
                            })
                            .collect(),
                    );
                }
            }
            assert_eq!(matrix.len(), cols.len());
            assert_eq!(rank(matrix), cols.len());
        }
        let mut points = BTreeSet::new();
        let mut values = vec![];
        let mut zeros = vec![];
        for x in 0..13 {
            for y in x..13 {
                for z in y..13 {
                    let bits = (1 << x) | (1 << y) | (1 << z);
                    if bits & mask != bits {
                        continue;
                    }
                    let p = powers(x, y, z);
                    assert!(points.insert(p.map(|a| a[1])));
                    for id in 0..78 {
                        assert_eq!(eval(&grid[&(mask, id)], &p), 0);
                    }
                    for (&t, q) in &quartic {
                        let val = eval(q, &p);
                        assert_eq!(val, resultant(x, y, z, t as i32));
                        if val == 0 {
                            zeros.push((t, values.len()));
                            outputs.entry((mask, t)).or_default().push(
                                b.iter()
                                    .map(|&[i, j, k]| p[0][i] * p[1][j] * p[2][k] % 13)
                                    .collect(),
                            );
                        }
                    }
                    values.push(p);
                }
            }
        }
        assert_eq!(points.len(), 286);
        let dual = functionals(&values, &multipliers);
        for (t, i) in zeros {
            restrictions
                .entry((mask, t))
                .or_default()
                .push(dual[i].clone());
        }
    }
    println!("mask,t,dim,linear_rank,trim_rank,grid_terms,quartic_terms");
    assert_eq!(cases.len(), 891);
    for (mask, t) in cases {
        let data = outputs.remove(&(mask, t)).unwrap();
        let n = data.len();
        let h = rank(data);
        assert_eq!(h, n);
        let d = rank(restrictions.remove(&(mask, t)).unwrap());
        assert_eq!(d, 3);
        println!(
            "{mask},{t},{n},{h},{d},{},{}",
            counts[&(true, mask)],
            counts[&(false, t)]
        );
    }
}
trait Digits {
    fn map_digits(&self) -> E;
}
impl Digits for [u8] {
    fn map_digits(&self) -> E {
        std::array::from_fn(|i| (self[i] - b'0') as usize)
    }
}
