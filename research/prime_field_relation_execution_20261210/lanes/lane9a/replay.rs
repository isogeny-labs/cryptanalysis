use cryptanalysis_suite::cryptanalysis::ai_schoof::count_points_small;
use cryptanalysis_suite::cryptanalysis::residual_walk::{is_prime_u64, RelationSystem};
use cryptanalysis_suite::cryptanalysis::weak_curves::arith::{AffinePoint, Ec};
use cryptanalysis_suite::cryptanalysis::xedni_lift::{PlaneCubicGroup, PlaneCubicPoint};
use cryptanalysis_suite::cryptanalysis::xedni_solver::find_relations_modular_kernel_lll;
use num_bigint::{BigInt, BigUint};
use num_integer::Integer;
use num_traits::{One, Zero};
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::error::Error;
use std::fs;

#[derive(Clone, Debug, Deserialize)]
struct Base {
    id: String,
    indices: Vec<usize>,
}

#[derive(Clone, Debug, Deserialize)]
struct Panel {
    prime_start: u64,
    prime_end: u64,
    valid_prime_count: usize,
    bases: Vec<Base>,
}

#[derive(Debug, Deserialize)]
struct Input {
    study_id: String,
    lmfdb_label: String,
    declared_rank: usize,
    coefficients: Vec<String>,
    points: Vec<[String; 3]>,
    development: Panel,
    held_out: Panel,
    lifts_per_cell: usize,
    sample_size: usize,
    num_aux_primes: usize,
    max_coeff_abs: i64,
    max_exact_checks: usize,
}

#[derive(Clone)]
struct PlannedLift {
    lift_index: usize,
    child_seed: String,
    selected_global_indices: Vec<usize>,
    origin_pair: [usize; 2],
}

#[derive(Clone)]
struct Selection {
    phase: String,
    p: u64,
    curve_order: u64,
    generator_order: u64,
    ec: Ec,
    source_points: Vec<AffinePoint>,
    logs: Vec<u64>,
    certificate_add_calls: u64,
    candidate_rows: Vec<Value>,
}

#[derive(Clone)]
struct CellPlan {
    phase: String,
    p: u64,
    curve_order: u64,
    generator_order: u64,
    ec: Ec,
    base: Base,
    source_points: Vec<AffinePoint>,
    logs: Vec<u64>,
    certificate_add_calls: u64,
    lifts: Vec<PlannedLift>,
}

#[derive(Clone, Copy)]
enum AliasMode {
    DirectEc,
    LogScreen,
}

#[derive(Default)]
struct AliasOutcome {
    system: Option<RelationSystem>,
    multisets: u64,
    zero_sum_rows: u64,
    ec_add_calls: u64,
    log_add_calls: u64,
    rank_insert_calls: u64,
}

#[derive(Default)]
struct SourceSumOutcome {
    point: Option<AffinePoint>,
    mul_calls: u64,
    add_calls: u64,
    neg_calls: u64,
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

fn source_sum(ec: &Ec, scalars: &[i64], points: &[AffinePoint]) -> SourceSumOutcome {
    let mut out = SourceSumOutcome {
        point: Some(AffinePoint::Infinity),
        ..Default::default()
    };
    let mut sum = AffinePoint::Infinity;
    for (&scalar, point) in scalars.iter().zip(points) {
        if scalar == 0 {
            continue;
        }
        let magnitude = BigUint::from(scalar.unsigned_abs());
        let mut term = ec.mul(point, &magnitude);
        out.mul_calls += 1;
        if scalar < 0 {
            term = ec.neg(&term);
            out.neg_calls += 1;
        }
        sum = ec.add(&sum, &term);
        out.add_calls += 1;
    }
    out.point = Some(sum);
    out
}

fn scalar_sum_mod(scalars: &[i64], logs: &[u64], q: u64) -> i128 {
    scalars
        .iter()
        .zip(logs)
        .fold(0i128, |acc, (&scalar, &log)| {
            (acc + (scalar as i128) * (log as i128)).rem_euclid(q as i128)
        })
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

#[allow(clippy::too_many_arguments)]
fn alias_system(
    ec: &Ec,
    geometric_points: &[AffinePoint],
    geometric_logs: &[u64],
    affine_count: usize,
    size: usize,
    q: u64,
    mode: AliasMode,
    mut system: RelationSystem,
) -> Result<AliasOutcome, Box<dyn Error>> {
    let mut current = Vec::with_capacity(size);
    let mut out = AliasOutcome {
        system: None,
        ..Default::default()
    };
    enumerate_multisets(
        0,
        size,
        geometric_points.len(),
        &mut current,
        &mut |indices| {
            out.multisets += 1;
            let mut row = vec![0u64; affine_count];
            let zero_sum = match mode {
                AliasMode::DirectEc => {
                    let mut sum = geometric_points[indices[0]].clone();
                    for &index in &indices[1..] {
                        sum = ec.add(&sum, &geometric_points[index]);
                        out.ec_add_calls += 1;
                    }
                    for &index in indices {
                        if index < affine_count {
                            row[index] += 1;
                        }
                    }
                    sum == AffinePoint::Infinity
                }
                AliasMode::LogScreen => {
                    let mut sum = 0u64;
                    for &index in indices {
                        sum = (sum + geometric_logs[index]) % q;
                        out.log_add_calls += 1;
                        if index < affine_count {
                            row[index] += 1;
                        }
                    }
                    sum == 0
                }
            };
            if zero_sum && row.iter().any(|&v| v != 0) {
                system.insert(row, 0);
                out.zero_sum_rows += 1;
                out.rank_insert_calls += 1;
            }
            Ok(())
        },
    )?;
    out.system = Some(system);
    Ok(out)
}

fn subgroup_certificate(
    ec: &Ec,
    points: &[AffinePoint],
    curve_order: u64,
) -> (u64, Vec<Option<u64>>, u64) {
    let generator = points[0].clone();
    let mut current = AffinePoint::Infinity;
    let mut logs = vec![None; points.len()];
    let mut add_calls = 0u64;
    let mut order = 0u64;
    for k in 0..=curve_order {
        for (index, point) in points.iter().enumerate() {
            if logs[index].is_none() && current == *point {
                logs[index] = Some(k);
            }
        }
        if k > 0 && current == AffinePoint::Infinity {
            order = k;
            break;
        }
        current = ec.add(&current, &generator);
        add_calls += 1;
    }
    (order, logs, add_calls)
}

fn select_primes(
    phase: &str,
    panel: &Panel,
    global_points: &[PlaneCubicPoint],
) -> Result<Vec<Selection>, Box<dyn Error>> {
    let mut selections = Vec::new();
    let mut pending_rows = Vec::new();
    for p in panel.prime_start..=panel.prime_end {
        if !is_prime_u64(p) {
            continue;
        }
        let a = (p - 112 % p) % p;
        let b = 400 % p;
        let ec = Ec::new(&BigUint::from(p), &BigUint::from(a), &BigUint::from(b));
        let good_reduction = ec.discriminant() != BigUint::zero();
        let curve_order = good_reduction.then(|| count_points_small(p, a, b));
        let mut source_points = Vec::with_capacity(global_points.len());
        let mut points_valid = good_reduction;
        let mut invalid_point_indices = Vec::new();
        for (point_index, point) in global_points.iter().enumerate() {
            let x = biguint_mod(&point.coordinates[0], p)?;
            let y = biguint_mod(&point.coordinates[1], p)?;
            let z = biguint_mod(&point.coordinates[2], p)?;
            if z == BigUint::zero() {
                points_valid = false;
                invalid_point_indices.push(point_index);
                break;
            }
            let modulus = BigUint::from(p);
            let z_inverse = z.modpow(&BigUint::from(p - 2), &modulus);
            let affine =
                AffinePoint::Affine((x * &z_inverse) % &modulus, (y * &z_inverse) % &modulus);
            if !ec.is_on_curve(&affine) {
                points_valid = false;
                invalid_point_indices.push(point_index);
            }
            source_points.push(affine);
        }
        let distinct = source_points.len() == global_points.len()
            && source_points.iter().cloned().collect::<HashSet<_>>().len() == global_points.len();
        let (generator_order, optional_logs, certificate_add_calls) =
            if let Some(order) = curve_order {
                if points_valid && distinct {
                    subgroup_certificate(&ec, &source_points, order)
                } else {
                    (0, vec![None; source_points.len()], 0)
                }
            } else {
                (0, vec![None; source_points.len()], 0)
            };
        let prime_generator_order = generator_order > 256 && is_prime_u64(generator_order);
        let in_subgroup = optional_logs.iter().all(Option::is_some);
        let selected = good_reduction
            && prime_generator_order
            && points_valid
            && distinct
            && in_subgroup
            && curve_order.is_some_and(|order| order % generator_order == 0);
        let status = if !good_reduction {
            "singular_reduction"
        } else if !points_valid {
            "invalid_reduced_point"
        } else if !distinct {
            "duplicate_reduced_point"
        } else if !prime_generator_order {
            "generator_order_not_prime_above_256"
        } else if !in_subgroup {
            "point_outside_generator_subgroup"
        } else {
            "selected"
        };
        pending_rows.push(json!([
            p,
            curve_order,
            generator_order,
            certificate_add_calls,
            status,
            invalid_point_indices
        ]));
        if selected {
            let logs = optional_logs
                .into_iter()
                .map(|v| v.ok_or("selected subgroup log missing"))
                .collect::<Result<Vec<_>, _>>()?;
            selections.push(Selection {
                phase: phase.to_string(),
                p,
                curve_order: curve_order.unwrap(),
                generator_order,
                ec,
                source_points,
                logs,
                certificate_add_calls,
                candidate_rows: std::mem::take(&mut pending_rows),
            });
            if selections.len() == panel.valid_prime_count {
                return Ok(selections);
            }
        }
    }
    Err(format!(
        "{phase}: only {} valid primes found; candidate diagnostics: {}",
        selections.len(),
        serde_json::to_string(&pending_rows)?
    )
    .into())
}

fn sample_lifts(input: &Input, base: &Base) -> Vec<PlannedLift> {
    (0..input.lifts_per_cell)
        .map(|lift_index| {
            let message = format!(
                "0x4c414e4539414445|{}|natural-subset-v1|{}|{}",
                input.study_id, base.id, lift_index
            );
            let digest = Sha256::digest(message.as_bytes());
            let mut seed = [0u8; 32];
            seed.copy_from_slice(&digest);
            let mut rng = ChaCha8Rng::from_seed(seed);
            let mut selected = base.indices.clone();
            selected.shuffle(&mut rng);
            selected.truncate(input.sample_size.min(selected.len()));
            selected.sort_unstable();
            let first = rng.gen_range(0..selected.len());
            let mut second = rng.gen_range(0..(selected.len() - 1));
            if second >= first {
                second += 1;
            }
            PlannedLift {
                lift_index,
                child_seed: hex::encode(digest),
                selected_global_indices: selected,
                origin_pair: [first, second],
            }
        })
        .collect()
}

fn planned_cells(
    input: &Input,
    global_points: &[PlaneCubicPoint],
) -> Result<(Vec<CellPlan>, Vec<Value>), Box<dyn Error>> {
    let mut cells = Vec::new();
    let mut selection_rows = Vec::new();
    for (phase_name, panel) in [
        ("development", &input.development),
        ("held_out", &input.held_out),
    ] {
        let selections = select_primes(phase_name, panel, global_points)?;
        for selection in selections {
            selection_rows.push(json!({
                "phase": selection.phase,
                "p": selection.p,
                "curve_order": selection.curve_order,
                "generator_order": selection.generator_order,
                "cofactor": selection.curve_order / selection.generator_order,
                "candidate_schema": ["p", "curve_order", "generator_order", "certificate_add_calls", "status", "invalid_point_indices"],
                "candidates": selection.candidate_rows,
            }));
            for base in &panel.bases {
                let source_points = base
                    .indices
                    .iter()
                    .map(|&index| selection.source_points[index].clone())
                    .collect::<Vec<_>>();
                let logs = base
                    .indices
                    .iter()
                    .map(|&index| selection.logs[index])
                    .collect::<Vec<_>>();
                cells.push(CellPlan {
                    phase: phase_name.to_string(),
                    p: selection.p,
                    curve_order: selection.curve_order,
                    generator_order: selection.generator_order,
                    ec: selection.ec.clone(),
                    base: base.clone(),
                    source_points,
                    logs,
                    certificate_add_calls: selection.certificate_add_calls,
                    lifts: sample_lifts(input, base),
                });
            }
        }
    }
    Ok((cells, selection_rows))
}

fn evaluate_cell(
    input: &Input,
    cell: &CellPlan,
    global_points: &[PlaneCubicPoint],
    coefficients: &[BigInt],
    flex_group: &PlaneCubicGroup,
) -> Result<Value, Box<dyn Error>> {
    let q = cell.generator_order;
    let generator = cell.source_points[0].clone();
    let target = cell.source_points[1].clone();
    if cell.ec.mul(&generator, &BigUint::from(q)) != AffinePoint::Infinity
        || cell.ec.mul(&target, &BigUint::from(q)) != AffinePoint::Infinity
    {
        return Err("generator or target failed the prime-subgroup check".into());
    }
    let mut geometric_points = cell.source_points.clone();
    geometric_points.push(AffinePoint::Infinity);
    let mut geometric_logs = cell.logs.clone();
    geometric_logs.push(0);

    let line = alias_system(
        &cell.ec,
        &geometric_points,
        &geometric_logs,
        cell.source_points.len(),
        3,
        q,
        AliasMode::DirectEc,
        RelationSystem::new(q, cell.source_points.len()),
    )?;
    let conic = alias_system(
        &cell.ec,
        &geometric_points,
        &geometric_logs,
        cell.source_points.len(),
        6,
        q,
        AliasMode::DirectEc,
        line.system.clone().unwrap(),
    )?;
    let higher = alias_system(
        &cell.ec,
        &geometric_points,
        &geometric_logs,
        cell.source_points.len(),
        9,
        q,
        AliasMode::LogScreen,
        conic.system.clone().unwrap(),
    )?;
    let line_system = line.system.clone().unwrap();
    let conic_system = conic.system.clone().unwrap();
    let higher_system = higher.system.clone().unwrap();
    let direct_cost =
        line.ec_add_calls + line.rank_insert_calls + conic.ec_add_calls + conic.rank_insert_calls;
    let direct_rank = conic_system.rank();

    let mut lift_cost = cell.certificate_add_calls;
    let mut beyond_line_conic = conic_system.clone();
    let mut beyond_higher = higher_system.clone();
    let mut total_system = RelationSystem::new(q, cell.source_points.len());
    let mut relation_rows = Vec::new();
    let mut all_global_replays = true;
    let mut all_source_replays = true;
    let mut source_nonzero = 0usize;
    let mut line_aliases = 0usize;
    let mut conic_aliases = 0usize;
    let mut higher_aliases = 0usize;
    let mut novel_line_conic_rank = 0usize;
    let mut novel_higher_rank = 0usize;
    let mut global_noncollinear = 0usize;
    let mut first_relation = None;

    for planned in &cell.lifts {
        let selected_points = planned
            .selected_global_indices
            .iter()
            .map(|&index| global_points[index].clone())
            .collect::<Vec<_>>();
        let selected_base_positions = planned
            .selected_global_indices
            .iter()
            .map(|global_index| {
                cell.base
                    .indices
                    .iter()
                    .position(|base_index| base_index == global_index)
                    .ok_or("sampled point escaped fixed base")
            })
            .collect::<Result<Vec<_>, _>>()?;
        let chord_group = PlaneCubicGroup::with_chord_origin(
            coefficients.to_vec(),
            &selected_points[planned.origin_pair[0]],
            &selected_points[planned.origin_pair[1]],
        )?;
        let search = find_relations_modular_kernel_lll(
            coefficients,
            &selected_points,
            planned.origin_pair,
            input.num_aux_primes,
            input.max_coeff_abs,
            input.max_exact_checks,
        )?;
        lift_cost += search.aux_curve_group_ops + search.rational_cert_checks + 1;
        global_noncollinear += search
            .certified_relations
            .iter()
            .filter(|relation| !relation.is_collinear_alias)
            .count();

        for relation in &search.certified_relations {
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
            let chord_ok = chord_group.relation_sum(&chord_scalars, &selected_points)?
                == *chord_group.origin();
            let flex_ok =
                flex_group.relation_sum(&fixed_scalars, &selected_points)? == *flex_group.origin();
            all_global_replays &= chord_ok && flex_ok;
            lift_cost += 2;

            let mut expanded = vec![0i64; cell.source_points.len()];
            for (local, &base_position) in selected_base_positions.iter().enumerate() {
                expanded[base_position] = relation.fixed_flex_scalars[local];
            }
            let source = source_sum(&cell.ec, &expanded, &cell.source_points);
            lift_cost += source.mul_calls + source.add_calls + source.neg_calls;
            let source_ok = source.point == Some(AffinePoint::Infinity);
            let scalar_ok = scalar_sum_mod(&expanded, &cell.logs, q) == 0;
            all_source_replays &= source_ok && scalar_ok;
            let row = row_mod(&expanded, q);
            let nonzero = row.iter().any(|&v| v != 0);
            source_nonzero += usize::from(nonzero);
            let line_alias = contains(&line_system, &row);
            let conic_alias = contains(&conic_system, &row);
            let higher_alias = contains(&higher_system, &row);
            line_aliases += usize::from(line_alias);
            conic_aliases += usize::from(conic_alias);
            higher_aliases += usize::from(higher_alias);
            let adds_line_conic = beyond_line_conic.insert(row.clone(), 0);
            let adds_higher = beyond_higher.insert(row.clone(), 0);
            novel_line_conic_rank += usize::from(adds_line_conic);
            novel_higher_rank += usize::from(adds_higher);
            total_system.insert(row.clone(), 0);
            lift_cost += 1;
            if first_relation.is_none() {
                first_relation = Some(expanded.clone());
            }
            relation_rows.push(json!({
                "lift_index": planned.lift_index,
                "chord_scalars": &relation.scalars,
                "fixed_flex_scalars": &relation.fixed_flex_scalars,
                "expanded_source_row": expanded,
                "global_collinear_alias": relation.is_collinear_alias,
                "global_chord_replay": chord_ok,
                "global_flex_replay": flex_ok,
                "source_group_replay": source_ok,
                "source_scalar_replay": scalar_ok,
                "source_nonzero_mod_q": nonzero,
                "source_line_alias": line_alias,
                "source_line_or_conic_alias": conic_alias,
                "source_degree_through_three_alias": higher_alias,
                "adds_rank_beyond_line_conic": adds_line_conic,
                "adds_rank_beyond_degree_through_three": adds_higher,
            }));
        }
    }

    let (coefficient_mutation_status, coefficient_mutation_ok) =
        if let Some(mut mutated) = first_relation {
            if let Some(index) = mutated.iter().position(|&v| v != 0) {
                mutated[index] += 1;
                let rejected = source_sum(&cell.ec, &mutated, &cell.source_points).point
                    != Some(AffinePoint::Infinity);
                ("executed", rejected)
            } else {
                ("zero_relation_mutation_not_applicable", true)
            }
        } else {
            ("no_relation_mutation_not_applicable", true)
        };
    let mut off_curve = cell.source_points[0].clone();
    if let AffinePoint::Affine(x, y) = off_curve.clone() {
        off_curve = AffinePoint::Affine(x, (y + BigUint::one()) % &cell.ec.p);
    }
    let off_curve_rejected = !cell.ec.is_on_curve(&off_curve);
    let valid =
        all_global_replays && all_source_replays && coefficient_mutation_ok && off_curve_rejected;
    let below_direct_total = lift_cost < direct_cost;
    let below_direct_per_relation = if novel_higher_rank > 0 && direct_rank > 0 {
        (lift_cost as u128) * (direct_rank as u128)
            < (direct_cost as u128) * (novel_higher_rank as u128)
    } else {
        false
    };
    let promotable =
        valid && novel_higher_rank > 0 && below_direct_total && below_direct_per_relation;
    let planned_rows = cell
        .lifts
        .iter()
        .map(|planned| {
            json!({
                "lift_index": planned.lift_index,
                "child_seed": planned.child_seed,
                "selected_global_indices": planned.selected_global_indices,
                "origin_pair": planned.origin_pair,
            })
        })
        .collect::<Vec<_>>();

    Ok(json!({
        "phase": cell.phase,
        "p": cell.p,
        "curve_order": cell.curve_order,
        "generator_order": q,
        "cofactor": cell.curve_order / q,
        "base_id": cell.base.id,
        "base_global_indices": cell.base.indices,
        "base_size": cell.source_points.len(),
        "planned_lifts": planned_rows,
        "source_point_logs_to_G": cell.logs,
        "alias_reference": {
            "line": {
                "multisets": line.multisets,
                "zero_sum_rows": line.zero_sum_rows,
                "rank": line_system.rank(),
                "ec_add_calls": line.ec_add_calls,
                "rank_insert_calls": line.rank_insert_calls,
            },
            "line_conic": {
                "conic_multisets": conic.multisets,
                "conic_zero_sum_rows": conic.zero_sum_rows,
                "rank": direct_rank,
                "conic_ec_add_calls": conic.ec_add_calls,
                "conic_rank_insert_calls": conic.rank_insert_calls,
            },
            "degree_through_three": {
                "cubic_multisets": higher.multisets,
                "cubic_zero_sum_rows": higher.zero_sum_rows,
                "rank": higher_system.rank(),
                "log_add_calls": higher.log_add_calls,
                "cubic_rank_insert_calls": higher.rank_insert_calls,
            },
        },
        "summary": {
            "certified_global_relations": relation_rows.len(),
            "global_noncollinear_relations": global_noncollinear,
            "source_nonzero_relations": source_nonzero,
            "source_line_aliases": line_aliases,
            "source_line_or_conic_aliases": conic_aliases,
            "source_degree_through_three_aliases": higher_aliases,
            "source_relation_rank": total_system.rank(),
            "rank_beyond_line_conic": novel_line_conic_rank,
            "rank_beyond_degree_through_three": novel_higher_rank,
            "all_global_replays": all_global_replays,
            "all_source_replays": all_source_replays,
            "coefficient_mutation_status": coefficient_mutation_status,
            "coefficient_mutation_rejected_or_not_applicable": coefficient_mutation_ok,
            "off_curve_mutation_rejected": off_curve_rejected,
            "valid": valid,
        },
        "cost": {
            "model": "charged API operations; not wall time or field-operation counts",
            "lift_charged_ops": lift_cost,
            "direct_line_conic_charged_ops": direct_cost,
            "direct_line_conic_rank": direct_rank,
            "below_direct_total_cost": below_direct_total,
            "below_direct_cost_per_independent_relation": below_direct_per_relation,
            "promotable": promotable,
        },
        "status": if novel_higher_rank > 0 { "geometrically_positive" } else { "negative_bounded_zero_non_alias" },
        "relations": relation_rows,
    }))
}

fn run(input_path: &str, output_path: &str) -> Result<(), Box<dyn Error>> {
    let input: Input = serde_json::from_slice(&fs::read(input_path)?)?;
    let coefficients = input
        .coefficients
        .iter()
        .map(|v| bigint(v))
        .collect::<Result<Vec<_>, _>>()?;
    let global_points = input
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
    if input.declared_rank < 3 || global_points.len() != 14 || input.lifts_per_cell != 2 {
        return Err("frozen rank-three/14-point/two-lift input changed".into());
    }
    let infinity = PlaneCubicPoint::new([BigInt::zero(), BigInt::one(), BigInt::zero()])?;
    let flex_group = PlaneCubicGroup::new(coefficients.clone(), infinity)?;
    if global_points
        .iter()
        .any(|point| !flex_group.is_on_curve(point))
    {
        return Err("a frozen global point is not on the cubic".into());
    }

    let (cells, selection_rows) = planned_cells(&input, &global_points)?;
    let mut cell_rows = Vec::new();
    for cell in &cells {
        cell_rows.push(evaluate_cell(
            &input,
            cell,
            &global_points,
            &coefficients,
            &flex_group,
        )?);
    }
    let all_valid = cell_rows.len() == 6
        && cell_rows
            .iter()
            .all(|row| row["summary"]["valid"].as_bool() == Some(true));
    let development_non_alias_cells = cell_rows
        .iter()
        .filter(|row| {
            row["phase"] == "development"
                && row["summary"]["rank_beyond_degree_through_three"].as_u64() > Some(0)
        })
        .count();
    let held_out_non_alias_cells = cell_rows
        .iter()
        .filter(|row| {
            row["phase"] == "held_out"
                && row["summary"]["rank_beyond_degree_through_three"].as_u64() > Some(0)
        })
        .count();
    let held_out_cells = cell_rows
        .iter()
        .filter(|row| row["phase"] == "held_out")
        .count();
    let held_out_promotion = held_out_cells == 4
        && cell_rows
            .iter()
            .filter(|row| row["phase"] == "held_out")
            .all(|row| row["cost"]["promotable"].as_bool() == Some(true));
    let report = json!({
        "schema": "lane9a.xedni-rank3-natural-harvest/v2",
        "study_id": input.study_id,
        "lmfdb_label": input.lmfdb_label,
        "declared_global_rank": input.declared_rank,
        "global_public_points": global_points.len(),
        "selection_reports": selection_rows,
        "summary": {
            "cells": cell_rows.len(),
            "held_out_cells": held_out_cells,
            "development_non_alias_cells": development_non_alias_cells,
            "held_out_non_alias_cells": held_out_non_alias_cells,
            "all_valid": all_valid,
            "held_out_promotion": held_out_promotion,
        },
        "cells": cell_rows,
        "scope": "Natural subsets of supplied rank-three global points; public toy scalar certificates only. No arbitrary-target selector, natural-frequency extrapolation, PCC claim, or wall-time speedup.",
    });
    let mut bytes = serde_json::to_vec_pretty(&report)?;
    bytes.push(b'\n');
    fs::write(output_path, bytes)?;
    if !all_valid {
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
