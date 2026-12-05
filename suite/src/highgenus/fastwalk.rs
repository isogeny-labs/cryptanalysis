//! Parallel Enge–Gaudry relation search for hyperelliptic curves over small
//! binary fields, on the byte engine of [`super::binfast`].
//!
//! DLP mode only (`D₁`, `D₂` and the prime `N` known). Each worker thread
//! runs its own `r`-adding walks with steps `Tⱼ = aⱼD₁ + bⱼD₂` (as in
//! Jacobson–Menezes–Stein 2001: no factor-base places in the steps, so a
//! relation row holds only the places of its smooth divisor) from a start
//! `α₀D₁ + β₀D₂`; a walk point `x` with `B`-smooth `u` is decomposed by the
//! generic engine (factorisation over `F_q`, places `(π, v mod π)`) into
//! `Σ c_P P = αD₁ + βD₂`, `α = α₀ + Σ nⱼaⱼ`, `β = β₀ + Σ nⱼbⱼ` with `nⱼ` the
//! number of times the walk took step `j`. Workers draw from their own
//! seeded streams (`seed`, worker index); which worker reaches the target
//! first, and so the exact relation set, depends on scheduling, which is
//! why every logarithm is still verified by a scalar multiplication.
//!
//! Relations can be appended to a JSON-lines checkpoint as they are found
//! (one header line, then one line per relation with its places as
//! coefficient lists, multiplicities and `α`, `β`) and loaded again by
//! [`load_checkpoint`], so a long search resumes where it stopped.

use std::collections::{HashSet, VecDeque};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use num_bigint::BigUint;
use num_traits::Zero;
use rand::rngs::StdRng;
use rand::SeedableRng;
use serde_json::{json, Value};

use super::binfast::{BinCurve, BD};
use super::cantor::{Divisor, HyperellipticCurve};
use super::fp::{Fe, Fp};
use super::ic::{
    resolve_places, FactorBase, IcParams, IndexCalculusCurve, LargePrimes, PlaceKey, Relation,
    SearchStats,
};
use super::poly::Poly;
use super::rho::random_below;
use super::HgError;

/// Options of the parallel search.
#[derive(Clone, Debug, Default)]
pub struct FastWalkParams {
    /// Worker threads (0: every available core).
    pub threads: usize,
    /// JSON-lines file the relations are appended to.
    pub checkpoint: Option<PathBuf>,
    /// Print a progress line to stderr about every this many seconds (0: off).
    pub progress_seconds: f64,
}

impl FastWalkParams {
    pub fn worker_count(&self) -> usize {
        if self.threads > 0 {
            self.threads
        } else {
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1)
        }
    }
}

/// Number of recent walk points remembered for cycle detection.
const CYCLE_WINDOW: usize = 64;
/// Trials between updates of the shared counters.
const FLUSH: u64 = 1024;

fn poly_json(p: &Poly) -> Value {
    Value::Array(
        p.c.iter()
            .map(|c| json!(c.to_biguint().to_string()))
            .collect(),
    )
}

fn poly_from_json(v: &Value, field: &Fp) -> Option<Poly> {
    let arr = v.as_array()?;
    let mut c = Vec::with_capacity(arr.len());
    for x in arr {
        c.push(Fe::parse(x.as_str()?)?);
    }
    Some(Poly::from_fe(c, field))
}

/// The header that ties a checkpoint to one curve, instance and bound.
pub fn checkpoint_header(
    curve_description: &str,
    n: &BigUint,
    d1: &Value,
    d2: &Value,
    bound: usize,
) -> Value {
    // Only the curve's own identity (its equation over its field) belongs in
    // the header, not the annotations appended after it (" [draw k of 32
    // curve draws: …; 0.00s for all of them]", supplied-target or subfield
    // notes), whose draw timing is not reproducible across runs: a resume of
    // the same instance must match its own earlier checkpoint. n, d1, d2 and
    // the bound pin the instance; the canonical equation guards the curve.
    let curve = curve_description
        .split(" [")
        .next()
        .unwrap_or(curve_description)
        .trim_end();
    json!({
        "schema": "ic.hec.relations/v1",
        "curve": curve,
        "n": n.to_string(),
        "d1": d1, "d2": d2,
        "bound": bound,
    })
}

/// The header line of a relation file.
pub fn read_checkpoint_header(path: &Path) -> Result<Value, String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let first = BufReader::new(file)
        .lines()
        .next()
        .ok_or_else(|| format!("{}: empty relation file", path.display()))?
        .map_err(|e| e.to_string())?;
    serde_json::from_str(&first).map_err(|e| format!("{}: bad header: {e}", path.display()))
}

/// Relations of a checkpoint whose header matches `header` (`Ok(empty)`
/// when the file does not exist), resolved against `fb` (and `lp`).
pub fn load_checkpoint(
    path: &Path,
    header: &Value,
    field: &Fp,
    fb: &FactorBase<impl Clone>,
    mut lp: Option<&mut LargePrimes>,
    seen: &mut HashSet<Vec<(usize, i64)>>,
) -> Result<(Vec<Relation>, usize), String> {
    let Ok(file) = File::open(path) else {
        return Ok((Vec::new(), 0));
    };
    let mut lines = BufReader::new(file).lines();
    let Some(first) = lines.next() else {
        return Ok((Vec::new(), 0));
    };
    let first: Value = serde_json::from_str(&first.map_err(|e| e.to_string())?)
        .map_err(|e| format!("checkpoint {}: bad header: {e}", path.display()))?;
    for key in ["schema", "curve", "n", "d1", "d2", "bound"] {
        if first[key] != header[key] {
            return Err(format!(
                "checkpoint {} belongs to another run ({key} differs); use a new --relations-file",
                path.display()
            ));
        }
    }
    let mut out = Vec::new();
    let mut skipped = 0usize;
    for line in lines {
        let line = line.map_err(|e| e.to_string())?;
        if line.trim().is_empty() {
            continue;
        }
        // A line cut short by an interrupted run is skipped.
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            skipped += 1;
            continue;
        };
        let parsed = (|| {
            let mut places = Vec::new();
            for pl in v["places"].as_array()? {
                let pi = poly_from_json(&pl[0], field)?;
                let r = poly_from_json(&pl[1], field)?;
                places.push((PlaceKey { pi, r }, pl[2].as_i64()?));
            }
            let alpha: BigUint = v["alpha"].as_str()?.parse().ok()?;
            let beta: BigUint = v["beta"].as_str()?.parse().ok()?;
            Some((places, alpha, beta))
        })();
        let Some((places, alpha, beta)) = parsed else {
            skipped += 1;
            continue;
        };
        let Some(cols) = resolve_places(fb, lp.as_deref_mut(), places) else {
            skipped += 1;
            continue;
        };
        let coeffs = combine(cols);
        if seen.insert(coeffs.clone()) {
            out.push(Relation {
                coeffs,
                alpha,
                beta,
            });
        }
    }
    Ok((out, skipped))
}

fn combine(cols: Vec<(usize, i64)>) -> Vec<(usize, i64)> {
    let mut v = cols;
    v.sort_unstable();
    let mut out: Vec<(usize, i64)> = Vec::with_capacity(v.len());
    for (i, c) in v {
        match out.last_mut() {
            Some((j, d)) if *j == i => *d += c,
            _ => out.push((i, c)),
        }
    }
    out.retain(|&(_, c)| c != 0);
    out
}

struct Shared<'a> {
    found: Mutex<Vec<Relation>>,
    seen: Mutex<HashSet<Vec<(usize, i64)>>>,
    lp: Option<Mutex<&'a mut LargePrimes>>,
    sink: Option<Mutex<BufWriter<File>>>,
    count: AtomicUsize,
    trials: AtomicU64,
    smooth: AtomicU64,
    duplicates: AtomicU64,
    walks: AtomicU64,
    group_ops: AtomicU64,
    stop: AtomicBool,
    exhausted: AtomicBool,
}

/// Collect `count` new DLP relations in parallel (see the module docs).
#[allow(clippy::too_many_arguments)]
pub fn collect_dlp_relations(
    curve: &HyperellipticCurve,
    bc: &BinCurve,
    fb: &FactorBase<Divisor>,
    d1: &Divisor,
    d2: &Divisor,
    n: &BigUint,
    count: usize,
    params: &IcParams,
    fast: &FastWalkParams,
    lp: Option<&mut LargePrimes>,
    seen: &mut HashSet<Vec<(usize, i64)>>,
    header: Option<&Value>,
) -> Result<(Vec<Relation>, SearchStats), HgError> {
    if fb.is_empty() {
        return Err(HgError::Unsupported("empty factor base"));
    }
    let workers = fast.worker_count().max(1);
    let sink = match &fast.checkpoint {
        Some(path) => {
            let fresh = std::fs::metadata(path)
                .map(|m| m.len() == 0)
                .unwrap_or(true);
            let file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .map_err(|_| HgError::Unsupported("cannot open the relations file"))?;
            let mut w = BufWriter::new(file);
            if fresh {
                if let Some(h) = header {
                    let _ = writeln!(w, "{h}");
                    let _ = w.flush();
                }
            }
            Some(Mutex::new(w))
        }
        None => None,
    };
    let shared = Shared {
        found: Mutex::new(Vec::with_capacity(count)),
        seen: Mutex::new(std::mem::take(seen)),
        lp: lp.map(Mutex::new),
        sink,
        count: AtomicUsize::new(0),
        trials: AtomicU64::new(0),
        smooth: AtomicU64::new(0),
        duplicates: AtomicU64::new(0),
        walks: AtomicU64::new(0),
        group_ops: AtomicU64::new(0),
        stop: AtomicBool::new(count == 0),
        exhausted: AtomicBool::new(false),
    };
    let d1f = bc.from_divisor(d1);
    let d2f = bc.from_divisor(d2);
    let bound = fb.bound;
    let q = curve.field().q_f64();
    let max_walk_len = (q.powf(curve.genus() as f64 / 2.0) / 16.0).clamp(256.0, 1.0e6) as u64;
    let t0 = Instant::now();
    std::thread::scope(|scope| {
        for w in 0..workers {
            let shared = &shared;
            let d1f = &d1f;
            let d2f = &d2f;
            // Each worker owns a copy: the curve's operation counter is a Cell.
            let own = curve.clone();
            scope.spawn(move || {
                worker(
                    w,
                    workers,
                    own,
                    bc,
                    fb,
                    d1f,
                    d2f,
                    n,
                    count,
                    bound,
                    params,
                    fast,
                    max_walk_len,
                    shared,
                    t0,
                )
            });
        }
    });
    if let Some(sink) = &shared.sink {
        let _ = sink.lock().unwrap().flush();
    }
    *seen = shared.seen.into_inner().unwrap();
    let stats = SearchStats {
        exhausted: shared.exhausted.load(Ordering::Relaxed),
        trials: shared.trials.load(Ordering::Relaxed),
        smooth: shared.smooth.load(Ordering::Relaxed),
        duplicates: shared.duplicates.load(Ordering::Relaxed),
        walk_ops: shared.group_ops.load(Ordering::Relaxed),
        setup_ops: 0,
        walks: shared.walks.load(Ordering::Relaxed),
    };
    Ok((shared.found.into_inner().unwrap(), stats))
}

#[allow(clippy::too_many_arguments)]
fn worker(
    w: usize,
    workers: usize,
    gcurve: HyperellipticCurve,
    bc: &BinCurve,
    fb: &FactorBase<Divisor>,
    d1: &BD,
    d2: &BD,
    n: &BigUint,
    count: usize,
    bound: usize,
    params: &IcParams,
    fast: &FastWalkParams,
    max_walk_len: u64,
    shared: &Shared<'_>,
    t0: Instant,
) {
    let mut rng = StdRng::seed_from_u64(
        params.seed ^ 0xfa57_3a1c_0000_0000 ^ ((w as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15)),
    );
    let r = params.branches.max(4);
    let mut a = Vec::with_capacity(r);
    let mut b = Vec::with_capacity(r);
    let mut steps = Vec::with_capacity(r);
    let mut ops = 0u64;
    let bits = n.bits();
    for _ in 0..r {
        let aj = random_below(&mut rng, n);
        let bj = random_below(&mut rng, n);
        steps.push(bc.add(&bc.scalar_mul(&aj, d1), &bc.scalar_mul(&bj, d2)));
        ops += 4 * bits + 1;
        a.push(aj);
        b.push(bj);
    }
    let mut local_trials = 0u64;
    let mut last_report = Instant::now();
    'walks: loop {
        if shared.stop.load(Ordering::Relaxed) {
            break;
        }
        shared.walks.fetch_add(1, Ordering::Relaxed);
        let a0 = random_below(&mut rng, n);
        let b0 = random_below(&mut rng, n);
        let mut x = bc.add(&bc.scalar_mul(&a0, d1), &bc.scalar_mul(&b0, d2));
        ops += 4 * bits + 1;
        let mut counts = vec![0u64; r];
        let mut hits = 0u64;
        let mut walk_len = 0u64;
        let mut recent: VecDeque<u64> = VecDeque::with_capacity(CYCLE_WINDOW);
        loop {
            walk_len += 1;
            if walk_len > max_walk_len {
                continue 'walks;
            }
            local_trials += 1;
            if local_trials == FLUSH {
                let total = shared.trials.fetch_add(local_trials, Ordering::Relaxed) + local_trials;
                shared.group_ops.fetch_add(ops, Ordering::Relaxed);
                ops = 0;
                local_trials = 0;
                if total >= params.max_trials {
                    shared.exhausted.store(true, Ordering::Relaxed);
                    shared.stop.store(true, Ordering::Relaxed);
                }
                if shared.stop.load(Ordering::Relaxed) {
                    break 'walks;
                }
                if w == 0
                    && fast.progress_seconds > 0.0
                    && last_report.elapsed().as_secs_f64() >= fast.progress_seconds
                {
                    last_report = Instant::now();
                    let found = shared.count.load(Ordering::Relaxed);
                    let secs = t0.elapsed().as_secs_f64();
                    let rate = total as f64 / secs.max(1e-9);
                    let smooth = shared.smooth.load(Ordering::Relaxed);
                    let per = if found > 0 {
                        total as f64 / found as f64
                    } else {
                        f64::NAN
                    };
                    let eta = if found > 0 {
                        (count.saturating_sub(found)) as f64 * per / rate
                    } else {
                        f64::NAN
                    };
                    eprintln!(
                        "[ic-fast] {secs:.0}s workers {workers} trials {total} ({rate:.0}/s) smooth {smooth} relations {found}/{count} trials/relation {per:.0} eta {eta:.0}s"
                    );
                }
            }
            let hx = x.hash64();
            if recent.contains(&hx) {
                continue 'walks;
            }
            if recent.len() == CYCLE_WINDOW {
                recent.pop_front();
            }
            recent.push_back(hx);
            if bc.is_smooth(&x.u, bound) == Some(true) {
                shared.smooth.fetch_add(1, Ordering::Relaxed);
                let div = bc.to_divisor(&x);
                if let Some(dec) = gcurve.decompose(&div, bound, &mut rng) {
                    let places: Vec<(PlaceKey, i64)> =
                        dec.into_iter().map(|(k, c)| (k, c as i64)).collect();
                    let mut alpha = a0.clone();
                    let mut beta = b0.clone();
                    for j in 0..r {
                        if counts[j] > 0 {
                            alpha += &a[j] * counts[j];
                            beta += &b[j] * counts[j];
                        }
                    }
                    alpha %= n;
                    beta %= n;
                    record(shared, fb, places, alpha, beta, count);
                }
                hits += 1;
                if params.restart_every > 0 && hits >= params.restart_every {
                    continue 'walks;
                }
            }
            let j = (hx % r as u64) as usize;
            counts[j] += 1;
            x = bc.add(&x, &steps[j]);
            ops += 1;
        }
    }
    shared.trials.fetch_add(local_trials, Ordering::Relaxed);
    shared.group_ops.fetch_add(ops, Ordering::Relaxed);
}

fn record(
    shared: &Shared<'_>,
    fb: &FactorBase<Divisor>,
    places: Vec<(PlaceKey, i64)>,
    alpha: BigUint,
    beta: BigUint,
    count: usize,
) {
    if alpha.is_zero() && beta.is_zero() && places.is_empty() {
        return;
    }
    let line = shared.sink.as_ref().map(|_| {
        let pl: Vec<Value> = places
            .iter()
            .map(|(k, c)| json!([poly_json(&k.pi), poly_json(&k.r), c]))
            .collect();
        json!({"places": pl, "alpha": alpha.to_string(), "beta": beta.to_string()}).to_string()
    });
    let cols = {
        let mut guard = shared.lp.as_ref().map(|m| m.lock().unwrap());
        resolve_places(fb, guard.as_deref_mut().map(|g| &mut **g), places)
    };
    let Some(cols) = cols else {
        return;
    };
    let coeffs = combine(cols);
    if !shared.seen.lock().unwrap().insert(coeffs.clone()) {
        shared.duplicates.fetch_add(1, Ordering::Relaxed);
        return;
    }
    if let (Some(sink), Some(line)) = (&shared.sink, line) {
        let mut w = sink.lock().unwrap();
        let _ = writeln!(w, "{line}");
        let _ = w.flush();
    }
    shared.found.lock().unwrap().push(Relation {
        coeffs,
        alpha,
        beta,
    });
    if shared.count.fetch_add(1, Ordering::Relaxed) + 1 >= count {
        shared.stop.store(true, Ordering::Relaxed);
    }
}
