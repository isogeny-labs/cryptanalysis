#![allow(dead_code)]
include!("control.inc");
type Row = Vec<(F, i32)>;

fn parse(s: &str, vars: usize, p: &[P], g: &Forms) -> (usize, Row) {
    let mut terms = BTreeMap::new();
    for term in s.strip_prefix("R ").unwrap().split_whitespace() {
        let w: Vec<_> = term.split(',').map(num).collect();
        let e: F = w[1..].try_into().unwrap();
        assert!((1..13).contains(&w[0]) && e[vars..].iter().all(|&i| i == 0));
        assert!(terms.insert(e, w[0] as i32).is_none());
    }
    let degree = |e: &F| e.iter().sum::<usize>();
    let d = terms.keys().map(degree).max().unwrap();
    assert!((1..=3).contains(&d));
    for &x in p {
        assert_eq!(m(terms.iter().map(|(&e, &c)| eval(x, e, g) * c).sum()), 0);
    }
    (
        d,
        terms.into_iter().filter(|(e, _)| degree(e) == d).collect(),
    )
}
fn layer(vars: usize, d: usize) -> Vec<F> {
    let mut layer = BTreeSet::from([[0; 10]]);
    for _ in 0..d {
        let mut next = BTreeSet::new();
        for e in layer {
            for i in 0..vars {
                let mut a = e;
                a[i] += 1;
                next.insert(a);
            }
        }
        layer = next;
    }
    layer.into_iter().collect()
}

// In the original ring, without eliminating linear variables, measure
// the lower-degree multiples and then append the new generators.
fn ranks(rows: &[Vec<Row>], vars: usize, d: usize) -> (usize, usize, usize) {
    let basis = layer(vars, d);
    let mut piv = vec![vec![]; basis.len()];
    let mut rank = 0;
    let mut lower = 0;
    for i in 1..=d {
        if i == d {
            lower = rank;
        }
        for shift in layer(vars, d - i) {
            for f in &rows[i] {
                let mut v = vec![0; basis.len()];
                for &(mut e, c) in f {
                    for j in 0..vars {
                        e[j] += shift[j];
                    }
                    v[basis.binary_search(&e).unwrap()] = c;
                }
                rank += usize::from(insert(v, &mut piv));
            }
        }
    }
    (basis.len(), lower, rank)
}

fn main() {
    let data = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut lines = data.lines().skip(1);
    let mut count = 0;
    println!("mask,t,deg1,low2,deg2,low3,deg3,columns3");
    for parent in include_str!("frontier.csv").lines().skip(1) {
        let old: Vec<_> = parent.split(',').collect();
        let f: Vec<_> = lines.next().unwrap().split(',').map(num).collect();
        assert_eq!(f.len(), 17);
        assert_eq!([f[0], f[1]], [num(old[0]), num(old[1])]);
        let p = survivors(f[0], f[1] as i32);
        let h: Vec<_> = old[8].split(':').map(num).collect();
        let g = if h.len() == 3 {
            let raw = profile(&p, &vec![]);
            linear(&p, old[7], &raw).0
        } else {
            screen::graph(num(old[6]))
        };
        assert_eq!(profile(&p, &g), h);
        let vars = 3 + g.len();
        assert_eq!(f[2], vars);
        assert_eq!(f[13], h.len() - 1);
        let mut rows = vec![vec![]; 4];
        for _ in 0..f[12] {
            let (d, row) = parse(lines.next().unwrap(), vars, &p, &g);
            rows[d].push(row);
        }
        let mut results = vec![];
        let mut length = 1;
        for d in 1..=3 {
            let (width, lower, rank) = ranks(&rows, vars, d);
            assert_eq!(rank - lower, rows[d].len());
            let deficit = width - rank;
            assert_eq!(deficit, h.get(d).copied().unwrap_or(0));
            assert_eq!(deficit == 0, d >= f[13]);
            length += deficit;
            results.push((width, lower, rank));
        }
        assert_eq!(length, p.len());
        let [(a, _, l), (_, b, _), (c, t, z)] = results[..] else {
            unreachable!()
        };
        let r = a - l;
        let q = rows[2].len();
        let space = r * (r + 1) * (r + 2) / 6;
        let cubics = c - t;
        let rank = space - cubics;
        assert_eq!(
            f[3..11],
            [r, l, q, q * r, rank, q * r - rank, space, cubics]
        );
        assert_eq!(f[11] + l + q, num(old[9]));
        println!("{},{},{l},{b},{},{t},{z},{c}", f[0], f[1], results[1].2);
        count += 1;
    }
    assert!(lines.next().is_none());
    assert_eq!(count, 891);
    eprintln!("Verified 891 filtered ideals, minimality certificates and regularity degrees");
}
