// Width cap of the F13 Hasse multiset grid. Every suite in this chain assumes
// the grid heads span R_w (Grid::new's assertion); this suite measures where
// that fails. The span holds for every width <= 13, where the nodes 0..w-1
// are distinct residues mod 13. At width 14 the node 13 duplicates node 0
// and at width 15 the node 14 duplicates node 1; the degenerate factors
// collapse the span. The width-14 decomposition is asserted exactly: every
// generator except G_{13,0} = v^2 * prod_{d=1..12} F_d is divisible by r,
// and the 105 generators carrying the degenerate node-13 factor, divided by
// r, are the negations of the width-13 grid (F_13 = -r exactly).
#[allow(dead_code)]
mod input {
    include!("../s4_bucket_check_20261213/main.rs");
    // The Hasse factor at node d for the ordinary, single and double
    // modification, reduced mod 13 over the monomial basis [1, u, v, r].
    pub(super) fn factor(d: i32, mode: usize) -> [i32; 4] {
        let x = m(d);
        match mode {
            0 => [m(x.pow(3)), m(-x * x), m(x), m(-1)],
            1 => [m(3 * x * x), m(-2 * x), 1, 0],
            _ => [m(3 * x), m(-1), 0, 0],
        }
    }
    pub(super) fn generators(w: usize) -> Vec<Poly> {
        grid(w)
    }
    // v^2 * prod_{d=1..12} F_d: the unique width-14 generator that escapes
    // the factor r.
    pub(super) fn escaped_form() -> Poly {
        let mut p = Poly::from([([0; 4], 1)]);
        for d in 1..=12 {
            p = product(&p, &factor_poly(d, 0));
        }
        let mut out = Poly::new();
        for (&e, &x) in &p {
            let mut f = e;
            f[1] += 2;
            out.insert(f, x);
        }
        out
    }
    pub(super) fn factor_poly(d: i32, mode: usize) -> Poly {
        let mut f = Poly::new();
        for (k, c) in factor(d, mode).into_iter().enumerate() {
            if c != 0 {
                let mut e = [0; 4];
                if k > 0 {
                    e[k - 1] = 1;
                }
                f.insert(e, c);
            }
        }
        f
    }
}
#[allow(dead_code)]
mod study {
    include!("../s4_threshold_20261213/main.rs");

    // Echelon rank of the grid generators without Grid::new's span assertion.
    fn grid_rank(w: usize) -> (usize, usize) {
        let exps: Vec<_> = (0..=w).flat_map(layer).collect();
        let ids: BTreeMap<E, usize> = exps.iter().enumerate().map(|(i, &e)| (e, i)).collect();
        let mut g = Matrix::new(count(w));
        for f in super::input::generators(w) {
            let mut v = vec![0; exps.len()];
            for (e, x) in f {
                v[ids[&e]] = x;
            }
            g.insert(v);
        }
        (g.rank, count(w) - count(w - 1))
    }
    fn divisible_by_r(f: &Poly) -> bool {
        !f.is_empty() && f.keys().all(|e| e[2] >= 1)
    }
    // Exact division of a grid generator by r: lower every r exponent by one.
    fn divide_by_r(f: &Poly) -> Poly {
        f.iter()
            .map(|(&e, &x)| {
                let mut g = e;
                g[2] -= 1;
                (g, x)
            })
            .collect()
    }
    pub(super) fn measure() {
        println!("width,n,dim,rank,deficiency");
        for w in 5..=15 {
            let (rank, dim) = grid_rank(w);
            let n = (w + 1) * (w + 2) / 2;
            if w <= 13 {
                assert_eq!(rank, dim, "spanning must hold at width {w}");
            }
            println!("{w},{n},{dim},{rank},{}", dim - rank);
        }
        // Duplicate nodes mod 13: F_13 = F_0 = -r and F_14 = F_1.
        assert_eq!(super::input::factor(13, 0), super::input::factor(0, 0));
        assert_eq!(super::input::factor(13, 0), [0, 0, 0, mod13(-1)]);
        assert_eq!(super::input::factor(14, 0), super::input::factor(1, 0));
        // Width-14 decomposition.
        let w = 14;
        let gens: Vec<Poly> = super::input::generators(w);
        assert_eq!(gens.len(), 120);
        let mut escaped = Vec::new();
        let mut carrying = Vec::new();
        let mut k = 0;
        for i in 0..=w {
            for j in i..=w {
                let f = &gens[k];
                if divisible_by_r(f) {
                    if 13 != i && 13 != j {
                        carrying.push(divide_by_r(f));
                    }
                } else {
                    escaped.push((i, j));
                }
                k += 1;
            }
        }
        // Exactly one generator escapes the factor r: the one modifying both
        // colliding nodes, G_{0,13} = G_{13,0} = v^2 * prod_{d=1..12} F_d.
        assert_eq!(escaped, vec![(0, 13)]);
        // The enumeration is (i, j >= i), so G_{0,13} sits at index 13.
        assert_eq!(gens[13], super::input::escaped_form());
        // The 105 generators carrying the degenerate node-13 factor are
        // -r times width-13 grid generators (F_13 = -r exactly), so dividing
        // by r yields their negations.
        let width13: BTreeSet<Poly> = super::input::generators(13)
            .into_iter()
            .map(|f| {
                f.iter()
                    .map(|(&e, &x)| (e, mod13(-x)))
                    .collect::<Poly>()
            })
            .collect();
        let divided: BTreeSet<Poly> = carrying.into_iter().collect();
        assert_eq!(divided.len(), 105);
        assert_eq!(divided, width13);
        // The escaped generator contributes exactly one direction mod r: the
        // measured rank is 105 + 1 = 106.
        let (rank, dim) = grid_rank(w);
        assert_eq!((rank, dim), (106, 120));
    }
}
fn main() {
    study::measure()
}
#[test]
fn widthcap() {
    study::measure()
}