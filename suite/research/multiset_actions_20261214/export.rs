//! Export only the cyclic quotient in a monomial basis, without grid sites.
#![allow(dead_code)]
include!("../s4_orbitbase_20261214/algebra.rs");
include!("../s4_orbitbase_20261214/control.rs");

fn strict(f: &Field) -> Poly {
    let mul = |a: &Poly, b: &Poly| {
        let mut c = Poly::new();
        for (&i, &x) in a {
            for (&j, &y) in b {
                let s = c.entry(plus(i, j)).or_default();
                *s = f.a(*s, f.m(x, y))
            }
        }
        c.retain(|_, c| *c != 0);
        c
    };
    let add = |mut a: Poly, b: Poly| {
        for (i, x) in b {
            let s = a.entry(i).or_default();
            *s = f.a(*s, x)
        }
        a.retain(|_, c| *c != 0);
        a
    };
    let [mut u, v, r] = elementary();
    u.insert(ONE, f.minus(2));
    let mut w = v.clone();
    w.insert(ONE, f.minus(1));
    let b = mul(&v, &add(mul(&u, &u), mul(&w, &w)));
    add(mul(&r, &r), mul(&b, &b))
}

fn export(f: &Field, poly: Poly) {
    let family = Family::new(f, poly);
    let nodes: V = (0..f.q).map(|x| x as u8).collect();
    let mut factors: Vec<_> = nodes.chunks(2).map(Vec::from).collect();
    if factors.len() > 1 && factors.last().unwrap().len() == 1 {
        let last = factors.pop().unwrap();
        factors.last_mut().unwrap().extend(last);
    }
    let mut pieces = vec![];
    let mut columns = 0;
    for i in 0..factors.len() {
        for j in i..factors.len() {
            for k in j..factors.len() {
                let key = [i, j, k].map(|l| factors[l].clone());
                let t = Tensor::new(f, &key);
                columns += t.orbits.len();
                pieces.push(t.solve(&family.q));
            }
        }
    }
    let parts: Vec<_> = pieces.iter().filter(|p| !p.one.is_empty()).collect();
    let one: V = parts.iter().flat_map(|p| p.one.iter().copied()).collect();
    let n = one.len();
    let mut span = Span {
        f,
        piv: vec![None; n],
    };
    let mut basis = vec![];
    let mut vectors = vec![];
    // Breadth first generation in degree then lexicographic word order.
    if n > 0 {
        assert!(span.insert(one.clone(), 0));
        basis.push(Vec::<usize>::new());
        vectors.push(one);
    }
    let mut i = 0;
    let mut calls = 0;
    while basis.len() < n {
        assert!(i < basis.len());
        for j in basis[i].last().copied().unwrap_or(0)..3 {
            let v = step(f, &parts, &vectors[i], j);
            calls += 1;
            if span.insert(v.clone(), basis.len()) {
                let mut t = basis[i].clone();
                t.push(j);
                basis.push(t);
                vectors.push(v);
            }
            if basis.len() == n {
                break;
            }
        }
        i += 1;
    }
    let actions: Vec<M> = (0..3)
        .map(|j| {
            vectors
                .iter()
                .map(|v| {
                    calls += 1;
                    span.convert(step(f, &parts, v, j))
                })
                .collect()
        })
        .collect();
    let extra = if f.q == 7 {
        r#""budgets":[3],"restrictions":[1],"#
    } else {
        ""
    };
    println!("{{{extra}\"p\":{},\"terms\":{},\"blocks\":{},\"columns\":{},\"steps\":{},\"basis\":{:?},\"actions\":{:?}}}",
        f.q, family.q.len(), pieces.len(), columns, calls, basis, actions);
}

fn main() {
    let f = Field::new(13, &[0]);
    for t in 0..13 {
        export(&f, control::input(t));
    }
    let seven = Field::new(7, &[0]);
    export(&seven, strict(&seven));
}
