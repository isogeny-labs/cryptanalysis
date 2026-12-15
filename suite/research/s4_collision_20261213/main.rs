// Coefficient construction and the older normal-form reference are pinned.
#[allow(dead_code)]
mod input {
    include!("../s4_bucket_check_20261213/main.rs");
    pub(super) fn generators(w: usize) -> Vec<Poly> {
        grid(w)
    }
    pub(super) fn quartic(t: i32) -> Poly {
        Transform::new(&[0, 1, 2, 3, 4]).convert(|[i, j, k]| s4(i as i32, j as i32, k as i32, t))
    }
}
#[allow(dead_code)]
mod study {
    include!("../s4_threshold_20261213/main.rs");

    fn sum(a: Cost, b: Cost) -> Cost {
        Cost {
            mul: a.mul + b.mul,
            sub: a.sub + b.sub,
            inv: a.inv + b.inv,
        }
    }
    fn translate(f: &Poly, e: E) -> Poly {
        f.iter()
            .map(|(&a, &x)| (std::array::from_fn(|i| a[i] + e[i]), x))
            .collect()
    }
    fn reduce_grid(g: &Grid, mut v: Vector, cost: &mut Cost) -> Vector {
        for i in (g.n..v.len()).rev() {
            if v[i] != 0 {
                subtract(&mut v, &g.grid.rows[i], i, cost);
            }
        }
        v.truncate(g.n);
        v
    }
    // Thin reduction uses a separate matrix stored only in degrees w-1 and w.
    // Below start, all coefficients may be discarded before elimination.
    fn thin_grid(g: &Grid, raw: &[Poly]) -> Matrix {
        let start = count(g.w - 2);
        let mut b = Matrix::new(g.exps.len() - start);
        for f in raw {
            let mut row = vec![0; b.rows.len()];
            for (e, &x) in f {
                if g.ids[e] >= start {
                    row[g.ids[e] - start] = x;
                }
            }
            b.insert(row);
        }
        b
    }
    fn thin(g: &Grid, b: &Matrix, q: &Poly, cost: &mut Cost) -> usize {
        let w = g.w;
        let start = count(w - 2);
        let size = g.n - start;
        let mut block = Matrix::new(size);
        let q4: Poly = q
            .iter()
            .filter(|(e, _)| deg(**e) == 4)
            .map(|(&e, &x)| (e, x))
            .collect();
        for e in layer(w - 5) {
            let mut v = vec![0; size];
            for (a, x) in translate(&q4, e) {
                v[g.ids[&a] - start] = x;
            }
            block.insert(v);
        }
        let base = block.rank;
        assert_eq!(size - base, 4 * w - 6);
        for e in layer(w - 4) {
            let mut v = vec![0; b.rows.len()];
            for (a, x) in translate(q, e) {
                if g.ids[&a] >= start {
                    v[g.ids[&a] - start] = x;
                }
            }
            for i in (size..v.len()).rev() {
                if v[i] != 0 {
                    subtract(&mut v, &b.rows[i], i, cost);
                }
            }
            v.truncate(size);
            block.insert(v);
        }
        *cost = sum(*cost, block.cost);
        block.rank - base
    }

    // Monic polynomial division in r. All products cancel in descending r order.
    fn reduce_q(g: &Grid, q: &Poly, v: &mut Vector, cost: &mut Cost) {
        assert_eq!(q.get(&[0, 0, 4, 0]), Some(&1));
        for k in (4..g.w).rev() {
            for i in 0..g.n {
                let mut e = g.exps[i];
                if e[2] != k || v[i] == 0 {
                    continue;
                }
                let factor = v[i];
                e[2] -= 4;
                for (&a, &x) in q {
                    let f = std::array::from_fn(|j| e[j] + a[j]);
                    let j = g.ids[&f];
                    v[j] = mod13(v[j] - factor * x);
                    cost.mul += 1;
                    cost.sub += 1;
                }
            }
        }
    }

    fn case(g: &Grid, b: &Matrix, q: Poly, name: &str) {
        let w = g.w;
        let mut fast = b.cost;
        let rank = thin(g, b, &q, &mut fast);
        let mut exact = g.grid.cost;
        let mut lifted = Matrix::new(g.n);
        for e in layer(w - 4) {
            let mut v = reduce_grid(g, g.encode(&translate(&q, e)), &mut exact);
            reduce_q(g, &q, &mut v, &mut exact);
            lifted.insert(v);
        }
        let boundary = count(w - 2);
        let high = lifted.rows[boundary..]
            .iter()
            .filter(|r| !r.is_empty())
            .count();
        assert_eq!(high, rank);
        let lower = lifted.rank - high;
        let mut v = g.encode(&q);
        v.truncate(g.n);
        lifted.insert(v);
        let (profile, finish) = g.profile(&lifted);
        exact = sum(sum(exact, lifted.cost), finish);

        // Full reference. Shift each previous normal form by one variable.
        // No division by Q. Include every multiplier of smaller degree.
        let mut reference = g.grid.cost;
        let mut span = Matrix::new(g.n);
        let mut prev = BTreeMap::<E, Vector>::new();
        for k in 0..=w - 4 {
            for e in layer(k) {
                let v = if k == 0 {
                    g.encode(&q)[..g.n].to_vec()
                } else {
                    let j = e.iter().rposition(|&x| x > 0).unwrap();
                    let mut a = e;
                    a[j] -= 1;
                    g.step(&prev[&a], j, &mut reference)
                };
                span.insert(v.clone());
                prev.insert(e, v);
            }
        }
        let (truth, last) = g.profile(&span);
        reference = sum(sum(reference, span.cost), last);
        assert_eq!(truth, profile, "{w} {name}");
        assert_eq!(span.rank, count(w - 5) + high + lower);
        let target = 4 * w - 6;
        let gap = profile.get(w - 1).copied().unwrap_or(0);
        assert!(gap <= target - rank);
        if lower == 0 {
            assert_eq!(gap, target - rank);
        }
        if w == 9 && (name == "0" || name == "3") {
            let prev = include_str!("../s4_threshold_20261213/results.csv")
                .lines()
                .find(|s| s.starts_with(&format!("9,{name},5,")))
                .unwrap();
            assert_eq!(list(&profile), prev.split(',').next_back().unwrap());
        }
        println!(
            "{w},{name},{},{target},{rank},{lower},{},{gap},{},{},{},{},{}",
            layer(w - 4).len(),
            target - rank,
            profile.len() - 1,
            fast.csv(),
            exact.csv(),
            reference.csv(),
            list(&profile)
        );
    }

    pub(super) fn panel() {
        println!("width,t,domain,target,rank,lower,thin_gap,exact_gap,regularity,thin_mul,thin_sub,thin_inv,lift_mul,lift_sub,lift_inv,full_mul,full_sub,full_inv,deficits");
        for w in 9..=13 {
            let raw = super::input::generators(w);
            let g = Grid::new(w, &raw);
            let thin = thin_grid(&g, &raw);
            for t in 0..13 {
                case(&g, &thin, super::input::quartic(t), &t.to_string());
            }
            let mut q = Poly::from([([0, 0, 4, 0], 1)]);
            case(&g, &thin, q.clone(), "r4");
            q.insert([1, 0, 0, 0], 1);
            case(&g, &thin, q, "r4+u");
        }
    }
}
fn main() {
    study::panel()
}
#[test]
fn collision_profiles() {
    study::panel()
}
