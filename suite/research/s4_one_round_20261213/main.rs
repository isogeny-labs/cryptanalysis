// Reuse the published field, generator, rank recurrence and elimination accounting.
#[allow(dead_code)]
mod experiment {
    include!("../s4_row_span_20261213/main.rs");

    fn expand(rows: &[Row], c: &Columns, n: usize) -> Vec<Row> {
        let mut out = rows.to_vec();
        for var in 0..n {
            for row in rows {
                // Translation preserves graded lexicographic order.
                out.push(
                    row.iter()
                        .map(|&(j, x)| {
                            let mut e = c.exps[j];
                            e[var] += 1;
                            (c.ids[&e], x)
                        })
                        .collect(),
                );
            }
        }
        out
    }

    fn contained(rows: &[Row], basis: &[Row], width: usize) {
        let mut b = Basis::new(width);
        for r in basis {
            let i = r.last().unwrap().0;
            assert!(b.rows[i].is_empty());
            b.rows[i] = r.clone();
        }
        for r in rows {
            assert!(b.insert(r, None).is_none());
        }
    }

    fn head_excess(naive: &[Row], opt: &[Row], c: &Columns) -> Vec<usize> {
        let mut b = Basis::new(c.exps.len());
        let mut counts = vec![0; c.starts.len() - 1];
        for r in naive {
            let d = c.layer(r);
            let head: Row = r.iter().copied().filter(|x| x.0 >= c.starts[d]).collect();
            if b.insert(&head, None).is_some() {
                counts[d] += 1;
            }
        }
        let mut hist = vec![0usize; counts.len()];
        for r in opt {
            hist[c.layer(r)] += 1;
        }
        hist.iter()
            .zip(counts)
            .map(|(&a, b)| a.checked_sub(b).unwrap())
            .collect()
    }

    fn profile(v: &[usize]) -> String {
        v.iter().map(usize::to_string).collect::<Vec<_>>().join(":")
    }
    fn terms(v: &[Row]) -> usize {
        v.iter().map(Row::len).sum()
    }

    fn paired(rows: &[Poly], record: &str) {
        let f: Vec<_> = record.split(',').collect();
        let num = |i: usize| f[i].parse::<usize>().unwrap();
        let (w, t, n, limit) = (num(0), num(1), num(2), num(9));
        let c = Columns::new(n, limit + 1);
        let width = c.exps.len();
        let raw: Vec<_> = rows.iter().map(|r| c.encode(r)).collect();
        let (base, prior) = filtered(&raw, width);
        let orig = ranks(&raw, &c, n);
        let prev = ranks(&base, &c, n);
        assert_eq!(profile(&orig), f[15]);
        assert_eq!(profile(&prev), f[16]);
        assert_eq!(
            [
                orig.len() - 1,
                prev.len() - 1,
                raw.len(),
                base.len(),
                terms(&raw),
                terms(&base),
                c.layer(base.last().unwrap()),
                raw.len() * c.starts[limit + 1],
                base.len() * c.starts[limit + 1],
                prior.mul,
                prior.sub,
                prior.inv
            ],
            std::array::from_fn(|i| num(i + 3))
        );

        let input = expand(&raw, &c, n);
        let (out, cost) = filtered(&input, width);
        let alt = expand(&base, &c, n);
        let (other, _) = filtered(&alt, width);
        assert_eq!(out.len(), other.len());
        contained(&out, &other, width);
        contained(&other, &out, width);
        let optimal = ranks(&out, &c, n);
        assert_eq!(optimal, ranks(&other, &c, n));
        assert_eq!(prev, ranks(&alt, &c, n));
        assert!(optimal.len() <= prev.len());
        for (x, y) in optimal.iter().zip(&prev) {
            assert!(x <= y);
        }
        let excess = head_excess(&alt, &out, &c);
        let last = prev.len() - 2;
        let residual = optimal.get(last).copied().unwrap_or(0);
        let first = optimal
            .iter()
            .zip(&prev)
            .position(|(a, b)| a < b)
            .map_or("-".to_string(), |i| i.to_string());
        println!(
            "{w},{t},{n},{},{},{},{first},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            orig.len() - 1,
            prev.len() - 1,
            optimal.len() - 1,
            prev[last],
            residual,
            excess.iter().sum::<usize>(),
            input.len(),
            out.len(),
            terms(&input),
            terms(&out),
            input.len() * width,
            out.len() * width,
            prior.mul,
            prior.sub,
            prior.inv,
            cost.mul,
            cost.sub,
            cost.inv,
            profile(&excess),
            profile(&optimal),
            terms(&base),
            num(11)
        );
    }

    fn strict() {
        let c = Columns::new(2, 4);
        let id = |i, j| c.ids[&[i, j, 0, 0]];
        let raw = vec![
            vec![(id(0, 1), 1), (id(2, 0), 1)],
            vec![(id(1, 1), 1)],
            vec![(id(0, 3), 1)],
        ];
        let (base, _) = filtered(&raw, c.exps.len());
        let shifted = expand(&base, &c, 2);
        let (out, _) = filtered(&shifted, c.exps.len());
        assert_eq!(ranks(&base, &c, 2), [1, 2, 1, 0]);
        assert_eq!(ranks(&shifted, &c, 2), [1, 2, 1, 0]);
        assert_eq!(ranks(&out, &c, 2), [1, 2, 0]);
        assert_eq!(head_excess(&shifted, &out, &c)[2], 1);
    }

    pub(super) fn check_round() {
        strict();
        println!("width,t,n,original,constant,one_round,first_gain,prior_gap,gap,excess,input_rows,basis,input_terms,output_terms,input_slots,output_slots,prior_mul,prior_sub,prior_inv,mul,sub,inv,excess_by_degree,deficits,prior_terms,prior_slots");
        let data: Vec<_> = include_str!("../s4_row_span_20261213/results.csv")
            .lines()
            .skip(1)
            .collect();
        assert_eq!(data.len(), 12);
        for pair in data.chunks_exact(2) {
            let key = |s: &str| {
                s.split(',')
                    .take(3)
                    .map(|x| x.parse::<usize>().unwrap())
                    .collect::<Vec<_>>()
            };
            let a = key(pair[0]);
            let b = key(pair[1]);
            assert_eq!(&a[..2], &b[..2]);
            assert_eq!((a[2], b[2]), (3, 4));
            let (x, y) = source::inputs(a[0], a[1] as i32);
            paired(&x, pair[0]);
            paired(&y, pair[1]);
        }
    }
}
fn main() {
    experiment::check_round()
}
#[test]
fn one_round_pairs() {
    experiment::check_round()
}
