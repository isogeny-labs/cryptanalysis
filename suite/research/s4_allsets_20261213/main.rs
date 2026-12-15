//! Compile together with the pinned emission template and coefficient adapter.
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufWriter, Write};
include!("template.inc");
mod source {
    include!("input.inc");
    pub fn quartic(t: usize) -> Vec<([usize; 3], u8)> {
        input::quartic(t as i32)
            .into_iter()
            .map(|([a, b, c, j], v)| {
                assert_eq!(j, 0);
                ([a, b, c], v as u8)
            })
            .collect()
    }
    pub fn grid(mask: usize) -> Vec<Vec<([usize; 3], u8)>> {
        let xs: Vec<_> = (0..13).filter(|i| mask & (1 << i) != 0).collect();
        input::on(&xs)
            .into_iter()
            .map(|r| {
                r.into_iter()
                    .map(|([a, b, c, j], v)| {
                        assert_eq!(j, 0);
                        ([a, b, c], v as u8)
                    })
                    .collect()
            })
            .collect()
    }
}
fn count(d: usize) -> usize {
    (d + 1) * (d + 2) * (d + 3) / 6
}
fn pos(i: usize, j: usize, w: usize) -> usize {
    i * (2 * w + 3 - i) / 2 + j - i
}
struct Layout {
    template: Template,
    mon: Vec<E>,
    id: BTreeMap<E, usize>,
    shift: Vec<Vec<usize>>,
}
impl Layout {
    fn new() -> Self {
        let template = Template::build(include_str!("block.txt"));
        let mon: Vec<E> = (0..=16)
            .flat_map(|d| (0..=d).flat_map(move |a| (0..=d - a).map(move |b| [a, b, d - a - b])))
            .collect();
        let id: BTreeMap<_, _> = mon.iter().enumerate().map(|(i, &e)| (e, i)).collect();
        let shift = mon
            .iter()
            .map(|&e| {
                mon[..count(16 - e.iter().sum::<usize>())]
                    .iter()
                    .map(|&h| id[&std::array::from_fn(|i| e[i] + h[i])])
                    .collect()
            })
            .collect();
        Self {
            template,
            mon,
            id,
            shift,
        }
    }
    fn encode(&self, r: Vec<(E, u8)>) -> Row {
        r.into_iter().map(|(e, c)| (self.id[&e], c)).collect()
    }
    fn q(&self, t: usize) -> Row {
        self.encode(source::quartic(t))
    }
    fn base(&self, mask: usize) -> Vec<Row> {
        source::grid(mask)
            .into_iter()
            .map(|r| self.encode(r))
            .collect()
    }
    fn shift_row(&self, r: &Row, h: usize) -> Row {
        r.iter().map(|&(i, c)| (self.shift[i][h], c)).collect()
    }
    fn grid_shifts(&self, w: usize, mut visit: impl FnMut(usize, usize)) {
        for i in 0..=w {
            for j in i..=w {
                for (h, &[_, v, r]) in self.mon[..count(16 - w)].iter().enumerate() {
                    if v + r == 0 || (j == w && r == 0) || i == w {
                        visit(pos(i, j, w), h)
                    }
                }
            }
        }
    }
    // Cold emission from the node mask and parameter only.
    fn emit_case(&self, mask: usize, t: usize, out: &mut impl Write) -> (Cost, usize) {
        assert!((1..8192).contains(&mask) && t < 13);
        let w = mask.count_ones() as usize;
        let base = self.base(mask);
        let q = self.q(t);
        let mut g = Vec::new();
        self.grid_shifts(w, |i, h| g.push(self.shift_row(&base[i], h)));
        let rows: Vec<_> = (0..count(w - 1)).map(|h| self.shift_row(&q, h)).collect();
        self.template
            .emit(&g, &rows, &(0..rows.len()).collect::<Vec<_>>(), out)
    }
}

#[cfg(panel)]
include!("panel.rs");

#[cfg(not(panel))]
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let b = Layout::new();
    let mut out = file(&args[3]);
    let (cost, nnz) = b.emit_case(num(&args[1]), num(&args[2]), &mut out);
    out.flush().unwrap();
    println!(
        "setup,{},{},{}",
        b.template.setup.mul, b.template.setup.add, b.template.setup.inv
    );
    println!("emission,{},{},{},{}", cost.mul, cost.add, cost.inv, nnz);
}
