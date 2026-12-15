#![allow(unused_imports)]
include!("span.inc");
include!("forms.rs");
fn main() {
    for id in include_str!("initial.csv")
        .lines()
        .filter(|x| x.ends_with(",999"))
    {
        let f: Vec<_> = id.split(',').map(num).collect();
        let p = survivors(f[0], f[1] as i32);
        let mut planes = BTreeMap::new();
        let mut lines = BTreeMap::new();
        for a in 0..13 {
            for b in 0..13 {
                for c in 0..13 {
                    if [a, b, c].into_iter().find(|&x| x != 0) != Some(1) {
                        continue;
                    }
                    for &[u, v, r] in &p {
                        *planes
                            .entry((a, b, c, m(a * u + b * v + c * r)))
                            .or_insert(0) += 1;
                        *lines
                            .entry((
                                a,
                                b,
                                c,
                                m(a * v - b * u),
                                m(a * r - c * u),
                                m(b * r - c * v),
                            ))
                            .or_insert(0) += 1;
                    }
                }
            }
        }
        let plane = planes.iter().max_by_key(|x| x.1).unwrap();
        let line = lines.iter().max_by_key(|x| x.1).unwrap();
        let winner = (0..200).find(|&s| defect(&p, &candidate(f[5] + 1, s)) == (0, 0));
        println!(
            "{} {} n{} {:?} {:?} next {:?} {:?}",
            f[0],
            f[1],
            p.len(),
            plane,
            line,
            winner,
            p
        );
    }
}
