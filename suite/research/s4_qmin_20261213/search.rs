#![allow(unused_imports)]
include!("span.inc");
include!("forms.rs");
fn main() {
    println!("mask,t,n,a,b,lower,seed");
    for line in include_str!("ref.csv").lines().skip(1) {
        let f: Vec<_> = line.split(',').collect();
        let p = survivors(num(f[0]), f[1].parse().unwrap());
        let n = p.len();
        assert_eq!(num(f[2]), n);
        let h: Vec<_> = f[7].split(':').map(num).collect();
        let a = h[1] + 1;
        let b = a + h[2];
        let k = (0..=9)
            .find(|&k| {
                let r = a - 1 + k;
                (r + 1) * (r + 2) >= 3 * n
                    && b + k * a + (k * k - k) / 2 >= n
                    && (k != 1 || h.iter().take(5).sum::<usize>() >= n)
            })
            .unwrap();
        let seed = (0..48)
            .find(|&s| defect(&p, &candidate(k, s)) == (0, 0))
            .unwrap_or(999);
        println!("{},{},{n},{a},{b},{k},{seed}", f[0], f[1]);
    }
}
