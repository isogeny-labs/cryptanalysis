#![allow(dead_code)]
mod nine {
    include!("core.inc");
    type F = [usize; 12];
    fn term12(e: F, x: i32) -> String {
        let mut line = x.to_string();
        for a in e {
            line.push_str(&format!(",{a}"));
        }
        line
    }
    // Plain u,v,r then their squares A,B,C. The first six slots
    // are the only inputs to the second layer.
    fn first(g: &Grid, v: &[i32], j: usize, c: &mut Cost) -> Vector {
        if j < 3 {
            return g.step(v, j, c);
        }
        assert!(j < 6);
        g.step(&g.step(v, j - 3, c), j - 3, c)
    }
    fn apply(g: &Grid, v: &[i32], j: usize, c: &mut Cost, seed: bool) -> Vector {
        if j < 6 {
            return first(g, v, j, c);
        }
        let (a, b) = [(3, 3), (4, 4), (5, 5), (3, 4), (4, 5), (3, 5)][j - 6];
        let w = first(g, v, a, c);
        let mut out = first(g, &w, b, c);
        if j == 11 || seed {
            let (x, y, k) = [
                (1, 1, 3),
                (0, 4, 11),
                (1, 4, 2),
                (1, 2, 1),
                (1, 2, 1),
                (3, 0, 1),
            ][j - 6];
            let term = if x == a {
                first(g, &w, y, c)
            } else {
                first(g, &first(g, v, x, c), y, c)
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
    pub(super) fn panel() {
        println!(
            "mask,t,dim,setup_mul,setup_add,setup_inv,graph,profile,rows,cols,quot,mul,add,inv"
        );
        for line in include_str!("../s4_symbolic_20261213/cases.csv").lines() {
            let (mask, t) = line.split_once(',').unwrap();
            let mask: usize = mask.parse().unwrap();
            let xs: Vec<i32> = (0..13).filter(|i| mask & (1 << i) != 0).collect();
            let g = Grid::new(xs.len(), &input::on(&xs));
            let a = adaptive(&g, &input::quartic(t.parse().unwrap()), Policy::First);
            let c = g.grid.cost;
            for name in ["seed", "simple"] {
                let result = extend(&g, &a.span, name == "seed");
                println!(
                    "{line},{},{},{},{},{name},{}",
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
}
#[cfg(not(test))]
fn main() {
    nine::panel()
}
#[test]
fn nine_panel() {
    nine::panel()
}
