struct Panel {
    ids: Vec<u16>,
    rows: Matrix,
}

#[derive(Default)]
struct Storage {
    keys: usize,
    probes: usize,
    live: usize,
    peak: usize,
    largest: usize,
}
impl Storage {
    fn retain(&mut self, bytes: usize) {
        self.live += bytes;
        self.peak = self.peak.max(self.live);
    }
}

fn scaled(x: u8, y: u8, c: &mut Cost) -> u8 {
    match (x, y) {
        (0, _) | (_, 0) => 0,
        (1, v) | (v, 1) => v,
        _ => c.times(x, y),
    }
}
fn sum(x: u8, y: u8, c: &mut Cost) -> u8 {
    if x == 0 {
        y
    } else if y == 0 {
        x
    } else {
        c.add(x, y)
    }
}

// Each identifier is a lossless code for one restriction of a coefficient vector.
// Keep only two child panels plus the parent under construction at each merge.
fn tree(
    start: usize,
    end: usize,
    inputs: &[&V],
    inv: &Matrix,
    c: &mut Cost,
    s: &mut Storage,
) -> Panel {
    let n = inv.len();
    let leaf = end == start + 1;
    let kids = if leaf {
        None
    } else {
        let mid = (start + end) / 2;
        Some((
            tree(start, mid, inputs, inv, c, s),
            tree(mid, end, inputs, inv, c, s),
        ))
    };
    let mut ids = Vec::with_capacity(inputs.len());
    let mut rows = vec![];
    let mut dictionary = BTreeMap::<(u16, u16), u16>::new();
    s.retain(2 * inputs.len());
    for (j, v) in inputs.iter().enumerate() {
        let key = match &kids {
            None => (v[start] as u16, 0),
            Some((a, b)) => (a.ids[j], b.ids[j]),
        };
        s.probes += 1;
        let id = dictionary.entry(key).or_insert_with(|| {
            let row: V = match &kids {
                None => inv[start]
                    .iter()
                    .map(|&y| scaled(key.0 as u8, y, c))
                    .collect(),
                Some((a, b)) => a.rows[key.0 as usize]
                    .iter()
                    .zip(&b.rows[key.1 as usize])
                    .map(|(&x, &y)| sum(x, y, c))
                    .collect(),
            };
            s.keys += 1;
            s.retain(n + 6);
            let id = u16::try_from(rows.len()).unwrap();
            rows.push(row);
            id
        });
        ids.push(*id);
    }
    s.largest = s.largest.max(rows.len());
    s.live -= 6 * rows.len();
    if let Some((a, b)) = kids {
        s.live -= 4 * inputs.len() + n * (a.rows.len() + b.rows.len());
    }
    Panel { ids, rows }
}

fn project(
    sel: &[usize],
    slots: &[Poly],
    power: &BTreeMap<E, V>,
    inv: &Matrix,
    c: &mut Cost,
    s: &mut Storage,
) -> (BTreeMap<E, usize>, Panel) {
    let mut index = BTreeMap::new();
    let mut inputs = vec![];
    for (i, &u) in sel.iter().enumerate().skip(1) {
        for &v in &sel[i..] {
            for &e in slots[u].keys() {
                for &f in slots[v].keys() {
                    let g = plus(e, f);
                    index.entry(g).or_insert_with(|| {
                        inputs.push(&power[&g]);
                        inputs.len() - 1
                    });
                }
            }
        }
    }
    let result = tree(0, sel.len(), &inputs, inv, c, s);
    assert_eq!(s.live, 2 * inputs.len() + sel.len() * result.rows.len());
    (index, result)
}
pub fn build() {
    let a: Vec<_> = env::args().collect();
    assert!(a.len() == 4 || a.len() == 5);
    let mask: usize = a[1].parse().unwrap();
    let t: u8 = a[2].parse().unwrap();
    assert!((1..8192).contains(&mask) && t < 13);
    let mut cert: Box<dyn Write> = if a.len() == 5 {
        Box::new(std::io::BufWriter::new(fs::File::create(&a[4]).unwrap()))
    } else {
        Box::new(std::io::sink())
    };
    let mut c = Cost::default();
    let masks = groups(mask);
    let mut factors = vec![];
    for &m in &masks {
        let h = c.node(m);
        cert.write_all(&h).unwrap();
        factors.push(h);
        c.stage(&format!("node-{m}"));
    }
    let q = c.quartic(t);
    c.stage("quartic");
    let mut power: BTreeMap<E, V> = BTreeMap::new();
    let mut n = 0;
    for i in 0..masks.len() {
        for j in i..masks.len() {
            for k in j..masks.len() {
                let g = Local::new([i, j, k], &factors);
                let mut charges: [Cost; 5] = Default::default();
                let (dim, norm) = g.solve(&q, &mut cert, &mut charges);
                for (e, v) in norm {
                    power.entry(e).or_default().extend(v)
                }
                n += dim;
                for (s, charge) in ["rem", "image", "reduce", "actions", "powers"]
                    .iter()
                    .zip(&mut charges)
                {
                    charge.stage(&format!("{s}-{}-{}-{}", masks[i], masks[j], masks[k]));
                }
            }
        }
    }
    cert.flush().unwrap();
    assert!(n <= 57);
    let mut table: Matrix = vec![];
    let mut stats = Storage::default();
    let (mut count, mut terms, mut roots) = (0, 0, 0);
    if n == 0 {
        for i in 0..57 {
            table.push(unit(57, i))
        }
        for i in 1..57 {
            for j in i..57 {
                table.push(if i != j {
                    vec![0; 57]
                } else {
                    unit(57, if i == 1 { 2 } else { 0 })
                })
            }
        }
        for s in ["basis", "project", "emit"] {
            c.stage(s)
        }
    } else {
        let block = block();
        assert_eq!(block.len(), 57);
        let slots = block
            .iter()
            .map(|p| {
                let mut v = vec![0; n];
                for (e, &x) in p {
                    c.axpy(&mut v, x, &power[e], false)
                }
                v
            })
            .collect();
        let (sel, map, inv) = change(&slots, n, &mut c);
        c.stage("basis");
        table.extend(map);
        let (index, projections) = project(&sel, &block, &power, &inv, &mut c, &mut stats);
        count = index.len();
        roots = projections.rows.len();
        c.stage("project");
        for i in 1..57 {
            for j in i..57 {
                let mut row = vec![0; 57];
                if j < n {
                    for (&e, &x) in &block[sel[i]] {
                        for (&f, &y) in &block[sel[j]] {
                            let a = scaled(x, y, &mut c);
                            let k = index[&plus(e, f)];
                            let projected = &projections.rows[projections.ids[k] as usize];
                            terms += 1;
                            for (r, &v) in row.iter_mut().zip(projected) {
                                let b = scaled(a, v, &mut c);
                                *r = sum(*r, b, &mut c)
                            }
                        }
                    }
                    if n == 56 && i == 1 && j == 1 {
                        row[n] = c.sub(1, row[0])
                    }
                } else if i == j {
                    row[if i == 56 { n } else { i + 1 }] = 1
                }
                table.push(row)
            }
        }
        c.stage("emit");
    }
    println!(
        "storage,{count},{terms},{roots},{},{},{},{},{}",
        stats.keys, stats.probes, stats.largest, stats.peak, stats.live
    );
    println!("dimension,{n}");
    assert_eq!(table.len(), 1653);
    let mut out = std::io::BufWriter::new(fs::File::create(&a[3]).unwrap());
    for r in table {
        out.write_all(&r).unwrap()
    }
    out.flush().unwrap();
}
