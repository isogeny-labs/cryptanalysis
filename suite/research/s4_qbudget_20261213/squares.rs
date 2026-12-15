#![allow(unused_imports)]
include!("span.inc");
fn main() {
    println!("mask,t,code,interpolation,cubic");
    for row in include_str!("prior.csv").lines().skip(1) {
        let f: Vec<_> = row.split(',').collect();
        if num(f[8]) != 8 {
            continue;
        }
        if include_str!("screen.csv")
            .lines()
            .chain(include_str!("mixed.csv").lines())
            .any(|l| l.starts_with(&format!("{},{},", f[0], f[1])) && l.ends_with(",0,0"))
        {
            continue;
        }
        let p = survivors(num(f[0]), num(f[1]) as i32);
        for code in 0..22 {
            let mut g: Graph = (0..8).map(|i| vec![(i, i, 1)]).collect();
            if code > 0 {
                let (i, j) = (0..6)
                    .flat_map(|i| (i..6).map(move |j| (i, j)))
                    .nth(code - 1)
                    .unwrap();
                g[7].push((i, j, 1));
            }
            let (a, b) = defect(&p, &g);
            println!("{},{},{code},{a},{b}", f[0], f[1]);
            if a + b == 0 {
                break;
            }
        }
    }
}
