#![allow(unused_imports, dead_code)]
include!("project.inc");
fn main() {
    println!("code,mask,interpolation,cubic");
    for z in 0..36 {
        let mut g: Graph = (0..7).map(|i| vec![(i, i, 1)]).collect();
        for i in 0..4 {
            g[3 + i].push((
                3 + (z + i * i + 2 * i) % 3,
                (z / 3 + i + z * i) % 3,
                1 + ((z * (i + 1) + i * i) % 12) as i32,
            ));
        }
        let mut all = true;
        for mask in [6655, 7103, 7159, 7163] {
            let (a, b) = defect(&survivors(mask, 0), &g);
            println!("{z},{mask},{a},{b}");
            all &= a + b == 0;
        }
        if all {
            break;
        }
    }
}
