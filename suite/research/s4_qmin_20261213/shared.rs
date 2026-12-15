#![allow(unused_imports)]
include!("span.inc");
include!("forms.rs");
fn main() {
    let mut groups: BTreeMap<usize, Vec<_>> = BTreeMap::new();
    for line in include_str!("initial.csv").lines().skip(1) {
        let f: Vec<_> = line.split(',').map(num).collect();
        let p = survivors(f[0], f[1] as i32);
        groups
            .entry(f[5] + usize::from(f[6] == 999))
            .or_default()
            .push((f[0], f[1], p));
    }
    for (k, mut group) in groups {
        group.sort_by_key(|x| std::cmp::Reverse(x.2.len()));
        let mut found = false;
        'trial: for seed in 0..160 {
            let g = candidate(k, seed);
            for (i, (mask, t, p)) in group.iter().enumerate() {
                let (a, b) = defect(p, &g);
                if a + b > 0 {
                    println!("miss,{k},{seed},{i},{mask},{t},{a},{b}");
                    continue 'trial;
                }
            }
            println!("winner,{k},{seed},{},{g:?}", group.len());
            found = true;
            break;
        }
        assert!(found, "no shared seed at {k}");
    }
}
