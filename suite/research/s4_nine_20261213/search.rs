#![allow(unused_imports)]
include!("../s4_double_20261213/points.rs");
type Graph = Vec<Vec<(usize, usize, i32)>>;
fn candidate(seed: u64) -> Graph {
    let mut s = seed;
    let mut draw = |n: usize| {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (s >> 32) as usize % n
    };
    let mut g = vec![vec![(0, 0, 1)], vec![(1, 1, 1)], vec![(2, 2, 1)]];
    for (a, b) in [(3, 3), (4, 4), (5, 5), (3, 4), (4, 5), (3, 5)] {
        let mut f = vec![(a, b, 1)];
        for _ in 0..1 + seed / 4 {
            f.push((draw(3), draw(6), 1 + draw(12) as i32));
        }
        g.push(f);
    }
    g
}

// Keep tags on evaluation columns so a dependent quadratic gives a head.
fn insert(piv: &mut [Vec<i32>], mut v: Vec<i32>) -> Option<Vec<i32>> {
    for (i, p) in piv.iter_mut().enumerate() {
        let t = v[i];
        if t == 0 {
            continue;
        }
        if p.is_empty() {
            let inv = (1..13).find(|a| m(a * t) == 1).unwrap();
            for x in &mut v[i..] {
                *x = m(*x * inv);
            }
            *p = v;
            return None;
        }
        for j in i..v.len() {
            v[j] = m(v[j] - t * p[j]);
        }
    }
    Some(v)
}
fn defect(p: &[P], g: &Graph) -> (usize, usize) {
    let n = p.len();
    let mut piv = vec![vec![]; n];
    let mut cols: Vec<Vec<i32>> = (0..3).map(|i| p.iter().map(|x| x[i]).collect()).collect();
    for f in g {
        cols.push(
            (0..n)
                .map(|j| m(f.iter().map(|&(a, b, c)| c * cols[a][j] * cols[b][j]).sum()))
                .collect(),
        );
    }
    let max = cols.len() * (cols.len() + 1) / 2;
    let mut one = vec![1; n];
    one.resize(n + max, 0);
    insert(&mut piv, one);
    cols.retain(|x| {
        let mut v = x.clone();
        v.resize(n + max, 0);
        insert(&mut piv, v).is_none()
    });
    let r = cols.len();
    let mut pairs = vec![];
    let mut heads = vec![];
    for i in 0..r {
        for j in 0..=i {
            let mut v = vec![0; n + max];
            for b in 0..n {
                v[b] = m(cols[i][b] * cols[j][b]);
            }
            v[n + pairs.len()] = 1;
            pairs.push((i, j));
            if let Some(v) = insert(&mut piv, v) {
                heads.push(v);
            }
        }
    }
    let missing = piv.iter().filter(|x| x.is_empty()).count();
    if missing > 0 {
        return (missing, 0);
    }
    let dim = r * (r + 1) * (r + 2) / 6;
    let mut cubic = vec![vec![]; dim];
    for h in heads {
        for l in 0..r {
            let mut v = vec![0; dim];
            for (&(i, j), &c) in pairs.iter().zip(&h[n..]) {
                if c != 0 {
                    let mut triple = [i, j, l];
                    triple.sort();
                    let [a, b, d] = triple;
                    let idx = d * (d + 1) * (d + 2) / 6 + b * (b + 1) / 2 + a;
                    v[dim - 1 - idx] = c;
                }
            }
            insert(&mut cubic, v);
        }
    }
    (0, cubic.iter().filter(|x| x.is_empty()).count())
}
fn main() {
    let mut cases: Vec<_> = include_str!("../s4_symbolic_20261213/cases.csv")
        .lines()
        .map(|id| {
            let (a, b) = id.split_once(',').unwrap();
            (id, survivors(num(a), b.parse().unwrap()))
        })
        .collect();
    cases.sort_by_key(|x| std::cmp::Reverse(x.1.len()));
    assert_eq!(cases.len(), 891);
    assert_eq!(cases[1].1.len(), 54);
    'screen: for seed in 0..24 {
        let g = candidate(seed);
        for (idx, (id, p)) in cases.iter().enumerate() {
            let (a, b) = defect(p, &g);
            if a + b != 0 {
                println!("reject,{seed},{idx},{id},{a},{b}");
                continue 'screen;
            }
        }
        println!("winner,{seed},{g:?}");
        assert_eq!(seed, 0);
        // Post-screen simplification, keeping only a subset of correction terms.
        let mut masks: Vec<_> = (0u32..64).collect();
        masks.sort_by_key(|x| x.count_ones());
        'subset: for mask in masks {
            let mut simple = g.clone();
            for i in 0..6 {
                if mask & (1 << i) == 0 {
                    simple[3 + i].truncate(1);
                }
            }
            for (idx, (id, p)) in cases.iter().enumerate() {
                let (a, b) = defect(p, &simple);
                if a + b != 0 {
                    println!("miss,{mask},{idx},{id},{a},{b}");
                    continue 'subset;
                }
            }
            println!("keep,{mask},{simple:?}");
            return;
        }
        unreachable!()
    }
    panic!("no winner");
}
