// Coefficient construction and the older normal-form reference are pinned.
#[allow(dead_code)]
mod input {
    include!("../s4_bucket_check_20261213/main.rs");
    pub(super) fn line(t: i32) -> i32 {
        let y = (0..13).find(|&a| m((t - 7) * (a - 7)) == 5).unwrap();
        let a = m((7 - y).pow(2));
        assert_eq!(coeff(7, y), [a, m(-2 * a * t), m(a * t * t)]);
        let [zero, b, c] = coeff(t, t);
        assert_eq!(zero, 0);
        assert_ne!(b, 0);
        for z in 0..13 {
            assert_eq!(s4(7, y, z, t), m(a * a * (m(b * z + c)).pow(2)));
        }
        y
    }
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
    type Point = [i32; 3];
    fn dot(v: &[i32], u: &[i32]) -> i32 {
        mod13(v.iter().zip(u).map(|(x, y)| x * y).sum())
    }
    fn eval(p: Point, e: E) -> i32 {
        let mut a = 1;
        for j in 0..3 {
            for _ in 0..e[j] {
                a = a * p[j] % 13;
            }
        }
        a
    }
    fn projective() -> Vec<Point> {
        let mut pts = vec![[0, 0, 1]];
        for i in 0..13 {
            pts.push([0, 1, i]);
            for j in 0..13 {
                pts.push([1, i, j]);
            }
        }
        assert_eq!(pts.len(), 183);
        pts
    }
    fn block(g: &Grid, span: &Matrix) -> Matrix {
        let start = count(g.w - 2);
        let mut m = Matrix::new(g.n - start);
        for (i, r) in span.rows.iter().enumerate().filter(|(_, r)| !r.is_empty()) {
            let d = deg(g.exps[i]);
            for s in layer(g.w - 1 - d) {
                let mut row = vec![0; g.n - start];
                for (j, &a) in r
                    .iter()
                    .enumerate()
                    .rev()
                    .take_while(|(j, _)| deg(g.exps[*j]) == d)
                {
                    if a != 0 {
                        let e = std::array::from_fn(|k| g.exps[j][k] + s[k]);
                        row[g.ids[&e] - start] = a;
                    }
                }
                m.insert(row);
            }
        }
        m
    }
    fn dual(m: &Matrix) -> Vector {
        assert_eq!(m.rows.len(), m.rank + 1);
        let mut h = vec![0; m.rows.len()];
        for (i, r) in m.rows.iter().enumerate() {
            h[i] = if r.is_empty() { 1 } else { mod13(-dot(r, &h)) };
        }
        assert!(m.rows.iter().all(|r| dot(r, &h) == 0));
        h
    }
    fn flatten(g: &Grid, h: &Vector) -> usize {
        let mut m = Matrix::new(3);
        for e in layer(g.w - 2) {
            m.insert(
                (0..3)
                    .map(|j| {
                        let mut f = e;
                        f[j] += 1;
                        h[g.ids[&f] - count(g.w - 2)]
                    })
                    .collect(),
            );
        }
        m.rank
    }
    fn controls(w: usize, plus: bool) -> Vec<Point> {
        let mut pts = BTreeSet::new();
        for x in 0..w as i32 {
            for y in x..w as i32 {
                for z in y..w as i32 {
                    let p = [
                        mod13(x + y + z),
                        mod13(x * y + x * z + y * z),
                        mod13(x * y * z),
                    ];
                    if mod13(p[2].pow(4) + if plus { p[0] } else { 0 }) == 0 {
                        pts.insert(p);
                    }
                }
            }
        }
        pts.into_iter().collect()
    }
    fn case(g: &Grid, line: &str) {
        let w = g.w;
        let fields: Vec<_> = line.split(',').collect();
        let t = fields[1];
        let (q, pts) = if let Ok(a) = t.parse::<i32>() {
            (super::input::quartic(a), solutions(w, a))
        } else {
            let mut f = Poly::from([([0, 0, 4, 0], 1)]);
            if t == "r4+u" {
                f.insert([1, 0, 0, 0], 1);
            }
            (f, controls(w, t == "r4+u"))
        };
        let goal = endpoint(&pts, w);
        let mut span = Matrix::new(g.n);
        let mut rem = BTreeMap::<E, Vector>::new();
        let mut cost = Cost::default();
        let mut h = vec![];
        let mut dirs = vec![];
        let mut flat = 0;
        let mut profiles = vec![];
        let mut chosen = String::from("-");
        let mut one = 0;
        let mut attempts = 0;
        let mut search = 0;
        let mut full = 0;
        let mut base = 0;
        let mut check = 0;
        let mut saved: Option<Matrix> = None;
        for k in 0..w {
            for e in layer(k) {
                let v = if k == 0 {
                    g.encode(&q)[..g.n].to_vec()
                } else {
                    let j = e.iter().position(|&a| a != 0).unwrap();
                    let mut f = e;
                    f[j] -= 1;
                    g.step(&rem[&f], j, &mut cost)
                };
                if k == w - 3 && !h.is_empty() && one == 0 {
                    attempts += 1;
                    if dot(&v[count(w - 2)..], &h) != 0 {
                        chosen = list(&e[..3]);
                        let mut augmented = saved.take().unwrap();
                        augmented.insert(v.clone());
                        let (p, c) = g.profile(&augmented);
                        one = p.len() - 1;
                        assert!(one < w);
                        search = cost.mul - check + attempts * h.len() + augmented.cost.mul + c.mul;
                    }
                }
                span.insert(v.clone());
                rem.insert(e, v);
            }
            if k < w - 4 {
                continue;
            }
            let (p, c) = g.profile(&span);
            if k == w - 4 {
                assert_eq!(list(&p), *fields.last().unwrap());
                let m = block(g, &span);
                let gap = m.rows.len() - m.rank;
                assert_eq!(gap, p.get(w - 1).copied().unwrap_or(0));
                for a in projective() {
                    let v: Vec<_> = layer(w - 1).into_iter().map(|e| eval(a, e)).collect();
                    if m.rows.iter().all(|r| dot(r, &v) == 0) {
                        dirs.push(a);
                    }
                }
                // Exploratory follow-up after reading the direction table.
                if let Ok(z) = t.parse::<i32>() {
                    if z != 7 {
                        let y = super::input::line(z);
                        let expected = if y < w as i32 {
                            vec![[1, mod13(7 + y), mod13(7 * y)]]
                        } else {
                            vec![]
                        };
                        assert_eq!(dirs, expected);
                    }
                }
                if gap == 1 {
                    saved = Some(Matrix {
                        rows: span.rows.clone(),
                        rank: span.rank,
                        cost: Cost::default(),
                    });
                    h = dual(&m);
                    flat = flatten(g, &h);
                    assert_eq!(flat == 1, !dirs.is_empty());
                    assert!(dirs.len() <= 1);
                }
                check = cost.mul;
                base = cost.mul + span.cost.mul;
            }
            if k == w - 3 {
                full = cost.mul + span.cost.mul + c.mul - base;
            }
            profiles.push(p);
        }
        assert_eq!(span.rank + pts.len(), g.n);
        assert_eq!(profiles.last().unwrap(), &goal);
        let reg: Vec<_> = profiles.iter().map(|p| p.len() - 1).collect();
        let gaps: Vec<_> = profiles
            .iter()
            .map(|p| p.get(w - 1).copied().unwrap_or(0))
            .collect();
        assert!(reg.windows(2).all(|a| a[1] <= a[0]));
        let a = dirs
            .iter()
            .map(|a| format!("{}:{}:{}", a[0], a[1], a[2]))
            .collect::<Vec<_>>()
            .join("|");
        println!(
            "{w},{t},{},{},{flat},{},{a},{},{chosen},{attempts},{one},{search},{full}",
            list(&gaps),
            list(&reg),
            dirs.len(),
            pts.len()
        );
    }
    pub(super) fn panel() {
        println!("width,t,gaps,regs,flat,points,directions,survivors,extra,trials,one_reg,one_mul,next_mul");
        for w in 9..=13 {
            let g = Grid::new(w, &super::input::generators(w));
            for line in include_str!("../s4_collision_20261213/results.csv")
                .lines()
                .filter(|s| s.starts_with(&format!("{w},")))
            {
                case(&g, line);
            }
        }
    }
}
#[test]
fn directions() {
    study::panel()
}
