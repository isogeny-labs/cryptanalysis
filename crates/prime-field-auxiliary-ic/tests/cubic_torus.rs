use prime_field_auxiliary_ic::{
    verify_multi_certificate, Config, CubicTorusBase, Curve, Error, FactorBase, MultiSolveOutcome,
    PairIndex, PreparedSolver,
};
use std::collections::{BTreeMap, BTreeSet};

fn pow(mut base: u64, mut exp: u32, modulus: u64) -> u64 {
    let mut value = 1;
    while exp != 0 {
        if exp & 1 != 0 {
            value = value * base % modulus;
        }
        base = base * base % modulus;
        exp >>= 1;
    }
    value
}

#[test]
fn cubic_orbits_lift_the_complete_trace_set_and_partition_the_rows() {
    let p = 8191;
    let curve = Curve::<13>::new(p - 3, 3).unwrap();
    for order in [3, 6, 21, 42, 90] {
        let expected: BTreeSet<_> = (1..p)
            .filter(|&z| pow(z, order, p) == 1)
            .map(|z| (z + pow(z, order - 1, p)) % p)
            .collect();
        assert_eq!(expected.len(), (order / 2 + 1) as usize);
        let direct =
            FactorBase::without_maps(curve, &expected.into_iter().collect::<Vec<_>>()).unwrap();
        let lifted = CubicTorusBase::build(curve, order, true).unwrap();
        let unseeded = CubicTorusBase::build(curve, order, false).unwrap();
        assert_eq!(direct.representatives(), lifted.base.representatives());
        assert_eq!(
            unseeded.base.representatives(),
            lifted.base.representatives()
        );
        assert!(unseeded.seed_rows.is_empty());
        let mut columns = BTreeSet::new();
        for row in lifted.seed_rows {
            assert_eq!((row.a, row.b), (0, 0));
            assert!(lifted.base.check_multi_relation(None, row.decomposition));
            let orbit: BTreeSet<_> = row
                .decomposition
                .summands()
                .iter()
                .map(|term| term.index)
                .collect();
            for index in orbit {
                assert!(columns.insert(index));
            }
        }
        assert_eq!(columns.len(), direct.representatives().len());
    }
    assert!(CubicTorusBase::build(curve, 7, true).is_err());
    assert!(CubicTorusBase::build(curve, 12, true).is_err());
    let wrong = Curve::<13>::new(2, 3).unwrap();
    assert!(CubicTorusBase::build(wrong, 42, true).is_err());
}

#[test]
fn cubic_rows_contain_the_complete_horizontal_intersection() {
    const P: u64 = 127;
    let squares: BTreeSet<_> = (0..P).map(|y| y * y % P).collect();
    let value = |x: u64| (x * x * x + (P - 3) * x) % P;
    let mut fibers = BTreeMap::new();
    for x in 0..P {
        let roots = fibers.entry(value(x)).or_insert_with(Vec::new);
        roots.push(x);
        // A zero derivative means that the intersection counts twice.
        if x * x % P == 1 {
            roots.push(x);
        }
    }
    // Every supported split order over F127, including the odd orders
    // for which negation need not preserve the trace set.
    for order in [3, 6, 9, 18, 21, 42, 63, 126] {
        let mut levels = BTreeSet::new();
        for z in (1..P).filter(|&z| pow(z, order, P) == 1) {
            let cube = pow(z, 3, P);
            levels.insert((cube + pow(cube, (P - 2) as u32, P)) % P);
        }
        let expected_count = (0..P).filter(|&x| levels.contains(&value(x))).count();
        assert_eq!(expected_count, (order / 2 + 1) as usize);

        for b in (0..P).filter(|&b| b != 2 && b != P - 2) {
            let curve = Curve::<7>::new(P - 3, b).unwrap();
            let lifted: BTreeSet<_> = levels
                .iter()
                .copied()
                .filter(|level| squares.contains(&((level + b) % P)))
                .collect();
            let base = match CubicTorusBase::build(curve, order, true) {
                Ok(base) => base,
                Err(Error::Invalid("factor base contains no rational target points"))
                    if lifted.is_empty() =>
                {
                    continue
                }
                Err(error) => panic!("order={order}, b={b}: {error:?}"),
            };
            let mut seen = BTreeSet::new();
            for row in base.seed_rows {
                let mut actual: Vec<_> = row
                    .decomposition
                    .summands()
                    .iter()
                    .map(|term| {
                        assert!(!term.negative);
                        base.base.representatives()[term.index].x()
                    })
                    .collect();
                actual.sort_unstable();
                let level = value(actual[0]);
                assert!(seen.insert(level));
                assert_eq!(
                    actual, fibers[&level],
                    "order={order}, b={b}, level={level}"
                );
            }
            assert_eq!(seen, lifted, "order={order}, b={b}");
        }
    }
}

#[test]
fn horizontal_lifts_and_twists_cover_every_smooth_shift() {
    const P: u64 = 127;
    // Order six has two tangent fibers. Order eighteen also has ordinary
    // triples, including smooth shifts with zero right-hand side.
    for order in [6, 18] {
        let traces: BTreeSet<_> = (1..P)
            .filter(|&z| pow(z, order, P) == 1)
            .map(|z| (z + pow(z, order - 1, P)) % P)
            .collect();
        let mut widths = [0; 5];
        let mut with_anchor = 0;
        let mut shared_zeros = 0;
        for b in 0..P {
            if b == 2 || b == P - 2 {
                assert!(Curve::<7>::new(P - 3, b).is_err());
                continue;
            }
            let curve = Curve::<7>::new(P - 3, b).unwrap();
            let twist = curve.quadratic_twist(P - 1).unwrap();
            assert_eq!(twist.coefficients(), (P - 3, (P - b) % P));
            let lifts = |model: Curve<7>| {
                let expected: Vec<_> = traces
                    .iter()
                    .filter_map(|&x| (0..=P / 2).find_map(|y| model.point(x, y).ok()))
                    .collect();
                match CubicTorusBase::build(model, order, true) {
                    Ok(base) => {
                        let levels: BTreeSet<_> = expected.iter().map(|point| point.y()).collect();
                        assert_eq!(base.seed_rows.len(), levels.len());
                        assert_eq!(
                            base.base.representatives(),
                            expected,
                            "order={order}, b={b}"
                        );
                        assert!(base
                            .seed_rows
                            .iter()
                            .all(|row| base.base.check_multi_relation(None, row.decomposition)));
                    }
                    Err(Error::Invalid("factor base contains no rational target points")) => {
                        assert!(expected.is_empty(), "order={order}, b={b}");
                    }
                    Err(error) => panic!("order={order}, b={b}: {error:?}"),
                }
                expected
            };
            let original = lifts(curve);
            let opposite = lifts(twist);
            let zeros = original.iter().filter(|point| point.y() == 0).count();
            assert_eq!(original.len() + opposite.len(), traces.len() + zeros);
            shared_zeros += zeros;
            if order == 6 {
                // Independent geometric check of same_horizontal_support.
                // For a horizontal tangent at P, its third intersection
                // -2P has the same ordinate and a distinct abscissa.
                let mut tangent_support = BTreeSet::new();
                for point in (0..P).filter_map(|x| curve.lift_x(x).unwrap()) {
                    let Some(double) = curve.add(Some(point), Some(point)).unwrap() else {
                        continue;
                    };
                    let third = curve.negate(double).unwrap();
                    if point.y() == third.y() && point.x() != third.x() {
                        tangent_support.extend([point.x(), third.x()]);
                    }
                }
                let columns: BTreeSet<_> = original.iter().map(|point| point.x()).collect();
                assert_eq!(tangent_support, columns, "b={b}");
                if columns.contains(&1) {
                    with_anchor += 1;
                }
                widths[original.len()] += 1;
            }
        }
        if order == 6 {
            // ShiftCount.lean gives (127-3)/4 full bases. Negation exchanges
            // full and empty bases. The remaining shifts lift just one pair.
            assert_eq!(widths, [31, 0, 63, 0, 31]);
            assert_eq!(with_anchor, 63);
            assert_eq!(shared_zeros, 0);
        } else {
            assert_eq!(shared_zeros, 6);
        }
    }
}

#[test]
fn cubic_seeded_and_unseeded_recovery_replay_the_same_log() {
    let curve = Curve::<13>::new(8188, 3).unwrap();
    let generator = curve.point(1, 1).unwrap();
    let order = 8221;
    let target = curve.mul(Some(generator), 781).unwrap().unwrap();
    let cubic = CubicTorusBase::build(curve, 42, true).unwrap();
    let index = PairIndex::new(&cubic.base, 1024, 64).unwrap();
    let solver = PreparedSolver::new(&cubic.base, order, generator).unwrap();
    let config = Config {
        seed: 283,
        max_queries: 16_000,
        walk_lanes: 8,
        ..Config::default()
    };
    for rows in [&cubic.seed_rows[..], &[]] {
        let (outcome, _) = solver
            .solve_multi_indexed_seeded(3, target, &config, &index, rows)
            .unwrap();
        let MultiSolveOutcome::Solved { certificate, .. } = outcome else {
            panic!("cubic torus control exhausted: {outcome:?}");
        };
        assert_eq!(certificate.scalar, 781);
        assert_eq!(&certificate.relations[..rows.len()], rows);
        verify_multi_certificate(&cubic.base, &certificate).unwrap();
    }
}

#[test]
fn batched_residual_plans_return_the_same_first_witness_on_every_toy_point() {
    use prime_field_auxiliary_ic::ThreeResiduals;

    let p = 127;
    for b in [0, 3, 38] {
        let curve = Curve::<7>::new(p - 3, b).unwrap();
        let torus = CubicTorusBase::build(curve, 42, true).unwrap();
        let ordinary = PairIndex::new(&torus.base, 2048, 3).unwrap();
        let paired = PairIndex::new(&torus.base, 2048, 3)
            .unwrap()
            .with_three_residuals(ThreeResiduals::PairedX)
            .unwrap();
        let cubic = PairIndex::new(&torus.base, 2048, 3)
            .unwrap()
            .with_three_residuals(ThreeResiduals::Cubic(&torus.seed_rows))
            .unwrap();
        let mut ordinary_work = ordinary.workspace();
        let mut paired_work = paired.workspace();
        let mut cubic_work = cubic.workspace();
        let mut hits = 0;
        for x in 0..p {
            if let Some(point) = curve.lift_x(x).unwrap() {
                for target in [point, curve.negate(point).unwrap()] {
                    let expected = ordinary.decompose(3, target, &mut ordinary_work).unwrap();
                    assert_eq!(
                        paired.decompose(3, target, &mut paired_work).unwrap(),
                        expected
                    );
                    assert_eq!(
                        cubic.decompose(3, target, &mut cubic_work).unwrap(),
                        expected
                    );
                    hits += usize::from(expected.is_some());
                }
            }
        }
        assert!(hits > 0);
        let mut bad = torus.seed_rows.clone();
        bad.push(bad[0]);
        assert!(PairIndex::new(&torus.base, 2048, 64)
            .unwrap()
            .with_three_residuals(ThreeResiduals::Cubic(&bad))
            .is_err());
        bad.truncate(1);
        assert!(PairIndex::new(&torus.base, 2048, 64)
            .unwrap()
            .with_three_residuals(ThreeResiduals::Cubic(&bad))
            .is_err());
    }
}
