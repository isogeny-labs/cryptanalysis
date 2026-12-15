// Compile with rustc --edition 2021 main.rs. The replay also builds a counted copy.
#![allow(dead_code)]
#[cfg(not(counted))]
include!("../s4_orbitbase_20261214/algebra.rs");
#[cfg(counted)]
include!(env!("COUNTED_PARENT"));

type Word = Vec<usize>;
type Sym = BTreeMap<Word, u8>;

// Orbit representatives and distinct permutations, with no factorials.
fn representatives(d: usize, w: usize) -> Vec<Word> {
    let mut out = vec![];
    let mut a = vec![0; d];
    loop {
        out.push(a.clone());
        let Some(i) = (0..d).rev().find(|&i| a[i] + 1 < w) else {
            break;
        };
        let next = a[i] + 1;
        a[i..].fill(next);
    }
    out
}
fn orbit(mut a: Word, mut visit: impl FnMut(&[usize])) {
    loop {
        visit(&a);
        let Some(i) = (1..a.len()).rev().find(|&i| a[i - 1] < a[i]) else {
            break;
        };
        let j = (i..a.len()).rev().find(|&j| a[j] > a[i - 1]).unwrap();
        a.swap(i - 1, j);
        a[i..].reverse();
    }
}

struct Grid<'a> {
    f: &'a Field,
    powers: M,
    index: BTreeMap<Word, usize>,
}
impl Grid<'_> {
    // Each reduced tensor product contributes only at sorted output indices.
    fn scatter(&self, coeff: u8, exps: &[usize], prefix: &mut Word, out: &mut V) {
        let Some((&e, tail)) = exps.split_first() else {
            let i = self.index[&*prefix];
            out[i] = self.f.a(out[i], coeff);
            return;
        };
        for j in prefix.last().copied().unwrap_or(0)..self.powers[e].len() {
            let v = self.powers[e][j];
            if v != 0 {
                prefix.push(j);
                self.scatter(
                    if v == 1 { coeff } else { self.f.m(coeff, v) },
                    tail,
                    prefix,
                    out,
                );
                prefix.pop();
            }
        }
    }
    fn product(&self, a: &Word, poly: &Sym) -> V {
        let mut out = vec![0; self.index.len()];
        let mut exp = vec![0; a.len()];
        for (b, &c) in poly {
            orbit(b.clone(), |t| {
                orbit(a.clone(), |s| {
                    for i in 0..s.len() {
                        exp[i] = s[i] + t[i];
                    }
                    self.scatter(c, &exp, &mut vec![], &mut out)
                })
            });
        }
        out
    }
}

// Stack the images of the generators. Stream independent rows into a square
// basis for the parent projection routine. No empty-sum special assumption.
fn construct(f: &Field, d: usize, mut nodes: V, eqs: &[Sym]) -> Presentation {
    assert!(d > 0 && !nodes.is_empty());
    nodes.sort_unstable();
    let w = nodes.len();
    assert!((nodes[w - 1] as usize) < f.q && nodes.windows(2).all(|a| a[0] < a[1]));
    let high = eqs
        .iter()
        .flat_map(|p| p.keys())
        .map(|e| e[d - 1])
        .max()
        .unwrap_or(0)
        .max(1);
    let h = f.factor(&nodes);
    let mut powers: M = (0..w).map(|i| unit(w, i)).collect();
    for i in w..w.checked_add(high).unwrap() {
        let mut v = vec![0];
        v.extend_from_slice(&powers[i - 1][..w - 1]);
        f.axpy(&mut v, f.minus(powers[i - 1][w - 1]), &h);
        powers.push(v)
    }
    let reps = representatives(d, w);
    let m = reps.len();
    let grid = Grid {
        f,
        powers,
        index: reps
            .iter()
            .cloned()
            .enumerate()
            .map(|(i, a)| (a, i))
            .collect(),
    };
    let mut image = Span {
        f,
        piv: vec![None; m],
    };
    let mut rank = 0;
    'images: for p in eqs {
        for a in &reps {
            if image.insert(grid.product(a, p), rank) {
                rank += 1
            }
            if rank == m {
                break 'images;
            }
        }
    }
    let rows = image
        .piv
        .into_iter()
        .map(|p| p.map_or_else(|| vec![0; m], |e| e.0))
        .collect();
    let (free, nf) = f.quotient(rows);
    let act: Vec<M> = (1..=d)
        .map(|j| {
            let mut b = vec![0; d];
            b[d - j..].fill(1);
            let e = Sym::from([(b, 1)]);
            free.iter()
                .map(|&i| f.apply(&grid.product(&reps[i], &e), &nf))
                .collect()
        })
        .collect();
    present(f, d, nf[0].clone(), act)
}

struct Presentation {
    n: usize,
    k: usize,
    basis: Vec<Word>,
    map: M,
    rhs: M,
}
fn present(f: &Field, d: usize, one: V, act: Vec<M>) -> Presentation {
    let n = one.len();
    if n == 0 {
        let s = d + 1;
        let mut rhs = vec![];
        for i in 1..s {
            for j in i..s {
                rhs.push(if i != j {
                    vec![0; s]
                } else if i == 1 && d > 1 {
                    unit(s, 2)
                } else {
                    unit(s, 0)
                })
            }
        }
        if d == 1 {
            rhs.push(vec![0; s])
        }
        return Presentation {
            n,
            k: 0,
            basis: vec![],
            map: (0..s).map(|i| unit(s, i)).collect(),
            rhs,
        };
    }
    let mut span = Span {
        f,
        piv: vec![None; n],
    };
    let mut basis = vec![vec![0usize; d]];
    let mut powers = vec![one.clone()];
    let mut parent = vec![(0, 0)];
    assert!(span.insert(one.clone(), 0));
    let mut originals = vec![(one, true)];
    for (j, op) in act.iter().enumerate() {
        let v = f.apply(&powers[0], op);
        let keep = span.insert(v.clone(), basis.len());
        originals.push((v.clone(), keep));
        if keep {
            let mut a = vec![0; d];
            a[j] = 1;
            basis.push(a);
            powers.push(v);
            parent.push((0, j))
        }
    }
    let k = basis.len();
    let mut head = 1;
    while basis.len() < n {
        assert!(head < basis.len());
        for (j, op) in act.iter().enumerate() {
            let v = f.apply(&powers[head], op);
            if span.insert(v.clone(), basis.len()) {
                let mut a = basis[head].clone();
                a[j] += 1;
                basis.push(a);
                powers.push(v);
                parent.push((head, j));
                if basis.len() == n {
                    break;
                }
            }
        }
        head += 1
    }
    let s = n + d + 1 - k;
    let mut map = vec![];
    let mut residual = n;
    for (v, keep) in originals {
        let mut row = span.convert(v);
        row.resize(s, 0);
        if !keep {
            row[residual] = 1;
            residual += 1
        }
        map.push(row)
    }
    map.extend((k..n).map(|i| unit(s, i)));
    let mut rhs = vec![];
    for i in 1..s {
        let mut product = vec![];
        if i < n {
            product.push(powers[i].clone());
            for &(prev, j) in &parent[1..] {
                product.push(f.apply(&product[prev], &act[j]))
            }
        }
        for j in i..s {
            let mut row = vec![0; s];
            if j < n {
                row[..n].copy_from_slice(&span.convert(product[j].clone()));
                if s == n + 1 && i == 1 && j == 1 {
                    row[n] = f.a(1, f.minus(row[0]))
                }
            } else if i == j {
                row[if i + 1 == s { n } else { i + 1 }] = 1
            }
            rhs.push(row)
        }
    }
    if d == 1 && n == 1 {
        rhs.push(vec![0; s])
    }
    Presentation {
        n,
        k,
        basis,
        map,
        rhs,
    }
}

fn parse(f: &Field, d: usize, input: &str) -> Sym {
    let mut poly = Sym::new();
    if input != "0" {
        for term in input.split(';') {
            let mut e: Word = term.split(',').map(|s| s.parse().unwrap()).collect();
            assert_eq!(e.len(), d + 1);
            let c = e.pop().unwrap();
            assert!(c > 0 && c < f.q);
            e.sort_unstable();
            assert!(poly.insert(e, c as u8).is_none(), "duplicate orbit")
        }
    }
    poly
}
fn main() {
    use std::io::BufRead;
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let mut args = line.split_whitespace();
        let p = args.next().unwrap().parse().unwrap();
        let h: Word = args
            .next()
            .unwrap()
            .split(',')
            .map(|a| a.parse().unwrap())
            .collect();
        let f = Field::new(p, &h);
        let d = args.next().unwrap().parse().unwrap();
        let nodes: V = args
            .next()
            .unwrap()
            .split(',')
            .map(|a| a.parse().unwrap())
            .collect();
        let eqs: Vec<_> = args.map(|s| parse(&f, d, s)).collect();
        #[cfg(counted)]
        take_counts();
        let t = construct(&f, d, nodes.clone(), &eqs);
        println!("[{},{},{:?},{:?},{:?}]", t.n, t.k, t.basis, t.map, t.rhs);
        #[cfg(counted)]
        {
            let ours = take_counts();
            if d == 3 && eqs.len() == 1 {
                let mut p = Poly::new();
                for (e, &c) in &eqs[0] {
                    orbit(e.clone(), |a| {
                        p.insert(a.try_into().unwrap(), c);
                    });
                }
                let old = Family::new(&f, p).construct(nodes);
                let theirs = take_counts();
                assert_eq!((t.n, t.k), (old.n, old.k));
                println!(
                    "[{:?},[{:?},{:?},{:?},{:?}]]",
                    ours, theirs, old.basis, old.map, old.rhs
                )
            } else {
                println!("[{:?},null]", ours)
            }
        }
    }
}
