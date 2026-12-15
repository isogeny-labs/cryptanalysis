#![allow(dead_code)]
mod budget {
    include!("core.inc");
    include!("parent.inc");
    include!("stair.inc");
    include!("elimination.inc");

    fn cheap(code: usize) -> &'static [Form] {
        const D: Form = &[(6, 6, 1)];
        const E: Form = &[(7, 7, 1)];
        const BC: Form = &[(4, 5, 1)];
        match code {
            1 => &[U, V, R, AA, BB, CC, AB, BC],
            2 => &[U, V, R, AA, BB, CC, AB, &[(4, 5, 1), (3, 0, 1)]],
            40 => &[
                U,
                V,
                R,
                &[(3, 3, 1), (3, 0, 1)],
                &[(4, 4, 1), (3, 1, 2)],
                &[(5, 5, 1), (5, 2, 5)],
                &[(3, 4, 1), (3, 0, 10)],
                &[(4, 5, 1), (3, 1, 5)],
            ],
            71 => &[
                U,
                V,
                R,
                &[(3, 3, 1), (3, 0, 1)],
                &[(4, 4, 1), (3, 1, 2)],
                &[(5, 5, 1), (5, 2, 5)],
                &[(6, 6, 1), (3, 0, 10)],
            ],
            80 => &[U, V, R, AA, BB, CC, D, E],
            82 => &[U, V, R, AA, BB, CC, D, &[(7, 7, 1), (0, 1, 1)]],
            83 => &[U, V, R, AA, BB, CC, D, &[(7, 7, 1), (0, 2, 1)]],
            110 => &[U, V, R, &[(3, 3, 1), (3, 0, 1)], BB, CC, D, E],
            _ => unreachable!(),
        }
    }
    fn multiply(
        g: &Grid,
        v: &[i32],
        j: usize,
        c: &mut Cost,
        forms: &[Form],
        words: &[Vec<usize>],
    ) -> Vector {
        if words.is_empty() || j < 3 {
            return apply(g, v, j, c, forms);
        }
        words[j - 3]
            .iter()
            .fold(v.to_vec(), |w, &i| g.step(&w, i, c))
    }
    pub(super) fn panel() {
        let codes: BTreeMap<&str, usize> = include_str!("codes.csv")
            .lines()
            .map(|line| {
                let (key, c) = line.rsplit_once(',').unwrap();
                (key, c.parse().unwrap())
            })
            .collect();
        println!("mask,t,dim,setup_mul,setup_add,setup_inv,h1,base,aux,profile,rows,cols,quot,mul,add,inv,minimum,code,stair,flags");
        for line in include_str!("../s4_symbolic_20261213/cases.csv").lines() {
            let (mask, t) = line.split_once(',').unwrap();
            let mask: usize = mask.parse().unwrap();
            let xs: Vec<i32> = (0..13).filter(|i| mask & (1 << i) != 0).collect();
            let g = Grid::new(xs.len(), &input::on(&xs));
            let a = adaptive(&g, &input::quartic(t.parse().unwrap()), Policy::First);
            let (h, base, minimum) = select(&a.span);
            let n = g.n - a.span.rank;
            let mut flags = 4 + 6 * usize::from(3 * n <= h * (h + 1));
            let linear = n - h <= 9;
            let words = if linear && n > h {
                staircase(&g, &a.span, h, &mut flags)
            } else {
                vec![]
            };
            let k = if linear { n - h } else { minimum };
            let code = if k == 7 && n == 43 {
                71
            } else if !linear && k == 8 {
                codes[line]
            } else {
                0
            };
            let forms = if linear {
                &[U; 9][..k]
            } else if code > 0 {
                cheap(code)
            } else {
                witness(k)
            };
            let result = extend(&g, &a.span, forms, &words);
            let c = g.grid.cost;
            println!(
                "{line},{},{},{},{},{h},{base},{k},{},{minimum},{code},{},{flags}",
                g.n - a.span.rank,
                c.mul + a.steps.mul + a.elimination.mul,
                c.sub + a.steps.sub + a.elimination.sub,
                c.inv + a.elimination.inv,
                result.csv(),
                encode(&words)
            );
            for row in &result.basis {
                println!("R {row}");
            }
        }
    }
}
#[cfg(not(test))]
fn main() {
    budget::panel()
}
