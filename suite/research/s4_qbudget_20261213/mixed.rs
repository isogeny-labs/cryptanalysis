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
            .any(|l| l.starts_with(&format!("{},{},", f[0], f[1])) && l.ends_with(",0,0"))
        {
            continue;
        }
        let p = survivors(num(f[0]), num(f[1]) as i32);
        for code in 0..36 {
            let mut g: Graph = (0..6).map(|i| vec![(i, i, 1)]).collect();
            g.push(vec![(3, 4, 1)]);
            g.push(vec![(4, 5, 1)]);
            for i in 0..5 {
                g[3 + i].push((
                    3 + (code + i * i + 2 * i) % 3,
                    (code / 3 + i + code * i) % 3,
                    1 + ((code * (i + 1) + i * i) % 12) as i32,
                ));
            }
            let (a, b) = defect(&p, &g);
            println!("{},{},{code},{a},{b}", f[0], f[1]);
            if a + b == 0 {
                break;
            }
        }
    }
}
