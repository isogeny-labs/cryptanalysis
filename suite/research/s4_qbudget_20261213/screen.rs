#![allow(unused_imports)]
include!("span.inc");
fn main() {
    println!("mask,t,code,interpolation,cubic");
    for row in include_str!("prior.csv").lines().skip(1) {
        let f: Vec<_> = row.split(',').collect();
        if num(f[8]) != 8 {
            continue;
        }
        let p = survivors(num(f[0]), num(f[1]) as i32);
        for code in 0..=36 {
            let mut g: Graph = (0..6).map(|i| vec![(i, i, 1)]).collect();
            g.push(vec![(3, 4, 1)]);
            g.push(vec![(4, 5, 1)]);
            if code > 0 {
                g[7].push((3 + (code - 1) / 12, 0, 1 + ((code - 1) % 12) as i32));
            }
            let (a, b) = defect(&p, &g);
            println!("{},{},{code},{a},{b}", f[0], f[1]);
            if a + b == 0 {
                break;
            }
        }
    }
}
