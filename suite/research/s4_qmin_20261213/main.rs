#![allow(dead_code)]
mod qmin {
    include!("core.inc");
    type F = [usize; 12];
    fn term12(e: F, x: i32) -> String {
        let mut line = x.to_string();
        for a in e {
            line.push_str(&format!(",{a}"));
        }
        line
    }
    type Form = &'static [(usize, usize, i32)];
    const U: Form = &[(0, 0, 1)];
    const V: Form = &[(1, 1, 1)];
    const R: Form = &[(2, 2, 1)];
    const AA: Form = &[(3, 3, 1)];
    const BB: Form = &[(4, 4, 1)];
    const CC: Form = &[(5, 5, 1)];
    const AB: Form = &[(3, 4, 1)];
    const THREE: &[Form] = &[
        &[(0, 0, 1), (0, 2, 9)],
        &[(1, 1, 1), (3, 2, 12)],
        &[(2, 2, 1), (4, 3, 6)],
    ];
    const EIGHT: &[Form] = &[
        U,
        V,
        R,
        &[(3, 3, 1), (3, 5, 8)],
        &[(4, 4, 1), (6, 0, 4)],
        &[(5, 5, 1), (1, 3, 11)],
        &[(6, 6, 1), (2, 3, 12)],
        &[(7, 7, 1), (5, 6, 7)],
    ];
    const SEVEN: &[Form] = &[U, V, R, AA, BB, &[(5, 5, 1), (0, 1, 1)], AB];
    fn witness(k: usize) -> &'static [Form] {
        match k {
            0 => &[],
            1 => &[U],
            2 => &[&[(0, 0, 1), (0, 1, 1)], &[(1, 1, 1), (0, 3, 11)]],
            3 => THREE,
            8 => EIGHT,
            4 => &[&[(0, 0, 1), (1, 2, 7)], V, R, AA],
            5 => &[U, V, R, &[(3, 3, 1), (0, 1, 9)], &[(4, 4, 1), (1, 3, 8)]],
            6 | 7 => &SEVEN[..k],
            9 => &[
                U,
                V,
                R,
                AA,
                BB,
                CC,
                AB,
                &[(4, 5, 1)],
                &[(3, 5, 1), (3, 0, 1)],
            ],
            _ => unreachable!(),
        }
    }
    fn apply(g: &Grid, v: &[i32], j: usize, c: &mut Cost, forms: &[Form]) -> Vector {
        if j < 3 {
            return g.step(v, j, c);
        }
        let f = forms[j - 3];
        let (a, b, one) = f[0];
        assert_eq!(one, 1);
        let w = apply(g, v, a, c, forms);
        let mut out = apply(g, &w, b, c, forms);
        for &(x, y, k) in &f[1..] {
            let term = if x == a {
                apply(g, &w, y, c, forms)
            } else if y == a {
                apply(g, &w, x, c, forms)
            } else {
                apply(g, &apply(g, v, x, c, forms), y, c, forms)
            };
            for (s, t) in out.iter_mut().zip(term) {
                if t != 0 {
                    *s = mod13(*s + k * t);
                    c.mul += 1;
                    c.sub += 1;
                }
            }
        }
        out
    }
    include!("elimination.inc");
    fn select(m: &Matrix) -> (usize, usize, usize) {
        let n = m.rows.len() - m.rank;
        let a = m.rows[..4].iter().filter(|v| v.is_empty()).count();
        // Capacity floor((r+1)(r+2)/3) after eliminating linear forms.
        let caps = [0, 2, 4, 6, 10, 14, 18, 24, 30, 36, 44, 52, 60];
        let mut r = a - 1;
        while caps[r] < n {
            r += 1;
        }
        let mut base = r - (a - 1);
        if base == 0 && a + m.rows[4..10].iter().filter(|p| p.is_empty()).count() < n {
            base = 1;
        }
        // Panel-specific restriction certificates, checked independently.
        let bump = usize::from((n == 8 && base == 1) || base == 2);
        (a, base, base + bump)
    }
    pub(super) fn panel() {
        println!("mask,t,dim,setup_mul,setup_add,setup_inv,h1,base,aux,profile,rows,cols,quot,mul,add,inv");
        for line in include_str!("../s4_symbolic_20261213/cases.csv").lines() {
            let (mask, t) = line.split_once(',').unwrap();
            let mask: usize = mask.parse().unwrap();
            let xs: Vec<i32> = (0..13).filter(|i| mask & (1 << i) != 0).collect();
            let g = Grid::new(xs.len(), &input::on(&xs));
            let a = adaptive(&g, &input::quartic(t.parse().unwrap()), Policy::First);
            let (h, base, k) = select(&a.span);
            let result = extend(&g, &a.span, witness(k));
            let c = g.grid.cost;
            println!(
                "{line},{},{},{},{},{h},{base},{k},{}",
                g.n - a.span.rank,
                c.mul + a.steps.mul + a.elimination.mul,
                c.sub + a.steps.sub + a.elimination.sub,
                c.inv + a.elimination.inv,
                result.csv()
            );
            for row in &result.basis {
                println!("R {row}");
            }
        }
    }
}
#[cfg(not(test))]
fn main() {
    qmin::panel()
}
#[test]
fn minimum_quadratic() {
    qmin::panel()
}
