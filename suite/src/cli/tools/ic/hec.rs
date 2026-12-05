//! `ic hec`: index calculus on hyperelliptic Jacobians (genus 2–32 and up to
//! 64), plane quartics (Picard `y³ = f₄`, `y⁴ = f₃`) and the other one-point
//! superelliptic models, on planted known-answer instances. The engine is
//! [`crate::highgenus::pipeline`]; this module parses arguments, runs it and
//! prints the result. Every logarithm is verified by a scalar
//! multiplication; nothing here is a speed claim (`[pcc:unverified]`).

use clap::{Args, Subcommand};
use num_bigint::BigUint;
use serde_json::{json, Value};
use std::time::Instant;

use crate::highgenus::fp::Fe;
use crate::highgenus::pipeline::{
    default_source, inspect_any, instance_any, prepare, run_spec, verify_any, CurveSpec, Model,
    OrderMethod, RelationSource, RunParams, Source, GENUS_RANGE, LATTICE_FB_CAP, PH_BSGS_BITS,
};

#[derive(Args, Clone, Debug)]
pub struct HecArgs {
    #[command(subcommand)]
    action: HecAction,
}

#[derive(Subcommand, Clone, Debug)]
enum HecAction {
    /// List the curve models, their genera, instance sources and relation sources.
    Models,
    /// Curve facts, the line-relation shape and the factor-base plan, without solving.
    Inspect(HecRun),
    /// Plant a known-answer instance D2 = k·D1 and print it (curve, N, D1, D2, k).
    Instance(HecRun),
    /// Index calculus on a planted instance, the logarithm verified (add --rho for the matched rho reference).
    Run(HecRun),
    /// Pollard rho alone on the same planted instance.
    Rho(HecRun),
    /// Run a genus × model matrix (for example --genera 2..32) and tabulate.
    Sweep(SweepArgs),
    /// Check a logarithm against supplied targets, [k]D1 = D2, without solving (exit 1 when it fails).
    Verify(HecVerify),
}

#[derive(Args, Clone, Debug)]
struct HecVerify {
    #[command(flatten)]
    curve: CurveArgs,
    /// The logarithm to check: [k]D1 = D2 for --d1/--d2 (decimal, or 0x hex).
    #[arg(long)]
    k: String,
}

#[derive(Args, Clone, Debug)]
struct CurveArgs {
    /// hyperelliptic | picard | quartic-y4 | superelliptic | trigonal | three-point | c34 | plane-quartic.
    #[arg(long, default_value = "hyperelliptic")]
    model: String,
    /// Genus (hyperelliptic, superelliptic, trigonal, three-point; plane quartics are genus 3).
    #[arg(long)]
    genus: Option<u32>,
    /// Superelliptic exponent m of y^m = f(x).
    #[arg(long)]
    m: Option<u32>,
    /// Superelliptic degree n = deg f.
    #[arg(long = "deg-f")]
    deg_f: Option<u32>,
    /// jacobi (exact order, planted) | random (small field, exact or lattice order) | custom (--f) | supersingular (closed-form order, any p < 2^256: hyperelliptic with 2g+1 prime, picard, quartic-y4, and y^3 = x^4 + a as c34 or plane-quartic) | subfield (curve over F_p taken over F_{p^n} from --field, exact lifted order).
    #[arg(long)]
    source: Option<String>,
    /// Field for random, custom and supersingular curves: an odd prime below 2^256 not dividing m (decimal or 0x hex).
    #[arg(long)]
    p: Option<String>,
    /// Bits of p for the supersingular source, 3..=256 (default: the top of --n-bits plus 16).
    #[arg(long)]
    p_bits: Option<u32>,
    /// The field as p^k (2^127, 3^5, ...) or a prime: F_{2^k} for k <= 256, odd F_{p^k} for p < 2^64 and k·bits(p) <= 256. Elements are written as integers whose base-2^w digits (w = bits of p; bits for F_{2^k}) are the coefficients in the polynomial basis. With --source subfield the curve is drawn over F_p and taken over F_{p^k}.
    #[arg(long)]
    field: Option<String>,
    /// Coefficients of h in y^2 + h(x) y = f(x), constant term first (hyperelliptic custom curves; needed in characteristic 2).
    #[arg(long, value_delimiter = ',')]
    h: Option<Vec<String>>,
    /// a1:a2:a3 of a c34 quartic y^3 + a1(x) y^2 + a2(x) y + a3(x) = 0 (each comma-separated, constant term first; deg a1 <= 1, deg a2 <= 2, deg a3 = 4).
    #[arg(long)]
    c34: Option<String>,
    /// The 15 coefficients of a plane-quartic F(X, Y, Z), comma-separated, in the order X^4, X^3Y, X^3Z, X^2Y^2, X^2YZ, X^2Z^2, XY^3, XY^2Z, XYZ^2, XZ^3, Y^4, Y^3Z, Y^2Z^2, YZ^3, Z^4 (any smooth quartic; the engine moves it so that Z = 0 carries no rational point).
    #[arg(long)]
    quartic: Option<String>,
    /// prime (default: D1 in a prime-order subgroup) | full (D1 of its full, usually composite, order; solved by Pohlig-Hellman; on a curve whose order comes from the relation lattice, D1 is drawn inside the subgroup the factor base generates once the run has the lattice's multiple h). Supplied targets of composite order are always solved by Pohlig-Hellman.
    #[arg(long, default_value = "prime")]
    subgroup: String,
    /// Order of a random or custom curve without --order: auto (point counting, else baby-step giant-step in the Hasse-Weil interval, else the relation lattice) | count | bsgs | lattice.
    #[arg(long, default_value = "auto")]
    order_from: String,
    /// Smallest p for the Jacobi-sum family.
    #[arg(long)]
    min_p: Option<u64>,
    /// Coefficients of a monic squarefree f, constant term first, decimal or 0x hex (custom curves).
    #[arg(long, value_delimiter = ',')]
    f: Option<Vec<String>>,
    /// A multiple of the group order of a custom or random curve (decimal).
    #[arg(long)]
    order: Option<String>,
    /// A target base D1 = [D - deg u·∞] for the effective divisor D = {u(x) = 0, y = v(x)}, given as u:v, each constant term first (every model; the ideal (u, y - v) on superelliptic and c34 curves, u prime to F; on plane-quartic curves [D - deg u·P0] with P0 the base point, u | F(x, v(x), 1)); every source, replacing its planted instance. With no order before relations (--order-from lattice), the run checks the targets against the relation lattice's multiple of the group exponent.
    #[arg(long)]
    d1: Option<String>,
    /// The target D2 = k·D1, same format; the logarithm is then unknown to the run.
    #[arg(long)]
    d2: Option<String>,
    /// Base point P0 of a plane-quartic curve, x:y or X:Y:Z on the input model (default: the engine's choice, printed by `instance`); --d1/--d2 are [D - deg u·P0].
    #[arg(long)]
    base_point: Option<String>,
    /// Bit range lo,hi of the prime subgroup order N, at most 256 (Jacobi-sum and supersingular families; lo also sizes a random p).
    #[arg(long, value_delimiter = ',', default_value = "16,40")]
    n_bits: Vec<u32>,
    /// Curve and instance seed.
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// A public label for an unknown-logarithm target: D2 is the first nontrivial (order/N)-multiple of a random class drawn from a generator seeded with SHA-256("ic.hec.challenge/v1\n" + label); D1 stays the seed's base. N must divide the order once.
    #[arg(long)]
    challenge: Option<String>,
}

#[derive(Args, Clone, Debug)]
struct IcArgs {
    /// Factor-base bound B (places of degree <= B); default: chosen from exact smoothness counts.
    #[arg(long)]
    bound: Option<usize>,
    /// auto (lines when they leave fewer points than a reduced divisor, else walk) | walk | lines.
    #[arg(long, default_value = "auto")]
    relations: String,
    /// Interpolation degree l of y - L(x) (default: the one with the smallest residual).
    #[arg(long)]
    line_degree: Option<usize>,
    /// Keep only this many places, degree first (a reduced factor base); 0 keeps all.
    #[arg(long, default_value_t = 0)]
    fb_limit: usize,
    /// Relations beyond the factor-base size.
    #[arg(long, default_value_t = 24)]
    extra: usize,
    /// Walk relations that tie D1 and D2 to homogeneous line relations.
    #[arg(long, default_value_t = 6)]
    anchors: usize,
    /// Trial budget per relation search (default 20000000, raised at an
    /// automatic bound to three times the plan's predicted trials).
    #[arg(long)]
    max_trials: Option<u64>,
    /// Branches of the relation walk.
    #[arg(long, default_value_t = 32)]
    branches: usize,
    /// Relations replayed in the group as a check.
    #[arg(long, default_value_t = 16)]
    replay: usize,
    /// Largest factor base the automatic bound may choose.
    #[arg(long, default_value_t = 12_000)]
    fb_cap: usize,
    /// Largest factor base when the order must come from the relation lattice; below it the automatic bound weighs the order phase's relations against its minors and checks.
    #[arg(long, default_value_t = LATTICE_FB_CAP)]
    lattice_fb_cap: usize,
    /// Large places allowed per relation (0 off, 1 single, 2 double large primes): places of degree <= B left out of a reduced factor base (--fb-limit) become extra columns.
    #[arg(long, default_value_t = 0)]
    large_primes: usize,
    /// Also run Pollard rho on the same instance.
    #[arg(long)]
    rho: bool,
    /// Seed of the relation search and of rho (default: the curve seed).
    #[arg(long)]
    run_seed: Option<u64>,
    /// Refuse a rho run predicted (expected group operations times the measured cost of one) to take longer than this many seconds, and an index-calculus run whose automatic bound is predicted (the plan's trials and order phase at the curve's measured c_J and time per addition) to.
    #[arg(long, default_value_t = 3600.0)]
    max_seconds: f64,
    /// Run even when the predicted cost is above --max-seconds or a given --bound enumerates too many polynomials.
    #[arg(long)]
    force: bool,
    /// Plain rho on subfield curves: do not walk on Frobenius classes.
    #[arg(long)]
    no_frobenius: bool,
    /// Worker threads of the parallel relation search (0: every core). Used by the fast walk (hyperelliptic over F_2^k, k <= 8).
    #[arg(long, default_value_t = 0)]
    threads: usize,
    /// Use the generic single-threaded walk even where the fast byte engine applies.
    #[arg(long)]
    no_fast: bool,
    /// Append walk relations to this JSON-lines file and resume from it (fast walk only); the header ties it to the curve, N, D1, D2 and B.
    #[arg(long)]
    relations_file: Option<String>,
    /// Print a progress line to stderr about every this many seconds (0: off).
    #[arg(long, default_value_t = 0.0)]
    progress: f64,
    /// The relation file of a solved run on the same curve, D1 and bound: its relations become rows in D1 alone, so a new target (for example --challenge) needs only a few fresh relations and the linear algebra.
    #[arg(long, requires = "reuse_log")]
    reuse_relations: Option<String>,
    /// The logarithm of the D2 of --reuse-relations (checked: K·D1 must equal that file's D2).
    #[arg(long, requires = "reuse_relations")]
    reuse_log: Option<String>,
    /// Do not fold the curve automorphism into the index-calculus columns
    /// (the hyperelliptic involution, or y -> zeta*y on the plane quartics).
    #[arg(long)]
    no_fold: bool,
    /// Baby-step giant-step threshold inside Pohlig-Hellman, in bits.
    #[arg(long = "bsgs-below-bits", default_value_t = PH_BSGS_BITS, value_parser = clap::value_parser!(u32).range(3..=40))]
    bsgs_below_bits: u32,
    /// Solve the relation system with the iterative Wiedemann solver instead
    /// of structured Gaussian elimination (diagnostic arm for the dense-core
    /// bottleneck; ignored with folding or large primes).
    #[arg(long)]
    wiedemann: bool,
    /// Restart the Enge–Gaudry walk before its accumulated support exceeds this
    /// many places (0 = the classic unbounded walk). A small cap bounds each
    /// relation's row weight to about this plus the genus, shrinking the dense
    /// linear-algebra core at the cost of walk amortisation.
    #[arg(long, default_value_t = 0)]
    weight_cap: usize,
}

#[derive(Args, Clone, Debug)]
struct HecRun {
    #[command(flatten)]
    curve: CurveArgs,
    #[command(flatten)]
    ic: IcArgs,
}

#[derive(Args, Clone, Debug)]
struct SweepArgs {
    /// Models to sweep (comma separated).
    #[arg(long, value_delimiter = ',', default_value = "hyperelliptic")]
    models: Vec<String>,
    /// Genera: comma-separated genera and ranges, e.g. 2..32 or 3..7,9,12.
    #[arg(long, default_value = "2..8")]
    genera: String,
    #[arg(long, value_delimiter = ',', default_value = "16,40")]
    n_bits: Vec<u32>,
    /// Instance source for every cell (default: per model and genus).
    #[arg(long)]
    source: Option<String>,
    /// Field for random cells (default: per genus; decimal or 0x hex).
    #[arg(long)]
    p: Option<String>,
    /// Bits of p for supersingular cells.
    #[arg(long)]
    p_bits: Option<u32>,
    /// Field p^k for random and subfield cells.
    #[arg(long)]
    field: Option<String>,
    /// prime | full, for every cell, as for `run` (full: D1 of its full order, solved by Pohlig-Hellman).
    #[arg(long, default_value = "prime")]
    subgroup: String,
    /// Order of random cells: auto | count | bsgs | lattice, as for `run`.
    #[arg(long, default_value = "auto")]
    order_from: String,
    /// Smallest p for Jacobi-sum cells.
    #[arg(long)]
    min_p: Option<u64>,
    /// Exponent m of the superelliptic cells (deg f follows from the genus; a genus with no such shape is skipped). Other models fix their own.
    #[arg(long)]
    m: Option<u32>,
    #[arg(long, default_value_t = 1)]
    seed: u64,
    #[command(flatten)]
    ic: IcArgs,
}

fn parse_genera(text: &str) -> Result<Vec<u32>, String> {
    // Comma-separated items, each a genus or a range lo..hi, lo..=hi or lo-hi.
    let mut out = Vec::new();
    for item in text.split(',') {
        let t = item.trim();
        let range = t.split_once("..").or_else(|| t.split_once('-'));
        match range {
            Some((a, b)) => {
                let lo: u32 = a
                    .trim()
                    .parse()
                    .map_err(|_| format!("usage: bad genus range {t:?}"))?;
                let hi: u32 = b
                    .trim()
                    .trim_start_matches('=')
                    .parse()
                    .map_err(|_| format!("usage: bad genus range {t:?}"))?;
                if lo > hi {
                    return Err(format!("usage: empty genus range {t:?}"));
                }
                out.extend(lo..=hi);
            }
            None => out.push(t.parse().map_err(|_| format!("usage: bad genus {t:?}"))?),
        }
    }
    Ok(out)
}

/// `u0,u1,...:v0,v1,...` (ascending coefficients).
fn mumford(text: &str) -> Result<(Vec<Fe>, Vec<Fe>), String> {
    let (u, v) = text
        .split_once(':')
        .ok_or_else(|| format!("usage: a divisor is u0,u1,...:v0,v1,... (got {text:?})"))?;
    let parse = |part: &str| -> Result<Vec<Fe>, String> {
        if part.trim().is_empty() {
            return Ok(Vec::new());
        }
        part.split(',').map(coefficient).collect()
    };
    Ok((parse(u)?, parse(v)?))
}

/// A coefficient or field size: decimal or `0x` hexadecimal below `2^256`.
fn coefficient(text: &str) -> Result<Fe, String> {
    Fe::parse(text)
        .ok_or_else(|| format!("usage: bad integer {text:?} (decimal or 0x hex, below 2^256)"))
}

fn big_integer(text: &str) -> Result<BigUint, String> {
    coefficient(text).map(Fe::to_biguint)
}

/// `p^k` or `p`.
fn field_spec(text: &str) -> Result<(BigUint, u32), String> {
    let (p, k) = match text.split_once('^') {
        Some((p, k)) => (
            big_integer(p)?,
            k.trim()
                .parse::<u32>()
                .map_err(|_| format!("usage: bad extension degree in --field {text:?}"))?,
        ),
        None => (big_integer(text)?, 1),
    };
    if k == 0 {
        return Err(format!(
            "usage: --field {text:?} needs a degree of at least 1"
        ));
    }
    Ok((p, k))
}

fn n_bits(v: &[u32]) -> Result<(u32, u32), String> {
    match v {
        [lo, hi] if lo <= hi && *hi <= 256 && *lo >= 2 => Ok((*lo, *hi)),
        _ => Err("usage: --n-bits takes lo,hi with 2 <= lo <= hi <= 256".into()),
    }
}

fn spec_of(c: &CurveArgs) -> Result<CurveSpec, String> {
    let mut spec = CurveSpec::new(Model::parse(&c.model)?);
    spec.genus = c.genus;
    spec.m = c.m;
    spec.n = c.deg_f;
    spec.source = c.source.as_deref().map(Source::parse).transpose()?;
    spec.p = c.p.as_deref().map(big_integer).transpose()?;
    if let Some(text) = &c.field {
        if spec.p.is_some() {
            return Err("usage: give --p or --field, not both".into());
        }
        let (p, k) = field_spec(text)?;
        spec.p = Some(p);
        spec.ext_degree = k;
    }
    spec.h =
        c.h.as_ref()
            .map(|v| {
                v.iter()
                    .map(|t| coefficient(t))
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?;
    spec.min_p = c.min_p;
    spec.f =
        c.f.as_ref()
            .map(|v| {
                v.iter()
                    .map(|t| coefficient(t))
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?;
    spec.order = match &c.order {
        Some(s) => Some(
            s.parse::<BigUint>()
                .map_err(|_| format!("usage: --order {s:?} is not a decimal integer"))?,
        ),
        None => None,
    };
    spec.d1 = c.d1.as_deref().map(mumford).transpose()?;
    spec.d2 = c.d2.as_deref().map(mumford).transpose()?;
    spec.base_point = c
        .base_point
        .as_deref()
        .map(|t| t.split(':').map(str::trim).map(coefficient).collect())
        .transpose()?;
    spec.n_bits = n_bits(&c.n_bits)?;
    spec.p_bits = c.p_bits;
    spec.c34 = c
        .c34
        .as_deref()
        .map(|t| {
            crate::highgenus::c34::parse_coefficients(t)
                .ok_or_else(|| format!("usage: --c34 takes a1:a2:a3 (got {t:?})"))
        })
        .transpose()?;
    spec.quartic = c
        .quartic
        .as_deref()
        .map(|t| {
            let v: Vec<&str> = t.split(',').map(str::trim).collect();
            if v.len() != 15 {
                return Err(format!(
                    "usage: --quartic takes 15 comma-separated coefficients (got {})",
                    v.len()
                ));
            }
            v.into_iter()
                .map(coefficient)
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?;
    spec.full_subgroup = subgroup_of(&c.subgroup)?;
    spec.order_method = OrderMethod::parse(&c.order_from)?;
    spec.seed = c.seed;
    spec.challenge = c.challenge.clone();
    Ok(spec)
}

fn params_of(ic: &IcArgs, seed: u64) -> Result<RunParams, String> {
    Ok(RunParams {
        bound: ic.bound,
        relations: RelationSource::parse(&ic.relations)?,
        line_degree: ic.line_degree,
        fb_limit: ic.fb_limit,
        extra: ic.extra,
        anchors: ic.anchors,
        max_trials: ic.max_trials.unwrap_or(20_000_000),
        trials_from_plan: ic.max_trials.is_none(),
        branches: ic.branches,
        seed: ic.run_seed.unwrap_or(seed),
        replay: ic.replay,
        index_calculus: true,
        rho: ic.rho,
        fb_cap: ic.fb_cap,
        lattice_fb_cap: ic.lattice_fb_cap,
        large_primes: ic.large_primes,
        min_subgroup_bits: 0,
        max_seconds: ic.max_seconds,
        force: ic.force,
        frobenius: !ic.no_frobenius,
        threads: ic.threads,
        fast: !ic.no_fast,
        relations_file: ic.relations_file.clone(),
        progress_seconds: ic.progress,
        reuse_relations: ic.reuse_relations.clone(),
        reuse_log: ic
            .reuse_log
            .as_deref()
            .map(|k| {
                k.parse::<BigUint>()
                    .map_err(|_| format!("usage: --reuse-log {k:?} is not a decimal integer"))
            })
            .transpose()?,
        fold: !ic.no_fold,
        ph_bsgs_bits: ic.bsgs_below_bits,
        wiedemann: ic.wiedemann,
        weight_cap: ic.weight_cap,
    })
}

/// Record the label and seed of a `--challenge` target in the report.
fn with_challenge(c: &CurveArgs, mut v: Value) -> Value {
    if let Some(label) = &c.challenge {
        let seed: String = crate::highgenus::pipeline::challenge_seed(label)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if v.get("instance").is_some_and(Value::is_object) {
            v["instance"]["challenge"] = json!({
                "label": label,
                "seed_sha256": seed,
                "rule": "D2 = (order/N)·R, R the first nontrivial class drawn by random_class from \
                         StdRng::from_seed(SHA-256(\"ic.hec.challenge/v1\\n\" + label)); D1 from --seed",
            });
        }
    }
    v
}

fn models() -> Value {
    let rows: Vec<Value> = Model::ALL
        .iter()
        .map(|m| {
            let genera = match m {
                Model::Picard | Model::QuarticY4 | Model::C34 | Model::PlaneQuartic => {
                    "3".to_string()
                }
                Model::Superelliptic => format!(
                    "2..={} where (m-1)(n-1) = 2g has a coprime solution with m >= 3; the n = 2 \
                     shapes y^(2g+1) = x^2 + b x + c (the default at g = 2, 5, 8, 11, 17, 23, 29) \
                     run on the hyperelliptic engine as X^2 = Y^(2g+1) - c' (X = x + b/2, Y = y) \
                     in odd characteristic, targets as (u(Y), v(Y))",
                    GENUS_RANGE.1
                ),
                Model::ThreePoint => "3..: where m = 2g+1 admits the exponent b (prime m >= 7 does; not g = 2, 4); rank-m ideals, slow beyond g = 5".to_string(),
                _ => format!("{}..={}", GENUS_RANGE.0, GENUS_RANGE.1),
            };
            json!({
                "model": m.name(), "equation": m.equation(), "genera": genera,
                "plane_quartic": m.plane_quartic(),
                "sources": m.sources().iter().map(|s| s.name()).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!({
        "schema_version": 1, "operation": "hec-models", "status": "complete",
        "models": rows,
        "relation_sources": {
            "walk": "Enge-Gaudry r-adding walk; a reduced divisor of degree g must split over the factor base",
            "lines": "functions y - L(x) through factor-base places (Diem); the residual of degree max(m l, n) - l - 1 must split: g - 1 for plane quartics, g for hyperelliptic curves",
            "auto": "lines when their residual is below g, else the walk",
        },
        "instance_sources": {
            "jacobi": "Jacobi-sum families with exact #Jac (p = 1 mod 2(2g+1) for hyperelliptic curves)",
            "random": "random curve over a small p; #Jac exact from the L-polynomial when counting is cheap, else a certified multiple of the exponent of <FB> from the relation lattice",
            "custom": "--f (monic squarefree, constant first) over --p; order from --order or as for random",
            "subfield": "a curve drawn over F_p (p < 2^16; y^2 + h y = f in characteristic 2) taken over F_{p^n} from --field p^n: #Jac(F_{p^n}) exact, lifted from the L-polynomial over F_p; N from the part of the order that is new over F_{p^n}",
            "supersingular": "y^2 = x^(2g+1) + a (2g+1 prime, p a primitive root mod 2g+1: #Jac = p^g + 1) and y^3 = x^4 + a, y^4 = x^3 + a (p = 11 mod 12: #Jac = (p+1)^3), over a --p-bits prime up to 2^256; N built first when it is at least 12 bits below p, else the prime part of a cyclotomic factor of #Jac; embedding degree <= 2g, so test instances, not hard ones",
        },
        "genus_range": [GENUS_RANGE.0, GENUS_RANGE.1],
        "limits": "fields F_q, q < 2^256: odd primes, F_{2^k} (k <= 256) and odd F_{p^k} (p < 2^64, k·bits(p) <= 256); the characteristic must not divide m, except for y^2 + h y = f in characteristic 2; prime subgroup order 5 <= N < 2^256; exact point counting only for small p (work cap); index calculus refuses when the smallest factor base is above --fb-cap, rho when its predicted time is above --max-seconds (--force overrides)",
    })
}

/// The §5a band of one report: the index calculus in additions plus its
/// native multiplications (linear algebra mod `N`, order phase modulo the
/// CRT primes) priced at 0, 0.1 and 1 GAE each, over rho in additions.
/// `None` without rho or without the field-operation counts.
fn band_of(v: &Value, native: u64) -> Option<(Vec<f64>, &'static str)> {
    let ic = v["field_ops"]["index_calculus_in_additions"].as_f64()?;
    let rho = v["field_ops"]["rho_in_additions"].as_f64()?;
    if rho <= 0.0 {
        return None;
    }
    let ratios: Vec<f64> = [0.0, 0.1, 1.0]
        .iter()
        .map(|c| (ic + c * native as f64) / rho)
        .collect();
    let order = if ratios.iter().all(|&r| r > 1.0) {
        "IC above rho"
    } else if ratios.iter().all(|&r| r < 1.0) {
        "IC below rho"
    } else {
        "not ranked"
    };
    Some((ratios, order))
}

/// One sweep row from a run report. A Pohlig–Hellman report has no plan of
/// its own: its factor-base columns are those of the index-calculus digit
/// with the largest prime.
fn sweep_row(model: Model, g: u32, v: &Value, seconds: f64) -> Value {
    let ph = v["pohlig_hellman"].is_object();
    let ic_digits: Vec<&Value> = v["pohlig_hellman"]["subproblems"]
        .as_array()
        .map(|a| a.iter().filter(|d| d["for"] == "index_calculus").collect())
        .unwrap_or_default();
    let largest = ic_digits
        .iter()
        .filter(|d| d["solver"] == "index_calculus")
        .max_by_key(|d| d["q_bits"].as_u64().unwrap_or(0))
        .map(|d| &d["sub_run"]);
    let la_mulmods = if ph {
        v["index_calculus"]["linear_algebra_mulmods"].as_u64()
    } else {
        v["linear_algebra"]["stats"]["mulmods"].as_u64()
    };
    let op_mulmods = v["index_calculus"]["order_phase_mulmods"].as_u64();
    let native = la_mulmods.unwrap_or(0) + op_mulmods.unwrap_or(0);
    let band = band_of(v, native);
    let mut row = json!({
        "model": model.name(), "genus": g, "status": v["status"],
        "p": v["shape"]["p"], "field": v["shape"]["field"],
        "source": v["shape"]["source"],
        "curve_draws": v["curve_draws"], "seed": v["seed"],
        "order_source": v["group"]["order_source"],
        "order_bits": v["group"]["order_bits"],
        "n_bits": v["group"]["n_bits"],
        "solver": if ph { "pohlig-hellman" } else { "direct" },
        "ph_ic_digits": if ph { json!(ic_digits.len()) } else { Value::Null },
        "ph_ic_sub_runs": if ph {
            json!(ic_digits.iter().filter(|d| d["solver"] == "index_calculus").count())
        } else {
            Value::Null
        },
        "ph_largest_q_bits": if ph {
            json!(ic_digits.iter().filter_map(|d| d["q_bits"].as_u64()).max())
        } else {
            Value::Null
        },
        "relation_source": v["plan"]["relation_source"],
        "bound": v["plan"]["bound"],
        "factor_base": if ph {
            largest.map_or(Value::Null, |r| r["factor_base"].clone())
        } else {
            v["factor_base"]["size"].clone()
        },
        "reused_relations": largest.map_or(Value::Null, |r| r["reused_relations"].clone()),
    });
    // Two objects: one `json!` with every field exceeds the macro's
    // recursion limit.
    let costs = json!({
        "m": v["shape"]["m"],
        "lattice_fallbacks": v["index_calculus"]["lattice_fallbacks"],
        "trials": v["index_calculus"]["trials"],
        "line_smooth_rate": v["relations"]["line_smooth_rate"],
        "walk_smooth_rate": v["relations"]["walk"]["smooth_rate"],
        "ic_group_ops": v["index_calculus"]["group_ops"],
        "ic_verified": v["index_calculus"]["verified"],
        "ic_matches_planted": v["index_calculus"]["matches_planted"],
        "order_phase_seconds": v["group"]["order_phase"]["seconds"],
        "order_phase_group_ops": v["group"]["order_phase"]["group_ops"],
        "order_phase_mulmods": v["group"]["order_phase"]["mulmods"]["total"],
        "ic_order_phase_group_ops": v["index_calculus"]["order_phase_group_ops"],
        "ic_order_phase_mulmods": op_mulmods,
        "ic_linear_algebra_mulmods": la_mulmods,
        "ic_native_mulmods": native,
        "rho_walk_group_ops": v["rho"]["walk_group_ops"],
        "rho_group_ops": v["rho"]["group_ops"],
        "rho_verified": v["rho"]["verified"],
        "group_ops_total": v["group_ops_total"],
        "c_j_add_mul": v["field_ops"]["c_j"]["add_mul"],
        "ic_in_additions": v["field_ops"]["index_calculus_in_additions"],
        "rho_in_additions": v["field_ops"]["rho_in_additions"],
        "ic_over_rho_at_0_01_1_gae": band.as_ref().map(|(r, _)| r.clone()),
        "band_order": band.map(|(_, o)| o),
        "seconds_total": v["seconds_total"],
        "seconds_prepare": v["seconds_prepare"],
        "discarded_draws": v["discarded_draws"].as_array().map(|a| a.len()),
        "seconds_with_draws": v["seconds_with_draws"],
        "seconds": seconds,
    });
    if let (Some(a), Value::Object(b)) = (row.as_object_mut(), costs) {
        a.extend(b);
    }
    row
}

/// The time `seconds_total` leaves out: the reported draw's preparation
/// (curve, order, instance) and the random-curve draws refused before it.
fn print_discarded_draws(report: &Value) {
    if let Some(s) = report["seconds_prepare"].as_f64() {
        println!(
            "Prepared in {s:.2}s (curve, order by counting or BSGS, instance; not in the run's time)"
        );
    }
    let Some(d) = report["discarded_draws"]
        .as_array()
        .filter(|d| !d.is_empty())
    else {
        return;
    };
    let secs: f64 = d.iter().filter_map(|x| x["seconds"].as_f64()).sum();
    println!(
        "Discarded draws: {} ({:.2}s; with them the run took {:.2}s)",
        d.len(),
        secs,
        report["seconds_with_draws"].as_f64().unwrap_or(0.0)
    );
    for x in d {
        println!(
            "  seed {}: {} ({:.2}s)",
            x["seed"],
            x["reason"].as_str().unwrap_or("?"),
            x["seconds"].as_f64().unwrap_or(0.0)
        );
    }
}

fn subgroup_of(text: &str) -> Result<bool, String> {
    match text {
        "prime" => Ok(false),
        "full" => Ok(true),
        other => Err(format!(
            "usage: --subgroup takes prime or full (got {other:?})"
        )),
    }
}

fn sweep(args: &SweepArgs) -> Result<Value, String> {
    let genera = parse_genera(&args.genera)?;
    let bits = n_bits(&args.n_bits)?;
    let full_subgroup = subgroup_of(&args.subgroup)?;
    let order_method = OrderMethod::parse(&args.order_from)?;
    let mut models = Vec::new();
    for name in &args.models {
        models.push(Model::parse(name)?);
    }
    if args.m.is_some() && !models.contains(&Model::Superelliptic) {
        return Err("usage: --m is for superelliptic cells, and --models has none".into());
    }
    let params = params_of(&args.ic, args.seed)?;
    let mut rows = Vec::new();
    let (mut run, mut verified, mut skipped, mut failed) = (0usize, 0usize, 0usize, 0usize);
    let mut ranked = [0usize; 3];
    let t0 = Instant::now();
    for &model in &models {
        for &g in &genera {
            let mut spec = CurveSpec::new(model);
            spec.genus = Some(g);
            spec.n_bits = bits;
            spec.seed = args.seed;
            spec.p_bits = args.p_bits;
            spec.full_subgroup = full_subgroup;
            spec.order_method = order_method;
            spec.min_p = args.min_p;
            if model == Model::Superelliptic {
                spec.m = args.m;
            }
            spec.source = args.source.as_deref().map(Source::parse).transpose()?;
            // As for `run`: without --source, a given --p or --field turns a
            // Jacobi-sum default into a random curve over that field; cells
            // that stay Jacobi-sum (three-point) choose their own prime.
            let field_given = args.p.is_some() || args.field.is_some();
            let source = spec.source.unwrap_or_else(|| {
                let s = default_source(model, g, false);
                if s == Source::Jacobi && field_given && model.sources().contains(&Source::Random) {
                    Source::Random
                } else {
                    s
                }
            });
            if source != Source::Jacobi {
                spec.p = args.p.as_deref().map(big_integer).transpose()?;
                if let Some(text) = &args.field {
                    let (p, k) = field_spec(text)?;
                    spec.p = Some(p);
                    spec.ext_degree = k;
                }
            }
            let t = Instant::now();
            let outcome = run_spec(&spec, &params);
            if let Err(e) = &outcome {
                // Not run: a shape the model does not take, a cell refused
                // for its predicted cost, or a Jacobian too small to hold a
                // prime subgroup of 8 bits in any of its draws (no instance
                // exists). The reason is kept in the row.
                if e.starts_with("usage:")
                    || e.starts_with("unsupported:")
                    || e.starts_with("refused:")
                    || e.starts_with("no prime subgroup")
                {
                    skipped += 1;
                    eprintln!("  {:<14} g={g:<3} skipped: {e}", model.name());
                    rows.push(json!({"model": model.name(), "genus": g, "status": "skipped", "reason": e}));
                    continue;
                }
            }
            run += 1;
            let row = match outcome {
                Ok(v) => {
                    let ok = v["status"] == "complete";
                    if ok {
                        verified += 1;
                    } else {
                        failed += 1;
                    }
                    let r = sweep_row(model, g, &v, t.elapsed().as_secs_f64());
                    if r["solver"] == "pohlig-hellman" {
                        eprintln!(
                            "  {:<14} g={g:<3} p={:<6} N={:>2} bits  Pohlig-Hellman: {} digit(s) for IC, {} by sub-run (largest q {} bits, |FB|={}) verified={} ({:.2}s)",
                            model.name(),
                            r["p"],
                            r["n_bits"],
                            r["ph_ic_digits"],
                            r["ph_ic_sub_runs"],
                            r["ph_largest_q_bits"],
                            r["factor_base"],
                            r["ic_verified"],
                            t.elapsed().as_secs_f64()
                        );
                    } else {
                        eprintln!(
                            "  {:<14} g={g:<3} p={:<6} N={:>2} bits  B={} |FB|={:<6} {:<5} trials={:<9} verified={} ({:.2}s)",
                            model.name(),
                            r["p"],
                            r["n_bits"],
                            r["bound"],
                            r["factor_base"],
                            r["relation_source"].as_str().unwrap_or("?"),
                            r["trials"],
                            r["ic_verified"],
                            t.elapsed().as_secs_f64()
                        );
                    }
                    if let Some(s) = r["order_phase_seconds"].as_f64() {
                        eprintln!(
                            "  {:<14}       order phase: {s:.2}s, {} group ops, {} mulmods mod the CRT primes",
                            "", r["order_phase_group_ops"], r["order_phase_mulmods"]
                        );
                    }
                    if let (Some(ic), Some(rho), Some(cj)) = (
                        r["ic_in_additions"].as_f64(),
                        r["rho_in_additions"].as_f64(),
                        r["c_j_add_mul"].as_f64(),
                    ) {
                        eprintln!(
                            "  {:<14}       in additions (c_J = {cj:.0} products): IC {ic:.0}, rho {rho:.0}",
                            ""
                        );
                    }
                    if let (Some(ratios), Some(order)) = (
                        r["ic_over_rho_at_0_01_1_gae"].as_array(),
                        r["band_order"].as_str(),
                    ) {
                        let text: Vec<String> = ratios
                            .iter()
                            .map(|x| format!("{:.2}", x.as_f64().unwrap_or(f64::NAN)))
                            .collect();
                        eprintln!(
                            "  {:<14}       IC / rho at 0 / 0.1 / 1 GAE per native mulmod ({} of them): {} ({order})",
                            "", r["ic_native_mulmods"], text.join(" / ")
                        );
                        ranked[match order {
                            "IC above rho" => 0,
                            "IC below rho" => 1,
                            _ => 2,
                        }] += 1;
                    }
                    r
                }
                Err(e) => {
                    failed += 1;
                    eprintln!("  {:<14} g={g:<3} failed: {e}", model.name());
                    json!({"model": model.name(), "genus": g, "status": "failed", "reason": e, "seconds": t.elapsed().as_secs_f64()})
                }
            };
            rows.push(row);
        }
    }
    let status = if failed == 0 && run > 0 {
        "complete"
    } else {
        "failed"
    };
    Ok(json!({
        "schema_version": 1, "schema": "ic.hec.sweep/v1", "operation": "hec-sweep",
        "status": status, "cells_run": run, "cells_verified": verified,
        "cells_skipped": skipped, "cells_failed": failed,
        "all_verified": failed == 0 && run > 0,
        "subgroup": args.subgroup, "order_from": args.order_from,
        "band": {
            "rows_ic_above_rho": ranked[0], "rows_ic_below_rho": ranked[1],
            "rows_not_ranked": ranked[2],
            "note": "rows with --rho: the index calculus in additions plus its native multiplications (linear algebra mod N, order phase modulo the CRT primes), priced at 0, 0.1 and 1 GAE each, over rho in additions; ranked only where the order holds across the band (AGENTS.md §5a). The order phase is charged to the index calculus only; rho is given its N",
        },
        "seconds": t0.elapsed().as_secs_f64(), "rows": rows, "pcc": "unverified",
    }))
}

/// Execute `ic hec`.
pub fn run(args: HecArgs) -> Result<Value, String> {
    match &args.action {
        HecAction::Models => Ok(models()),
        HecAction::Inspect(r) => {
            let prep = prepare(&spec_of(&r.curve)?)?;
            Ok(inspect_any(&prep, &params_of(&r.ic, r.curve.seed)?))
        }
        HecAction::Instance(r) => Ok(with_challenge(
            &r.curve,
            instance_any(&prepare(&spec_of(&r.curve)?)?),
        )),
        HecAction::Run(r) => Ok(with_challenge(
            &r.curve,
            run_spec(&spec_of(&r.curve)?, &params_of(&r.ic, r.curve.seed)?)?,
        )),
        HecAction::Rho(r) => {
            let mut params = params_of(&r.ic, r.curve.seed)?;
            params.index_calculus = false;
            params.rho = true;
            let mut v = run_spec(&spec_of(&r.curve)?, &params)?;
            v["operation"] = json!("hec-rho");
            Ok(with_challenge(&r.curve, v))
        }
        HecAction::Sweep(s) => sweep(s),
        HecAction::Verify(r) => {
            let k = match r.k.strip_prefix("0x").or_else(|| r.k.strip_prefix("0X")) {
                Some(hex) => BigUint::parse_bytes(hex.as_bytes(), 16),
                None => r.k.parse::<BigUint>().ok(),
            }
            .ok_or_else(|| format!("usage: --k {:?} is not a decimal or 0x hex integer", r.k))?;
            let spec = spec_of(&r.curve)?;
            if spec.d1.is_none() || spec.d2.is_none() {
                return Err(
                    "usage: verify checks supplied targets: give --d1, --d2 and --k".into(),
                );
            }
            verify_any(&prepare(&spec)?, &k)
        }
    }
}

/// A target as `u:v` (coefficients constant first), from its `mumford`
/// JSON; `None` when the class has no such form.
fn target_pair(elem: &Value) -> Option<String> {
    let coeffs = |a: &Value| -> Option<String> {
        let items: Option<Vec<String>> = a
            .as_array()?
            .iter()
            .map(|x| match x {
                Value::String(s) => Some(s.clone()),
                Value::Number(n) => Some(n.to_string()),
                _ => None,
            })
            .collect();
        Some(items?.join(","))
    };
    let m = elem.get("mumford")?;
    Some(format!("{}:{}", coeffs(&m["u"])?, coeffs(&m["v"])?))
}

/// Human-readable summary of an `ic hec` report.
pub fn display(report: &Value) {
    let shape = &report["shape"];
    let head = || {
        println!(
            "{} genus {} over {} ({}): {}",
            shape["model"].as_str().unwrap_or("?"),
            shape["genus"],
            shape["field"]
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| format!("F_{}", shape["p"])),
            shape["source"].as_str().unwrap_or("?"),
            shape["curve"].as_str().unwrap_or("?")
        );
    };
    match report["operation"].as_str() {
        Some("hec-models") => {
            for m in report["models"].as_array().into_iter().flatten() {
                println!(
                    "{:<14} genus {:<10} sources {:<22} {}",
                    m["model"].as_str().unwrap_or("?"),
                    m["genera"]
                        .as_str()
                        .unwrap_or("?")
                        .split(' ')
                        .next()
                        .unwrap_or("?"),
                    m["sources"]
                        .as_array()
                        .map(|a| a
                            .iter()
                            .filter_map(|s| s.as_str())
                            .collect::<Vec<_>>()
                            .join(","))
                        .unwrap_or_default(),
                    m["equation"].as_str().unwrap_or("")
                );
            }
        }
        Some("hec-inspect") => {
            head();
            let lr = &report["line_relations"];
            println!(
                "Lines y - L(x), deg L = {}: residual degree {} against {} for a reduced divisor",
                lr["degree"], lr["residual_degree"], lr["walk_degree"]
            );
            println!(
                "Order: {} ({})",
                report["order"]
                    .as_str()
                    .unwrap_or("unknown before relations"),
                report["order_source"].as_str().unwrap_or("-")
            );
            println!(
                "Planned bound: walk B = {}, lines B = {}",
                report["bound_walk"], report["bound_lines"]
            );
            for c in report["plan_lines"].as_array().into_iter().flatten() {
                println!(
                    "  B={:<2} places ~{:<10.0} walk P(smooth) {:.3e}  line P(smooth) {:.3e}  predicted trials {:.3e}{}",
                    c["bound"].as_u64().unwrap_or(0),
                    c["places_estimate"].as_f64().unwrap_or(0.0),
                    c["walk_smooth_probability"].as_f64().unwrap_or(0.0),
                    c["line_smooth_probability"].as_f64().unwrap_or(0.0),
                    c["predicted_trials"].as_f64().unwrap_or(0.0),
                    if c["admissible"] == true { "" } else { "  (over a cap)" }
                );
            }
        }
        Some("hec-instance") => {
            head();
            match report["instance"].as_object().filter(|i| !i["n"].is_null()) {
                Some(i) => println!(
                    "N = {} ({} bits), planted k = {}; order {} ({})",
                    i["n"].as_str().unwrap_or("?"),
                    i["n_bits"],
                    i["planted_k"].as_str().unwrap_or("?"),
                    report["order"].as_str().unwrap_or("?"),
                    report["order_source"].as_str().unwrap_or("?")
                ),
                None => println!("{}", report["note"].as_str().unwrap_or("no instance")),
            }
            // The targets in the form --d1/--d2 take, when they have one
            // (plane quartics: at the base point the run must reuse).
            if let Some(bp) = shape["base_point"]["arg"].as_str() {
                println!("--base-point {bp}");
            }
            for name in ["d1", "d2"] {
                if let Some(pair) = target_pair(&report["instance"][name]) {
                    println!("--{name} {pair}");
                }
            }
        }
        Some("hec-verify") => {
            head();
            if let Some(bp) = shape["base_point"]["arg"].as_str() {
                println!("Base point: {bp}");
            }
            let n = report["n"].as_str();
            println!(
                "[k]D1 = D2: {} for k = {}{}",
                if report["verified"] == true {
                    "holds"
                } else {
                    "does not hold"
                },
                report["k"].as_str().unwrap_or("?"),
                n.map(|n| format!(
                    " (N = {n}, k mod N = {})",
                    report["k_mod_n"].as_str().unwrap_or("?")
                ))
                .unwrap_or_default()
            );
            if let Some(note) = report["note"].as_str() {
                println!("Note: {note}");
            }
            println!(
                "Status: {} [pcc:unverified]",
                report["status"].as_str().unwrap_or("?")
            );
        }
        Some("hec-run") | Some("hec-rho") => {
            head();
            let grp = &report["group"];
            println!(
                "Subgroup N = {} ({} bits); order {} [{}]",
                grp["n"].as_str().unwrap_or("?"),
                grp["n_bits"],
                grp["order"].as_str().unwrap_or("?"),
                grp["order_source"].as_str().unwrap_or("?")
            );
            // With the order from the relation lattice, `instance` cannot
            // plant: the run prints the targets in the form --d1/--d2 take.
            if grp["order_phase"].is_object() {
                let pairs: Vec<String> = ["d1", "d2"]
                    .iter()
                    .filter_map(|name| {
                        target_pair(&report["instance"][name]).map(|p| format!("--{name} {p}"))
                    })
                    .collect();
                if pairs.len() == 2 {
                    // A random curve is fixed by its seed, which a redraw
                    // (a subgroup below --n-bits) moves on from the one given.
                    let seed = if shape["source"] == "random" {
                        format!("--seed {} ", report["seed"])
                    } else {
                        String::new()
                    };
                    let bp = shape["base_point"]["arg"]
                        .as_str()
                        .map(|b| format!("--base-point {b} "))
                        .unwrap_or_default();
                    println!("Targets: {seed}{bp}{}", pairs.join(" "));
                }
            }
            if let Some(subs) = report["pohlig_hellman"]["subproblems"].as_array() {
                let fac: Vec<String> = grp["factorization"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|f| format!("{}^{}", f["q"].as_str().unwrap_or("?"), f["e"]))
                    .collect();
                println!("Pohlig-Hellman: N = {}", fac.join(" * "));
                for s in subs {
                    println!(
                        "  mod {} ({} bits), digit {} for {}: {} -> {}, {:.3}s",
                        s["q"].as_str().unwrap_or("?"),
                        s["q_bits"],
                        s["digit_index"],
                        s["for"].as_str().unwrap_or("?"),
                        s["solver"].as_str().unwrap_or("?"),
                        s["digit"].as_str().unwrap_or("?"),
                        s["seconds"].as_f64().unwrap_or(0.0)
                    );
                }
                for key in ["index_calculus", "rho"] {
                    let r = &report[key];
                    if !r.is_null() {
                        println!(
                            "{}: k = {}, verified {}, matches planted {}",
                            if key == "rho" {
                                "Rho"
                            } else {
                                "Index calculus"
                            },
                            r["recovered"].as_str().unwrap_or("?"),
                            r["verified"],
                            r["matches_planted"]
                        );
                    }
                }
                for n in report["notes"].as_array().into_iter().flatten() {
                    println!("Note: {}", n.as_str().unwrap_or(""));
                }
                print_discarded_draws(report);
                println!(
                    "Status: {} in {:.3}s [pcc:unverified]",
                    report["status"].as_str().unwrap_or("?"),
                    report["seconds_total"].as_f64().unwrap_or(0.0)
                );
                return;
            }
            let ic = &report["index_calculus"];
            if !ic.is_null() {
                let plan = &report["plan"];
                let fb = &report["factor_base"];
                let rel = &report["relations"];
                println!(
                    "Factor base: B = {} ({}), {} places; relations: {} ({} vertical, {} homogeneous, {} anchored)",
                    plan["bound"],
                    plan["bound_source"].as_str().unwrap_or("?"),
                    fb["size"],
                    plan["relation_source"].as_str().unwrap_or("?"),
                    rel["vertical"],
                    rel["homogeneous"],
                    rel["anchored"]
                );
                if !rel["lines"].is_null() {
                    println!(
                        "Lines (deg L = {}, residual {}): {} trials, smooth rate {:.4} (predicted {:.4})",
                        plan["line_degree"],
                        plan["line_residual_degree"],
                        rel["lines"]["trials"],
                        rel["line_smooth_rate"].as_f64().unwrap_or(0.0),
                        rel["line_smooth_rate_predicted_from_places"]
                            .as_f64()
                            .unwrap_or(f64::NAN)
                    );
                }
                println!(
                    "Walk: {} trials, smooth rate {:.4} (predicted {:.4}), {} group operations",
                    rel["walk"]["trials"],
                    rel["walk"]["smooth_rate"].as_f64().unwrap_or(0.0),
                    rel["walk_smooth_rate_predicted_from_places"]
                        .as_f64()
                        .unwrap_or(f64::NAN),
                    rel["walk"]["walk_group_ops"]
                );
                let la = &report["linear_algebra"]["stats"];
                println!(
                    "Linear algebra: {} rows x {} columns, {} eliminated sparsely, dense core {}x{}, {:.3}s",
                    la["rows_in"],
                    la["columns_in"],
                    la["eliminated_columns"],
                    la["dense_rows"],
                    la["dense_columns"],
                    report["linear_algebra"]["seconds"].as_f64().unwrap_or(0.0)
                );
                println!(
                    "Index calculus: k = {}, verified {}, matches planted {}; {} group operations, {} trials; {} relations replayed, {} failed",
                    ic["recovered"].as_str().unwrap_or("none"),
                    ic["verified"],
                    ic["matches_planted"],
                    ic["group_ops"],
                    ic["trials"],
                    rel["replayed_in_group"],
                    rel["replay_failures"]
                );
            }
            let rho = &report["rho"];
            if !rho.is_null() {
                if rho["error"].is_string() {
                    println!("Rho: {}", rho["error"].as_str().unwrap_or("?"));
                } else {
                    println!(
                        "Rho: k = {}, verified {}; {} walk + {} setup group operations (S = {:.2}), {:.3}s",
                        rho["recovered"].as_str().unwrap_or("?"),
                        rho["verified"],
                        rho["walk_group_ops"],
                        rho["setup_group_ops"],
                        rho["s_walk"].as_f64().unwrap_or(0.0),
                        rho["seconds"].as_f64().unwrap_or(0.0)
                    );
                }
            }
            for note in report["notes"].as_array().into_iter().flatten() {
                println!("Note: {}", note.as_str().unwrap_or(""));
            }
            print_discarded_draws(report);
            println!(
                "Status: {} in {:.3}s [pcc:unverified]",
                report["status"].as_str().unwrap_or("?"),
                report["seconds_total"].as_f64().unwrap_or(0.0)
            );
        }
        Some("hec-sweep") => {
            println!(
                "Sweep: {} cell(s) run, {} verified, {} skipped, {} failed in {:.1}s; all verified: {}",
                report["cells_run"],
                report["cells_verified"],
                report["cells_skipped"],
                report["cells_failed"],
                report["seconds"].as_f64().unwrap_or(0.0),
                report["all_verified"]
            );
        }
        _ => println!("{}", serde_json::to_string_pretty(report).unwrap()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genus_lists_and_ranges_parse() {
        assert_eq!(parse_genera("2..5").unwrap(), vec![2, 3, 4, 5]);
        assert_eq!(parse_genera("2..=4").unwrap(), vec![2, 3, 4]);
        assert_eq!(parse_genera("2-4").unwrap(), vec![2, 3, 4]);
        assert_eq!(parse_genera("2,8,32").unwrap(), vec![2, 8, 32]);
        assert!(parse_genera("5..2").is_err());
        assert_eq!(parse_genera("3..5,9,12").unwrap(), vec![3, 4, 5, 9, 12]);
    }
}
