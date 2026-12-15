#![allow(dead_code)]
mod frontier {
    include!("core.inc");
    include!("graph.inc");

    fn multiply(
        g: &Grid,
        v: &[i32],
        j: usize,
        c: &mut Cost,
        k: usize,
        stair: Option<&[Vec<usize>]>,
    ) -> Vector {
        match stair {
            None => apply(g, v, j, c, witness(k)),
            Some(_) if j < 3 => g.step(v, j, c),
            Some(list) => list[j - 3]
                .iter()
                .fold(v.to_vec(), |r, &i| g.step(&r, i, c)),
        }
    }

    // Encode each non-linear standard monomial as its sorted factor list.
    // The two halves name earlier graph entries or original variables.
    fn staircase(g: &Grid, m: &Matrix, h1: usize) -> Vec<Vec<usize>> {
        let mut words = vec![];
        for (e, p) in g.exps.iter().zip(&m.rows).skip(4) {
            if p.is_empty() {
                let word: Vec<usize> = (0..3)
                    .flat_map(|a| std::iter::repeat(a).take(e[a]))
                    .collect();
                let (x, y) = word.split_at(word.len() / 2);
                for part in [x, y] {
                    assert!(part.len() == 1 || words.iter().any(|w: &Vec<usize>| w == part));
                }
                words.push(word);
                if words.len() + h1 == g.n - m.rank {
                    break;
                }
            }
        }
        assert_eq!(words.len() + h1, g.n - m.rank);
        words
    }
    fn encode(words: &[Vec<usize>]) -> String {
        words
            .iter()
            .map(|w| w.iter().map(usize::to_string).collect::<String>())
            .collect::<Vec<_>>()
            .join(":")
    }
    pub(super) fn panel() {
        println!(
            "mask,t,dim,setup_mul,setup_add,setup_inv,aux,stair,profile,rows,cols,quot,mul,add,inv"
        );
        for line in include_str!("../s4_symbolic_20261213/cases.csv").lines() {
            let (mask, t) = line.split_once(',').unwrap();
            let mask: usize = mask.parse().unwrap();
            let xs: Vec<i32> = (0..13).filter(|i| mask & (1 << i) != 0).collect();
            let g = Grid::new(xs.len(), &input::on(&xs));
            let a = adaptive(&g, &input::quartic(t.parse().unwrap()), Policy::First);
            let n = g.n - a.span.rank;
            let (k, h1, _, _) = select(&a.span);
            let words = staircase(&g, &a.span, h1);
            let linear = words.len() <= 7;
            let size = if linear { words.len() } else { k };
            let result = extend(&g, &a.span, size, linear.then_some(&words));
            assert_eq!(result.profile.len(), if linear { 3 } else { 4 });
            let c = g.grid.cost;
            println!(
                "{line},{n},{},{},{},{size},{},{}",
                c.mul + a.steps.mul + a.elimination.mul,
                c.sub + a.steps.sub + a.elimination.sub,
                c.inv + a.elimination.inv,
                encode(&words),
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
    frontier::panel()
}
#[test]
fn frontier_panel() {
    frontier::panel()
}
