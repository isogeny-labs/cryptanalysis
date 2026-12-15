//! Rebuild the entire rational table from the mixed basis. Only the older
//! divisor primitive and second pullback are used for construction.
use super::divisor_a::{cantor, gamma, neg, pull1, pull2, push, scalar, Div};
use super::elliptic_a::{add_base as plus, mul_base as times, points, EP};
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[test]
fn cm19_mixed_product() {
    let data: Value = serde_json::from_str(include_str!(
        "../../../research/cm19_complement_20261215/qualification/cli.stdout"
    ))
    .unwrap();
    assert_eq!(
        data["columns"],
        json!(["P", "Q", "u", "v", "p1", "p2", "H3", "K", "roots"])
    );
    let mut archived = BTreeMap::new();
    for row in data["classes"].as_array().unwrap() {
        let div = Div {
            u: serde_json::from_value(row[2].clone()).unwrap(),
            v: serde_json::from_value(row[3].clone()).unwrap(),
        };
        assert!(archived.insert(div, row).is_none());
    }
    let all = points();
    assert_eq!(all.len(), 11);
    let mut tab = BTreeMap::new();
    let mut swapped = 0;
    for &p in &all {
        for &q in &all {
            let a = cantor(&gamma(p), &pull2(q));
            let row = archived.remove(&a).expect("unique archived class");
            let r = plus(times(p, 9), times(q, 2));
            let h = plus(times(p, 3), times(q, 3));
            assert_eq!(
                &row.as_array().unwrap()[4..8],
                &[json!(p), json!(r), json!(h), json!(q)]
            );
            let input: EP = serde_json::from_value(row[0].clone()).unwrap();
            let other: EP = serde_json::from_value(row[1].clone()).unwrap();
            assert_eq!((p, q), (plus(input, times(other, 8)), times(other, 3)));
            let packet = push(&a);
            assert_eq!(packet.pair, (p, r));
            assert_eq!(packet.kind, row[8].as_str().unwrap());
            assert!(packet.roots.iter().all(|x| packet.field.pow(*x, 49) == *x));
            assert_eq!(cantor(&pull1(p), &pull2(r)), scalar(&a, 2));
            if p != q {
                assert_ne!(cantor(&gamma(q), &pull2(p)), a);
                swapped += 1;
            }
            assert!(tab.insert((p, q), a).is_none());
        }
    }
    assert!(archived.is_empty());
    assert_eq!((tab.len(), swapped), (121, 110));
    let mut additions = 0;
    for (&(p, q), a) in &tab {
        assert_eq!(neg(a), tab[&(times(p, 10), times(q, 10))]);
        for (&(r, s), b) in &tab {
            assert_eq!(cantor(a, b), tab[&(plus(p, r), plus(q, s))]);
            additions += 1;
        }
    }
    assert_eq!(additions, 14641);
    println!(
        "{} classes, {swapped} swap rejections, {additions} ordered additions",
        tab.len()
    );
}

#[test]
fn cm19_iterated_chain() {
    use std::collections::BTreeSet;
    let data: Value = serde_json::from_str(include_str!(
        "../../../research/cm19_complement_20261215/qualification/cli.stdout"
    ))
    .unwrap();
    assert_eq!(
        data["columns"],
        json!(["P", "Q", "u", "v", "p1", "p2", "H3", "K", "roots"])
    );
    let mut step = BTreeMap::new();
    for row in data["classes"].as_array().unwrap() {
        let get = |i: usize| -> EP { serde_json::from_value(row[i].clone()).unwrap() };
        assert!(step.insert((get(0), get(1)), (get(4), get(7))).is_none());
    }
    assert_eq!(step.len(), 121);
    assert_eq!(step.values().collect::<BTreeSet<_>>().len(), 121);
    let mut periods = [0; 5];
    let mut losses = [0; 5];
    let mut affected = BTreeSet::new();
    let mut checks = 0;
    let scale = |(x, y), n| (times(x, n), times(y, n));
    for (&start, &image) in &step {
        for n in 0..11 {
            assert_eq!(step[&scale(start, n)], scale(image, n));
            checks += 1;
        }
        let (p, q) = start;
        let invariant = plus(times(p, 2), times(q, 3));
        let mut state = start;
        let mut period = None;
        let mut a = 0;
        for (index, nloss) in losses.iter_mut().enumerate() {
            state = step[&state];
            a = 1 + 3 * a;
            let expected = (
                plus(p, times(q, (11 - 3 * a % 11) % 11)),
                times(q, 3usize.pow(index as u32 + 1)),
            );
            assert_eq!(state, expected);
            assert_eq!(plus(times(state.0, 2), times(state.1, 3)), invariant);
            if start != (None, None) && state.0.is_none() {
                assert!(state.1.is_some());
                affected.insert(start);
                *nloss += 1;
            }
            if state == start && period.is_none() {
                period = Some(index);
            }
        }
        assert_eq!(state, start);
        periods[period.unwrap()] += 1;
    }
    assert_eq!(periods, [11, 0, 0, 0, 110]);
    assert_eq!(checks, 1331);
    println!(
        "{}",
        json!({"periods":periods,"lost_first":losses,"distinct_affected":affected.len(),"scalar_checks":checks})
    );
}

#[test]
fn cm19_kernel_fields() {
    let data = serde_json::from_str(include_str!(
        "../../../research/cm19_complement_20261215/qualification/cli.stdout"
    ))
    .unwrap();
    let points = super::parse_points(&data);
    let sigma = super::permutation(&points);
    let mut first = Vec::new();
    for level in 1..=4u32 {
        let modulus = 3i32.pow(level);
        let mut fixed = vec![0u32; 108];
        for x in 0..modulus {
            for y in 0..modulus {
                let (mut a, mut b) = (x, y);
                for count in &mut fixed {
                    // Matrix columns (0,1) and (-7,-3) in a cyclic basis.
                    (a, b) = (
                        (-7 * b).rem_euclid(modulus),
                        (a - 3 * b).rem_euclid(modulus),
                    );
                    *count += u32::from((a, b) == (x, y));
                }
            }
        }
        let mut images: Vec<_> = (0..points.len()).collect();
        for (index, &observed) in fixed.iter().enumerate() {
            let e = index + 1;
            let expected = if e % 4 == 0 {
                let mut unit = e / 4;
                let mut height = 1;
                while unit % 3 == 0 {
                    unit /= 3;
                    height += 1;
                }
                9u32.pow(level.min(height))
            } else {
                1
            };
            assert_eq!(observed, expected, "level {level} extension {e}");
            if level == 1 {
                for v in &mut images {
                    *v = sigma[*v];
                }
                assert_eq!(
                    images.iter().enumerate().filter(|&(i, j)| i == *j).count(),
                    observed as usize
                );
                if e == 1 {
                    assert_ne!(observed as usize, points.len());
                }
            }
        }
        let full = fixed.iter().position(|&v| v == 9u32.pow(level)).unwrap() + 1;
        first.push(full);
        println!(
            "{}",
            json!({"level":level,"first_full":full,"degree_1_to_108":fixed})
        );
    }
    assert_eq!(first, [4, 12, 36, 108]);
}
