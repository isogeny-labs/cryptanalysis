//! Bounded native auxiliary-map IC, with an explicit public-relation replay mode.
use super::{binary_hash, experiment, git_commit};
use crate::cryptanalysis::prime_auxiliary_index_calculus as aux;
use clap::{Args, ValueEnum};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum BackendArg {
    Auto,
    Scalar,
    Avx2,
    Avx512,
}
impl From<BackendArg> for aux::Backend {
    fn from(value: BackendArg) -> Self {
        match value {
            BackendArg::Auto => Self::Auto,
            BackendArg::Scalar => Self::Scalar,
            BackendArg::Avx2 => Self::Avx2,
            BackendArg::Avx512 => Self::Avx512,
        }
    }
}

#[derive(Clone, Debug, Args)]
pub struct AuxiliaryArgs {
    /// Public curve and target, with optional auxiliary curve or map fiber (JSON).
    #[arg(long)]
    pub input: PathBuf,
    /// Exact circuit backend; auto detects available SIMD, with a scalar fallback.
    #[arg(long, value_enum, default_value_t = BackendArg::Auto)]
    pub backend: BackendArg,
    /// Use batched direct subtraction without auxiliary maps. Reuse this input
    /// for a same-base control, or supply arbitrary roots without an auxiliary block.
    #[arg(long)]
    pub without_auxiliary: bool,
    /// Ordinary random-base IC with exactly this many usable signed columns.
    /// Match this to the special base's folded_columns, not its raw root count.
    #[arg(long, conflicts_with_all = ["without_auxiliary", "multiplicative_degree", "torus_depth", "replay_relations"],
        value_parser = clap::value_parser!(u32).range(1..=1_048_576))]
    pub random_base_columns: Option<u32>,
    /// Public random-base seed, independent of the --seed relation sampler.
    #[arg(long, requires = "random_base_columns")]
    pub factor_base_seed: Option<u64>,
    /// Raw random-base draw budget, including rejections (default 4194304).
    #[arg(long, requires = "random_base_columns", value_parser = clap::value_parser!(u64).range(1..))]
    pub random_base_max_draws: Option<u64>,
    /// Generate a power-map fiber of this degree (divides p-1; factors 2,3,7).
    #[arg(long, conflicts_with = "torus_depth", value_parser = clap::value_parser!(u32).range(2..=1_048_576))]
    pub multiplicative_degree: Option<u32>,
    /// Nonzero coset representative for --multiplicative-degree (default 1).
    #[arg(long, requires = "multiplicative_degree")]
    pub coset: Option<u64>,
    /// Number of x^2-2 steps for the norm-one trace factor base.
    #[arg(long, conflicts_with = "multiplicative_degree", value_parser = clap::value_parser!(u8).range(1..=20))]
    pub torus_depth: Option<u8>,
    /// Explicit primitive norm-one trace; otherwise use bounded deterministic search.
    #[arg(long, requires = "torus_depth")]
    pub torus_trace: Option<u64>,
    /// Use the norm-one subgroup trace set with terminal value 2.
    #[arg(long, requires = "torus_depth")]
    pub torus_subgroup: bool,
    /// Public coefficient sampler seed; never a target logarithm.
    #[arg(long, default_value_t = 0)]
    pub seed: u64,
    /// Signed factor-base summands per relation (2, 3, or 4).
    #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u8).range(2..=4))]
    pub summands: u8,
    /// Precompute signed pair witnesses for indexed end-to-end recovery.
    /// Preparation and memory are charged; the original direct path is retained.
    #[arg(long, conflicts_with_all = ["decompose_only", "replay_relations", "relation_yield_only"])]
    pub pair_index: bool,
    /// Pair build/probe chunk (default 64), used with --pair-index.
    #[arg(long, requires = "pair_index", value_parser = clap::value_parser!(u16).range(1..=16384))]
    pub pair_index_chunk: Option<u16>,
    /// Maximum raw pair witnesses reserved (default 4194304).
    #[arg(long, requires = "pair_index", value_parser = clap::value_parser!(u64).range(1..=4194304))]
    pub pair_index_max_pairs: Option<u64>,
    /// Processed-query cap, including failed queries and infinity targets.
    #[arg(long, default_value_t = 1_000_000)]
    pub max_queries: u64,
    /// Independent target walks sharing an inversion, 1..=1024.
    #[arg(long, default_value_t = 64, value_parser = clap::value_parser!(u16).range(1..=1024))]
    pub walk_lanes: u16,
    /// Distinct-row cap; zero chooses 4*columns+64.
    #[arg(long, default_value_t = 0)]
    pub max_relations: usize,
    /// Certificate DAG node cap.
    #[arg(long, default_value_t = 4_194_304)]
    pub max_proof_nodes: usize,
    /// Soft online deadline, checked between complete lane batches.
    #[arg(long)]
    pub max_millis: Option<u64>,
    /// Recover from existing public aG+bQ=±Fi±Fj rows (JSONL), with no search.
    /// This is certificate replay, not an attack-time or relation-yield measurement.
    #[arg(long, conflicts_with_all = ["decompose_only", "rho"])]
    pub replay_relations: Option<PathBuf>,
    /// Find a signed decomposition of Q without starting relation collection.
    #[arg(long, conflicts_with = "rho")]
    pub decompose_only: bool,
    /// Collect a fixed query prefix without early recovery or linear algebra.
    /// Compare only completed prefixes with identical --seed and --walk-lanes.
    #[arg(long, conflicts_with_all = ["decompose_only", "replay_relations", "rho"])]
    pub relation_yield_only: bool,
    /// Partition the core online interval; clock overhead is included.
    /// This is producer instrumentation, not a qualified timing result.
    #[arg(long, conflicts_with_all = ["decompose_only", "replay_relations"])]
    pub profile_phases: bool,
    /// Also run the repository's bounded batched, negation-map rho on this Q.
    #[arg(long)]
    pub rho: bool,
    /// Group-operation cap for the optional rho reference.
    #[arg(long, default_value_t = 10_000_000, value_parser = clap::value_parser!(u64).range(1..))]
    pub rho_max_ops: u64,
}

#[derive(Deserialize)]
struct Public {
    p: u64,
    a: u64,
    b: u64,
    n: u64,
    twist_nonresidue: Option<u64>,
    #[serde(rename = "P")]
    generator: [u64; 2],
    #[serde(rename = "Q")]
    target: [u64; 2],
}
#[derive(Deserialize)]
struct Map {
    r: u64,
    #[serde(rename = "A", alias = "offset")]
    offset: u64,
    #[serde(rename = "B", alias = "residue")]
    residue: u64,
}
#[derive(Deserialize)]
struct Encoding {
    p: u64,
    maps: Vec<Map>,
    terminal_c: u64,
    root_count: Option<usize>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AuxiliaryCurve {
    a: u64,
    b: u64,
    twist_nonresidue: Option<u64>,
    depth: u8,
    kernel: [u64; 2],
    fiber: [u64; 2],
}
#[derive(Deserialize)]
struct Input {
    public: Public,
    auxiliary: Option<Encoding>,
    auxiliary_curve: Option<AuxiliaryCurve>,
    #[serde(default, alias = "roots")]
    structured_roots: Vec<u64>,
}
#[derive(Deserialize)]
struct ImportedRow {
    a: u64,
    b: u64,
    i: usize,
    j: usize,
    si: i8,
    sj: i8,
}
#[derive(Deserialize)]
struct ImportedTerm {
    column: usize,
    sign: i8,
}
#[derive(Deserialize)]
struct ImportedMultiRow {
    a: u64,
    b: u64,
    terms: Vec<ImportedTerm>,
}

fn read_bounded(path: &Path) -> Result<Vec<u8>, String> {
    const LIMIT: u64 = 64 << 20;
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > LIMIT {
        return Err("input exceeds the 64 MiB envelope".into());
    }
    Ok(bytes)
}
fn row_json(row: &aux::Relation) -> Value {
    let d = row.decomposition;
    json!({"a":row.a,"b":row.b,"i":d.i,"j":d.j,"si":if d.negative_i {-1} else {1},"sj":if d.negative_j {-1} else {1}})
}
fn certificate_json(certificate: &aux::Certificate) -> Value {
    json!({"order":certificate.order,"P":certificate.generator.coordinates(),"Q":certificate.target.coordinates(),
        "scalar":certificate.scalar,"relations":certificate.relations.iter().map(row_json).collect::<Vec<_>>(),"weights":certificate.weights})
}
fn multi_row_json(row: &aux::MultiRelation) -> Value {
    let terms: Vec<Value> = row
        .decomposition
        .summands()
        .iter()
        .map(|t| json!({"column": t.index, "sign": if t.negative { -1 } else { 1 }}))
        .collect();
    json!({"a":row.a,"b":row.b,"terms":terms})
}
fn multi_certificate_json(certificate: &aux::MultiCertificate) -> Value {
    if certificate.summands == 2 {
        let rows:Vec<Value>=certificate.relations.iter().map(|row|{
            let t=row.decomposition.summands();
            json!({"a":row.a,"b":row.b,"i":t[0].index,"j":t[1].index,"si":if t[0].negative{-1}else{1},"sj":if t[1].negative{-1}else{1}})
        }).collect();
        return json!({"summands":2,"order":certificate.order,"P":certificate.generator.coordinates(),"Q":certificate.target.coordinates(),"scalar":certificate.scalar,"relations":rows,"weights":certificate.weights});
    }
    json!({"summands":certificate.summands,"order":certificate.order,"P":certificate.generator.coordinates(),"Q":certificate.target.coordinates(),
        "scalar":certificate.scalar,"relations":certificate.relations.iter().map(multi_row_json).collect::<Vec<_>>(),"weights":certificate.weights})
}
fn stats_json(stats: &aux::SearchStats) -> Value {
    json!({"queries":stats.queries,"generated_targets":stats.generated_targets,"circuit_queries":stats.circuit_queries,
        "lane_rounds":stats.lane_rounds,"relations":stats.relations,"duplicate_rows":stats.duplicate_rows,
        "matrix_rank":stats.matrix_rank,"proof_nodes":stats.proof_nodes,"backend":stats.backend.name()})
}

fn nanos(duration: Duration) -> Result<u64, String> {
    u64::try_from(duration.as_nanos()).map_err(|_| "duration exceeds u64 nanoseconds".into())
}

fn cli_costs_json(
    prepared: Duration,
    online_start: Duration,
    online_end: Duration,
    reference_start: Duration,
    reference_end: Duration,
    finished: Duration,
) -> Result<Value, String> {
    if !(prepared <= online_start
        && online_start <= online_end
        && online_end <= reference_start
        && reference_start <= reference_end
        && reference_end <= finished)
    {
        return Err("CLI accounting boundaries are not monotonic".into());
    }
    let reference = reference_end - reference_start;
    Ok(json!({
        "schema":"auxiliary-ic-cli-costs/v1","unit":"ns",
        "scope":"run-entry-through-resource-snapshot; excludes accounting serialization",
        "preparation":nanos(prepared)?,
        "before_online":nanos(online_start - prepared)?,
        "online":nanos(online_end - online_start)?,
        "reporting":nanos((reference_start - online_end) + (finished - reference_end))?,
        "reference":nanos(reference)?,"observed_total":nanos(finished)?,
        "ic_observed_total":nanos(finished - reference)?,
        "upstream_preparation":null,"process_start_exit":null,
        "independent_replay":null,"cold_total":null
    }))
}

fn phases_json(phases: &aux::SearchPhases) -> Result<Value, String> {
    let mut durations = serde_json::Map::new();
    for (name, duration) in [
        ("initialization", phases.initialization),
        ("target_walk", phases.target_walk),
        ("decomposition", phases.decomposition),
        ("row_validation", phases.row_validation),
        ("graph_recovery", phases.graph_recovery),
        ("certificate_replay", phases.certificate_replay),
        ("bookkeeping", phases.bookkeeping),
    ] {
        let ns = nanos(duration)?;
        durations.insert(name.into(), json!(ns));
    }
    let total = nanos(phases.total)?;
    Ok(json!({
        "schema":"auxiliary-ic-online-phases/v1","unit":"ns",
        "scope":"core-search-including-local-replay",
        "clock":"std::time::Instant","clock_reads":phases.clock_reads,
        "clock_overhead":"included-not-subtracted",
        "durations":durations,"total":total,"independent_replay":null
    }))
}

fn record_online_time(
    report: &mut Value,
    call_wall: Duration,
    input_validation: Duration,
    phases: Option<&aux::SearchPhases>,
) -> Result<(), String> {
    report["online_call_wall_seconds"] = json!(call_wall.as_secs_f64());
    report["online_wall_seconds"] = json!(call_wall.as_secs_f64());
    report["online_wall_ns"] = json!(nanos(call_wall)?);
    let after_input = call_wall
        .checked_sub(input_validation)
        .ok_or("target validation exceeds the caller interval")?;
    let overhead = phases
        .map(|p| {
            after_input
                .checked_sub(p.total)
                .ok_or("core phases exceed the target-dependent caller interval")
        })
        .transpose()?;
    report["online_accounting"] = json!({
        "schema":"auxiliary-ic-online-call/v1","unit":"ns",
        "scope":"target-point-validation-through-local-replay",
        "input_validation":nanos(input_validation)?,
        "core":phases.map(|p| nanos(p.total)).transpose()?,
        "call_overhead":overhead.map(nanos).transpose()?,
        "total":nanos(call_wall)?,"independent_replay":null
    });
    if let Some(phases) = phases {
        report["online_exclusive_phases"] = phases_json(phases)?;
    }
    Ok(())
}

pub fn run(args: AuxiliaryArgs) -> Result<Value, String> {
    let started = Instant::now();
    let bytes = read_bounded(&args.input)?;
    let input: Input = serde_json::from_slice(&bytes).map_err(|e| format!("public input: {e}"))?;
    if let Some(encoding) = &input.auxiliary {
        if input.public.p != encoding.p {
            return Err("target and auxiliary fields differ".into());
        }
        if encoding
            .root_count
            .is_some_and(|n| n != input.structured_roots.len())
        {
            return Err("declared root count differs from supplied roots".into());
        }
    }
    let digest = blake3::hash(&bytes).to_hex().to_string();
    match input.public.p {
        7 => execute::<3>(&args, &input, digest, started),
        31 => execute::<5>(&args, &input, digest, started),
        127 => execute::<7>(&args, &input, digest, started),
        8191 => execute::<13>(&args, &input, digest, started),
        131071 => execute::<17>(&args, &input, digest, started),
        524287 => execute::<19>(&args, &input, digest, started),
        2147483647 => execute::<31>(&args, &input, digest, started),
        2305843009213693951 => execute::<61>(&args, &input, digest, started),
        _ => Err("this solver requires a supported Mersenne prime field".into()),
    }
}

fn encoding_json(encoding: aux::FactorBaseEncoding) -> Value {
    match encoding {
        aux::FactorBaseEncoding::Direct => json!({"kind":"direct"}),
        aux::FactorBaseEncoding::Auxiliary => json!({"kind":"auxiliary"}),
        aux::FactorBaseEncoding::Multiplicative { degree, coset } => {
            json!({"kind":"multiplicative","degree":degree,"coset":coset})
        }
        aux::FactorBaseEncoding::Torus { depth, trace } => {
            json!({"kind":"torus","depth":depth,"trace":trace})
        }
        aux::FactorBaseEncoding::TorusSubgroup { depth, trace } => {
            json!({"kind":"torus-subgroup","depth":depth,"trace":trace})
        }
    }
}

fn columns_blake3<const B: u32>(base: &aux::FactorBase<B>, order: u64) -> String {
    let curve = base.curve();
    let (a, b) = curve.coefficients();
    let mut hash = blake3::Hasher::new();
    hash.update(b"auxiliary-ic-signed-columns/v1\0");
    for value in [
        curve.modulus(),
        a,
        b,
        order,
        base.representatives().len() as u64,
    ] {
        hash.update(&value.to_le_bytes());
    }
    for point in base.representatives() {
        hash.update(&point.x().to_le_bytes());
        hash.update(&point.y().to_le_bytes());
    }
    hash.finalize().to_hex().to_string()
}

fn execute<const B: u32>(
    args: &AuxiliaryArgs,
    input: &Input,
    input_hash: String,
    begin: Instant,
) -> Result<Value, String> {
    let public = &input.public;
    let mut curve = aux::Curve::<B>::new(public.a, public.b).map_err(|e| e.to_string())?;
    if let Some(d) = public.twist_nonresidue {
        curve = curve
            .quadratic_twist(d)
            .map_err(|e| format!("target twist: {e}"))?;
    }
    let generator = curve
        .point(public.generator[0], public.generator[1])
        .map_err(|e| e.to_string())?;
    if (args.without_auxiliary || args.random_base_columns.is_some())
        && !matches!(args.backend, BackendArg::Auto | BackendArg::Scalar)
    {
        return Err("direct control uses scalar group arithmetic".into());
    }
    if input.auxiliary_curve.is_some()
        && (input.auxiliary.is_some()
            || !input.structured_roots.is_empty()
            || args.random_base_columns.is_some()
            || args.multiplicative_degree.is_some()
            || args.torus_depth.is_some())
    {
        return Err("auxiliary_curve conflicts with another factor-base source".into());
    }
    let mut random_stats = None;
    let mut auxiliary_curve_metadata = None;
    let base = if let Some(columns) = args.random_base_columns {
        aux::FactorBase::random_control(
            curve,
            public.n,
            generator,
            columns as usize,
            args.factor_base_seed.unwrap_or(0),
            args.random_base_max_draws.unwrap_or(4_194_304),
        )
        .map(|(base, stats)| {
            random_stats = Some(stats);
            base
        })
    } else if let Some(degree) = args.multiplicative_degree {
        aux::FactorBase::multiplicative(curve, degree, args.coset.unwrap_or(1), args.backend.into())
    } else if let Some(depth) = args.torus_depth {
        if args.torus_subgroup {
            aux::FactorBase::torus_subgroup(curve, depth, args.torus_trace, args.backend.into())
        } else {
            aux::FactorBase::torus(curve, depth, args.torus_trace, args.backend.into())
        }
    } else if let Some(source) = &input.auxiliary_curve {
        let mut auxiliary = aux::Curve::<B>::new(source.a, source.b)
            .map_err(|e| format!("auxiliary curve: {e}"))?;
        if let Some(d) = source.twist_nonresidue {
            auxiliary = auxiliary
                .quadratic_twist(d)
                .map_err(|e| format!("auxiliary twist: {e}"))?;
        }
        let kernel = auxiliary
            .point(source.kernel[0], source.kernel[1])
            .map_err(|e| format!("auxiliary kernel: {e}"))?;
        let fiber = auxiliary
            .point(source.fiber[0], source.fiber[1])
            .map_err(|e| format!("auxiliary fiber: {e}"))?;
        let (a, b) = auxiliary.coefficients();
        auxiliary_curve_metadata = Some(json!({
            "a":a,"b":b,"source_a":source.a,"source_b":source.b,
            "twist_nonresidue":source.twist_nonresidue,"depth":source.depth,
            "kernel":source.kernel,"fiber":source.fiber,
        }));
        aux::FactorBase::from_auxiliary_curve(
            curve,
            auxiliary,
            source.depth,
            kernel,
            fiber,
            args.backend.into(),
        )
    } else if args.without_auxiliary {
        aux::FactorBase::without_maps(curve, &input.structured_roots)
    } else {
        let encoding = input
            .auxiliary
            .as_ref()
            .ok_or("auxiliary block required; use --without-auxiliary for a direct control")?;
        let maps = encoding
            .maps
            .iter()
            .map(|m| aux::AuxiliaryMap {
                r: m.r,
                offset: m.offset,
                residue: m.residue,
            })
            .collect();
        aux::FactorBase::new(
            curve,
            maps,
            encoding.terminal_c,
            &input.structured_roots,
            args.backend.into(),
        )
    }
    .map_err(|e| e.to_string())?;
    let selection_encoding = if let Some(stats) = &random_stats {
        json!({"kind":"random-subgroup","seed":stats.seed,"columns":base.representatives().len(),
            "cofactor":stats.cofactor,"max_draws":args.random_base_max_draws.unwrap_or(4_194_304)})
    } else {
        encoding_json(base.encoding())
    };
    let terminal_coordinate = base.terminal_coordinate();
    let mut filtered_columns = None;
    let base = if public.twist_nonresidue.is_some() {
        let before = base.representatives().len();
        let restricted = base
            .restrict_to_prime_torsion(public.n, generator)
            .map_err(|e| e.to_string())?;
        filtered_columns = Some(before - restricted.representatives().len());
        restricted
    } else {
        base
    };
    let base = if args.without_auxiliary && base.uses_circuit() {
        base.direct_control().map_err(|e| e.to_string())?
    } else {
        base
    };
    let (a, b) = curve.coefficients();
    let mut report = json!({
        "schema_version":2,"operation":"auxiliary-prime-field-ic","field_bits":B,"execution_class":"cpu-only",
        "input_blake3":input_hash,"binary_blake3":binary_hash(),"source_commit":git_commit(),
        "public":{"p":public.p,"a":a,"b":b,"n":public.n,"P":public.generator,"Q":public.target},
        "factor_base":{"raw_roots":base.raw_root_count(),"affine_points":base.affine_point_count(),"uses_auxiliary_maps":base.uses_auxiliary_maps(),
            "columns_blake3":columns_blake3(&base, public.n),
            "uses_circuit":base.uses_circuit(),"encoding":encoding_json(base.encoding()),
            "selection_encoding":selection_encoding,"terminal_coordinate":terminal_coordinate,
            "folded_columns":base.representatives().len(),"backend":base.backend().name()},
        "qualification":"unverified producer diagnostic; no signed independent replay or admitted performance tier",
        "configured_search":{"seed":args.seed,"summands":args.summands,"max_queries":args.max_queries,"walk_lanes":args.walk_lanes,
            "max_relations":args.max_relations,"max_proof_nodes":args.max_proof_nodes,"max_millis":args.max_millis,
            "profile_phases":args.profile_phases},
        "online_exclusive_phases":null,"online_accounting":null,"online_wall_ns":null,
        "cli_accounting":null,"qualified_speedup":null,"gpu":{"devices":[]}
    });
    if let Some(d) = public.twist_nonresidue {
        report["public"]["twist"] = json!({"nonresidue":d,"source_a":public.a,"source_b":public.b});
    }
    if let Some(removed) = filtered_columns {
        report["factor_base"]["columns_outside_target_torsion"] = json!(removed);
    }
    if let Some(source) = auxiliary_curve_metadata {
        report["factor_base"]["auxiliary_curve"] = source;
    }
    if let Some(stats) = random_stats {
        report["factor_base"]["random_preparation"] = json!({
            "sampler":"splitmix64-rejection-field-coordinates-cofactor-clear-negation-fold",
            "seed":stats.seed,"cofactor":stats.cofactor,"draws":stats.draws,
            "field_rejections":stats.field_rejections,"non_lifts":stats.non_lifts,
            "cleared_to_identity":stats.cleared_to_identity,"duplicate_columns":stats.duplicate_columns
        });
    }
    if args.decompose_only {
        let target = curve
            .point(public.target[0], public.target[1])
            .map_err(|e| e.to_string())?;
        let mut workspace = base.workspace();
        report["mode"] = json!("single-decomposition-control");
        if args.summands == 2 {
            let row = base
                .decompose(target, &mut workspace)
                .map_err(|e| e.to_string())?;
            report["status"] = json!(if row.is_some() {
                "relation_found"
            } else {
                "no_relation"
            });
            report["decomposition"] = row.map_or(
                Value::Null,
                |d| json!({"i":d.i,"j":d.j,"negative_i":d.negative_i,"negative_j":d.negative_j}),
            );
        } else {
            let row = base
                .decompose_multi(args.summands, target, &mut workspace)
                .map_err(|e| e.to_string())?;
            report["status"] = json!(if row.is_some() {
                "relation_found"
            } else {
                "no_relation"
            });
            report["decomposition"] = row.map_or(Value::Null, |d| {
                let terms: Vec<Value> = d
                    .summands()
                    .iter()
                    .map(|t| json!({"column": t.index, "sign": if t.negative { -1 } else { 1 }}))
                    .collect();
                json!({"summands": args.summands, "terms": terms})
            });
        }
        return Ok(report);
    }
    let prepared =
        aux::PreparedSolver::new(&base, public.n, generator).map_err(|e| e.to_string())?;
    let pair_begin = Instant::now();
    let pair_index = if args.pair_index {
        Some(
            aux::PairIndex::new(
                &base,
                args.pair_index_max_pairs.unwrap_or(4_194_304) as usize,
                usize::from(args.pair_index_chunk.unwrap_or(64)),
            )
            .map_err(|e| e.to_string())?,
        )
    } else {
        None
    };
    if let Some(index) = &pair_index {
        report["decomposition_oracle"] = json!("retained-signed-pair-index");
        report["pair_index"] = json!({"preparation_ns":nanos(pair_begin.elapsed())?,"setup_counts":pair_index_stats_json(index.stats()),"chunk":args.pair_index_chunk.unwrap_or(64),"max_pairs":args.pair_index_max_pairs.unwrap_or(4_194_304),"online_counts":null});
        report["factor_base"]["queries_bypass_auxiliary_maps"] = json!(true);
    }
    let prepared_at = Instant::now();
    let preparation = prepared_at.duration_since(begin);
    report["target_independent_preparation_seconds"] = json!(preparation.as_secs_f64());
    report["target_independent_preparation_ns"] = json!(nanos(preparation)?);
    if let Some(path) = &args.replay_relations {
        let target = curve
            .point(public.target[0], public.target[1])
            .map_err(|e| e.to_string())?;
        let raw = read_bounded(path)?;
        report["mode"] = json!("public-relation-certificate-replay");
        report["queries"] = Value::Null;
        report["online_wall_seconds"] = Value::Null;
        if args.summands == 2 {
            let mut rows = Vec::new();
            for (index, line) in raw
                .split(|&b| b == b'\n')
                .filter(|line| !line.is_empty())
                .enumerate()
            {
                if index >= 1_000_000 {
                    return Err("replay relation cap reached".into());
                }
                let row: ImportedRow = serde_json::from_slice(line)
                    .map_err(|e| format!("relation {}: {e}", index + 1))?;
                if ![-1, 1].contains(&row.si) || ![-1, 1].contains(&row.sj) {
                    return Err("relation signs must be -1 or 1".into());
                }
                rows.push(aux::Relation {
                    a: row.a,
                    b: row.b,
                    decomposition: aux::SignedRelation {
                        i: row.i,
                        j: row.j,
                        negative_i: row.si < 0,
                        negative_j: row.sj < 0,
                    },
                });
            }
            let certificate = prepared
                .recover_from_relations(target, &rows, args.max_proof_nodes)
                .map_err(|e| e.to_string())?;
            report["status"] = json!(if certificate.is_some() {
                "replayed"
            } else {
                "insufficient_relations"
            });
            report["producer_check_passed"] = json!(certificate.is_some());
            report["certificate"] = certificate.as_ref().map_or(Value::Null, certificate_json);
        } else {
            let mut rows = Vec::new();
            for (index, line) in raw
                .split(|&b| b == b'\n')
                .filter(|line| !line.is_empty())
                .enumerate()
            {
                if index >= 1_000_000 {
                    return Err("replay relation cap reached".into());
                }
                let row: ImportedMultiRow = serde_json::from_slice(line)
                    .map_err(|e| format!("relation {}: {e}", index + 1))?;
                let mut terms = Vec::with_capacity(row.terms.len());
                for term in row.terms {
                    if ![-1, 1].contains(&term.sign) {
                        return Err("relation signs must be -1 or 1".into());
                    }
                    terms.push(aux::SignedTerm {
                        index: term.column,
                        negative: term.sign < 0,
                    });
                }
                let decomposition =
                    aux::MultiSignedRelation::new(&terms).map_err(|e| e.to_string())?;
                rows.push(aux::MultiRelation {
                    a: row.a,
                    b: row.b,
                    decomposition,
                });
            }
            let certificate = prepared
                .recover_from_multi_relations(args.summands, target, &rows, args.max_proof_nodes)
                .map_err(|e| e.to_string())?;
            report["status"] = json!(if certificate.is_some() {
                "replayed"
            } else {
                "insufficient_relations"
            });
            report["producer_check_passed"] = json!(certificate.is_some());
            report["certificate"] = certificate
                .as_ref()
                .map_or(Value::Null, multi_certificate_json);
        }
        return Ok(report);
    }
    let config = aux::Config {
        seed: args.seed,
        max_queries: args.max_queries,
        walk_lanes: usize::from(args.walk_lanes),
        max_relations: args.max_relations,
        max_proof_nodes: args.max_proof_nodes,
        max_duration: args.max_millis.map(Duration::from_millis),
    };
    let online = Instant::now();
    let target = curve
        .point(public.target[0], public.target[1])
        .map_err(|e| e.to_string())?;
    let validated_at = Instant::now();
    let input_validation = validated_at.duration_since(online);
    if args.relation_yield_only {
        let (reason, stats, phases) = if args.summands == 2 {
            if args.profile_phases {
                prepared
                    .relation_yield_profiled(target, &config)
                    .map(|(reason, stats, phases)| (reason, stats, Some(phases)))
            } else {
                prepared
                    .relation_yield(target, &config)
                    .map(|(reason, stats)| (reason, stats, None))
            }
        } else if args.profile_phases {
            prepared
                .relation_yield_multi_profiled(args.summands, target, &config)
                .map(|(reason, stats, phases)| (reason, stats, Some(phases)))
        } else {
            prepared
                .relation_yield_multi(args.summands, target, &config)
                .map(|(reason, stats)| (reason, stats, None))
        }
        .map_err(|e| e.to_string())?;
        let online_end = Instant::now();
        record_online_time(
            &mut report,
            online_end.duration_since(online),
            input_validation,
            phases.as_ref(),
        )?;
        report["mode"] = json!("bounded-relation-yield");
        report["sampler"] = json!("splitmix64-rejection-public-coefficient-walks");
        report["status"] = json!(if reason == aux::StopReason::QueryBudget {
            "complete"
        } else {
            "incomplete"
        });
        report["stop_reason"] = json!(format!("{reason:?}"));
        report["work"] = stats_json(&stats);
        report["certificate"] = Value::Null;
        report["resources"] = experiment::resources();
        report["cli_accounting"] = cli_costs_json(
            preparation,
            online.duration_since(begin),
            online_end.duration_since(begin),
            online_end.duration_since(begin),
            online_end.duration_since(begin),
            begin.elapsed(),
        )?;
        return Ok(report);
    }
    if args.summands == 2 && pair_index.is_none() {
        let (outcome, phases) = if args.profile_phases {
            prepared
                .solve_profiled(target, &config)
                .map(|(outcome, phases)| (outcome, Some(phases)))
        } else {
            prepared
                .solve(target, &config)
                .map(|outcome| (outcome, None))
        }
        .map_err(|e| e.to_string())?;
        let online_end = Instant::now();
        record_online_time(
            &mut report,
            online_end.duration_since(online),
            input_validation,
            phases.as_ref(),
        )?;
        report["mode"] = json!("bounded-single-target-search");
        report["sampler"] = json!("splitmix64-rejection-public-coefficient-walks");
        report["work"] = stats_json(outcome.stats());
        match &outcome {
            aux::SolveOutcome::Solved { certificate, .. } => {
                report["status"] = json!("solved");
                report["producer_check_passed"] = json!(true);
                report["certificate"] = certificate_json(certificate);
            }
            aux::SolveOutcome::Exhausted { reason, .. } => {
                report["status"] = json!("incomplete");
                report["stop_reason"] = json!(format!("{reason:?}"));
                report["certificate"] = Value::Null;
                report["producer_check_passed"] = json!(false);
            }
        }
        let mut reference_start = online_end;
        let mut reference_end = online_end;
        if args.rho {
            reference_start = Instant::now();
            report["rho"] = run_rho_reference(&curve, public, generator, target, args)?;
            reference_end = Instant::now();
        }
        report["resources"] = experiment::resources();
        report["cli_accounting"] = cli_costs_json(
            preparation,
            online.duration_since(begin),
            online_end.duration_since(begin),
            reference_start.duration_since(begin),
            reference_end.duration_since(begin),
            begin.elapsed(),
        )?;
        Ok(report)
    } else {
        let (outcome, phases) = if let Some(index) = &pair_index {
            if args.profile_phases {
                prepared
                    .solve_multi_indexed_profiled(args.summands, target, &config, index)
                    .map(|(outcome, stats, phases)| {
                        report["pair_index"]["online_counts"] = pair_index_stats_json(&stats);
                        (outcome, Some(phases))
                    })
            } else {
                prepared
                    .solve_multi_indexed(args.summands, target, &config, index)
                    .map(|(outcome, stats)| {
                        report["pair_index"]["online_counts"] = pair_index_stats_json(&stats);
                        (outcome, None)
                    })
            }
        } else if args.profile_phases {
            prepared
                .solve_multi_profiled(args.summands, target, &config)
                .map(|(outcome, phases)| (outcome, Some(phases)))
        } else {
            prepared
                .solve_multi(args.summands, target, &config)
                .map(|outcome| (outcome, None))
        }
        .map_err(|e| e.to_string())?;
        let online_end = Instant::now();
        record_online_time(
            &mut report,
            online_end.duration_since(online),
            input_validation,
            phases.as_ref(),
        )?;
        report["mode"] = json!("bounded-single-target-search");
        report["sampler"] = json!("splitmix64-rejection-public-coefficient-walks");
        report["work"] = stats_json(outcome.stats());
        match &outcome {
            aux::MultiSolveOutcome::Solved { certificate, .. } => {
                report["status"] = json!("solved");
                report["producer_check_passed"] = json!(true);
                report["certificate"] = multi_certificate_json(certificate);
            }
            aux::MultiSolveOutcome::Exhausted { reason, .. } => {
                report["status"] = json!("incomplete");
                report["stop_reason"] = json!(format!("{reason:?}"));
                report["certificate"] = Value::Null;
                report["producer_check_passed"] = json!(false);
            }
        }
        let mut reference_start = online_end;
        let mut reference_end = online_end;
        if args.rho {
            reference_start = Instant::now();
            report["rho"] = run_rho_reference(&curve, public, generator, target, args)?;
            reference_end = Instant::now();
        }
        report["resources"] = experiment::resources();
        report["cli_accounting"] = cli_costs_json(
            preparation,
            online.duration_since(begin),
            online_end.duration_since(begin),
            reference_start.duration_since(begin),
            reference_end.duration_since(begin),
            begin.elapsed(),
        )?;
        Ok(report)
    }
}

fn pair_index_stats_json(stats: &aux::PairIndexStats) -> Value {
    json!({"constructed_pairs":stats.constructed_pairs,"entries":stats.entries,"collision_witnesses":stats.collision_witnesses,"generated_candidates":stats.generated_candidates,"lookups":stats.lookups,"hits":stats.hits,"cache_hits":stats.cache_hits,"group_replays":stats.group_replays})
}

fn run_rho_reference<const B: u32>(
    curve: &aux::Curve<B>,
    public: &Public,
    generator: aux::Point,
    target: aux::Point,
    args: &AuxiliaryArgs,
) -> Result<Value, String> {
    let (a, b) = curve.coefficients();
    let group = libca::Group::ec(curve.modulus(), a, b, public.n).map_err(|e| e.to_string())?;
    let options = libca::Options {
        solver: libca::Solver::Rho,
        seed: args.seed.max(1),
        threads: 1,
        max_ops: args.rho_max_ops,
        rho_max_table_entries: 1 << 20,
        ..libca::Options::default()
    };
    let start = Instant::now();
    let result = group.dlog(
        &libca::Elem::ec(public.generator[0], public.generator[1]),
        &libca::Elem::ec(public.target[0], public.target[1]),
        &options,
    );
    let recovered_at = Instant::now();
    let search_wall = recovered_at.duration_since(start);
    // Raw unqualified durations only. Complete cold accounting, admission
    // and independent replay belong to the frozen measurement harness.
    Ok(match result {
        Ok((scalar, stats)) => {
            let replayed = curve
                .mul(Some(generator), scalar)
                .map_err(|e| e.to_string())?
                == Some(target);
            let checked_at = Instant::now();
            if !replayed {
                return Err("rho public-key replay failed".into());
            }
            let total = checked_at.duration_since(start);
            json!({"status":"solved","scalar":scalar,"producer_check_passed":true,
                "online_wall_seconds":total.as_secs_f64(),"online_wall_ns":nanos(total)?,
                "online_accounting":{"unit":"ns","search":nanos(search_wall)?,
                    "local_replay":nanos(checked_at.duration_since(recovered_at))?,"total":nanos(total)?,"independent_replay":null},
                "group_ops":stats.group_ops,"seed":options.seed,"threads":1,
                "group_ops_scope":"native solver only; excludes Rust scalar replay",
                "reference":"repository C batched negation-map rho; Montgomery arithmetic"})
        }
        Err(error) => {
            json!({"status":"incomplete","error":error.to_string(),"online_wall_seconds":search_wall.as_secs_f64(),
                "online_wall_ns":nanos(search_wall)?,"online_accounting":{"unit":"ns","search":nanos(search_wall)?,
                    "local_replay":0,"total":nanos(search_wall)?,"independent_replay":null},"seed":options.seed})
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[derive(Parser)]
    struct TestCli {
        #[command(flatten)]
        args: AuxiliaryArgs,
    }

    fn check_cli_costs(report: &Value) {
        let costs = &report["cli_accounting"];
        let ns = |key: &str| costs[key].as_u64().unwrap();
        assert_eq!(
            ns("observed_total"),
            [
                "preparation",
                "before_online",
                "online",
                "reporting",
                "reference"
            ]
            .iter()
            .map(|key| ns(key))
            .sum::<u64>()
        );
        assert_eq!(
            ns("ic_observed_total"),
            ns("observed_total") - ns("reference")
        );
        assert_eq!(ns("online"), report["online_wall_ns"].as_u64().unwrap());
        assert_eq!(
            ns("preparation"),
            report["target_independent_preparation_ns"]
                .as_u64()
                .unwrap()
        );
        for key in [
            "cold_total",
            "upstream_preparation",
            "process_start_exit",
            "independent_replay",
        ] {
            assert!(costs[key].is_null());
        }
    }

    #[test]
    fn cli_boundaries_partition_costs_without_charging_rho_to_ic() {
        let ns = Duration::from_nanos;
        let c = cli_costs_json(ns(10), ns(12), ns(50), ns(70), ns(90), ns(100)).unwrap();
        assert_eq!(c["preparation"], 10);
        assert_eq!(c["before_online"], 2);
        assert_eq!(c["online"], 38);
        assert_eq!(c["reporting"], 30);
        assert_eq!(c["reference"], 20);
        assert_eq!(c["observed_total"], 100);
        assert_eq!(c["ic_observed_total"], 80);
        let c = cli_costs_json(ns(10), ns(12), ns(50), ns(50), ns(50), ns(100)).unwrap();
        assert_eq!(c["reference"], 0);
        assert_eq!(c["ic_observed_total"], 100);
        for positions in [
            [13, 12, 50, 70, 90, 100],
            [10, 51, 50, 70, 90, 100],
            [10, 12, 71, 70, 90, 100],
            [10, 12, 50, 91, 90, 100],
            [10, 12, 50, 70, 101, 100],
        ] {
            let [a, b, c, d, e, f] = positions.map(ns);
            assert!(cli_costs_json(a, b, c, d, e, f).is_err());
        }
        assert!(nanos(Duration::from_secs(u64::MAX)).is_err());
    }

    #[test]
    fn caller_charges_target_validation_and_preserves_unknown_unprofiled_core_costs() {
        let ns = Duration::from_nanos;
        let core = aux::SearchPhases {
            initialization: ns(80),
            total: ns(80),
            clock_reads: 2,
            ..aux::SearchPhases::default()
        };
        let mut report = json!({});
        record_online_time(&mut report, ns(100), ns(7), Some(&core)).unwrap();
        assert_eq!(report["online_wall_ns"], 100);
        assert_eq!(report["online_accounting"]["input_validation"], 7);
        assert_eq!(report["online_accounting"]["core"], 80);
        assert_eq!(report["online_accounting"]["call_overhead"], 13);
        assert!(record_online_time(&mut report, ns(86), ns(7), Some(&core)).is_err());
        assert!(record_online_time(&mut report, ns(6), ns(7), None).is_err());
        let mut report = json!({});
        record_online_time(&mut report, ns(100), ns(7), None).unwrap();
        assert!(report["online_accounting"]["core"].is_null());
        assert!(report["online_accounting"]["call_overhead"].is_null());
    }

    #[test]
    fn replay_cannot_be_compared_as_a_rho_attack() {
        assert!(TestCli::try_parse_from([
            "test",
            "--input",
            "x",
            "--replay-relations",
            "rows",
            "--rho"
        ])
        .is_err());
        assert!(TestCli::try_parse_from(["test", "--input", "x", "--walk-lanes", "0"]).is_err());
    }

    #[test]
    fn native_and_direct_cli_modes_recover_the_same_public_target() {
        let curve = aux::Curve::<7>::new(2, 51).unwrap();
        let generator = curve.point(3, 46).unwrap();
        let target = curve.mul(Some(generator), 37).unwrap().unwrap();
        let input: Input = serde_json::from_value(json!({
            "public":{"p":127,"a":2,"b":51,"n":109,"P":[3,46],"Q":[target.x(),target.y()]},
            "auxiliary":{"p":127,"maps":[{"r":0,"A":0,"B":1},{"r":2,"A":6,"B":8},{"r":70,"A":71,"B":70}],"terminal_c":38},
            "roots":[3,111,78,67,85,119,57,91]
        })).unwrap();
        let mut args = TestCli::parse_from([
            "test",
            "--input",
            "unused",
            "--seed",
            "43",
            "--max-queries",
            "10000",
        ])
        .args;
        let auxiliary = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
        args.without_auxiliary = true;
        args.rho = true;
        let direct = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
        assert_eq!(auxiliary["status"], "solved");
        assert_eq!(direct["status"], "solved");
        assert_eq!(auxiliary["certificate"], direct["certificate"]);
        assert_eq!(direct["certificate"]["scalar"], 37);
        assert_eq!(direct["rho"]["status"], "solved");
        assert_eq!(direct["rho"]["scalar"], 37);
        check_cli_costs(&auxiliary);
        check_cli_costs(&direct);
        let rho = &direct["rho"]["online_accounting"];
        assert_eq!(
            rho["total"].as_u64().unwrap(),
            rho["search"].as_u64().unwrap() + rho["local_replay"].as_u64().unwrap()
        );
        assert_eq!(rho["total"], direct["rho"]["online_wall_ns"]);
        assert!(
            direct["cli_accounting"]["reference"].as_u64().unwrap()
                >= rho["total"].as_u64().unwrap()
        );
        assert_eq!(auxiliary["cli_accounting"]["reference"], 0);
        assert_eq!(auxiliary["work"]["queries"], direct["work"]["queries"]);
        assert_eq!(direct["factor_base"]["uses_auxiliary_maps"], false);
        assert_eq!(direct["qualified_speedup"], Value::Null);
        args.max_queries = 0;
        args.rho = false;
        let incomplete = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
        assert_eq!(incomplete["status"], "incomplete");
        assert_eq!(incomplete["certificate"], Value::Null);
    }

    #[test]
    fn generated_auxiliary_curve_and_twist_match_the_same_base_control() {
        let mut args = TestCli::parse_from([
            "test",
            "--input",
            "unused",
            "--max-queries",
            "10000",
            "--rho",
        ])
        .args;

        let source = aux::Curve::<7>::new(1, 0).unwrap();
        for d in [None, Some(3)] {
            let auxiliary = d.map_or(source, |d| source.quadratic_twist(d).unwrap());
            let fiber = (0..127)
                .filter_map(|x| auxiliary.lift_x(x).unwrap())
                .find(|&point| {
                    auxiliary.mul(Some(point), 64).unwrap().is_some()
                        && auxiliary.mul(Some(point), 128).unwrap().is_none()
                })
                .unwrap();
            let kernel = auxiliary.mul(Some(fiber), 16).unwrap().unwrap();
            let input: Input = serde_json::from_value(json!({
                "public":{"p":127,"a":2,"b":76,"twist_nonresidue":126,"n":109,
                    "P":[3,46],"Q":[6,122]},
                "auxiliary_curve":{"a":1,"b":0,"twist_nonresidue":d,"depth":3,
                    "kernel":kernel.coordinates(),"fiber":fiber.coordinates()},
            }))
            .unwrap();

            args.without_auxiliary = false;
            let circuit = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
            args.without_auxiliary = true;
            let direct = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
            assert_eq!(circuit["status"], "solved");
            assert_eq!(circuit["public"]["b"], 51);
            assert_eq!(circuit["public"]["twist"]["source_b"], 76);
            assert_eq!(circuit["factor_base"]["raw_roots"], 8);
            assert_eq!(
                circuit["factor_base"]["auxiliary_curve"]["a"],
                auxiliary.coefficients().0
            );
            assert_eq!(circuit["rho"]["status"], "solved");
            assert_eq!(circuit["rho"]["scalar"], circuit["certificate"]["scalar"]);
            assert_eq!(circuit["certificate"], direct["certificate"]);
            assert_eq!(
                circuit["factor_base"]["columns_blake3"],
                direct["factor_base"]["columns_blake3"]
            );
        }
    }

    #[test]
    fn torus_subgroup_on_a_cofactor_twist_restricts_lifted_columns() {
        let mut args = TestCli::parse_from([
            "test",
            "--input",
            "unused",
            "--torus-depth",
            "7",
            "--torus-subgroup",
            "--decompose-only",
        ])
        .args;
        let input: Input = serde_json::from_value(json!({
            "public":{"p":127,"a":2,"b":1,"twist_nonresidue":126,"n":7,
                "P":[106,27],"Q":[106,27]},
        }))
        .unwrap();
        let circuit = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
        args.without_auxiliary = true;
        let direct = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
        assert_eq!(circuit["public"]["b"], 126);
        assert_eq!(circuit["factor_base"]["encoding"]["kind"], "torus-subgroup");
        assert_eq!(circuit["factor_base"]["raw_roots"], 65);
        assert_eq!(circuit["factor_base"]["columns_outside_target_torsion"], 33);
        assert_eq!(circuit["factor_base"]["folded_columns"], 2);
        assert_eq!(
            circuit["factor_base"]["columns_blake3"],
            direct["factor_base"]["columns_blake3"]
        );
        assert_eq!(circuit["status"], direct["status"]);
    }

    #[test]
    fn generated_field_fibers_have_matched_direct_cli_controls() {
        let curve = aux::Curve::<7>::new(2, 51).unwrap();
        let generator = curve.point(3, 46).unwrap();
        let target = curve.mul(Some(generator), 37).unwrap().unwrap();
        let input: Input = serde_json::from_value(json!({
            "public":{"p":127,"a":2,"b":51,"n":109,"P":[3,46],"Q":[target.x(),target.y()]}
        }))
        .unwrap();
        for flags in [["--multiplicative-degree", "18"], ["--torus-depth", "3"]] {
            let mut args = TestCli::parse_from([
                "test",
                "--input",
                "unused",
                "--max-queries",
                "10000",
                flags[0],
                flags[1],
            ])
            .args;
            let circuit = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
            args.without_auxiliary = true;
            let direct = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
            assert_eq!(circuit["status"], "solved");
            assert_eq!(circuit["certificate"], direct["certificate"]);
            assert_eq!(circuit["work"]["queries"], direct["work"]["queries"]);
            assert_eq!(
                circuit["factor_base"]["raw_roots"],
                direct["factor_base"]["raw_roots"]
            );
            assert_eq!(
                circuit["factor_base"]["selection_encoding"],
                direct["factor_base"]["selection_encoding"]
            );
            assert_eq!(circuit["factor_base"]["uses_circuit"], true);
            assert_eq!(circuit["factor_base"]["uses_auxiliary_maps"], false);
            assert_eq!(direct["factor_base"]["uses_circuit"], false);
            assert_eq!(direct["factor_base"]["encoding"]["kind"], "direct");
        }
        assert!(TestCli::try_parse_from([
            "test",
            "--input",
            "x",
            "--multiplicative-degree",
            "18",
            "--torus-depth",
            "3"
        ])
        .is_err());
        assert!(TestCli::try_parse_from(["test", "--input", "x", "--coset", "1"]).is_err());
        assert!(TestCli::try_parse_from(["test", "--input", "x", "--torus-trace", "4"]).is_err());
    }

    #[test]
    fn random_base_control_is_distinct_reproducible_and_matches_usable_columns() {
        let input: Input = serde_json::from_value(json!({
            "public":{"p":127,"a":2,"b":51,"n":109,"P":[3,46],"Q":[6,122]}
        }))
        .unwrap();
        let mut args = TestCli::parse_from([
            "test",
            "--input",
            "unused",
            "--random-base-columns",
            "5",
            "--factor-base-seed",
            "701",
            "--seed",
            "43",
            "--max-queries",
            "10000",
        ])
        .args;
        let report = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
        assert_eq!(report["status"], "solved");
        assert_eq!(report["factor_base"]["folded_columns"], 5);
        assert_eq!(report["factor_base"]["affine_points"], 10);
        assert_eq!(
            report["factor_base"]["selection_encoding"]["kind"],
            "random-subgroup"
        );
        assert_eq!(report["factor_base"]["random_preparation"]["seed"], 701);
        assert_eq!(report["factor_base"]["uses_circuit"], false);
        assert_eq!(report["qualified_speedup"], Value::Null);
        let repeated = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
        assert_eq!(report["certificate"], repeated["certificate"]);
        assert_eq!(report["work"], repeated["work"]);
        args.max_queries = 0;
        let stopped = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
        assert_eq!(stopped["status"], "incomplete");
        assert_eq!(stopped["work"]["queries"], 0);
        for flags in [
            vec!["--without-auxiliary"],
            vec!["--torus-depth", "3"],
            vec!["--multiplicative-degree", "18"],
            vec!["--replay-relations", "rows"],
        ] {
            let mut cmd = vec!["test", "--input", "x", "--random-base-columns", "5"];
            cmd.extend(flags);
            assert!(TestCli::try_parse_from(cmd).is_err());
        }
        assert!(
            TestCli::try_parse_from(["test", "--input", "x", "--factor-base-seed", "1"]).is_err()
        );
    }

    #[test]
    fn relation_yield_compares_three_arms_on_the_identical_query_prefix() {
        let input: Input = serde_json::from_value(json!({
            "public":{"p":127,"a":2,"b":51,"n":109,"P":[3,46],"Q":[6,122]},
            "auxiliary":{"p":127,"maps":[{"r":0,"A":0,"B":1},{"r":2,"A":6,"B":8},{"r":70,"A":71,"B":70}],"terminal_c":38},
            "roots":[3,111,78,67,85,119,57,91]
        })).unwrap();
        let mut args = TestCli::parse_from([
            "test",
            "--input",
            "unused",
            "--backend",
            "scalar",
            "--seed",
            "43",
            "--walk-lanes",
            "8",
            "--max-queries",
            "129",
            "--max-relations",
            "10000",
            "--relation-yield-only",
            "--profile-phases",
        ])
        .args;
        let special = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
        args.without_auxiliary = true;
        let direct = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
        args.without_auxiliary = false;
        args.random_base_columns =
            Some(special["factor_base"]["folded_columns"].as_u64().unwrap() as u32);
        args.factor_base_seed = Some(701);
        let random = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
        for report in [&special, &direct, &random] {
            check_cli_costs(report);
            assert_eq!(report["mode"], "bounded-relation-yield");
            assert_eq!(report["status"], "complete");
            assert_eq!(report["work"]["queries"], 129);
            assert_eq!(report["work"]["generated_targets"], 136);
            assert_eq!(report["work"]["matrix_rank"], 0);
            assert_eq!(report["work"]["proof_nodes"], 0);
            assert_eq!(report["certificate"], Value::Null);
            assert_eq!(
                report["factor_base"]["folded_columns"],
                special["factor_base"]["folded_columns"]
            );
            assert_eq!(report["configured_search"], special["configured_search"]);
        }
        assert_eq!(special["work"]["relations"], direct["work"]["relations"]);
        assert_eq!(
            special["factor_base"]["columns_blake3"],
            direct["factor_base"]["columns_blake3"]
        );
        assert_ne!(
            special["factor_base"]["columns_blake3"],
            random["factor_base"]["columns_blake3"]
        );
        assert_eq!(
            special["work"]["duplicate_rows"],
            direct["work"]["duplicate_rows"]
        );
        if let Some(folder) = std::env::var_os("AUXILIARY_IC_REPORT_FIXTURE_DIR") {
            let folder = PathBuf::from(folder);
            std::fs::create_dir_all(&folder).unwrap();
            for (name, report) in [
                ("auxiliary", &special),
                ("same_base", &direct),
                ("random", &random),
            ] {
                std::fs::write(
                    folder.join(format!("{name}.json")),
                    serde_json::to_vec_pretty(report).unwrap(),
                )
                .unwrap();
            }
        }

        for flag in ["--rho", "--decompose-only"] {
            assert!(TestCli::try_parse_from([
                "test",
                "--input",
                "x",
                "--relation-yield-only",
                flag
            ])
            .is_err());
        }
        assert!(TestCli::try_parse_from([
            "test",
            "--input",
            "x",
            "--relation-yield-only",
            "--replay-relations",
            "rows"
        ])
        .is_err());
    }

    #[test]
    fn phase_reports_partition_solve_and_exhausted_intervals_without_changing_work() {
        let input: Input = serde_json::from_value(json!({
            "public":{"p":127,"a":2,"b":51,"n":109,"P":[3,46],"Q":[6,122]},
            "roots":[3,111,78,67,85,119,57,91]
        }))
        .unwrap();
        let mut args = TestCli::parse_from([
            "test",
            "--input",
            "unused",
            "--without-auxiliary",
            "--seed",
            "43",
            "--max-queries",
            "10000",
        ])
        .args;
        let unprofiled = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
        assert!(unprofiled["online_exclusive_phases"].is_null());
        args.profile_phases = true;
        let profiled = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
        assert_eq!(profiled["status"], "solved");
        assert_eq!(profiled["certificate"], unprofiled["certificate"]);
        assert_eq!(profiled["work"], unprofiled["work"]);
        let check = |report: &Value| {
            check_cli_costs(report);
            let phases = &report["online_exclusive_phases"];
            assert_eq!(phases["scope"], "core-search-including-local-replay");
            let total = phases["total"].as_u64().unwrap();
            let sum: u64 = phases["durations"]
                .as_object()
                .unwrap()
                .values()
                .map(|v| v.as_u64().unwrap())
                .sum();
            assert_eq!(total, sum);
            let call = &report["online_accounting"];
            let online_ns = report["online_wall_ns"].as_u64().unwrap();
            assert_eq!(
                online_ns,
                total
                    + call["input_validation"].as_u64().unwrap()
                    + call["call_overhead"].as_u64().unwrap()
            );
            assert_eq!(
                report["online_wall_seconds"].as_f64().unwrap(),
                Duration::from_nanos(online_ns).as_secs_f64()
            );
            assert_eq!(
                report["online_call_wall_seconds"],
                report["online_wall_seconds"]
            );
            assert!(report["qualified_speedup"].is_null());
            assert!(phases["independent_replay"].is_null());
        };
        check(&profiled);
        for (queries, rows, proof_nodes, millis, expected) in [
            (0, 0, 1000, None, "QueryBudget"),
            (1000, 1, 1000, None, "RelationBudget"),
            (1000, 0, 1, None, "ProofBudget"),
            (1000, 0, 1000, Some(0), "TimeBudget"),
        ] {
            args.max_queries = queries;
            args.max_relations = rows;
            args.max_proof_nodes = proof_nodes;
            args.max_millis = millis;
            let report = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
            check(&report);
            assert_eq!(report["stop_reason"], expected);
            assert_eq!(
                report["online_exclusive_phases"]["durations"]["certificate_replay"],
                0
            );
        }
        for flags in [vec!["--decompose-only"], vec!["--replay-relations", "rows"]] {
            let mut cmd = vec!["test", "--input", "unused", "--profile-phases"];
            cmd.extend(flags);
            assert!(TestCli::try_parse_from(cmd).is_err());
        }
    }

    #[test]
    fn column_identity_is_independent_of_encoding_and_binds_curve_order_and_points() {
        let curve = aux::Curve::<7>::new(2, 51).unwrap();
        let g = curve.point(3, 46).unwrap();
        let power = aux::FactorBase::multiplicative(curve, 18, 1, aux::Backend::Scalar).unwrap();
        let direct = power.direct_control().unwrap();
        let (random, _) = aux::FactorBase::random_control(
            curve,
            109,
            g,
            power.representatives().len(),
            701,
            10000,
        )
        .unwrap();
        assert_eq!(columns_blake3(&power, 109), columns_blake3(&direct, 109));
        assert_ne!(columns_blake3(&power, 109), columns_blake3(&power, 107));
        assert_ne!(columns_blake3(&power, 109), columns_blake3(&random, 109));
        let mut roots: Vec<_> = direct.representatives().iter().map(|p| p.x()).collect();
        roots.reverse();
        let reordered = aux::FactorBase::without_maps(curve, &roots).unwrap();
        assert_eq!(
            columns_blake3(&direct, 109),
            columns_blake3(&reordered, 109)
        );
    }

    #[test]
    fn archived_public_rows_are_labeled_replay_and_never_timed_as_search() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../experiments/prime-field-auxiliary-ic/snapshot/algebraic/end_to_end/field31_s5_base0");
        let mut args = TestCli::parse_from(["test", "--input", "unused"]).args;
        args.input = folder.join("public.json");
        args.replay_relations = Some(folder.join("chain_seed0.relations.jsonl"));
        let report = run(args).unwrap();
        assert_eq!(report["mode"], "public-relation-certificate-replay");
        assert_eq!(report["certificate"]["scalar"], 123456789);
        assert_eq!(report["status"], "replayed");
        assert_eq!(report["queries"], Value::Null);
        assert_eq!(report["online_wall_seconds"], Value::Null);
    }

    #[test]
    fn multi_summand_cli_modes_solve_align_and_reject_invalid_bounds() {
        for invalid in ["0", "1", "5"] {
            assert!(
                TestCli::try_parse_from(["test", "--input", "x", "--summands", invalid]).is_err()
            );
        }
        let curve = aux::Curve::<7>::new(2, 51).unwrap();
        let generator = curve.point(3, 46).unwrap();
        let target = curve.mul(Some(generator), 37).unwrap().unwrap();
        let input: Input = serde_json::from_value(json!({
            "public":{"p":127,"a":2,"b":51,"n":109,"P":[3,46],"Q":[target.x(),target.y()]},
            "auxiliary":{"p":127,"maps":[{"r":0,"A":0,"B":1},{"r":2,"A":6,"B":8},{"r":70,"A":71,"B":70}],"terminal_c":38},
            "roots":[3,111,78,67,85,119,57,91]
        }))
        .unwrap();
        for summands in ["3", "4"] {
            let mut args = TestCli::parse_from([
                "test",
                "--input",
                "unused",
                "--summands",
                summands,
                "--seed",
                "43",
                "--max-queries",
                "10000",
                "--profile-phases",
            ])
            .args;
            let aux_rep = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
            args.without_auxiliary = true;
            args.rho = true;
            let dir_rep = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
            assert_eq!(aux_rep["status"], "solved");
            assert_eq!(dir_rep["status"], "solved");
            assert_eq!(aux_rep["certificate"], dir_rep["certificate"]);
            assert_eq!(aux_rep["certificate"]["scalar"], 37);
            assert_eq!(
                aux_rep["certificate"]["summands"],
                summands.parse::<u64>().unwrap()
            );
            assert_eq!(dir_rep["rho"]["scalar"], 37);
            assert_eq!(aux_rep["work"]["queries"], dir_rep["work"]["queries"]);
            check_cli_costs(&aux_rep);
            check_cli_costs(&dir_rep);

            let decomp_args = TestCli::parse_from([
                "test",
                "--input",
                "unused",
                "--summands",
                summands,
                "--decompose-only",
            ])
            .args;
            let decomp =
                execute::<7>(&decomp_args, &input, "fixture".into(), Instant::now()).unwrap();
            assert_eq!(decomp["mode"], "single-decomposition-control");
        }
    }

    #[test]
    fn indexed_cli_recovers_with_cold_setup_charged_and_rejects_reservation_overflow() {
        let c = aux::Curve::<7>::new(2, 51).unwrap();
        let g = c.point(3, 46).unwrap();
        let q = c.mul(Some(g), 37).unwrap().unwrap();
        let input:Input=serde_json::from_value(json!({"public":{"p":127,"a":2,"b":51,"n":109,"P":[g.x(),g.y()],"Q":[q.x(),q.y()]},"roots":(0..20).collect::<Vec<_>>()})).unwrap();
        let mut args = TestCli::parse_from([
            "test",
            "--input",
            "unused",
            "--without-auxiliary",
            "--pair-index",
            "--summands",
            "4",
            "--seed",
            "43",
            "--max-queries",
            "5000",
            "--profile-phases",
        ])
        .args;
        let r = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
        assert_eq!(r["status"], "solved");
        assert_eq!(r["certificate"]["scalar"], 37);
        assert_eq!(r["producer_check_passed"], true);
        let n = r["factor_base"]["folded_columns"].as_u64().unwrap();
        assert_eq!(r["pair_index"]["setup_counts"]["constructed_pairs"], n * n);
        assert!(
            r["target_independent_preparation_ns"].as_u64().unwrap()
                >= r["pair_index"]["preparation_ns"].as_u64().unwrap()
        );
        assert!(!r["pair_index"]["online_counts"].is_null());
        args.summands = 2;
        let pair = execute::<7>(&args, &input, "fixture".into(), Instant::now()).unwrap();
        assert_eq!(pair["status"], "solved");
        assert_eq!(pair["certificate"]["scalar"], 37);
        assert!(pair["certificate"]["relations"][0]["i"].is_u64());
        let path = std::env::temp_dir().join(format!(
            "m31-indexed-pair-replay-{}.jsonl",
            std::process::id()
        ));
        let rows = pair["certificate"]["relations"].as_array().unwrap();
        std::fs::write(
            &path,
            rows.iter()
                .map(|row| row.to_string() + "\n")
                .collect::<String>(),
        )
        .unwrap();
        let mut replay = args.clone();
        replay.pair_index = false;
        replay.profile_phases = false;
        replay.replay_relations = Some(path.clone());
        let check = execute::<7>(&replay, &input, "fixture".into(), Instant::now()).unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(check["status"], "replayed");
        assert_eq!(check["certificate"]["scalar"], 37);
        args.pair_index_max_pairs = Some(1);
        assert!(execute::<7>(&args, &input, "fixture".into(), Instant::now()).is_err());
        assert!(TestCli::try_parse_from([
            "test",
            "--input",
            "unused",
            "--pair-index",
            "--relation-yield-only"
        ])
        .is_err());
    }
}
