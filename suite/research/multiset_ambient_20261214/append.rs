//! Only the 35-row coefficient translator and the symbolic inputs.
#![allow(dead_code)]
use std::{collections::BTreeMap, env, fs, path::Path};
type Poly = BTreeMap<[usize; 3], u8>;
mod control {
    include!("../s4_powergrid_20261213/main.rs");
    pub fn measured(t: u8) -> (Poly, u64, u64) {
        let mut c = Cost::default();
        let p = c.quartic(t);
        (p, c.mul, c.add)
    }
}
fn main() {
    let dest = env::args().nth(1).unwrap();
    let dest = Path::new(&dest);
    let map = fs::read(dest.join("map.bin")).unwrap();
    assert_eq!(map.len(), 35 * 455);
    let mut rows = vec![];
    let mut report = String::from("t,expanded,orbits,mul,add,translate,terms,degree\n");
    for t in 0..13 {
        let (p, mul, add) = control::measured(t);
        assert!(p.keys().flatten().all(|&i| i <= 4));
        let mut out = vec![0u8; 455];
        let mut r = 0;
        let mut used = 0;
        for i in 0..=4 {
            for j in i..=4 {
                for k in j..=4 {
                    let c = *p.get(&[i, j, k]).unwrap_or(&0);
                    for e in [[i, k, j], [j, i, k], [j, k, i], [k, i, j], [k, j, i]] {
                        assert_eq!(*p.get(&e).unwrap_or(&0), c);
                    }
                    if c != 0 {
                        used += 1;
                        for (x, &y) in out.iter_mut().zip(&map[r * 455..(r + 1) * 455]) {
                            *x = (*x + c * y) % 13;
                        }
                    }
                    r += 1;
                }
            }
        }
        assert!(out[1..].iter().any(|&x| x != 0));
        let degree = if out[91..].iter().any(|&x| x != 0) {
            3
        } else if out[13..].iter().any(|&x| x != 0) {
            2
        } else {
            1
        };
        report.push_str(&format!(
            "{t},{},{used},{mul},{add},{},{},{degree}\n",
            p.len(),
            used * 455,
            out.iter().filter(|&&x| x != 0).count()
        ));
        rows.push(out);
    }
    fs::write(dest.join("costs.csv"), report).unwrap();
    fs::write(dest.join("constraints.json"), format!("{rows:?}\n")).unwrap();
}
