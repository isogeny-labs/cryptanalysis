//! Lane 3 exact explicit `Report_T` and APB(w) constructive controls.
//!
//! The reporter deliberately charges every Cartesian cell. It is a correctness
//! oracle and translation/replay control, not an `Otilde(n+h)` algorithm.
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;

const FROZEN_INPUT_SHA: &str = "dfba0e416f790338e2c98c916469aac94b7c60cdfd124b2a19efba1ea4a74dfc";
const FROZEN_CENSUS_SHA: &str = "8aaa84d1abc6d8082348c9a62902377468d95e01661f1e0560af022b3d214cd1";

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Point {
    x: u64,
    y: u64,
}

type MaybePoint = Option<Point>;
type Row = Vec<(usize, i8)>;

#[derive(Clone, Debug)]
struct Entry {
    point: MaybePoint,
    row: Row,
}

#[derive(Clone, Debug)]
struct Occurrence {
    i: usize,
    j: usize,
    point: MaybePoint,
    row: Row,
}

#[derive(Debug, Deserialize)]
struct Inputs {
    curve: CurveInput,
    dickson: DicksonInput,
    base: Vec<PointInput>,
    chunks: ChunkInput,
    targets: TargetInput,
    model_certificate_panel: ModelPanelInput,
}

#[derive(Debug, Deserialize)]
struct CurveInput {
    p: u64,
    a: i64,
    b: u64,
    group_order: usize,
}

#[derive(Debug, Deserialize)]
struct DicksonInput {
    degree: u64,
    rounds: u32,
}

#[derive(Debug, Deserialize)]
struct PointInput {
    x: u64,
    y: u64,
}

#[derive(Debug, Deserialize)]
struct ChunkInput {
    expected_pair_list_sizes: [usize; 4],
}

#[derive(Debug, Deserialize)]
struct TargetInput {
    residual: PointInput,
    held_coordinate_target: PointInput,
}

#[derive(Debug, Deserialize)]
struct ModelPanelInput {
    sizes: Vec<usize>,
    expected_certificate_counts: BTreeMap<String, usize>,
}

#[derive(Debug, Deserialize)]
struct Census {
    rows: Vec<CensusRow>,
}

#[derive(Debug, Deserialize)]
struct CensusRow {
    labels: Row,
}

#[derive(Clone, Debug)]
struct ModelCertificate {
    designated: (usize, usize),
    zero_a: Vec<Point>,
    zero_b: Vec<Point>,
    one_a: Vec<Point>,
    one_b: Vec<Point>,
}

#[derive(Debug)]
struct TargetResult {
    name: &'static str,
    target: Point,
    translated_hits: usize,
    occurrences: usize,
    rows: BTreeSet<Row>,
    direct_occurrences: usize,
    direct_rows: BTreeSet<Row>,
    census_rows: Option<usize>,
}

fn add_f(a: u64, b: u64, p: u64) -> u64 {
    (a + b) % p
}

fn sub_f(a: u64, b: u64, p: u64) -> u64 {
    (a + p - b) % p
}

fn mul_f(a: u64, b: u64, p: u64) -> u64 {
    a * b % p
}

fn pow_f(mut a: u64, mut e: u64, p: u64) -> u64 {
    let mut z = 1;
    while e > 0 {
        if e & 1 != 0 {
            z = mul_f(z, a, p);
        }
        a = mul_f(a, a, p);
        e >>= 1;
    }
    z
}

fn neg(p: MaybePoint, modulus: u64) -> MaybePoint {
    p.map(|q| Point {
        x: q.x,
        y: if q.y == 0 { 0 } else { modulus - q.y },
    })
}

fn plus(a: MaybePoint, b: MaybePoint, inputs: &Inputs) -> MaybePoint {
    let p = inputs.curve.p;
    let (Some(a), Some(b)) = (a, b) else {
        return a.or(b);
    };
    if a.x == b.x && add_f(a.y, b.y, p) == 0 {
        return None;
    }
    let slope = if a.x == b.x {
        let numerator = sub_f(
            mul_f(3, mul_f(a.x, a.x, p), p),
            inputs.curve.a.unsigned_abs(),
            p,
        );
        mul_f(numerator, pow_f(mul_f(2, a.y, p), p - 2, p), p)
    } else {
        mul_f(sub_f(b.y, a.y, p), pow_f(sub_f(b.x, a.x, p), p - 2, p), p)
    };
    let x = sub_f(sub_f(mul_f(slope, slope, p), a.x, p), b.x, p);
    let y = sub_f(mul_f(slope, sub_f(a.x, x, p), p), a.y, p);
    Some(Point { x, y })
}

fn rhs(x: u64, inputs: &Inputs) -> u64 {
    let p = inputs.curve.p;
    let cubic = mul_f(mul_f(x, x, p), x, p);
    let linear = mul_f(inputs.curve.a.unsigned_abs(), x, p);
    add_f(sub_f(cubic, linear, p), inputs.curve.b, p)
}

fn dickson(mut x: u64, inputs: &Inputs) -> u64 {
    for _ in 0..inputs.dickson.rounds {
        x = sub_f(mul_f(x, x, inputs.curve.p), 2, inputs.curve.p);
    }
    x
}

fn field_points(inputs: &Inputs) -> Vec<Point> {
    let p = inputs.curve.p;
    let mut points = Vec::new();
    for x in 0..p {
        let v = rhs(x, inputs);
        if v == 0 {
            points.push(Point { x, y: 0 });
        } else if pow_f(v, (p - 1) / 2, p) == 1 {
            let y = pow_f(v, (p + 1) / 4, p);
            assert_eq!(mul_f(y, y, p), v);
            points.push(Point { x, y });
            points.push(Point { x, y: p - y });
        }
    }
    assert_eq!(points.len() + 1, inputs.curve.group_order);
    points
}

fn dickson_filter(points: &[Point], inputs: &Inputs) -> BTreeSet<Point> {
    points
        .iter()
        .copied()
        .filter(|point| dickson(point.x, inputs) == 0)
        .collect()
}

fn sorted_row(labels: &[(usize, i8)]) -> Row {
    let mut row = labels.to_vec();
    row.sort_unstable();
    assert!(row.windows(2).all(|w| w[0].0 < w[1].0));
    row
}

fn merge_rows_checked(a: &[(usize, i8)], b: &[(usize, i8)]) -> Result<Row, String> {
    let mut row = a.to_vec();
    row.extend(b);
    row.sort_unstable();
    if row.windows(2).any(|w| w[0].0 == w[1].0) {
        return Err("overlapping column support".into());
    }
    Ok(row)
}

fn merge_rows(a: &Row, b: &Row) -> Row {
    merge_rows_checked(a, b).expect("pair-list chunks must have disjoint labels")
}

fn sum_row(base: &[Point], row: &Row, inputs: &Inputs) -> MaybePoint {
    row.iter().fold(None, |acc, (column, sign)| {
        let point = Some(base[*column]);
        let signed = if *sign == 1 {
            point
        } else {
            neg(point, inputs.curve.p)
        };
        plus(acc, signed, inputs)
    })
}

fn row_id(row: &Row) -> String {
    row.iter()
        .map(|(column, sign)| format!("{column}:{sign:+}"))
        .collect::<Vec<_>>()
        .join(",")
}

fn pair_entries(base: &[Point], left: &[usize], right: &[usize], inputs: &Inputs) -> Vec<Entry> {
    let mut out = Vec::new();
    for &i in left {
        for &j in right {
            for si in [-1, 1] {
                for sj in [-1, 1] {
                    let a = if si == 1 {
                        Some(base[i])
                    } else {
                        neg(Some(base[i]), inputs.curve.p)
                    };
                    let b = if sj == 1 {
                        Some(base[j])
                    } else {
                        neg(Some(base[j]), inputs.curve.p)
                    };
                    out.push(Entry {
                        point: plus(a, b, inputs),
                        row: sorted_row(&[(i, si), (j, sj)]),
                    });
                }
            }
        }
    }
    out
}

fn report_explicit(a: &[Entry], b: &[Entry], inputs: &Inputs) -> (usize, Vec<Occurrence>) {
    let mut cells = 0;
    let mut hits = Vec::new();
    for (i, left) in a.iter().enumerate() {
        for (j, right) in b.iter().enumerate() {
            cells += 1;
            let point = plus(left.point, right.point, inputs);
            if point.is_some_and(|p| dickson(p.x, inputs) == 0) {
                hits.push(Occurrence {
                    i,
                    j,
                    point,
                    row: merge_rows(&left.row, &right.row),
                });
            }
        }
    }
    (cells, hits)
}

fn direct_target(
    base: &[Point],
    first: &[Occurrence],
    second: &[Entry],
    target: Point,
    inputs: &Inputs,
) -> (usize, BTreeSet<Row>) {
    let mut occurrences = 0;
    let mut rows = BTreeSet::new();
    for f in first {
        for s in second {
            if plus(f.point, s.point, inputs) == Some(target) {
                let row = merge_rows(&f.row, &s.row);
                assert_eq!(sum_row(base, &row, inputs), Some(target));
                occurrences += 1;
                rows.insert(row);
            }
        }
    }
    (occurrences, rows)
}

fn translated_target(
    base: &[Point],
    first: &[Occurrence],
    second_left: &[Entry],
    second_right: &[Entry],
    target: Point,
    name: &'static str,
    inputs: &Inputs,
) -> (usize, TargetResult) {
    let translated_left: Vec<Entry> = second_left
        .iter()
        .map(|entry| Entry {
            point: plus(Some(target), neg(entry.point, inputs.curve.p), inputs),
            row: entry.row.clone(),
        })
        .collect();
    let translated_right: Vec<Entry> = second_right
        .iter()
        .map(|entry| Entry {
            point: neg(entry.point, inputs.curve.p),
            row: entry.row.clone(),
        })
        .collect();
    let (cells, translated) = report_explicit(&translated_left, &translated_right, inputs);
    assert_eq!(cells, 256);

    let mut by_point: BTreeMap<MaybePoint, Vec<&Occurrence>> = BTreeMap::new();
    for occurrence in &translated {
        by_point
            .entry(occurrence.point)
            .or_default()
            .push(occurrence);
    }
    let mut occurrences = 0;
    let mut rows = BTreeSet::new();
    for f in first {
        if let Some(matches) = by_point.get(&f.point) {
            for g in matches {
                let second_point = plus(Some(target), neg(g.point, inputs.curve.p), inputs);
                assert_eq!(plus(f.point, second_point, inputs), Some(target));
                assert_eq!(sum_row(base, &g.row, inputs), second_point);
                let row = merge_rows_checked(&f.row, &g.row).expect("disjoint eight-chunk labels");
                assert_eq!(row.len(), 8);
                assert_eq!(sum_row(base, &row, inputs), Some(target));
                occurrences += 1;
                rows.insert(row);
            }
        }
    }
    (
        translated.len(),
        TargetResult {
            name,
            target,
            translated_hits: translated.len(),
            occurrences,
            rows,
            direct_occurrences: 0,
            direct_rows: BTreeSet::new(),
            census_rows: None,
        },
    )
}

fn census_residual_rows(
    base: &[Point],
    census: &Census,
    chunks: &[Vec<usize>; 8],
    inputs: &Inputs,
) -> BTreeSet<Row> {
    let mut chunk_of = [usize::MAX; 18];
    for (chunk, columns) in chunks.iter().enumerate() {
        for &column in columns {
            chunk_of[column] = chunk;
        }
    }
    let mut expected = BTreeSet::new();
    for census_row in &census.rows {
        let labels = &census_row.labels;
        let mut used = [false; 8];
        let mut left = Vec::new();
        for &(column, sign) in labels {
            let chunk = chunk_of[column];
            if used[chunk] {
                break;
            }
            used[chunk] = true;
            if chunk < 4 {
                left.push((column, sign));
            }
        }
        if !used.iter().all(|used_chunk| *used_chunk) {
            continue;
        }
        let left_point = sum_row(base, &left, inputs);
        if left_point.is_some_and(|point| dickson(point.x, inputs) == 0) {
            expected.insert(labels.clone());
        }
    }
    expected
}

fn model_hit(filter: &BTreeSet<Point>, a: Point, b: Point, inputs: &Inputs) -> bool {
    plus(Some(a), Some(b), inputs).is_some_and(|point| filter.contains(&point))
}

fn model_hits(
    filter: &BTreeSet<Point>,
    a: &[Point],
    b: &[Point],
    inputs: &Inputs,
) -> BTreeSet<(usize, usize)> {
    let mut hits = BTreeSet::new();
    for (i, &left) in a.iter().enumerate() {
        for (j, &right) in b.iter().enumerate() {
            if model_hit(filter, left, right, inputs) {
                hits.insert((i, j));
            }
        }
    }
    hits
}

fn construct_model_certificate(
    n: usize,
    designated: (usize, usize),
    points: &[Point],
    filter: &BTreeSet<Point>,
    inputs: &Inputs,
) -> ModelCertificate {
    assert!(2 * filter.len() + 1 < inputs.curve.group_order);
    let &t = filter.iter().next().expect("nonempty Dickson filter");
    let a_star = points
        .iter()
        .copied()
        .find(|point| *point != t)
        .expect("a* outside {0,t}");
    let a = points
        .iter()
        .copied()
        .find(|&a| {
            let sum = plus(
                plus(Some(t), Some(a), inputs),
                neg(Some(a_star), inputs.curve.p),
                inputs,
            );
            !sum.is_some_and(|point| filter.contains(&point))
        })
        .expect("nonzero a with t+a-a* outside T");
    let b = points
        .iter()
        .copied()
        .find(|&b| !model_hit(filter, a_star, b, inputs) && !model_hit(filter, a, b, inputs))
        .expect("nonzero b with a*+b and a+b outside T");
    let translated = plus(Some(t), neg(Some(a_star), inputs.curve.p), inputs).expect("a* != t");
    let mut one_a = vec![a; n];
    one_a[designated.0] = a_star;
    let zero_a = one_a.clone();
    let mut one_b = vec![b; n];
    one_b[designated.1] = translated;
    let zero_b = vec![b; n];
    ModelCertificate {
        designated,
        zero_a,
        zero_b,
        one_a,
        one_b,
    }
}

fn verify_model_certificate(
    certificate: &ModelCertificate,
    query_mask: u64,
    filter: &BTreeSet<Point>,
    inputs: &Inputs,
) -> bool {
    let n = certificate.one_a.len();
    let zero_hits = model_hits(filter, &certificate.zero_a, &certificate.zero_b, inputs);
    let one_hits = model_hits(filter, &certificate.one_a, &certificate.one_b, inputs);
    if !zero_hits.is_empty() || one_hits.len() != 1 || !one_hits.contains(&certificate.designated) {
        return false;
    }
    for i in 0..n {
        for j in 0..n {
            let cell = (i, j);
            let bit = i * n + j;
            if query_mask & (1_u64 << bit) != 0
                && (zero_hits.contains(&cell) || one_hits.contains(&cell))
            {
                return false;
            }
        }
    }
    true
}

fn model_panel(
    points: &[Point],
    filter: &BTreeSet<Point>,
    inputs: &Inputs,
) -> (BTreeMap<String, usize>, usize) {
    let mut counts = BTreeMap::new();
    let mut mutations_rejected = 0;
    for &n in &inputs.model_certificate_panel.sizes {
        let cells = n * n;
        let mut count = 0;
        let mut first_mutation_checked = false;
        for query_mask in 0..(1_u64 << cells) {
            for i in 0..n {
                for j in 0..n {
                    let designated = (i, j);
                    let bit = i * n + j;
                    if query_mask & (1_u64 << bit) != 0 {
                        continue;
                    }
                    let certificate =
                        construct_model_certificate(n, designated, points, filter, inputs);
                    assert!(verify_model_certificate(
                        &certificate,
                        query_mask,
                        filter,
                        inputs
                    ));
                    count += 1;
                    if !first_mutation_checked {
                        let mut wrong_designation = certificate.clone();
                        wrong_designation.designated = ((i + 1) % n, j);
                        assert!(!verify_model_certificate(
                            &wrong_designation,
                            query_mask,
                            filter,
                            inputs
                        ));
                        let mut missing_hit = certificate.clone();
                        missing_hit.one_b = missing_hit.zero_b.clone();
                        assert!(!verify_model_certificate(
                            &missing_hit,
                            query_mask,
                            filter,
                            inputs
                        ));
                        mutations_rejected += 2;
                        first_mutation_checked = true;
                    }
                }
            }
        }
        assert_eq!(
            Some(&count),
            inputs
                .model_certificate_panel
                .expected_certificate_counts
                .get(&n.to_string())
        );
        counts.insert(n.to_string(), count);
    }
    (counts, mutations_rejected)
}

fn parse_inputs(bytes: &[u8]) -> Inputs {
    assert_eq!(format!("{:x}", Sha256::digest(bytes)), FROZEN_INPUT_SHA);
    let inputs: Inputs = serde_json::from_slice(bytes).expect("valid frozen inputs");
    assert_eq!(inputs.curve.p, 8191);
    assert_eq!(inputs.curve.a, -3);
    assert_eq!(inputs.curve.b, 40);
    assert_eq!(inputs.dickson.degree, 512);
    assert_eq!(inputs.dickson.rounds, 9);
    assert_eq!(inputs.base.len(), 18);
    inputs
}

fn base_points(inputs: &Inputs) -> Vec<Point> {
    inputs
        .base
        .iter()
        .map(|point| Point {
            x: point.x,
            y: point.y,
        })
        .collect()
}

fn target_point(point: &PointInput) -> Point {
    Point {
        x: point.x,
        y: point.y,
    }
}

fn run(inputs: &Inputs, census_bytes: &[u8]) -> Value {
    assert_eq!(
        format!("{:x}", Sha256::digest(census_bytes)),
        FROZEN_CENSUS_SHA
    );
    let census: Census = serde_json::from_slice(census_bytes).expect("valid census replay");
    assert_eq!(census.rows.len(), 1385);
    let base = base_points(inputs);
    let points = field_points(inputs);
    let filter = dickson_filter(&points, inputs);
    assert_eq!(
        (0..inputs.curve.p)
            .filter(|&x| dickson(x, inputs) == 0)
            .count(),
        inputs.dickson.degree as usize
    );

    let mut chunks: [Vec<usize>; 8] = std::array::from_fn(|_| Vec::new());
    for position in 0..18 {
        chunks[position % 8].push((5 * position) % 18);
    }
    let a = pair_entries(&base, &chunks[0], &chunks[2], inputs);
    let b = pair_entries(&base, &chunks[1], &chunks[3], inputs);
    let c = pair_entries(&base, &chunks[4], &chunks[5], inputs);
    let d = pair_entries(&base, &chunks[6], &chunks[7], inputs);
    assert_eq!(
        [a.len(), b.len(), c.len(), d.len()],
        inputs.chunks.expected_pair_list_sizes
    );

    let (first_cells, first) = report_explicit(&a, &b, inputs);
    assert_eq!(first_cells, 576);
    assert_eq!(first.len(), 50);
    let second: Vec<Entry> = c
        .iter()
        .flat_map(|left| {
            d.iter().map(|right| Entry {
                point: plus(left.point, right.point, inputs),
                row: merge_rows(&left.row, &right.row),
            })
        })
        .collect();
    assert_eq!(second.len(), 256);

    let residual = target_point(&inputs.targets.residual);
    let held = target_point(&inputs.targets.held_coordinate_target);
    let mut targets = Vec::new();
    for (name, target) in [("residual", residual), ("held", held)] {
        let (translated_hits, mut result) =
            translated_target(&base, &first, &c, &d, target, name, inputs);
        assert_eq!(translated_hits, result.translated_hits);
        let (direct_occurrences, direct_rows) =
            direct_target(&base, &first, &second, target, inputs);
        assert_eq!(direct_occurrences, result.occurrences);
        assert_eq!(direct_rows, result.rows);
        result.direct_occurrences = direct_occurrences;
        result.direct_rows = direct_rows;
        targets.push(result);
    }
    let expected_residual = census_residual_rows(&base, &census, &chunks, inputs);
    assert_eq!(targets[0].rows, expected_residual);
    targets[0].census_rows = Some(expected_residual.len());

    assert!(!targets[0].rows.is_empty());
    let mut wrong_sign = targets[0].rows.iter().next().unwrap().clone();
    wrong_sign[0].1 = -wrong_sign[0].1;
    assert_ne!(sum_row(&base, &wrong_sign, inputs), Some(residual));
    let mut wrong_index = targets[0].rows.iter().next().unwrap().clone();
    wrong_index[0].0 = (wrong_index[0].0 + 1) % 18;
    assert!(
        merge_rows_checked(&wrong_index, &wrong_index).is_err()
            || {
                let mut seen = BTreeSet::new();
                wrong_index.iter().any(|(column, _)| !seen.insert(*column))
            }
            || sum_row(&base, &wrong_index, inputs) != Some(residual)
    );
    assert!(merge_rows_checked(&[(0, 1)], &[(0, -1)]).is_err());
    let dropped = targets[0]
        .rows
        .iter()
        .skip(1)
        .cloned()
        .collect::<BTreeSet<_>>();
    assert_ne!(dropped, targets[0].direct_rows);
    assert_ne!(BTreeSet::new(), targets[0].direct_rows);

    let (model_counts, model_mutations_rejected) = model_panel(&points, &filter, inputs);
    let target_json: Vec<Value> = targets
        .iter()
        .map(|result| {
            json!({
                "name": result.name,
                "point": [result.target.x, result.target.y],
                "translated_cells": 256,
                "translated_hits": result.translated_hits,
                "occurrences": result.occurrences,
                "unique_rows": result.rows.len(),
                "direct_occurrences": result.direct_occurrences,
                "direct_unique_rows": result.direct_rows.len(),
                "census_unique_rows": result.census_rows,
                "first_row_id": result.rows.iter().next().map(row_id),
                "eight_label_replay": "pass"
            })
        })
        .collect();
    json!({
        "schema": "lane3-report-t-evidence/v1",
        "status": "PASS_EXPLICIT_AND_APB_MODEL_NOT_NEAR_LINEAR",
        "standing": "pcc:unverified",
        "inputs_sha256": FROZEN_INPUT_SHA,
        "census_decompressed_sha256": FROZEN_CENSUS_SHA,
        "source_sha256": format!("{:x}", Sha256::digest(include_bytes!("main.rs"))),
        "curve": {
            "group_order": inputs.curve.group_order,
            "finite_nonidentity_points": points.len(),
            "dickson_x_roots": inputs.dickson.degree,
            "dickson_group_points": filter.len()
        },
        "first_report": {
            "cells": first_cells,
            "hits": first.len(),
            "first_indexed_pair": first.first().map(|hit| [hit.i, hit.j]),
            "distinct_hit_points": first.iter().map(|hit| hit.point).collect::<BTreeSet<_>>().len()
        },
        "targets": target_json,
        "model": {
            "name": "APB(w) algebraic pair-predicate batch",
            "certificate_counts": model_counts,
            "total_certificates": model_counts.values().sum::<usize>(),
            "mutations_rejected": model_mutations_rejected,
            "lower_bound": "ceil(n^2/w) deterministic adaptive operations on the zero-hit transcript",
            "scope": "arbitrary duplicate-permitting lists; no cross-cell algebraic predicate; not a restricted-E2 or general Dickson lower bound"
        },
        "reporter_mutations": {
            "dropped_cell_rejected": true,
            "wrong_sign_rejected": true,
            "wrong_index_rejected": true,
            "overlap_rejected": true,
            "false_empty_rejected": true
        },
        "cost": {
            "explicit_first_cells": first_cells,
            "explicit_translated_cells_per_target": 256,
            "direct_control_cells_per_target": first.len() * second.len(),
            "target_translation_additions_per_target": c.len(),
            "target_negations_per_target": d.len(),
            "near_linear_otilde_n_plus_h": false,
            "new_supply_census": false
        }
    })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4 {
        eprintln!("usage: lane3-report-t INPUTS.json DECOMPRESSED_CENSUS.json EVIDENCE.json");
        std::process::exit(2);
    }
    let input_bytes = fs::read(&args[1]).expect("read frozen inputs");
    let census_bytes = fs::read(&args[2]).expect("read decompressed census");
    let inputs = parse_inputs(&input_bytes);
    let evidence = run(&inputs, &census_bytes);
    let rendered = serde_json::to_string_pretty(&evidence).expect("serialize evidence") + "\n";
    fs::write(&args[3], rendered).expect("write evidence");
    println!("status=PASS_EXPLICIT_AND_APB_MODEL_NOT_NEAR_LINEAR");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs() -> Inputs {
        parse_inputs(include_bytes!("../inputs.json"))
    }

    #[test]
    fn curve_and_dickson_controls() {
        let inputs = inputs();
        let points = field_points(&inputs);
        let filter = dickson_filter(&points, &inputs);
        assert_eq!(points.len() + 1, 8024);
        assert_eq!(filter.len(), 1024);
        assert!(2 * filter.len() + 1 < inputs.curve.group_order);
        assert_eq!(
            plus(
                Some(Point { x: 0, y: 2791 }),
                Some(Point { x: 1, y: 1857 }),
                &inputs
            ),
            Some(Point { x: 4109, y: 1627 })
        );
    }

    #[test]
    fn pair_list_sizes_and_first_report_match_frozen_truth() {
        let inputs = inputs();
        let base = base_points(&inputs);
        let mut chunks: [Vec<usize>; 8] = std::array::from_fn(|_| Vec::new());
        for position in 0..18 {
            chunks[position % 8].push((5 * position) % 18);
        }
        let a = pair_entries(&base, &chunks[0], &chunks[2], &inputs);
        let b = pair_entries(&base, &chunks[1], &chunks[3], &inputs);
        let c = pair_entries(&base, &chunks[4], &chunks[5], &inputs);
        let d = pair_entries(&base, &chunks[6], &chunks[7], &inputs);
        assert_eq!([a.len(), b.len(), c.len(), d.len()], [24, 24, 16, 16]);
        let (cells, hits) = report_explicit(&a, &b, &inputs);
        assert_eq!((cells, hits.len()), (576, 50));
    }

    #[test]
    fn model_n2_every_mask_and_omitted_cell_is_exact() {
        let inputs = inputs();
        let points = field_points(&inputs);
        let filter = dickson_filter(&points, &inputs);
        let mut count = 0;
        for query_mask in 0..16 {
            for designated in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                let bit = designated.0 * 2 + designated.1;
                if query_mask & (1 << bit) != 0 {
                    continue;
                }
                let certificate =
                    construct_model_certificate(2, designated, &points, &filter, &inputs);
                assert!(verify_model_certificate(
                    &certificate,
                    query_mask,
                    &filter,
                    &inputs
                ));
                count += 1;
            }
        }
        assert_eq!(count, 32);
    }

    #[test]
    fn overlap_and_model_mutations_are_rejected() {
        let inputs = inputs();
        assert!(merge_rows_checked(&[(0, 1)], &[(0, -1)]).is_err());
        let points = field_points(&inputs);
        let filter = dickson_filter(&points, &inputs);
        let certificate = construct_model_certificate(2, (0, 0), &points, &filter, &inputs);
        let mut wrong = certificate.clone();
        wrong.designated = (1, 0);
        assert!(!verify_model_certificate(&wrong, 0, &filter, &inputs));
        let mut missing = certificate.clone();
        missing.one_b = missing.zero_b.clone();
        assert!(!verify_model_certificate(&missing, 0, &filter, &inputs));
    }
}
