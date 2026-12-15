// Independent evaluation plus affine elimination in descending
// degree and ascending lex order. Reuse only the point and
// homogeneous-rank routines from the budget audit.
include!("eval.inc");
fn scaled(row: &Row, e: F) -> Row {
    row.iter()
        .map(|&(mut a, x)| {
            for j in 0..12 {
                a[j] += e[j];
            }
            (a, x)
        })
        .collect()
}

fn audit(f: &[&str], raw: &[&str]) -> String {
    let k = num(f[8]);
    let v = 3 + k;
    let p = survivors(num(f[0]), num(f[1]) as i32);
    let n = p.len();
    assert_eq!(n, num(f[2]));
    let graph = Forms {
        k,
        code: num(f[17]),
        stair: f[18]
            .split(':')
            .filter(|s| !s.is_empty())
            .map(|s| s.bytes().map(|b| (b - b'0') as usize).collect())
            .collect(),
    };
    let layers: Vec<_> = (0..=3).map(|d| layer(v, d)).collect();
    let mon: Vec<_> = layers.iter().rev().flatten().copied().collect();
    let pos: BTreeMap<_, _> = mon.iter().enumerate().map(|(i, &e)| (e, i)).collect();
    let w = mon.len();
    let t = layers[3].len();
    let target = w - n;
    let mut piv = vec![vec![]; w];
    let mut heads = vec![vec![]; 4];
    let mut shift_rows = vec![];
    let mut height = 0;
    let mut rank = 0;
    for s in raw {
        let (d, h) = parse(s, v, &p, &graph);
        assert!(d <= 2);
        heads[d].push(h);
        let poly: Row = s
            .split_whitespace()
            .skip(1)
            .map(|term| {
                let a: Vec<_> = term.split(',').map(num).collect();
                (a[1..].try_into().unwrap(), a[0] as i32)
            })
            .collect();
        shift_rows.push((poly, d));
    }
    let mut dreg = 0;
    let mut homogeneous = vec![];
    for d in 1..=3 {
        let (width, lower, r) = ranks(&heads, v, d);
        if dreg == 0 && width == r {
            dreg = d;
        }
        assert_eq!(r - lower, heads[d].len());
        homogeneous.push(r);
    }
    assert_eq!(dreg, f[9].split(':').count() - 1);
    let mut deficits = vec![];
    let mut initial = 0;
    for round in 0..=w {
        let prior = rank;
        let mut new = vec![];
        for (poly, d) in &shift_rows {
            for block in layers.iter().take(4 - d).skip(usize::from(round > 0)) {
                for &e in block {
                    let mut dense = vec![0; w];
                    for (a, x) in scaled(poly, e) {
                        dense[pos[&a]] = x;
                    }
                    let index = (0..w).find(|&i| dense[i] != 0);
                    assert!(index.is_some());
                    height += 1;
                    if insert(dense, &mut piv) {
                        rank += 1;
                    }
                }
            }
        }
        if round == 0 {
            initial = height;
        }
        assert!(piv[..t].iter().all(|row| !row.is_empty()));
        assert!(rank <= target);
        deficits.push(target - rank);
        if rank == target || rank == prior {
            break;
        }
        // With no linear relations every nonzero low row is quadratic.
        // Rebuild the entire low basis at each step. Halt only at equality
        // of successive nested spaces or full rank.
        assert_eq!(heads[1].len(), 0);
        if rank == t + heads[2].len() {
            break;
        }
        for (i, row) in piv.iter().enumerate().skip(t) {
            if row.is_empty() {
                continue;
            }
            assert_eq!(mon[i].iter().sum::<usize>(), 2);
            let h: Row = row
                .iter()
                .zip(&mon)
                .filter_map(|(&x, &e)| (x != 0).then_some((e, x)))
                .collect();
            new.push((h, 2));
        }
        shift_rows = new;
    }
    format!(
        "{dreg},{},{},{},{},{},{w},{initial},{height},{target},{rank},{}",
        heads[1].len(),
        heads[2].len(),
        homogeneous[0],
        homogeneous[1],
        homogeneous[2],
        deficits
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(":")
    )
}
fn main() {
    let input: Vec<_> = std::env::args()
        .skip(1)
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect();
    assert_eq!(input.len(), 4);
    let mut streams: Vec<_> = input.iter().map(|s| s.lines().skip(1)).collect();
    println!(
        "mask,t,policy,dreg,linear,quadratic,h1,h2,h3,width,rows,processed,target,rank,deficits"
    );
    for _ in 0..891 {
        let mut cache = BTreeMap::new();
        let mut reference = vec![];
        for (name, stream) in ["parent", "direct", "nested", "repeat"]
            .into_iter()
            .zip(&mut streams)
        {
            let fields: Vec<_> = stream.next().unwrap().split(',').collect();
            if name == "parent" {
                reference = fields.clone();
            }
            assert_eq!(fields[..10], reference[..10]);
            assert_eq!(fields[16..20], reference[16..20]);
            let raw: Vec<_> = stream.by_ref().take(num(fields[10])).collect();
            let line = cache
                .entry(raw.clone())
                .or_insert_with(|| audit(&fields, &raw));
            println!("{},{},{name},{line}", fields[0], fields[1]);
        }
    }
    assert!(streams.iter_mut().all(|s| s.next().is_none()));
}
