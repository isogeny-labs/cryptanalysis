//! Check threshold spanning by propagating labels on the proposed subgraphs.
//! No contractions, edge sorting, union-find or candidate reduction here.
use std::io::{self, Read};
const INV: [u8; 13] = [0, 1, 7, 9, 10, 8, 11, 2, 5, 3, 4, 6, 12];
type Edge = (usize, usize, u8, usize);
#[derive(Clone, Copy, PartialEq, Eq)]
struct Tag(usize, u8);

fn labels(edges: &[Edge], limit: usize, tree: bool) -> (Vec<Tag>, usize) {
    let m = edges.len();
    let mut adj = vec![vec![]; m + 1];
    let mut size = 0;
    for &(i, j, a, cost) in edges {
        if cost > limit {
            continue;
        }
        size += 1;
        let c = if tree || j == m { 1 } else { a };
        adj[j].push((i, c));
        adj[i].push((j, INV[c as usize]));
    }
    let mut mark = vec![Tag(m + 1, 0); m + 1];
    let mut free = 0;
    let mut cycles = 0;
    for root in 0..=m {
        if mark[root].0 != m + 1 {
            continue;
        }
        mark[root] = Tag(root, 1);
        let mut stack = vec![root];
        let mut component = vec![];
        let mut anchor = false;
        let mut conflict = false;
        while let Some(i) = stack.pop() {
            anchor |= i == m;
            component.push(i);
            for &(j, c) in &adj[i] {
                let expected = Tag(root, c * mark[i].1 % 13);
                if mark[j].0 == m + 1 {
                    mark[j] = expected;
                    stack.push(j);
                } else if mark[j] != expected {
                    conflict = true;
                }
            }
        }
        if anchor || conflict {
            for i in component {
                mark[i] = Tag(m, 0);
            }
            if !anchor {
                cycles += 1;
            }
        } else {
            free += 1;
        }
    }
    assert_eq!(m - free, size, "dependent sublevel at {limit}");
    (mark, cycles)
}

type Bits = [u64; 4];
fn bits(v: &[u8], a: u8) -> Bits {
    let mut out = [0; 4];
    for (k, &x) in v.iter().enumerate() {
        let y = x * a % 13;
        for (b, z) in out.iter_mut().enumerate() {
            *z |= (((y >> b) & 1) as u64) << k;
        }
    }
    out
}
fn distance(x: Bits, y: Bits) -> usize {
    ((x[0] ^ y[0]) | (x[1] ^ y[1]) | (x[2] ^ y[2]) | (x[3] ^ y[3])).count_ones() as usize
}

fn main() {
    let mut s = String::new();
    io::stdin().read_to_string(&mut s).unwrap();
    let mut numbers = s.split_whitespace().map(|x| x.parse::<usize>().unwrap());
    let n = numbers.next().unwrap();
    assert!((2..=64).contains(&n));
    let m = n * (n - 1) / 2;
    let mut masks = Vec::new();
    for _ in 0..m {
        let col: Vec<_> = (0..n)
            .map(|_| u8::try_from(numbers.next().unwrap()).unwrap())
            .collect();
        assert!(col.iter().all(|&x| x < 13));
        masks.push(std::array::from_fn::<_, 13, _>(|a| bits(&col, a as u8)));
    }
    let mut read_edges = || -> Vec<Edge> {
        (0..m)
            .map(|_| {
                (
                    numbers.next().unwrap(),
                    numbers.next().unwrap(),
                    numbers.next().unwrap() as u8,
                    numbers.next().unwrap(),
                )
            })
            .collect()
    };
    let direct = read_edges();
    let basis = read_edges();
    assert!(numbers.next().is_none());
    let mut forest = vec![];
    let mut linear = vec![];
    let mut cycles = 0;
    for k in 0..=n + 2 {
        forest.push(labels(&direct, k, true).0);
        let (marks, c) = labels(&basis, k, false);
        linear.push(marks);
        cycles = c;
    }
    for i in 0..m {
        let v = masks[i][1];
        let cost = 1 + distance(v, [0; 4]);
        assert_eq!(forest[cost][i].1, 0);
        assert_eq!(linear[cost][i].1, 0);
        for j in 0..i {
            for a in 1..13 {
                let cost = 2 + distance(v, masks[j][a]);
                assert!(
                    forest[cost][i] == forest[cost][j],
                    "tree certificate {i} {j} {cost}"
                );
                let Tag(x, b) = linear[cost][i];
                let Tag(y, c) = linear[cost][j];
                assert!(
                    x == y && b == c * (a as u8) % 13,
                    "basis certificate {i} {j} {a} {cost}"
                );
            }
        }
    }
    println!("{cycles} {}", m + 6 * m * (m - 1));
}
