use super::*;

#[test]
fn maximal_trace_and_nonempty_extension_corrections() {
    let d = [0, 1, 2, 3, 4, 5, 6];
    for p in [7, 11, gb::tag(16), gb::tag(27)] {
        let q = target("maximal", 0, p);
        let cols = evaluation::columns(d.len(), &external(&q));
        let pts = evaluation::filter(&d, &external(&q), p);
        let reference =
            evaluation::eliminate(&cols, evaluation::matrix(&pts, d.len(), &cols, p), p).0;
        gb::read();
        let mut cost = Stages::default();
        assert_eq!(slices::maximal(&d, &q, p, &cols, &mut cost), reference);
        assert_eq!(gb::read(), [0; 3]);
        if gb::size(p) == p {
            let mut old = Stages::default();
            assert_eq!(boundary::solve(&d, &q, p, &cols, &mut old), reference);
            assert_eq!(old.0, cost.0);
        }
        let c = addmod(d[3], addmod(d[4], d[5], p), p);
        let line = sub(&var(0), &con(c), p);
        let g = d[..3].iter().fold(line, |a, &m| mul(&a, &h(m, p), p));
        let (marks, left) = check(&d, g, p);
        assert_eq!(marks, 3);
        assert!(left > 0);
    }
}

#[test]
fn extension_arithmetic() {
    for q in [16, 27] {
        let p = gb::tag(q);
        let x = if q == 16 { 2 } else { 3 };
        let plus = |a, b| gb::sum(a, b, p);
        let times = |a, b| gb::product(a, b, p);
        let xx = times(x, x);
        if q == 16 {
            assert_eq!(times(xx, xx), plus(x, 1));
        } else {
            assert_eq!(times(xx, x), plus(x, 2));
        }
        for a in 0..q {
            assert_eq!(plus(a, neg(a, p)), 0);
            assert_eq!(times(a, p - 1), neg(a, p));
            if a > 0 {
                assert_eq!(times(a, gb::invmod(a, p)), 1);
            }
            for b in 0..q {
                assert!(plus(a, b) < q && times(a, b) < q);
                assert_eq!(times(a, b), times(b, a));
                for c in 0..q {
                    assert_eq!(plus(a, plus(b, c)), plus(plus(a, b), c));
                    assert_eq!(times(a, plus(b, c)), plus(times(a, b), times(a, c)));
                    assert_eq!(times(a, times(b, c)), times(times(a, b), c));
                }
            }
        }
    }
}

fn check(d: &[u64], q: P, p: u64) -> (usize, usize) {
    let w = d.len();
    let ext = external(&q);
    let cols = evaluation::columns(w, &ext);
    gb::read();
    let scan = scan::filter(d, &ext, p);
    let c = gb::read();
    assert_eq!(scan.points, evaluation::filter(d, &ext, p));
    assert_eq!(c, gb::read());
    let pts = &scan.points;
    structured::check_rows(pts, &q, p, w, &cols);
    if p == gb::size(p) {
        blocks::verify(pts, &q, w, p, &cols)
    }
    let expected = evaluation::eliminate(&cols, evaluation::matrix(pts, w, &cols, p), p).0;
    if scan.can_peel(w) {
        gb::read();
        let mut stages = Stages::default();
        let out = peel::solve(d, &scan, p, &cols, &mut stages);
        assert_eq!(gb::read(), [0; 3]);
        assert_eq!(out, expected);
        assert!(stages.total() > 0);
    }
    (scan.marked.len(), scan.residual.len())
}

#[test]
fn residual_columns_match_dense_elimination() {
    let d = [6, 0, 4, 2, 3, 1, 5];
    for p in [7, 11, gb::tag(16), gb::tag(27)] {
        for marks in [&d[0..1], &d[1..2], &d[0..2], &d[2..4], &d[0..3], &d[2..5]] {
            let m = marks.len();
            let marked = marks.iter().fold(con(1), |g, &a| mul(&g, &h(a, p), p));
            for axis in 0..3 {
                let mut e = [0; 3];
                e[axis] = 4 - m as u32;
                let residual = P::from([(e, 1), ([0; 3], 3)]);
                let q = scale(&mul(&marked, &residual, p), 2, p);
                let (count, _) = check(&d, q, p);
                assert!(count >= m);
            }
        }
        for family in ["binary", "ternary"] {
            check(&d, fixture(family, &d, p, 0), p);
        }
    }
}
#[test]
fn growing_zero_sum_family() {
    // Only (8^i,8^i,-2*8^i) sums to zero on the residual nodes.
    let p = 65_537;
    let mut d = vec![0, 1, 2];
    let q = d.iter().fold(var(0), |g, &a| mul(&g, &h(a, p), p));
    for i in 1..=4 {
        let x = 8u64.pow(i);
        assert!(6 * x < p);
        d.extend([x, p - 2 * x]);
        assert_eq!(check(&d, q.clone(), p), (3, i as usize));
    }
}

#[test]
fn extrema_and_cutoff() {
    let p = 101;
    let d = [0, 1, 2, 3, 4, 5];
    let m = h(0, p);
    assert_eq!(
        check(&d, mul(&mul(&m, &m, p), &mul(&m, &m, p), p), p),
        (1, 0)
    );
    assert_eq!(check(&d, target("maximal", 0, p), p), (4, 0));
    let absent = h(8, p);
    let sq = mul(&absent, &absent, p);
    assert_eq!(check(&d, mul(&sq, &sq, p), p), (0, 0));
    let mut s = scan::Scan {
        points: vec![[0; 3]; 100],
        marked: vec![1],
        residual: vec![[0; 3]; 50],
    };
    assert!(s.choose(10));
    s.residual.push([0; 3]);
    assert!(!s.choose(10));
    s.marked.clear();
    assert!(!s.can_peel(10));
}
