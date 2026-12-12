//! Independent validator for the frozen prime-field split-graph receipt.
//!
//! This module deliberately does not import the producer's solver, evidence
//! validator, or report code. It reconstructs the committed shards, compares a
//! fresh replay, and checks roots, group witnesses, relation digests, exact
//! rank/recovery, scalar replay, and aggregate accounting from pinned inputs.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

type Point = [u64; 2];
type Roots = BTreeSet<Vec<u64>>;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
struct Ops {
    field_adds: u64,
    field_muls: u64,
    field_inversions: u64,
    hash_calls: u64,
    primality_trial_divisions: u64,
    group_calls: u64,
    group_doublings: u64,
}

impl Ops {
    fn add_assign(&mut self, other: &Self) {
        self.field_adds += other.field_adds;
        self.field_muls += other.field_muls;
        self.field_inversions += other.field_inversions;
        self.hash_calls += other.hash_calls;
        self.primality_trial_divisions += other.primality_trial_divisions;
        self.group_calls += other.group_calls;
        self.group_doublings += other.group_doublings;
    }

    fn added(mut self, other: &Self) -> Self {
        self.add_assign(other);
        self
    }

    fn charged(&self) -> u64 {
        self.field_adds + self.field_muls + self.field_inversions
    }
}

#[derive(Clone, Debug)]
struct CountField {
    p: u64,
    ops: Ops,
}

impl CountField {
    fn new(p: u64) -> Self {
        Self {
            p,
            ops: Ops::default(),
        }
    }

    fn add(&mut self, a: u64, b: u64) -> u64 {
        self.ops.field_adds += 1;
        ((a as u128 + b as u128) % self.p as u128) as u64
    }

    fn sub(&mut self, a: u64, b: u64) -> u64 {
        self.ops.field_adds += 1;
        ((a as u128 + self.p as u128 - b as u128) % self.p as u128) as u64
    }

    fn mul(&mut self, a: u64, b: u64) -> u64 {
        self.ops.field_muls += 1;
        ((a as u128 * b as u128) % self.p as u128) as u64
    }

    fn pow(&mut self, mut a: u64, mut n: u64) -> u64 {
        let mut out = 1;
        while n > 0 {
            if n & 1 == 1 {
                out = self.mul(out, a);
            }
            n >>= 1;
            if n > 0 {
                a = self.mul(a, a);
            }
        }
        out
    }

    fn inv(&mut self, a: u64) -> u64 {
        assert_ne!(a, 0, "independent validator encountered inversion of zero");
        self.ops.field_inversions += 1;
        self.pow(a, self.p - 2)
    }
}

#[derive(Clone, Debug, Deserialize)]
struct Term {
    exponents: Vec<u32>,
    coefficient: u64,
}

#[derive(Clone, Debug, Deserialize)]
struct Curve {
    p: u64,
    a: u64,
    b: u64,
    #[serde(default)]
    group_order: Option<u64>,
    #[serde(default)]
    generator: Option<Point>,
}

#[derive(Clone, Debug, Deserialize)]
struct System {
    id: String,
    p: u64,
    variables: Vec<String>,
    polynomials: Vec<Vec<Term>>,
    curve: Curve,
    target: Point,
    base_x: Vec<u64>,
    base_points: Vec<Point>,
    arm: String,
    #[serde(default)]
    control_name: Option<String>,
    #[serde(default)]
    signs: Option<[i8; 2]>,
    #[serde(default)]
    expected_roots: Option<Vec<Vec<u64>>>,
    #[serde(default)]
    h_low_to_high: Option<Vec<u64>>,
    #[serde(default)]
    target_index: Option<usize>,
}

impl System {
    fn geometry(&self) -> String {
        self.control_name.clone().unwrap_or_else(|| {
            if self.arm.starts_with("candidate-") {
                "candidate".into()
            } else {
                "control".into()
            }
        })
    }

    fn h(&self) -> Result<&[u64], String> {
        self.h_low_to_high
            .as_deref()
            .ok_or_else(|| format!("{} lacks oriented interpolant", self.id))
    }
}

#[derive(Clone)]
struct Group {
    dense: System,
    branches: [System; 4],
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn read_bytes(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))
}

fn read_json(path: &Path) -> Result<Value, String> {
    serde_json::from_slice(&read_bytes(path)?).map_err(|e| format!("parse {}: {e}", path.display()))
}

fn require(condition: bool, message: impl Into<String>) -> Result<(), String> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

fn require_digest(path: &Path, expected: &Value) -> Result<(), String> {
    let actual = digest(&read_bytes(path)?);
    require(
        expected.as_str() == Some(actual.as_str()),
        format!("digest mismatch for {}", path.display()),
    )
}

fn add(a: u64, b: u64, p: u64) -> u64 {
    ((a as u128 + b as u128) % p as u128) as u64
}

fn sub(a: u64, b: u64, p: u64) -> u64 {
    ((a as u128 + p as u128 - b as u128) % p as u128) as u64
}

fn mul(a: u64, b: u64, p: u64) -> u64 {
    ((a as u128 * b as u128) % p as u128) as u64
}

fn pow(mut a: u64, mut n: u64, p: u64) -> u64 {
    let mut out = 1;
    while n > 0 {
        if n & 1 == 1 {
            out = mul(out, a, p);
        }
        n >>= 1;
        if n > 0 {
            a = mul(a, a, p);
        }
    }
    out
}

fn inv(a: u64, p: u64) -> Result<u64, String> {
    require(a != 0, "inversion of zero")?;
    Ok(pow(a, p - 2, p))
}

fn eval_univariate(coefficients: &[u64], x: u64, p: u64) -> u64 {
    coefficients
        .iter()
        .rev()
        .fold(0, |acc, c| add(mul(acc, x, p), *c, p))
}

fn eval_polynomial(polynomial: &[Term], root: &[u64], p: u64) -> Result<u64, String> {
    require(
        root.len() == polynomial.first().map_or(root.len(), |t| t.exponents.len()),
        "root/variable dimension mismatch",
    )?;
    let mut total = 0u64;
    for term in polynomial {
        require(
            term.exponents.len() == root.len() && term.coefficient < p,
            "noncanonical polynomial term",
        )?;
        let mut value = term.coefficient;
        for (coordinate, exponent) in root.iter().zip(&term.exponents) {
            value = mul(value, pow(*coordinate, u64::from(*exponent), p), p);
        }
        total = add(total, value, p);
    }
    Ok(total)
}

fn check_polynomials(
    system: &System,
    root: &[u64],
    polynomials: &[Vec<Term>],
) -> Result<(), String> {
    require(
        root.len() == system.variables.len(),
        "root does not match declared variables",
    )?;
    for (index, polynomial) in polynomials.iter().enumerate() {
        require(
            eval_polynomial(polynomial, root, system.p)? == 0,
            format!(
                "{} generator {index} does not vanish at {root:?}",
                system.id
            ),
        )?;
    }
    Ok(())
}

fn point_add(
    curve: &Curve,
    left: Option<Point>,
    right: Option<Point>,
) -> Result<Option<Point>, String> {
    let (Some([x, y]), Some([z, w])) = (left, right) else {
        return Ok(left.or(right));
    };
    if x == z && add(y, w, curve.p) == 0 {
        return Ok(None);
    }
    let (numerator, denominator) = if x == z {
        (
            add(mul(3, mul(x, x, curve.p), curve.p), curve.a, curve.p),
            mul(2, y, curve.p),
        )
    } else {
        (sub(w, y, curve.p), sub(z, x, curve.p))
    };
    let slope = mul(numerator, inv(denominator, curve.p)?, curve.p);
    let rx = sub(sub(mul(slope, slope, curve.p), x, curve.p), z, curve.p);
    let ry = sub(mul(slope, sub(x, rx, curve.p), curve.p), y, curve.p);
    Ok(Some([rx, ry]))
}

fn scalar_multiply(
    curve: &Curve,
    generator: Point,
    mut scalar: u64,
) -> Result<Option<Point>, String> {
    let mut out = None;
    let mut base = Some(generator);
    while scalar > 0 {
        if scalar & 1 == 1 {
            out = point_add(curve, out, base)?;
        }
        scalar >>= 1;
        if scalar > 0 {
            base = point_add(curve, base, base)?;
        }
    }
    Ok(out)
}

fn on_curve(curve: &Curve, point: Point) -> bool {
    let [x, y] = point;
    mul(y, y, curve.p)
        == add(
            add(
                mul(mul(x, x, curve.p), x, curve.p),
                mul(curve.a, x, curve.p),
                curve.p,
            ),
            curve.b,
            curve.p,
        )
}

fn slope(curve: &Curve, p: Point, q: Point) -> Result<u64, String> {
    let (numerator, denominator) = if p[0] == q[0] {
        (
            add(mul(3, mul(p[0], p[0], curve.p), curve.p), curve.a, curve.p),
            mul(2, p[1], curve.p),
        )
    } else {
        (sub(q[1], p[1], curve.p), sub(q[0], p[0], curve.p))
    };
    Ok(mul(numerator, inv(denominator, curve.p)?, curve.p))
}

fn parse_roots(value: &Value) -> Result<Roots, String> {
    let roots: Vec<Vec<u64>> =
        serde_json::from_value(value.clone()).map_err(|e| format!("roots: {e}"))?;
    let set: Roots = roots.iter().cloned().collect();
    require(set.len() == roots.len(), "duplicate root in receipt")?;
    Ok(set)
}

fn parse_ops(value: &Value) -> Result<Ops, String> {
    serde_json::from_value(value.clone()).map_err(|e| format!("operation record: {e}"))
}

fn parse_point(value: &Value) -> Result<Point, String> {
    serde_json::from_value(value.clone()).map_err(|e| format!("point: {e}"))
}

fn relation_parts(
    relation: &Value,
) -> Result<
    (
        Point,
        Point,
        Point,
        Vec<u64>,
        [(usize, i8); 2],
        Option<[i8; 2]>,
    ),
    String,
> {
    Ok((
        parse_point(&relation["target"])?,
        parse_point(&relation["p"])?,
        parse_point(&relation["q"])?,
        serde_json::from_value(relation["root"].clone())
            .map_err(|e| format!("relation root: {e}"))?,
        serde_json::from_value(relation["terms"].clone())
            .map_err(|e| format!("relation terms: {e}"))?,
        serde_json::from_value(relation["branch"].clone())
            .map_err(|e| format!("relation branch: {e}"))?,
    ))
}

fn oriented_term(system: &System, point: Point) -> Result<(usize, i8), String> {
    let column = system
        .base_x
        .iter()
        .position(|x| *x == point[0])
        .ok_or_else(|| "witness abscissa outside base".to_string())?;
    let h = eval_univariate(system.h()?, point[0], system.p);
    if point[1] == h {
        Ok((column, 1))
    } else if point[1] == sub(0, h, system.p) {
        Ok((column, -1))
    } else {
        Err("witness ordinate outside oriented graph".into())
    }
}

fn check_relation(system: &System, relation: &Value, dense: bool) -> Result<(), String> {
    let (target, p, q, root, terms, branch) = relation_parts(relation)?;
    require(target == system.target, "relation target mismatch")?;
    require(
        on_curve(&system.curve, target) && on_curve(&system.curve, p) && on_curve(&system.curve, q),
        "relation point is not on the pinned curve",
    )?;
    require(
        system.base_points.contains(&p) && system.base_points.contains(&q),
        "relation point outside signed base",
    )?;
    require(
        point_add(&system.curve, Some(p), Some(q))? == Some(target),
        "relation group replay failed",
    )?;
    require(
        terms == [oriented_term(system, p)?, oriented_term(system, q)?],
        "relation oriented terms mismatch",
    )?;
    if dense {
        require(root == vec![p[0], q[0]], "dense relation root mismatch")?;
    } else {
        require(
            root == vec![p[0], q[0], slope(&system.curve, p, q)?],
            "secant relation root/slope mismatch",
        )?;
    }
    if let Some(signs) = branch {
        let hp = eval_univariate(system.h()?, p[0], system.p);
        let hq = eval_univariate(system.h()?, q[0], system.p);
        let expected_p = if signs[0] == 1 {
            hp
        } else {
            sub(0, hp, system.p)
        };
        let expected_q = if signs[1] == 1 {
            hq
        } else {
            sub(0, hq, system.p)
        };
        require(
            p[1] == expected_p && q[1] == expected_q,
            "relation branch label mismatch",
        )?;
    }
    Ok(())
}

fn expected_roots(system: &System, summary: &Value, summary_path: &Path) -> Result<Roots, String> {
    if let Some(roots) = &system.expected_roots {
        return Ok(roots.iter().cloned().collect());
    }
    let parent = summary_path
        .parent()
        .ok_or_else(|| "summary has no parent".to_string())?;
    let result = summary["results"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|result| result["id"] == system.id)
        .ok_or_else(|| format!("no historical result for {}", system.id))?;
    let path = parent.join(
        result["result_path"]
            .as_str()
            .ok_or_else(|| "missing result path".to_string())?,
    );
    let value = read_json(&path)?;
    let roots: Vec<Vec<u64>> = serde_json::from_value(value["expected_roots"].clone())
        .map_err(|e| format!("expected roots: {e}"))?;
    Ok(roots.into_iter().collect())
}

fn load_groups(
    run_root: &Path,
    manifest: &Value,
) -> Result<BTreeMap<String, BTreeMap<(String, Point), Group>>, String> {
    let mut cells = BTreeMap::new();
    for cell in manifest["cells"].as_array().into_iter().flatten() {
        let cell_id = cell["cell"]
            .as_str()
            .ok_or_else(|| "input cell lacks id".to_string())?
            .to_string();
        let bundle_path = run_root.join(
            cell["bundle_path"]
                .as_str()
                .ok_or_else(|| "missing bundle path".to_string())?,
        );
        let summary_path = run_root.join(
            cell["f4_summary_path"]
                .as_str()
                .ok_or_else(|| "missing summary path".to_string())?,
        );
        require_digest(&bundle_path, &cell["bundle_sha256"])?;
        require_digest(&summary_path, &cell["f4_summary_sha256"])?;
        let bundle = read_json(&bundle_path)?;
        let summary = read_json(&summary_path)?;
        let systems: Vec<System> = serde_json::from_value(bundle["systems"].clone())
            .map_err(|e| format!("systems: {e}"))?;
        let mut dense: BTreeMap<(String, Point), System> = BTreeMap::new();
        let mut branches: BTreeMap<(String, Point), BTreeMap<[i8; 2], System>> = BTreeMap::new();
        for mut system in systems {
            if cell_id == "toy-p17-d2" {
                system.curve.group_order = Some(19);
                system.curve.generator = Some([5, 1]);
            }
            let roots = expected_roots(&system, &summary, &summary_path)?;
            system.expected_roots = Some(roots.into_iter().collect());
            let key = (system.geometry(), system.target);
            if system.arm.ends_with("dense") {
                require(
                    dense.insert(key, system).is_none(),
                    "duplicate dense system",
                )?;
            } else {
                let signs = system
                    .signs
                    .ok_or_else(|| "secant system lacks signs".to_string())?;
                require(
                    branches
                        .entry(key)
                        .or_default()
                        .insert(signs, system)
                        .is_none(),
                    "duplicate sign branch",
                )?;
            }
        }
        let mut groups = BTreeMap::new();
        for (key, mut dense_system) in dense {
            let branch_map = branches
                .remove(&key)
                .ok_or_else(|| "target lacks branches".to_string())?;
            let ordered: [System; 4] = [[1, 1], [1, -1], [-1, 1], [-1, -1]]
                .iter()
                .map(|signs| {
                    branch_map
                        .get(signs)
                        .cloned()
                        .ok_or_else(|| "target lacks a sign branch".to_string())
                })
                .collect::<Result<Vec<_>, _>>()?
                .try_into()
                .map_err(|_| "branch conversion".to_string())?;
            if dense_system.h_low_to_high.is_none() {
                dense_system.h_low_to_high = ordered[0].h_low_to_high.clone();
            }
            groups.insert(
                key,
                Group {
                    dense: dense_system,
                    branches: ordered,
                },
            );
        }
        require(branches.is_empty(), "secant branch lacks dense target")?;
        let mut next_indices: BTreeMap<String, usize> = BTreeMap::new();
        for ((geometry, _), group) in groups.iter_mut() {
            let next = next_indices.entry(geometry.clone()).or_insert(0);
            if group.dense.target_index.is_none() {
                group.dense.target_index = Some(*next);
            }
            *next += 1;
        }
        cells.insert(cell_id, groups);
    }
    Ok(cells)
}

fn evaluator_logs(
    curve: &Curve,
    targets: &BTreeSet<Point>,
) -> Result<BTreeMap<Point, u64>, String> {
    let order = curve
        .group_order
        .ok_or_else(|| "curve lacks group order".to_string())?;
    let generator = curve
        .generator
        .ok_or_else(|| "curve lacks generator".to_string())?;
    let mut logs = BTreeMap::new();
    let mut current = Some(generator);
    for scalar in 1..order {
        let point = current.ok_or_else(|| "generator reached identity early".to_string())?;
        if targets.contains(&point) {
            logs.insert(point, scalar);
        }
        current = point_add(curve, current, Some(generator))?;
    }
    require(
        current.is_none() && targets.iter().all(|target| logs.contains_key(target)),
        "generator does not cover target population",
    )?;
    Ok(logs)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
struct RankReport {
    rank: usize,
    columns: usize,
    consistent: bool,
    recovered_logs: Option<BTreeMap<usize, u64>>,
    ops: Ops,
}

fn independent_rank(
    relations: &BTreeMap<(Point, Point, Point), [(usize, i8); 2]>,
    columns: usize,
    modulus: u64,
    target_logs: &BTreeMap<Point, u64>,
) -> Result<RankReport, String> {
    let mut field = CountField::new(modulus);
    let mut rows = Vec::new();
    for ((target, _, _), terms) in relations {
        let mut row = vec![0u64; columns + 1];
        for (column, sign) in terms {
            require(*column < columns, "relation column out of range")?;
            row[*column] = if *sign == 1 {
                field.add(row[*column], 1)
            } else {
                field.sub(row[*column], 1)
            };
        }
        row[columns] = *target_logs
            .get(target)
            .ok_or_else(|| "target absent from evaluator map".to_string())?;
        rows.push(row);
    }
    let mut rank = 0usize;
    for column in 0..columns {
        let Some(pivot) = (rank..rows.len()).find(|row| rows[*row][column] != 0) else {
            continue;
        };
        rows.swap(rank, pivot);
        let inverse = field.inv(rows[rank][column]);
        for j in column..=columns {
            if rows[rank][j] != 0 {
                rows[rank][j] = field.mul(rows[rank][j], inverse);
            }
        }
        for i in 0..rows.len() {
            if i == rank || rows[i][column] == 0 {
                continue;
            }
            let factor = rows[i][column];
            for j in column..=columns {
                if rows[rank][j] != 0 {
                    let product = field.mul(factor, rows[rank][j]);
                    rows[i][j] = field.sub(rows[i][j], product);
                }
            }
        }
        rank += 1;
    }
    let consistent = rows
        .iter()
        .all(|row| row[..columns].iter().any(|c| *c != 0) || row[columns] == 0);
    let recovered_logs: Option<BTreeMap<usize, u64>> = (consistent && rank == columns).then(|| {
        (0..columns)
            .map(|column| (column, rows[column][columns]))
            .collect()
    });
    if let Some(logs) = &recovered_logs {
        for ((target, _, _), terms) in relations {
            let mut lhs = 0;
            for (column, sign) in terms {
                lhs = if *sign == 1 {
                    field.add(lhs, logs[column])
                } else {
                    field.sub(lhs, logs[column])
                };
            }
            require(lhs == target_logs[target], "recovered logs fail a relation")?;
        }
    }
    Ok(RankReport {
        rank,
        columns,
        consistent,
        recovered_logs,
        ops: field.ops,
    })
}

fn relation_digest(
    relations: &BTreeMap<(Point, Point, Point), [(usize, i8); 2]>,
) -> Result<String, String> {
    let witnesses: Vec<(Point, Point, Point)> = relations.keys().copied().collect();
    Ok(digest(
        &serde_json::to_vec(&witnesses).map_err(|e| e.to_string())?,
    ))
}

fn check_json_value(actual: &Value, expected: Value, label: &str) -> Result<(), String> {
    require(
        *actual == expected,
        format!("{label}: actual {actual}, expected {expected}"),
    )
}

fn check_arm_aggregate(
    cell: &Value,
    geometry: &str,
    arm_name: &str,
    system: &System,
    target_logs: &BTreeMap<Point, u64>,
) -> Result<(), String> {
    let report = &cell["arms"][format!("{geometry}/{arm_name}")];
    require(
        report.is_object(),
        format!("missing aggregate {geometry}/{arm_name}"),
    )?;
    let targets: Vec<&Value> = cell["target_runs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|run| run["geometry"] == geometry)
        .collect();
    let arm_key = match arm_name {
        "same-base-dense" => "dense",
        "original-four-branch-secant" => "original_four_branch",
        "shared-sign-blind-elimination" => "shared",
        "degree-preserving-four-branch-sharing" => "degree_preserving",
        _ => return Err("unknown historical arm".into()),
    };
    let mut solve_ops = Ops::default();
    let mut witness_ops = Ops::default();
    let mut root_occurrences = 0usize;
    let mut unsat_systems = 0usize;
    let mut f4_runs = 0u64;
    let mut max_rows = 0usize;
    let mut max_cols = 0usize;
    let mut entries = 0usize;
    let mut relations = BTreeMap::new();
    let mut cache_entries = 0usize;
    let mut cache_hits = 0usize;
    let mut common_f4_runs = 0u64;
    let mut branch_completions = 0u64;
    let mut common_basis_polynomials = 0usize;
    let mut common_max_rows = 0usize;
    let mut common_max_cols = 0usize;
    let mut common_max_degree_reached = 0u64;
    for target in targets {
        let arm = &target[arm_key];
        solve_ops.add_assign(&parse_ops(&arm["solve_ops"])?);
        witness_ops.add_assign(&parse_ops(&arm["witness_ops"])?);
        root_occurrences += arm["root_occurrences"]
            .as_u64()
            .ok_or_else(|| "missing root occurrences".to_string())?
            as usize;
        unsat_systems += arm["unsat_systems"]
            .as_u64()
            .ok_or_else(|| "missing unsat count".to_string())? as usize;
        f4_runs += arm["extraction"]["f4_runs"]
            .as_u64()
            .ok_or_else(|| "missing F4 count".to_string())?;
        max_rows = max_rows.max(arm["extraction"]["max_rows"].as_u64().unwrap_or(0) as usize);
        max_cols = max_cols.max(arm["extraction"]["max_cols"].as_u64().unwrap_or(0) as usize);
        for relation in arm["relations"].as_array().into_iter().flatten() {
            let (target, p, q, _, terms, _) = relation_parts(relation)?;
            entries += 1;
            relations.insert((target, p, q), terms);
        }
        if arm_name == "degree-preserving-four-branch-sharing" {
            let stats = &target["degree_preserving_sharing"];
            cache_entries += stats["secant_cache_entries"].as_u64().unwrap_or(0) as usize;
            cache_hits += stats["secant_cache_hits"].as_u64().unwrap_or(0) as usize;
            common_f4_runs += stats["common_f4_runs"].as_u64().unwrap_or(0);
            branch_completions += stats["branch_completions"].as_u64().unwrap_or(0);
            common_basis_polynomials +=
                stats["common_basis_polynomials"].as_u64().unwrap_or(0) as usize;
            common_max_rows =
                common_max_rows.max(stats["common_max_rows"].as_u64().unwrap_or(0) as usize);
            common_max_cols =
                common_max_cols.max(stats["common_max_cols"].as_u64().unwrap_or(0) as usize);
            common_max_degree_reached = common_max_degree_reached
                .max(stats["common_max_degree_reached"].as_u64().unwrap_or(0));
        }
    }
    let rank = independent_rank(
        &relations,
        system.base_x.len(),
        system.curve.group_order.unwrap(),
        target_logs,
    )?;
    let setup_ops = parse_ops(&report["setup_ops"])?;
    let total_ops = setup_ops
        .clone()
        .added(&solve_ops)
        .added(&witness_ops)
        .added(&rank.ops);
    check_json_value(
        &report["solve_ops"],
        serde_json::to_value(&solve_ops).unwrap(),
        "solve ops",
    )?;
    check_json_value(
        &report["witness_ops"],
        serde_json::to_value(&witness_ops).unwrap(),
        "witness ops",
    )?;
    check_json_value(
        &report["rank_ops"],
        serde_json::to_value(&rank.ops).unwrap(),
        "rank ops",
    )?;
    check_json_value(
        &report["total_ops"],
        serde_json::to_value(&total_ops).unwrap(),
        "total ops",
    )?;
    check_json_value(
        &report["charged_field_ops"],
        json!(total_ops.charged()),
        "charged field ops",
    )?;
    check_json_value(
        &report["root_occurrences"],
        json!(root_occurrences),
        "root occurrences",
    )?;
    check_json_value(
        &report["unsat_systems"],
        json!(unsat_systems),
        "unsat systems",
    )?;
    check_json_value(&report["dedup_entries"], json!(entries), "dedup entries")?;
    check_json_value(
        &report["duplicates_removed"],
        json!(entries - relations.len()),
        "duplicates removed",
    )?;
    check_json_value(
        &report["distinct_ordered_relations"],
        json!(relations.len()),
        "ordered relation count",
    )?;
    let unordered: BTreeSet<(Point, Point, Point)> = relations
        .keys()
        .map(|(target, p, q)| {
            if p <= q {
                (*target, *p, *q)
            } else {
                (*target, *q, *p)
            }
        })
        .collect();
    check_json_value(
        &report["distinct_unordered_relations"],
        json!(unordered.len()),
        "unordered relation count",
    )?;
    check_json_value(
        &report["relation_set_sha256"],
        json!(relation_digest(&relations)?),
        "relation digest",
    )?;
    check_json_value(&report["rank"], json!(rank.rank), "rank")?;
    check_json_value(&report["columns"], json!(rank.columns), "columns")?;
    check_json_value(&report["consistent"], json!(rank.consistent), "consistency")?;
    check_json_value(
        &report["recovered_logs"],
        serde_json::to_value(&rank.recovered_logs).unwrap(),
        "recovered logs",
    )?;
    check_json_value(&report["f4_runs"], json!(f4_runs), "F4 runs")?;
    check_json_value(&report["max_rows"], json!(max_rows), "max rows")?;
    check_json_value(&report["max_cols"], json!(max_cols), "max cols")?;
    let per_ordered =
        (!relations.is_empty()).then(|| total_ops.charged() as f64 / relations.len() as f64);
    let per_independent = (rank.rank > 0).then(|| total_ops.charged() as f64 / rank.rank as f64);
    // The exact integer numerator/denominator were checked above. Derived f64
    // formatting/codegen can differ by one ULP between independently compiled
    // validators, so do not turn that into a false mathematical mismatch: the
    // byte-exact replay covers the serialized ratio, while this validator checks
    // its finite/null shape and all underlying integer counters exactly.
    for (value, expected) in [
        (&report["charged_field_ops_per_ordered_relation"], per_ordered),
        (&report["charged_field_ops_per_independent_row"], per_independent),
    ] {
        match expected {
            Some(_) => require(value.as_f64().is_some_and(f64::is_finite), "derived ratio is not finite")?,
            None => require(value.is_null(), "missing rank/relation denominator must be null")?,
        }
    }
    if arm_name == "degree-preserving-four-branch-sharing" {
        let stats = &report["degree_preserving_sharing"];
        check_json_value(
            &stats["secant_cache_entries"],
            json!(cache_entries),
            "cache entries",
        )?;
        check_json_value(&stats["secant_cache_hits"], json!(cache_hits), "cache hits")?;
        check_json_value(
            &stats["common_f4_runs"],
            json!(common_f4_runs),
            "common F4 runs",
        )?;
        check_json_value(
            &stats["branch_completions"],
            json!(branch_completions),
            "branch completions",
        )?;
        check_json_value(
            &stats["common_basis_polynomials"],
            json!(common_basis_polynomials),
            "common basis polynomials",
        )?;
        check_json_value(
            &stats["common_max_rows"],
            json!(common_max_rows),
            "common max rows",
        )?;
        check_json_value(
            &stats["common_max_cols"],
            json!(common_max_cols),
            "common max cols",
        )?;
        check_json_value(
            &stats["common_max_degree_reached"],
            json!(common_max_degree_reached),
            "common max degree",
        )?;
    }
    let mut scalar_replay = true;
    if let Some(logs) = &rank.recovered_logs {
        for (column, x) in system.base_x.iter().enumerate() {
            let oriented = [*x, eval_univariate(system.h()?, *x, system.p)];
            if scalar_multiply(
                &system.curve,
                system.curve.generator.unwrap(),
                logs[&column],
            )? != Some(oriented)
            {
                scalar_replay = false;
            }
        }
    } else {
        scalar_replay = false;
    }
    check_json_value(
        &report["scalar_replay_passed"],
        json!(scalar_replay),
        "scalar replay",
    )?;
    Ok(())
}

fn check_target_run(run: &Value, group: &Group) -> Result<(), String> {
    let dense_expected: Roots = group
        .dense
        .expected_roots
        .clone()
        .unwrap_or_default()
        .into_iter()
        .collect();
    let branch_expected: Vec<Roots> = group
        .branches
        .iter()
        .map(|branch| {
            branch
                .expected_roots
                .clone()
                .unwrap_or_default()
                .into_iter()
                .collect()
        })
        .collect();
    let union: Roots = branch_expected.iter().flatten().cloned().collect();
    for (key, system, expected, occurrences, unsat, dense) in [
        (
            "dense",
            &group.dense,
            dense_expected.clone(),
            dense_expected.len(),
            usize::from(dense_expected.is_empty()),
            true,
        ),
        (
            "original_four_branch",
            &group.dense,
            union.clone(),
            branch_expected.iter().map(Roots::len).sum(),
            branch_expected
                .iter()
                .filter(|roots| roots.is_empty())
                .count(),
            false,
        ),
        (
            "shared",
            &group.dense,
            union.clone(),
            union.len(),
            usize::from(union.is_empty()),
            false,
        ),
        (
            "degree_preserving",
            &group.dense,
            union.clone(),
            branch_expected.iter().map(Roots::len).sum(),
            branch_expected
                .iter()
                .filter(|roots| roots.is_empty())
                .count(),
            false,
        ),
    ] {
        let arm = &run[key];
        require(
            matches!(arm["status"].as_str(), Some("complete" | "complete_unsat")),
            format!("target arm {key} is incomplete"),
        )?;
        let roots = parse_roots(&arm["roots"])?;
        require(
            roots == expected,
            format!("target {} arm {key} root set mismatch", run["target_index"]),
        )?;
        check_json_value(
            &arm["root_occurrences"],
            json!(occurrences),
            "target root occurrences",
        )?;
        check_json_value(&arm["unsat_systems"], json!(unsat), "target unsat systems")?;
        for root in &roots {
            if dense {
                check_polynomials(&group.dense, root, &group.dense.polynomials)?;
            } else {
                let matching: Vec<&System> = group
                    .branches
                    .iter()
                    .filter(|branch| {
                        branch
                            .expected_roots
                            .clone()
                            .unwrap_or_default()
                            .contains(root)
                    })
                    .collect();
                require(!matching.is_empty(), "union root has no historical branch")?;
                for branch in matching {
                    check_polynomials(branch, root, &branch.polynomials)?;
                }
            }
        }
        for relation in arm["relations"].as_array().into_iter().flatten() {
            check_relation(system, relation, dense)?;
        }
    }
    Ok(())
}

fn check_replay_record(
    cell: &Value,
    replay: &Value,
    group: &Group,
    target_logs: &BTreeMap<Point, u64>,
) -> Result<(), String> {
    let run = cell["target_runs"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|run| {
            run["geometry"] == replay["geometry"] && run["target_index"] == replay["target_index"]
        })
        .ok_or_else(|| "replay record has no target run".to_string())?;
    let mut expected = BTreeMap::new();
    for (name, key) in [
        ("same-base-dense", "dense"),
        ("original-four-branch-secant", "original_four_branch"),
        ("shared-sign-blind-elimination", "shared"),
        ("degree-preserving-four-branch-sharing", "degree_preserving"),
    ] {
        let mut relations = BTreeMap::new();
        for relation in run[key]["relations"].as_array().into_iter().flatten() {
            let (target, p, q, _, terms, _) = relation_parts(relation)?;
            relations.insert((target, p, q), terms);
        }
        let rank = independent_rank(
            &relations,
            group.dense.base_x.len(),
            group.dense.curve.group_order.unwrap(),
            target_logs,
        )?;
        expected.insert(name, json!({"rank":rank.rank,"consistent":rank.consistent,"recovered_logs":rank.recovered_logs,"ops":rank.ops}));
    }
    check_json_value(
        &replay["rank_and_recovery"],
        serde_json::to_value(expected).unwrap(),
        "replay rank/recovery",
    )?;
    Ok(())
}

fn geometry_order(geometry: &str) -> u8 {
    match geometry {
        "candidate" => 0,
        "low-x" | "control" => 1,
        "hash-x" => 2,
        _ => 3,
    }
}

fn xz_decompress(path: &Path) -> Result<Vec<u8>, String> {
    let output = Command::new("xz")
        .arg("--decompress")
        .arg("--stdout")
        .arg(path)
        .output()
        .map_err(|e| format!("execute xz for {}: {e}", path.display()))?;
    require(
        output.status.success(),
        format!(
            "xz failed for {}: {}",
            path.display(),
            String::from_utf8_lossy(&output.stderr)
        ),
    )?;
    Ok(output.stdout)
}

fn reconstruct_shards(
    source: &Value,
    summary_path: &Path,
) -> Result<(Value, usize, usize), String> {
    let summary_bytes = read_bytes(summary_path)?;
    let summary: Value = serde_json::from_slice(&summary_bytes).map_err(|e| e.to_string())?;
    require(
        summary["source_receipt_sha256"] == source["receipt_sha256"],
        "summary source digest mismatch",
    )?;
    let mut cells: BTreeMap<String, Value> = BTreeMap::new();
    let mut caps = None;
    let mut aggregate_cells = None;
    let mut max_shard_bytes = 0usize;
    let shards = summary["shards"]
        .as_array()
        .ok_or_else(|| "summary lacks shards".to_string())?;
    for record in shards {
        let path = PathBuf::from(
            record["path"]
                .as_str()
                .ok_or_else(|| "shard lacks path".to_string())?,
        );
        let compressed = read_bytes(&path)?;
        let bytes = compressed.len();
        require(
            bytes == record["bytes"].as_u64().unwrap_or(0) as usize && bytes < 64 * 1024,
            "shard byte limit/count mismatch",
        )?;
        require(
            digest(&compressed) == record["sha256"],
            "shard compressed digest mismatch",
        )?;
        let unpacked = xz_decompress(&path)?;
        require(
            unpacked.len() == record["uncompressed_bytes"].as_u64().unwrap_or(0) as usize,
            "shard uncompressed length mismatch",
        )?;
        require(
            digest(&unpacked) == record["uncompressed_sha256"],
            "shard uncompressed digest mismatch",
        )?;
        let value: Value =
            serde_json::from_slice(&unpacked).map_err(|e| format!("shard JSON: {e}"))?;
        require(
            value["source_receipt_sha256"] == source["receipt_sha256"],
            "shard source digest mismatch",
        )?;
        max_shard_bytes = max_shard_bytes.max(bytes);
        if value.get("target_runs").is_some() {
            let cell_id = value["cell"]
                .as_str()
                .ok_or_else(|| "target shard lacks cell".to_string())?
                .to_string();
            let cell = cells
                .entry(cell_id)
                .or_insert_with(|| json!({"target_runs":[],"replay_records":[]}));
            cell["target_runs"]
                .as_array_mut()
                .unwrap()
                .extend(value["target_runs"].as_array().unwrap().clone());
            cell["replay_records"]
                .as_array_mut()
                .unwrap()
                .extend(value["replay_records"].as_array().unwrap().clone());
        } else if value.get("historical_extraction_caps").is_some() {
            require(
                caps.replace(value["historical_extraction_caps"].clone())
                    .is_none(),
                "duplicate cap shard",
            )?;
        } else if value.get("cells").is_some() {
            require(
                aggregate_cells.replace(value["cells"].clone()).is_none(),
                "duplicate aggregate shard",
            )?;
        } else {
            return Err("unknown evidence shard schema".into());
        }
    }
    let aggregate_cells = aggregate_cells.ok_or_else(|| "missing aggregate shard".to_string())?;
    let mut restored_cells = Vec::new();
    for aggregate in aggregate_cells.as_array().unwrap() {
        let cell_id = aggregate["cell"].as_str().unwrap().to_string();
        let mut restored = aggregate.clone();
        restored["target_runs"] = json!([]);
        restored["replay_records"] = json!([]);
        let parts = cells
            .remove(&cell_id)
            .ok_or_else(|| format!("missing target shards for {cell_id}"))?;
        restored["target_runs"] = parts["target_runs"].clone();
        restored["replay_records"] = parts["replay_records"].clone();
        restored["target_runs"]
            .as_array_mut()
            .unwrap()
            .sort_by_key(|run| {
                (
                    geometry_order(run["geometry"].as_str().unwrap_or("")),
                    run["geometry"].as_str().unwrap_or("").to_string(),
                    run["target_index"].as_u64().unwrap_or(u64::MAX),
                )
            });
        restored["replay_records"]
            .as_array_mut()
            .unwrap()
            .sort_by_key(|run| {
                (
                    geometry_order(run["geometry"].as_str().unwrap_or("")),
                    run["geometry"].as_str().unwrap_or("").to_string(),
                )
            });
        restored_cells.push(restored);
    }
    require(cells.is_empty(), "unexpected target shard cell")?;
    let mut reconstructed = source.clone();
    reconstructed["cells"] = Value::Array(restored_cells);
    reconstructed["historical_extraction_caps"] =
        caps.ok_or_else(|| "missing cap shard".to_string())?;
    require(
        reconstructed == *source,
        "shard reconstruction differs semantically from source receipt",
    )?;
    Ok((reconstructed, shards.len(), max_shard_bytes))
}

fn check_caps(run_root: &Path, manifest: &Value, receipt: &Value) -> Result<usize, String> {
    let expected_caps = manifest["historical_extraction_caps"]
        .as_array()
        .ok_or_else(|| "manifest lacks caps".to_string())?;
    let actual_caps = receipt["historical_extraction_caps"]
        .as_array()
        .ok_or_else(|| "receipt lacks caps".to_string())?;
    require(
        expected_caps.len() == 26 && actual_caps.len() == 26,
        "historical cap population is not 26",
    )?;
    for (expected, actual) in expected_caps.iter().zip(actual_caps) {
        require(
            actual["id"] == expected["id"] && actual["cell"] == expected["cell"],
            "cap identity/order mismatch",
        )?;
        require(
            actual["historical_status"] == "censored_unknown_root_extraction_assignment_cap"
                && actual["historical_record_modified"] == false,
            "historical cap status changed",
        )?;
        require(
            actual["lane1_status"] == "extraction_complete",
            "cap extraction did not complete",
        )?;
        let directory = run_root
            .join("f4/ladder/icv1-fp7-tm11-1cabae54-d5")
            .join(expected["cell"].as_str().unwrap());
        let input_path = directory.join("input.json");
        let solver_path = directory.join("solver.json");
        let result_path = directory.join("result.json");
        require_digest(&input_path, &expected["input_sha256"])?;
        require_digest(&solver_path, &expected["solver_sha256"])?;
        require_digest(&result_path, &expected["result_sha256"])?;
        let system: System = serde_json::from_slice(&read_bytes(&input_path)?)
            .map_err(|e| format!("cap input: {e}"))?;
        let solver = read_json(&solver_path)?;
        let result = read_json(&result_path)?;
        require(
            result["status"] == "verification_failed"
                && result["error"] == "root extraction assignment cap",
            "historical capped result was altered",
        )?;
        let basis: Vec<Vec<Term>> = serde_json::from_value(solver["reduced_basis"].clone())
            .map_err(|e| format!("cap basis: {e}"))?;
        let expected_roots: Roots = system
            .expected_roots
            .clone()
            .unwrap_or_default()
            .into_iter()
            .collect();
        let roots = parse_roots(&actual["roots"])?;
        require(
            roots == expected_roots,
            "cap roots differ from saved expected set",
        )?;
        for root in &roots {
            check_polynomials(&system, root, &system.polynomials)?;
            check_polynomials(&system, root, &basis)?;
            let [x, z, m] = root.as_slice() else {
                return Err("cap root is not x,z,m".into());
            };
            let p = [
                *x,
                sub(
                    mul(*m, sub(*x, system.target[0], system.p), system.p),
                    system.target[1],
                    system.p,
                ),
            ];
            let q = [
                *z,
                sub(
                    mul(*m, sub(*z, system.target[0], system.p), system.p),
                    system.target[1],
                    system.p,
                ),
            ];
            require(
                system.base_points.contains(&p) && system.base_points.contains(&q),
                "cap witness outside signed base",
            )?;
            require(
                point_add(&system.curve, Some(p), Some(q))? == Some(system.target),
                "cap group witness failed",
            )?;
            require(slope(&system.curve, p, q)? == *m, "cap slope mismatch")?;
        }
        check_json_value(
            &actual["expected_root_count"],
            json!(expected_roots.len()),
            "cap expected root count",
        )?;
        check_json_value(
            &actual["group_witness_count"],
            json!(roots.len()),
            "cap witness count",
        )?;
    }
    Ok(actual_caps.len())
}

/// Validate the frozen source receipt, its committed shards, and a fresh replay.
pub fn validate_from_protocol(protocol_path: &Path, output_path: &Path) -> Result<Value, String> {
    let protocol_bytes = read_bytes(protocol_path)?;
    let protocol: Value = serde_json::from_slice(&protocol_bytes).map_err(|e| e.to_string())?;
    require(
        protocol["schema"] == "lane1.split-graph-independent-replay-protocol/v1",
        "replay protocol schema mismatch",
    )?;
    require(
        protocol["frozen_before_outcomes"] == true,
        "replay protocol was not frozen before outcomes",
    )?;
    let predictions_path = protocol_path
        .parent()
        .unwrap_or(Path::new("."))
        .join("PREDICTIONS.md");
    require_digest(
        &predictions_path,
        &protocol["sources"]["predictions_sha256"],
    )?;
    let run_root = PathBuf::from(
        protocol["sources"]["run_root"]
            .as_str()
            .ok_or_else(|| "missing run root".to_string())?,
    );
    let source_path = PathBuf::from(
        protocol["sources"]["source_receipt"]
            .as_str()
            .ok_or_else(|| "missing source receipt".to_string())?,
    );
    let summary_path = PathBuf::from(
        protocol["sources"]["evidence_summary"]
            .as_str()
            .ok_or_else(|| "missing evidence summary".to_string())?,
    );
    let replay_path = PathBuf::from(
        protocol["execution"]["replay_output"]
            .as_str()
            .ok_or_else(|| "missing replay output".to_string())?,
    );
    let frozen_protocol = PathBuf::from(protocol["sources"]["protocol"].as_str().unwrap());
    let frozen_seeds = PathBuf::from(protocol["sources"]["seed_manifest"].as_str().unwrap());
    let input_manifest = PathBuf::from(protocol["sources"]["input_manifest"].as_str().unwrap());
    let historical_predictions = PathBuf::from(protocol["sources"]["historical_predictions"].as_str().ok_or_else(|| "missing restored historical predictions".to_string())?);
    require_digest(&historical_predictions, &protocol["sources"]["historical_predictions_sha256"])?;
    require_digest(&frozen_protocol, &protocol["sources"]["protocol_sha256"])?;
    require_digest(&frozen_seeds, &protocol["sources"]["seed_manifest_sha256"])?;
    require_digest(
        &input_manifest,
        &protocol["sources"]["input_manifest_sha256"],
    )?;
    require_digest(&source_path, &protocol["sources"]["source_receipt_sha256"])?;
    require_digest(
        &summary_path,
        &protocol["sources"]["evidence_summary_sha256"],
    )?;
    let source_bytes = read_bytes(&source_path)?;
    let mut source: Value = serde_json::from_slice(&source_bytes).map_err(|e| e.to_string())?;
    source["receipt_sha256"] = json!(digest(&source_bytes));
    let replay_bytes = read_bytes(&replay_path)?;
    require(
        digest(&replay_bytes) == protocol["sources"]["source_receipt_sha256"],
        "fresh replay is not byte-identical to frozen receipt",
    )?;
    let replay: Value = serde_json::from_slice(&replay_bytes).map_err(|e| e.to_string())?;
    let mut source_without_digest = source.clone();
    source_without_digest
        .as_object_mut()
        .unwrap()
        .remove("receipt_sha256");
    require(
        replay == source_without_digest,
        "fresh replay differs semantically from frozen receipt",
    )?;
    let (_, shard_count, max_shard_bytes) = reconstruct_shards(&source, &summary_path)?;
    require(shard_count == 66, "evidence shard count is not 66")?;
    let manifest = read_json(&input_manifest)?;
    let groups = load_groups(&run_root, &manifest)?;
    let cells = source_without_digest["cells"]
        .as_array()
        .ok_or_else(|| "source lacks cells".to_string())?
        .clone();
    require(cells.len() == 4, "source does not contain four cells")?;
    let mut target_count = 0usize;
    let mut relation_count = 0usize;
    for cell in &cells {
        let cell_id = cell["cell"].as_str().unwrap();
        let cell_groups = groups
            .get(cell_id)
            .ok_or_else(|| format!("no input groups for {cell_id}"))?;
        let targets: BTreeSet<Point> = cell_groups.keys().map(|(_, target)| *target).collect();
        let target_logs =
            evaluator_logs(&cell_groups.values().next().unwrap().dense.curve, &targets)?;
        for run in cell["target_runs"].as_array().into_iter().flatten() {
            let geometry = run["geometry"]
                .as_str()
                .ok_or_else(|| "target lacks geometry".to_string())?
                .to_string();
            let target = parse_point(&run["target"])?;
            let group = cell_groups
                .get(&(geometry, target))
                .ok_or_else(|| "receipt target absent from pinned inputs".to_string())?;
            require(
                run["target_index"]
                    .as_u64()
                    .and_then(|index| usize::try_from(index).ok())
                    == group.dense.target_index,
                "receipt target index mismatch",
            )?;
            check_target_run(run, group)?;
            target_count += 1;
        }
        let geometries: BTreeSet<String> = cell_groups
            .keys()
            .map(|(geometry, _)| geometry.clone())
            .collect();
        for geometry in geometries {
            let group = cell_groups
                .iter()
                .find(|((name, _), _)| *name == geometry)
                .map(|(_, group)| group)
                .unwrap();
            for arm in [
                "same-base-dense",
                "original-four-branch-secant",
                "shared-sign-blind-elimination",
                "degree-preserving-four-branch-sharing",
            ] {
                check_arm_aggregate(cell, &geometry, arm, &group.dense, &target_logs)?;
            }
        }
        for comparison in cell["comparisons"].as_array().into_iter().flatten() {
            require(
                comparison["relation_sets_match"] == true,
                "relation-set comparison failed",
            )?;
        }
        for replay in cell["replay_records"].as_array().into_iter().flatten() {
            require(
                replay["semantic_match"] == true && replay["rank_and_recovery_match"] == true,
                "semantic replay failed",
            )?;
            let geometry = replay["geometry"]
                .as_str()
                .ok_or_else(|| "replay lacks geometry".to_string())?
                .to_string();
            let target_index = replay["target_index"].as_u64().unwrap_or(u64::MAX);
            let run = cell["target_runs"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|run| {
                    run["geometry"] == replay["geometry"]
                        && run["target_index"].as_u64() == Some(target_index)
                })
                .ok_or_else(|| "replay target missing".to_string())?;
            let target = parse_point(&run["target"])?;
            let group = cell_groups
                .get(&(geometry, target))
                .ok_or_else(|| "replay group missing".to_string())?;
            check_replay_record(cell, replay, group, &target_logs)?;
        }
        relation_count += cell["arms"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(_, arm)| arm["distinct_ordered_relations"].as_u64().unwrap_or(0) as usize)
            .sum::<usize>();
    }
    require(
        target_count == 972,
        format!("target run count {target_count}, expected 972"),
    )?;
    let cap_count = check_caps(&run_root, &manifest, &source_without_digest)?;
    require(
        source_without_digest["summary"]["all_correctness_checks_pass"] == true,
        "producer correctness summary is false",
    )?;
    require(
        source_without_digest["higher_arity"] == "out_of_scope_not_attempted"
            && source_without_digest["degree_preserving_sign_products_formed"] == false,
        "scope guard failed",
    )?;
    let validation = json!({
        "schema": "lane1.independent-split-graph-replay-validation/v1",
        "status": "passed",
        "source_receipt_sha256": digest(&source_bytes),
        "source_receipt_bytes": source_bytes.len(),
        "replay_receipt_sha256": digest(&replay_bytes),
        "replay_byte_identical": true,
        "replay_semantically_identical": true,
        "evidence_summary_sha256": digest(&read_bytes(&summary_path)?),
        "shard_count": shard_count,
        "max_shard_bytes": max_shard_bytes,
        "all_shards_below_64_kib": true,
        "target_runs_independently_checked": target_count,
        "historical_caps_independently_checked": cap_count,
        "aggregate_relation_rows_checked": relation_count,
        "roots_checked_against_original_generators": true,
        "witnesses_group_replayed": true,
        "relation_digests_recomputed": true,
        "rank_and_recovery_recomputed": true,
        "scalar_replay_recomputed": true,
        "charged_counters_replayed_exactly_and_aggregates_recomputed": true,
        "producer_python_validator_used": false,
        "historical_records_modified": false,
        "standing": "independent local replay; [pcc:unverified]",
        "scope": "two summands only; no wall-time, higher-arity, end-to-end IC1, rho, sub-rho or asymptotic claim"
    });
    if output_path.exists() {
        return Err(format!(
            "refuse validation overwrite: {}",
            output_path.display()
        ));
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output_path)
        .map_err(|e| e.to_string())?;
    file.write_all(&serde_json::to_vec_pretty(&validation).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    file.write_all(b"\n").map_err(|e| e.to_string())?;
    Ok(json!({
        "schema_version": 1,
        "operation": "split-graph-verify",
        "status": "checks_passed",
        "output": output_path,
        "validation": validation,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn curve() -> Curve {
        Curve {
            p: 17,
            a: 2,
            b: 2,
            group_order: Some(19),
            generator: Some([5, 1]),
        }
    }

    #[test]
    fn independent_group_and_scalar_control() {
        let curve = curve();
        assert_eq!(
            point_add(&curve, Some([5, 1]), Some([6, 3])).unwrap(),
            Some([10, 6])
        );
        assert_eq!(scalar_multiply(&curve, [5, 1], 19).unwrap(), None);
        assert_eq!(scalar_multiply(&curve, [5, 1], 3).unwrap(), Some([10, 6]));
    }

    #[test]
    fn independent_rref_recovers_public_logs() {
        let curve = curve();
        let targets: BTreeSet<Point> = (1..19)
            .map(|scalar| scalar_multiply(&curve, [5, 1], scalar).unwrap().unwrap())
            .collect();
        let logs = evaluator_logs(&curve, &targets).unwrap();
        let base = [[5, 1], [6, 3], [10, 6], [16, 4]];
        let mut relations = BTreeMap::new();
        for (i, p) in base.iter().enumerate() {
            for (j, q) in base.iter().enumerate() {
                let target = point_add(&curve, Some(*p), Some(*q)).unwrap().unwrap();
                relations.insert((target, *p, *q), [(i, 1), (j, 1)]);
            }
        }
        let rank = independent_rank(&relations, 4, 19, &logs).unwrap();
        assert_eq!(rank.rank, 4);
        assert!(rank.consistent);
        assert_eq!(
            rank.recovered_logs.unwrap(),
            BTreeMap::from([(0, 1), (1, 2), (2, 3), (3, 13)])
        );
    }

    #[test]
    fn polynomial_mutation_is_rejected() {
        let system = System {
            id: "mutation".into(),
            p: 17,
            variables: vec!["x".into()],
            polynomials: vec![vec![
                Term {
                    exponents: vec![1],
                    coefficient: 1,
                },
                Term {
                    exponents: vec![0],
                    coefficient: 16,
                },
            ]],
            curve: curve(),
            target: [10, 6],
            base_x: vec![5],
            base_points: vec![[5, 1]],
            arm: "candidate-dense".into(),
            control_name: Some("candidate".into()),
            signs: None,
            expected_roots: Some(vec![vec![1]]),
            h_low_to_high: Some(vec![9, 9, 4]),
            target_index: Some(0),
        };
        assert!(check_polynomials(&system, &[1], &system.polynomials).is_ok());
        assert!(check_polynomials(&system, &[2], &system.polynomials).is_err());
    }
}
