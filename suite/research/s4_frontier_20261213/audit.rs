include!("check.inc");

// Independent column elimination, in order of increasing monomial degree.
fn insert(mut v: Vec<i32>, piv: &mut [Vec<i32>]) -> bool {
    for i in 0..v.len() {
        let t = v[i];
        if t == 0 {
            continue;
        }
        if piv[i].is_empty() {
            let inv = (1..13).find(|&u| m(u * t) == 1).unwrap();
            for x in &mut v[i..] {
                *x = m(inv * *x);
            }
            piv[i] = v;
            return true;
        }
        for j in i..v.len() {
            v[j] = m(v[j] - t * piv[i][j]);
        }
    }
    false
}
fn profile(p: &[P], g: &Forms) -> Vec<usize> {
    let mut piv = vec![vec![]; p.len()];
    let mut layer = BTreeSet::from([[0; 10]]);
    let mut h = vec![];
    let mut rank = 0;
    loop {
        let before = rank;
        for &e in &layer {
            rank += usize::from(insert(p.iter().map(|&x| eval(x, e, g)).collect(), &mut piv));
        }
        h.push(rank - before);
        if rank == p.len() {
            h.push(0);
            return h;
        }
        assert!(rank > before);
        let mut next = BTreeSet::new();
        for e in layer {
            for j in 0..3 + g.len() {
                let mut f = e;
                f[j] += 1;
                next.insert(f);
            }
        }
        layer = next;
    }
}
// Verify even the unrestricted linear graph, which may require more than seven slots.
fn linear(p: &[P], code: &str, h: &[usize]) -> (Forms, usize) {
    let words: Vec<_> = code.split(':').filter(|s| !s.is_empty()).collect();
    let mut values = vec![vec![1; p.len()]];
    let mut names = BTreeMap::new();
    let mut depths = vec![];
    for (i, x) in ["0", "1", "2"].iter().enumerate() {
        names.insert(x.to_string(), i);
        depths.push(0);
        values.push(p.iter().map(|v| v[i]).collect());
    }
    let mut graph = vec![];
    for &word in &words {
        assert!(
            word.len() >= 2
                && word.bytes().all(|x| b"012".contains(&x))
                && word.as_bytes().is_sorted()
        );
        for j in 0..word.len() {
            let mut div = word.to_string();
            div.remove(j);
            assert!(names.contains_key(&div));
        }
        let (x, y) = word.split_at(word.len() / 2);
        let (a, b) = (names[x], names[y]);
        assert!(names.insert(word.to_string(), graph.len() + 3).is_none());
        graph.push(vec![(a, b, 1)]);
        depths.push(1 + depths[a].max(depths[b]));
        values.push(
            values[a + 1]
                .iter()
                .zip(&values[b + 1])
                .map(|(u, v)| m(u * v))
                .collect(),
        );
    }
    let mut piv = vec![vec![]; p.len()];
    assert_eq!(
        values
            .into_iter()
            .filter(|v| insert(v.clone(), &mut piv))
            .count(),
        p.len()
    );
    assert_eq!(graph.len(), p.len() - h[0] - h[1]);
    let depth = *depths.iter().max().unwrap();
    let d = h.len() - 2;
    assert!(d <= 1usize << depth && (depth == 0 || d > 1usize << (depth - 1)));
    (graph, depth)
}
fn main() {
    let mut orig = BTreeMap::new();
    for line in include_str!("reference.csv").lines().skip(1) {
        let v: Vec<_> = line.split(',').collect();
        assert!(orig.insert((v[0], v[1]), v).is_none());
    }
    assert_eq!(orig.len(), 891);
    let data = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut lines = data.lines().skip(1);
    println!("mask,t,linear,depth,budget,cutoff,witness,size,prev_bound,profile");
    while let Some(line) = lines.next() {
        let f: Vec<_> = line.split(',').collect();
        assert_eq!(f.len(), 15);
        let old = orig.remove(&(f[0], f[1])).unwrap();
        let p = survivors(num(f[0]), f[1].parse().unwrap());
        let n = p.len();
        assert_eq!(n, num(f[2]));
        assert_eq!(&f[..6], &old[..6]);
        let h = profile(&p, &vec![]);
        assert_eq!(h, old[7].split(':').map(num).collect::<Vec<_>>());
        let (stair, depth) = linear(&p, f[7], &h);
        let size = num(f[6]);
        let graph = if stair.len() <= 7 {
            stair.clone()
        } else {
            screen::graph(size)
        };
        assert_eq!(size, graph.len());
        check(&mut lines, &f[8..], &p, &graph);
        let target: Vec<_> = f[8].split(':').map(num).collect();
        let forms = vec![
            vec![(1, 1, 1), (1, 2, 6), (2, 2, 3)],
            vec![(0, 0, 1)],
            vec![(2, 2, 1)],
        ];
        let mut bound: Vec<usize> = h
            .iter()
            .scan(0, |s, t| {
                *s += t;
                Some(*s)
            })
            .collect();
        let plain = bound.clone();
        for k in 0..=7 {
            if k > 0 {
                for j in (1..bound.len()).rev() {
                    bound[j] += bound[j - 1];
                }
            }
            let cap = |j: usize| bound[j].min(plain.get(j << k).copied().unwrap_or(n));
            let d = (0..bound.len()).find(|&j| cap(j) == n).unwrap();
            let (kind, used, gains) = if k >= size {
                ("selected", size, target.clone())
            } else if k == 0 {
                ("plain", 0, h.clone())
            } else {
                let t = k.min(3);
                ("prefix", t, profile(&p, &forms[..t].to_vec()))
            };
            assert_eq!(
                gains.len(),
                d + 2,
                "case {} {} budget {k} {:?}",
                f[0],
                f[1],
                gains
            );
            if k < size {
                assert!(gains.len() > target.len());
            }
            println!(
                "{},{},{},{depth},{k},{},{kind},{used},{},{}",
                f[0],
                f[1],
                stair.len(),
                d + 1,
                cap(d - 1),
                gains
                    .iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(":")
            );
        }
    }
    assert!(orig.is_empty());
    eprintln!("Verified 891 staircases and bases and 7128 budget certificates");
}
