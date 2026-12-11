use cryptanalysis_suite::cryptanalysis::ai_schoof::count_points_small;
use cryptanalysis_suite::cryptanalysis::residual_walk::{is_prime_u64, RelationSystem};
use cryptanalysis_suite::cryptanalysis::weak_curves::arith::{AffinePoint, Ec};
use cryptanalysis_suite::cryptanalysis::xedni_lift::{PlaneCubicGroup, PlaneCubicPoint};
use cryptanalysis_suite::cryptanalysis::xedni_solver::find_relations_modular_kernel_lll;
use num_bigint::{BigInt, BigUint};
use num_integer::Integer;
use num_traits::{One, Zero};
use serde::Deserialize;
use serde_json::json;
use std::collections::HashSet;
use std::error::Error;
use std::fs;

#[derive(Debug, Deserialize)]
struct Input {
    study_id: String,
    lmfdb_label: String,
    declared_rank: usize,
    coefficients: Vec<String>,
    points: Vec<[String; 3]>,
    origin_pair: [usize; 2],
    prime_start: u64,
    prime_end: u64,
    num_aux_primes: usize,
    max_coeff_abs: i64,
    max_exact_checks: usize,
}

fn bigint(value: &str) -> Result<BigInt, Box<dyn Error>> {
    Ok(value.parse::<BigInt>()?)
}

fn biguint_mod(value: &BigInt, p: u64) -> Result<BigUint, Box<dyn Error>> {
    let modulus = BigInt::from(p);
    Ok(value
        .mod_floor(&modulus)
        .to_biguint()
        .ok_or("nonnegative residue expected")?)
}

fn source_sum(ec: &Ec, scalars: &[i64], points: &[AffinePoint]) -> AffinePoint {
    let mut sum = AffinePoint::Infinity;
    for (&scalar, point) in scalars.iter().zip(points) {
        if scalar == 0 {
            continue;
        }
        let magnitude = BigUint::from(scalar.unsigned_abs());
        let mut term = ec.mul(point, &magnitude);
        if scalar < 0 {
            term = ec.neg(&term);
        }
        sum = ec.add(&sum, &term);
    }
    sum
}

fn scalar_sum_mod(scalars: &[i64], logs: &[u64], q: u64) -> i128 {
    scalars
        .iter()
        .zip(logs)
        .fold(0i128, |acc, (&scalar, &log)| {
            (acc + (scalar as i128) * (log as i128)).rem_euclid(q as i128)
        })
}

fn discrete_log(ec: &Ec, generator: &AffinePoint, point: &AffinePoint, q: u64) -> Option<u64> {
    (0..q).find(|&k| ec.mul(generator, &BigUint::from(k)) == *point)
}

fn row_mod(scalars: &[i64], q: u64) -> Vec<u64> {
    scalars
        .iter()
        .map(|&v| v.rem_euclid(q as i64) as u64)
        .collect()
}

fn contains(system: &RelationSystem, row: &[u64]) -> bool {
    let mut probe = system.clone();
    !probe.insert(row.to_vec(), 0)
}

fn enumerate_multisets<F>(
    start: usize,
    remaining: usize,
    universe: usize,
    current: &mut Vec<usize>,
    visit: &mut F,
) -> Result<(), Box<dyn Error>>
where
    F: FnMut(&[usize]) -> Result<(), Box<dyn Error>>,
{
    if remaining == 0 {
        return visit(current);
    }
    for index in start..universe {
        current.push(index);
        enumerate_multisets(index, remaining - 1, universe, current, visit)?;
        current.pop();
    }
    Ok(())
}

fn alias_system(
    ec: &Ec,
    geometric_points: &[AffinePoint],
    affine_count: usize,
    size: usize,
    q: u64,
    mut system: RelationSystem,
) -> Result<(RelationSystem, usize), Box<dyn Error>> {
    let mut current = Vec::with_capacity(size);
    let mut rows = 0usize;
    enumerate_multisets(
        0,
        size,
        geometric_points.len(),
        &mut current,
        &mut |indices| {
            let mut sum = AffinePoint::Infinity;
            let mut row = vec![0u64; affine_count];
            for &index in indices {
                sum = ec.add(&sum, &geometric_points[index]);
                if index < affine_count {
                    row[index] += 1;
                }
            }
            if sum == AffinePoint::Infinity && row.iter().any(|&v| v != 0) {
                system.insert(row, 0);
                rows += 1;
            }
            Ok(())
        },
    )?;
    let _ = q;
    Ok((system, rows))
}

fn run(input_path: &str, output_path: &str) -> Result<(), Box<dyn Error>> {
    let input: Input = serde_json::from_slice(&fs::read(input_path)?)?;
    let coefficients = input
        .coefficients
        .iter()
        .map(|v| bigint(v))
        .collect::<Result<Vec<_>, _>>()?;
    let points = input
        .points
        .iter()
        .map(|coords| {
            Ok(PlaneCubicPoint::new([
                bigint(&coords[0])?,
                bigint(&coords[1])?,
                bigint(&coords[2])?,
            ])?)
        })
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;
    if input.declared_rank < 3 || points.len() != 14 || input.origin_pair != [0, 1] {
        return Err("frozen rank-three/14-point/origin input changed".into());
    }

    let chord_group = PlaneCubicGroup::with_chord_origin(
        coefficients.clone(),
        &points[input.origin_pair[0]],
        &points[input.origin_pair[1]],
    )?;
    let infinity = PlaneCubicPoint::new([BigInt::zero(), BigInt::one(), BigInt::zero()])?;
    let flex_group = PlaneCubicGroup::new(coefficients.clone(), infinity)?;
    if points.iter().any(|point| !chord_group.is_on_curve(point)) {
        return Err("a frozen global point is not on the cubic".into());
    }

    let search = find_relations_modular_kernel_lll(
        &coefficients,
        &points,
        input.origin_pair,
        input.num_aux_primes,
        input.max_coeff_abs,
        input.max_exact_checks,
    )?;

    let mut candidate_rows = Vec::new();
    let mut selected: Option<(u64, u64, Ec, Vec<AffinePoint>)> = None;
    for p in input.prime_start..=input.prime_end {
        if !is_prime_u64(p) {
            continue;
        }
        let a = (p - 112 % p) % p;
        let b = 400 % p;
        let ec = Ec::new(&BigUint::from(p), &BigUint::from(a), &BigUint::from(b));
        let good_reduction = ec.discriminant() != BigUint::zero();
        let order = good_reduction.then(|| count_points_small(p, a, b));
        let prime_order = order.is_some_and(is_prime_u64);
        let mut source_points = Vec::with_capacity(points.len());
        let mut points_valid = good_reduction;
        for point in &points {
            let x = biguint_mod(&point.coordinates[0], p)?;
            let y = biguint_mod(&point.coordinates[1], p)?;
            let z = biguint_mod(&point.coordinates[2], p)?;
            if z != BigUint::one() {
                points_valid = false;
                break;
            }
            let affine = AffinePoint::Affine(x, y);
            if !ec.is_on_curve(&affine) {
                points_valid = false;
            }
            source_points.push(affine);
        }
        let distinct = source_points.len() == points.len()
            && source_points.iter().cloned().collect::<HashSet<_>>().len() == points.len();
        let is_selected = good_reduction && prime_order && points_valid && distinct;
        let status = if !good_reduction {
            "singular_reduction"
        } else if !prime_order {
            "composite_group_order"
        } else if !points_valid {
            "invalid_reduced_point"
        } else if !distinct {
            "duplicate_reduced_point"
        } else {
            "selected"
        };
        candidate_rows.push(json!({
            "p": p,
            "group_order": order,
            "good_reduction": good_reduction,
            "prime_group_order": prime_order,
            "points_valid": points_valid,
            "points_distinct": distinct,
            "status": status,
        }));
        if is_selected {
            selected = Some((p, order.unwrap(), ec, source_points));
            break;
        }
    }
    let (p, q, ec, source_points) = selected.ok_or("no prime source field met the frozen rule")?;
    let generator = source_points[0].clone();
    let target = source_points[1].clone();
    if generator == AffinePoint::Infinity {
        return Err("selected generator is infinity".into());
    }
    let logs = source_points
        .iter()
        .map(|point| {
            discrete_log(&ec, &generator, point, q).ok_or_else(|| "point log replay failed".into())
        })
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

    let mut geometric_points = source_points.clone();
    geometric_points.push(AffinePoint::Infinity);
    let (line_system, line_rows) = alias_system(
        &ec,
        &geometric_points,
        source_points.len(),
        3,
        q,
        RelationSystem::new(q, source_points.len()),
    )?;
    let (conic_system, conic_rows) = alias_system(
        &ec,
        &geometric_points,
        source_points.len(),
        6,
        q,
        line_system.clone(),
    )?;
    let line_rank = line_system.rank();
    let conic_rank = conic_system.rank();

    let mut beyond_aliases = conic_system.clone();
    let mut total_system = RelationSystem::new(q, source_points.len());
    let mut relation_rows = Vec::new();
    let mut all_global_replays = true;
    let mut all_source_replays = true;
    let mut source_nonzero = 0usize;
    let mut source_line_aliases = 0usize;
    let mut source_conic_aliases = 0usize;
    let mut source_nonaliases = 0usize;
    let mut novel_rank = 0usize;
    let mut first_fixed = None;

    for (index, relation) in search.certified_relations.iter().enumerate() {
        let chord_scalars = relation
            .scalars
            .iter()
            .map(|&v| BigInt::from(v))
            .collect::<Vec<_>>();
        let fixed_scalars = relation
            .fixed_flex_scalars
            .iter()
            .map(|&v| BigInt::from(v))
            .collect::<Vec<_>>();
        let chord_ok = chord_group.relation_sum(&chord_scalars, &points)? == *chord_group.origin();
        let flex_ok = flex_group.relation_sum(&fixed_scalars, &points)? == *flex_group.origin();
        all_global_replays &= chord_ok && flex_ok;

        let source_ok =
            source_sum(&ec, &relation.fixed_flex_scalars, &source_points) == AffinePoint::Infinity;
        let scalar_ok = scalar_sum_mod(&relation.fixed_flex_scalars, &logs, q) == 0;
        all_source_replays &= source_ok && scalar_ok;
        let row = row_mod(&relation.fixed_flex_scalars, q);
        let nonzero = row.iter().any(|&v| v != 0);
        source_nonzero += usize::from(nonzero);
        let line_alias = contains(&line_system, &row);
        let conic_alias = contains(&conic_system, &row);
        source_line_aliases += usize::from(line_alias);
        source_conic_aliases += usize::from(conic_alias);
        source_nonaliases += usize::from(!conic_alias);
        let adds_rank = beyond_aliases.insert(row.clone(), 0);
        novel_rank += usize::from(adds_rank);
        total_system.insert(row.clone(), 0);
        if first_fixed.is_none() {
            first_fixed = Some(relation.fixed_flex_scalars.clone());
        }
        relation_rows.push(json!({
            "index": index,
            "chord_scalars": &relation.scalars,
            "fixed_flex_scalars": &relation.fixed_flex_scalars,
            "global_collinear_alias": relation.is_collinear_alias,
            "global_chord_replay": chord_ok,
            "global_flex_replay": flex_ok,
            "source_group_replay": source_ok,
            "source_scalar_replay": scalar_ok,
            "source_nonzero_mod_q": nonzero,
            "source_line_alias": line_alias,
            "source_line_or_conic_alias": conic_alias,
            "adds_rank_beyond_line_conic": adds_rank,
        }));
    }

    let mut coefficient_mutation_rejected = false;
    if let Some(mut mutated) = first_fixed {
        if let Some(index) = mutated.iter().position(|&v| v != 0) {
            mutated[index] += 1;
            coefficient_mutation_rejected =
                source_sum(&ec, &mutated, &source_points) != AffinePoint::Infinity;
        }
    }
    let mut off_curve = source_points[0].clone();
    if let AffinePoint::Affine(x, y) = off_curve.clone() {
        off_curve = AffinePoint::Affine(x, (y + BigUint::one()) % &ec.p);
    }
    let off_curve_rejected = !ec.is_on_curve(&off_curve);
    let valid = all_global_replays
        && all_source_replays
        && coefficient_mutation_rejected
        && off_curve_rejected;

    let source_point_rows = source_points
        .iter()
        .zip(&logs)
        .enumerate()
        .map(|(index, (point, log))| {
            let (x, y) = match point {
                AffinePoint::Affine(x, y) => (x.to_string(), y.to_string()),
                AffinePoint::Infinity => unreachable!(),
            };
            json!({"index": index, "x": x, "y": y, "log_to_G_certificate": log})
        })
        .collect::<Vec<_>>();
    let target_coords = match &target {
        AffinePoint::Affine(x, y) => vec![x.to_string(), y.to_string()],
        AffinePoint::Infinity => unreachable!(),
    };
    let report = json!({
        "schema": "lane9a.xedni-rank3-replay/v1",
        "study_id": input.study_id,
        "lmfdb_label": input.lmfdb_label,
        "declared_global_rank": input.declared_rank,
        "selected_points": points.len(),
        "aux_primes_used": search.aux_primes_used,
        "aux_subgroup_orders": search.subgroup_orders,
        "candidate_fields": candidate_rows,
        "source": {
            "p": p,
            "q": q,
            "a": ec.a.to_string(),
            "b": ec.b.to_string(),
            "generator_coordinates": source_point_rows[0],
            "target_coordinates": target_coords,
            "target_log_certificate": logs[1],
            "points": source_point_rows,
        },
        "alias_reference": {
            "line_rows": line_rows,
            "line_rank": line_rank,
            "conic_rows": conic_rows,
            "line_conic_rank": conic_rank,
        },
        "summary": {
            "certified_global_relations": search.certified_relations.len(),
            "global_noncollinear_relations": search.certified_relations.iter().filter(|r| !r.is_collinear_alias).count(),
            "source_nonzero_relations": source_nonzero,
            "source_line_aliases": source_line_aliases,
            "source_line_or_conic_aliases": source_conic_aliases,
            "source_non_line_non_conic_relations": source_nonaliases,
            "source_relation_rank": total_system.rank(),
            "rank_beyond_line_conic": novel_rank,
            "all_global_replays": all_global_replays,
            "all_source_replays": all_source_replays,
            "coefficient_mutation_rejected": coefficient_mutation_rejected,
            "off_curve_mutation_rejected": off_curve_rejected,
            "valid": valid,
        },
        "relations": relation_rows,
        "scope": "Supplied dependent global points; post-extraction public toy scalar certificates only. No arbitrary-target selector, natural-yield estimate, PCC claim, or speedup.",
    });
    let mut bytes = serde_json::to_vec_pretty(&report)?;
    bytes.push(b'\n');
    fs::write(output_path, bytes)?;
    if !valid {
        return Err("a frozen replay or negative control failed; inspect output".into());
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = std::env::args().collect::<Vec<_>>();
    if args.len() != 5 || args[1] != "--input" || args[3] != "--output" {
        return Err("usage: lane9a-xedni-replay --input INPUT --output OUTPUT".into());
    }
    run(&args[2], &args[4])
}
