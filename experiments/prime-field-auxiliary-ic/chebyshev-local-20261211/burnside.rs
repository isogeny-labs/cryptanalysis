//! Compare direct generator orbits, cycle products and fixed-vector incidences.
//! Edge order and field arithmetic follow extrema.rs.
use std::collections::BTreeMap;
const EDGES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
type Vector = [usize; 6];
type Shape = [usize; 4];

fn mul(q: usize, x: usize, y: usize) -> usize {
    match q {
        4 | 9 => {
            let p = if q == 4 { 2 } else { 3 };
            let (a, b, c, d) = (x % p, x / p, y % p, y / p);
            // i² = i + 1 in F4 and i² = -1 in F9.
            let constant = (a * c + (p - 1) * b * d) % p;
            let linear = (a * d + b * c + if p == 2 { b * d } else { 0 }) % p;
            constant + p * linear
        }
        2 | 3 | 5 | 7 => x * y % q,
        _ => unreachable!(),
    }
}

fn digits<const N: usize>(mut code: usize, q: usize) -> [usize; N] {
    std::array::from_fn(|_| {
        let a = code % q;
        code /= q;
        a
    })
}

fn encode(v: Vector, q: usize) -> usize {
    v.into_iter().rev().fold(0, |n, x| n * q + x)
}

fn permute(s: [usize; 4]) -> Vector {
    EDGES.map(|(i, j)| {
        let (a, b) = (s[i], s[j]);
        EDGES
            .iter()
            .position(|&e| e == (a.min(b), a.max(b)))
            .unwrap()
    })
}

fn tag(v: Vector) -> Shape {
    let mut deg = [0; 4];
    for (a, (i, j)) in v.into_iter().zip(EDGES) {
        if a != 0 {
            deg[i] += 1;
            deg[j] += 1;
        }
    }
    deg.sort_unstable();
    deg
}

// Flood-fill via adjacent swaps and one nonzero scale at a time.
fn direct(q: usize) -> (Vec<usize>, Vec<Vector>) {
    let mut owner = vec![usize::MAX; q.pow(6)];
    let mut reps = Vec::new();
    let swaps = [0, 1, 2].map(|i| {
        let mut s = [0, 1, 2, 3];
        s.swap(i, i + 1);
        permute(s)
    });
    for id in 0..owner.len() {
        if owner[id] != usize::MAX {
            continue;
        }
        let label = reps.len();
        owner[id] = label;
        let v = digits(id, q);
        reps.push(v);
        let mut stack = vec![v];
        while let Some(a) = stack.pop() {
            let mut visit = |b: Vector| {
                let h = &mut owner[encode(b, q)];
                if *h == usize::MAX {
                    *h = label;
                    stack.push(b);
                }
                assert_eq!(*h, label);
            };
            for s in swaps {
                visit(s.map(|i| a[i]));
            }
            for i in 0..5 {
                for scale in 2..q {
                    let mut b = a;
                    for (j, (u, v)) in EDGES.iter().copied().enumerate() {
                        if i == 4 || u == i || v == i {
                            b[j] = mul(q, scale, b[j]);
                        }
                    }
                    visit(b);
                }
            }
        }
    }
    (owner, reps)
}

// Produce a unit-seed solution for each good cycle by walking backwards.
fn cycle_basis(q: usize, p: Vector, w: Vector) -> Vec<(Vector, usize)> {
    let mut back = [0; 6];
    for (i, &j) in p.iter().enumerate() {
        back[j] = i;
    }
    let mut seen = [false; 6];
    let mut basis = Vec::new();
    for start in 0..6 {
        if seen[start] {
            continue;
        }
        let mut e = [0; 6];
        e[start] = 1;
        let mut i = start;
        let mut len = 0;
        loop {
            seen[i] = true;
            len += 1;
            let j = back[i];
            let x = mul(q, w[j], e[i]);
            if j == start {
                if x == 1 {
                    basis.push((e, len));
                }
                break;
            }
            e[j] = x;
            i = j;
        }
    }
    basis
}

fn check(q: usize) {
    let (owner, reps) = direct(q);
    let t = q - 1;
    let tuples = 24 * t.pow(5);
    let mut mass = vec![0; reps.len()];
    let mut sum = [0; 7];
    let mut by_tag = BTreeMap::new();
    let mut visited = 0;
    for code in 0..256 {
        let s = digits::<4>(code, 4);
        let mut sorted = s;
        sorted.sort_unstable();
        if sorted != [0, 1, 2, 3] {
            continue;
        }
        let p = permute(s);
        for index in 0..t.pow(5) {
            let [u, a, b, c, d] = digits(index, t).map(|x| x + 1);
            let v = [a, b, c, d];
            let w = EDGES.map(|(i, j)| mul(q, u, mul(q, v[i], v[j])));
            visited += 1;
            let basis = cycle_basis(q, p, w);
            let mut poly = [1usize, 0, 0, 0, 0, 0, 0];
            for &(_, len) in &basis {
                for n in (len..=6).rev() {
                    poly[n] += t * poly[n - len];
                }
            }
            let mut actual = [0; 7];
            for mut k in 0..q.pow(basis.len() as u32) {
                let mut r = [0; 6];
                for &(e, _) in &basis {
                    let seed = k % q;
                    k /= q;
                    for (j, x) in e.into_iter().enumerate() {
                        if x != 0 {
                            r[j] = mul(q, seed, x);
                        }
                    }
                }
                assert!((0..6).all(|i| r[i] == mul(q, w[i], r[p[i]])));
                actual[r.iter().filter(|&&x| x != 0).count()] += 1;
                mass[owner[encode(r, q)]] += 1;
                *by_tag.entry(tag(r)).or_insert(0usize) += 1;
            }
            assert_eq!(poly, actual);
            for n in 0..=6 {
                sum[n] += poly[n];
            }
        }
    }
    assert_eq!(visited, tuples);
    assert!(mass.iter().all(|&m| m == tuples));
    let mut hist = [0; 7];
    let mut graphs = BTreeMap::new();
    for &r in &reps {
        hist[r.iter().filter(|&&x| x != 0).count()] += 1;
        *graphs.entry(tag(r)).or_insert(0usize) += tuples;
    }
    assert_eq!(graphs.len(), 11);
    assert_eq!(graphs, by_tag);
    assert_eq!(sum, hist.map(|x| x * tuples));
    let h = match t % 2 {
        0 => 2,
        _ => 1,
    };
    let d = match t % 3 {
        0 => 3,
        _ => 1,
    };
    let i = (t + h) / 2;
    let f = (t * t + 3 * t + 2 * d) / 6;
    assert_eq!(hist, [1, 1, 2, 3, 1 + i, i, f]);
    println!(
        "{q} {tuples} {} {hist:?} {}",
        reps.len(),
        sum.iter().sum::<usize>()
    );
}
fn main() {
    println!("Q tuples orbits [orbit counts by weight] fixed_pairs");
    for q in [2, 3, 4, 5, 7, 9] {
        check(q);
    }
}
