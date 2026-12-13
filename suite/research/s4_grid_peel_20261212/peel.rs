//! Remove the known standard monomials on complete slices by reducing
//! each remaining column first. Only the residual evaluations need pivots.
use super::*;
use scan::Scan;

type Column = Vec<(usize, u64)>;
struct Pivot {
    row: usize,
    value: Vec<u64>,
    // Expansion in the unmodified independent correction columns.
    combo: Vec<u64>,
    original: Column,
}
fn axpy(dst: &mut u64, a: u64, b: u64, p: u64) {
    if a == 0 || b == 0 {
        return;
    }
    let v = if a == 1 {
        b
    } else if b == 1 {
        a
    } else {
        mulmod(a, b, p)
    };
    *dst = if *dst == 0 { v } else { addmod(*dst, v, p) };
}
fn accumulate(total: &mut [u64; 3]) {
    for (a, b) in total.iter_mut().zip(gb::read()) {
        *a += b
    }
}
fn eligible(m: Exp, standard: &BTreeSet<Exp>) -> bool {
    (0..3).all(|a| {
        if m[a] == 0 {
            return true;
        }
        let mut x = m;
        x[a] -= 1;
        standard.contains(&x)
    })
}
pub fn solve(domain: &[u64], scan: &Scan, p: u64, cols: &[Exp], stages: &mut Stages) -> Vec<Poly> {
    let w = domain.len();
    assert!(scan.can_peel(w));
    let b = scan.residual.len();
    let l = scan
        .marked
        .iter()
        .fold(con(1), |f, &d| mul(&f, &h(d, p), p));
    let (ring, boundary) = slices::build(domain, &l, p, stages);
    let mut boundary_heads = 0;
    let index: BTreeMap<_, _> = cols
        .iter()
        .enumerate()
        .map(|(i, m)| (m.to_vec(), i))
        .collect();
    let matrix = evaluation::matrix(&scan.residual, w, cols, p);
    stages.record("residual_matrix");
    let mut pivots: Vec<Pivot> = Vec::new();
    let mut standard = BTreeSet::new();
    let mut out = Vec::new();
    let mut counts = [[0; 3]; 4];
    for (j, &m) in cols.iter().enumerate() {
        let inside = divides(ring.lm, m);
        if !inside && degree(&m) < w as u32 {
            standard.insert(m);
            continue;
        }
        if !eligible(m, &standard) {
            continue;
        }
        let g = if inside {
            ring.relation(m, &boundary)
        } else {
            boundary_heads += 1;
            boundary[&m].clone()
        };
        let column: Column = g.into_iter().map(|(e, c)| (index[&e], c)).collect();
        assert_eq!(column[0], (j, 1));
        assert!(column[1..]
            .iter()
            .all(|&(i, _)| i < j && standard.contains(&cols[i])));
        accumulate(&mut counts[0]);

        let mut v = vec![0; b];
        for &(i, c) in &column {
            for (dst, &x) in v.iter_mut().zip(&matrix[i]) {
                axpy(dst, c, x, p)
            }
        }
        accumulate(&mut counts[1]);
        let mut coeff = vec![0; pivots.len() + 1];
        coeff[pivots.len()] = 1;
        for pivot in &pivots {
            let t = v[pivot.row];
            if t == 0 {
                continue;
            }
            let c = neg(t, p);
            v[pivot.row] = 0;
            // Each stored pivot is zero before its first nonzero row.
            for (dst, &x) in v[pivot.row + 1..]
                .iter_mut()
                .zip(&pivot.value[pivot.row + 1..])
                .chain(coeff.iter_mut().zip(&pivot.combo))
            {
                axpy(dst, c, x, p)
            }
        }
        if let Some(row) = v.iter().position(|&x| x != 0) {
            assert!(inside && degree(&m) < w as u32);
            let inv = gb::invmod(v[row], p);
            for x in v.iter_mut().chain(&mut coeff) {
                if *x != 0 {
                    *x = mulmod(*x, inv, p)
                }
            }
            standard.insert(m);
            pivots.push(Pivot {
                row,
                value: v,
                combo: coeff,
                original: column,
            });
            accumulate(&mut counts[2]);
        } else {
            accumulate(&mut counts[2]);
            let mut row = vec![0; j + 1];
            for (i, x) in column {
                row[i] = x
            }
            for (&c, pivot) in coeff.iter().zip(&pivots) {
                if c != 0 {
                    for &(i, x) in &pivot.original {
                        axpy(&mut row[i], c, x, p)
                    }
                }
            }
            assert_eq!(row[j], 1);
            let f = row
                .into_iter()
                .enumerate()
                .rev()
                .filter_map(|(i, c)| {
                    if c == 0 {
                        return None;
                    }
                    assert!(i == j || standard.contains(&cols[i]));
                    Some((cols[i].to_vec(), c))
                })
                .collect();
            out.push(f);
            accumulate(&mut counts[3]);
        }
    }
    assert_eq!(pivots.len(), b);
    assert_eq!(standard.len(), scan.points.len());
    assert_eq!(boundary_heads, boundary.len());
    stages.0.extend(
        [
            "reduce_columns",
            "evaluate_columns",
            "residual_profile",
            "recover_emit",
        ]
        .into_iter()
        .zip(counts),
    );
    out
}
