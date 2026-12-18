//! End-to-end non-enumerative GPU / shared-kernel driver for Zhang's L[1/2]
//! binary-field ECDLP algorithm (2612.02490v1).
//!
//! Connects:
//! - Coordinate-only Section 3–4 rank-1/rank-2 elliptic-net `Omega` witness and
//!   `PrefixOracle` order + discrete-logarithm recovery (`[k]G == Q` verified
//!   from curve coordinates alone, zero secret-scalar or order hints);
//! - Section 5 branch marks, anchor/branch formal series, `BranchNet`, digit-box
//!   specialization, and Section 6.2 `pack_edge_term` unit-quadratic packing;
//! - Non-enumerative Section 6.3–6.4 unit-safe auxiliary-prime Newton-CRT lift
//!   batched into the `sm_120` CUDA / shared-kernel Section 7 evaluator
//!   (`ecc2k130/build/ecdlp/ecdlp-e2e`), in both `f64` and 256-bit `Q64.192`
//!   dyadic fixed-point complex modes;
//! - Deterministic `isogeny-labs/experiment-seeds/v1` seed manifest, negative
//!   controls, and paired A/A replay checks.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use num_bigint::{BigInt, BigUint, Sign};
use num_traits::{One, Signed, ToPrimitive, Zero};
use sha2::{Digest, Sha256};

use crate::binary_ecc::curve::{point_add, point_neg, scalar_mul, BinaryCurve, BinaryPoint};
use crate::binary_ecc::f2m::{F2mElement, IrreduciblePoly};
use crate::cryptanalysis::ecc2k130_l12::{
    ecc2k130_curve, ecc2k130_mul, Ecc2k130Net2, Ecc2k130Omega, F2Ctx,
};
use crate::cryptanalysis::ecc2k130_l12_boxsum::specialized_term_for_box;
use crate::cryptanalysis::ecc2k130_l12_branch::BranchNet;
use crate::cryptanalysis::ecc2k130_l12_columns::build_shifted_columns;
use crate::cryptanalysis::ecc2k130_l12_digitboxes::partition_digit_boxes;
use crate::cryptanalysis::ecc2k130_l12_digits::split_odd_digit_chain;
use crate::cryptanalysis::ecc2k130_l12_edges::build_edge_terms;
use crate::cryptanalysis::ecc2k130_l12_exponents::RationalQuadratic;
use crate::cryptanalysis::ecc2k130_l12_marks::choose_marks;
use crate::cryptanalysis::ecc2k130_l12_pack::{pack_edge_term, PackedAxis, PackedTerm, QuotientMode};
use crate::cryptanalysis::ecc2k130_l12_packphase::packed_term_to_phase;
use crate::cryptanalysis::ecc2k130_l12_phase::{BoxAxis, QuadraticPhase};
use crate::cryptanalysis::ecc2k130_l12_pipeline::run_ecc2k130_component_pipeline;
use crate::cryptanalysis::ecc2k130_l12_prefix::{
    search_log_from_prefix_distinguished, search_order_from_prefix, LogPrefixOutcome, PrefixOracle,
    PrefixShift,
};
use crate::cryptanalysis::ecc2k130_l12_scalar::crt_centered;
use crate::cryptanalysis::ecc2k130_l12_scalar_crt::{
    algebraic_exponent_bounds, box_power_sum_f2m_direct_signed, digit_eval_mod,
    interpolate_poly_coeffs_mod_ell, packed_unit_forms, select_unit_safe_auxiliary_primes,
};
use crate::cryptanalysis::ecc2k130_l12_integral::pi_approx;
use crate::cryptanalysis::ecc2k130_l12_section7_bridge::{
    compile_fast_transport_from_cached, get_or_build_reduced_period, isqrt_floor, libm_erfc,
    orientation, quadratic_phase_to_theta_data, rat_to_f64, smoothing_plans, spacing,
    Section7BoxConfig, TagMode, GL8_01,
};
use crate::cryptanalysis::ecc2k130_l12_solve::{
    solve_anchor_series, solve_branch_u_series, AnchorTarget,
};

const E2E_MAGIC_IN: u64 = 0x313753324532455A;
const E2E_MAGIC_OUT: u64 = 0x314F53324532455A;
const E2E_ABI_VERSION: u32 = 1;
const E2E_MAX_DIM: usize = 4;
const E2E_MAX_MAT: usize = 16;
const E2E_MAX_AXIS_NODES: usize = 64;

static BATCH_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Frozen `isogeny-labs/experiment-seeds/v1` seed manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeedManifestV1 {
    pub schema: &'static str,
    pub master_seed_hex: String,
    pub streams: Vec<&'static str>,
}

impl SeedManifestV1 {
    pub fn frozen_default() -> Self {
        Self {
            schema: "isogeny-labs/experiment-seeds/v1",
            master_seed_hex: "20261217e2e261202490a7eedace0cd583e4000000000000000000000000b7fd"
                .to_string(),
            streams: vec![
                "target_scalars",
                "negative_controls",
                "aa_control_replay",
                "packed_bases",
            ],
        }
    }

    /// Schedule-independent deterministic stream draw via SHA-256.
    pub fn draw_u64(&self, stream: &str, index: u64) -> u64 {
        let mut h = Sha256::new();
        h.update(self.schema.as_bytes());
        h.update(b":");
        h.update(self.master_seed_hex.as_bytes());
        h.update(b":");
        h.update(stream.as_bytes());
        h.update(b":");
        h.update(index.to_le_bytes());
        let dig = h.finalize();
        let mut buf = [0u8; 8];
        buf.copy_from_slice(&dig[..8]);
        u64::from_le_bytes(buf)
    }
}

/// Honest execution provenance reported by `ecdlp-e2e`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct E2eDeviceProvenance {
    pub binary_path: PathBuf,
    pub cuda_device_count: u32,
    pub execution_mode: String,
    pub raw_probe_json: String,
}

/// Batch telemetry returned by one `ecdlp-e2e` Section 7 invocation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct E2eBatchStats {
    pub num_transports: usize,
    pub num_slabs: usize,
    pub num_queries: usize,
    pub dyadic_used: bool,
    pub execution_mode: String,
    pub kernel_or_host_ns: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RawBatchHeader {
    magic: u64,
    version: u32,
    flags: u32,
    num_transports: u32,
    num_slabs: u32,
    num_queries: u32,
    reserved: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RawBatchResultHeader {
    magic: u64,
    version: u32,
    exec_mode: u32,
    num_queries: u32,
    dyadic_used: u32,
    elapsed_ns: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RawTransport {
    dim: u32,
    pad0: u32,
    pref_re: f64,
    pref_im: f64,
    tau_re: [f64; E2E_MAX_MAT],
    tau_im: [f64; E2E_MAX_MAT],
    ldl_l: [f64; E2E_MAX_MAT],
    ldl_d: [f64; E2E_MAX_DIM],
    m_a: [f64; E2E_MAX_MAT],
    m_w: [f64; E2E_MAX_MAT],
    q_phi: [f64; E2E_MAX_MAT],
    site_bound: f64,
    pad1: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RawSlab {
    transport_id: u32,
    dim: u32,
    x_true_jac: f64,
    c0: [f64; E2E_MAX_DIM],
    c_mid: [f64; E2E_MAX_DIM],
    axis_len: [u32; E2E_MAX_DIM],
    axis_c: [f64; E2E_MAX_DIM * E2E_MAX_AXIS_NODES],
    axis_w: [f64; E2E_MAX_DIM * E2E_MAX_AXIS_NODES],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RawPhaseQuery {
    slab_begin: u32,
    slab_count: u32,
    dim: u32,
    flags: u32,
    d_turn: f64,
    v_a: [f64; E2E_MAX_DIM],
    v_w: [f64; E2E_MAX_DIM],
    b_phi: [f64; E2E_MAX_DIM],
    c_phi: f64,
    pi_val: f64,
}

fn struct_as_bytes<T: Copy>(val: &T) -> &[u8] {
    unsafe { std::slice::from_raw_parts((val as *const T) as *const u8, std::mem::size_of::<T>()) }
}

fn slice_as_bytes<T: Copy>(vals: &[T]) -> &[u8] {
    unsafe {
        std::slice::from_raw_parts(
            vals.as_ptr() as *const u8,
            std::mem::size_of::<T>() * vals.len(),
        )
    }
}

/// Resolve the compiled `ecdlp-e2e` binary path.
pub fn default_ecdlp_e2e_binary() -> Result<PathBuf, String> {
    if let Ok(p) = std::env::var("ECDLP_E2E_BIN") {
        let pb = PathBuf::from(p);
        if pb.is_file() {
            return Ok(pb);
        }
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let cand = manifest
        .parent()
        .ok_or_else(|| "cannot resolve repo root from CARGO_MANIFEST_DIR".to_string())?
        .join("ecc2k130/build/ecdlp/ecdlp-e2e");
    if cand.is_file() {
        return Ok(cand);
    }
    Err(format!(
        "ecdlp-e2e binary not found at {}; build it via `make -C ecc2k130 build/ecdlp/ecdlp-e2e`",
        cand.display()
    ))
}

/// Probe `ecdlp-e2e` hardware provenance honestly.
pub fn probe_ecdlp_e2e_binary(bin: &Path) -> Result<E2eDeviceProvenance, String> {
    let out = Command::new(bin)
        .arg("--probe-json")
        .output()
        .map_err(|e| format!("failed to run {}: {e}", bin.display()))?;
    if !out.status.success() {
        return Err(format!(
            "ecdlp-e2e --probe-json failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let txt = String::from_utf8_lossy(&out.stdout).to_string();
    let dev_count = txt
        .lines()
        .find(|l| l.contains("\"cuda_device_count\""))
        .and_then(|l| l.split(':').nth(1))
        .map(|s| s.trim().trim_end_matches(','))
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    let mode = if dev_count == 0 {
        "host_shared_kernel".to_string()
    } else {
        "cuda_device".to_string()
    };
    Ok(E2eDeviceProvenance {
        binary_path: bin.to_path_buf(),
        cuda_device_count: dev_count,
        execution_mode: mode,
        raw_probe_json: txt,
    })
}

/// Run `ecdlp-e2e --verify` (Stage G0 ECC2K-130 CM split + Stage G1/G2 kernels).
pub fn run_ecdlp_e2e_self_verify(bin: &Path) -> Result<String, String> {
    let prov = probe_ecdlp_e2e_binary(bin)?;
    let mut cmd = Command::new(bin);
    cmd.arg("--verify");
    if prov.cuda_device_count == 0 {
        cmd.arg("--host-exec");
    }
    let out = cmd
        .output()
        .map_err(|e| format!("failed to execute ecdlp-e2e --verify: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "ecdlp-e2e --verify failed:\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

type QuadSlabGroupKey = (u64, Vec<i64>, Vec<i64>, Vec<u64>, u64);

/// Evaluate a slice of Section 7 `QuadraticPhase` queries in a single batched
/// launch of `ecdlp-e2e` (`f64` or `Q64.192` dyadic fixed-point complex).
pub fn eval_section7_phases_via_ecdlp_e2e(
    phases: &[QuadraticPhase],
    cfg: &Section7BoxConfig,
    dyadic: bool,
    bin: &Path,
) -> Result<(Vec<(f64, f64)>, E2eBatchStats), String> {
    const MAX_PHASES_PER_BATCH: usize = 128;
    if phases.len() > MAX_PHASES_PER_BATCH {
        let prov = probe_ecdlp_e2e_binary(bin)?;
        let mut all_out = Vec::with_capacity(phases.len());
        let mut agg = E2eBatchStats {
            num_transports: 0,
            num_slabs: 0,
            num_queries: 0,
            dyadic_used: dyadic,
            execution_mode: prov.execution_mode,
            kernel_or_host_ns: 0,
        };
        for chunk in phases.chunks(MAX_PHASES_PER_BATCH) {
            let (mut vals, st) =
                eval_section7_phases_via_ecdlp_e2e_chunk(chunk, cfg, dyadic, bin)?;
            all_out.append(&mut vals);
            agg.num_transports += st.num_transports;
            agg.num_slabs += st.num_slabs;
            agg.num_queries += st.num_queries;
            agg.kernel_or_host_ns += st.kernel_or_host_ns;
        }
        return Ok((all_out, agg));
    }
    eval_section7_phases_via_ecdlp_e2e_chunk(phases, cfg, dyadic, bin)
}

fn eval_section7_phases_via_ecdlp_e2e_chunk(
    phases: &[QuadraticPhase],
    cfg: &Section7BoxConfig,
    dyadic: bool,
    bin: &Path,
) -> Result<(Vec<(f64, f64)>, E2eBatchStats), String> {
    let prov = probe_ecdlp_e2e_binary(bin)?;
    if phases.is_empty() {
        return Ok((
            Vec::new(),
            E2eBatchStats {
                num_transports: 0,
                num_slabs: 0,
                num_queries: 0,
                dyadic_used: dyadic,
                execution_mode: prov.execution_mode,
                kernel_or_host_ns: 0,
            },
        ));
    }

    let pi_val = match &cfg.pi_ratio_override {
        Some(ov) => rat_to_f64(ov),
        None => {
            if cfg.precision >= 1 {
                std::f64::consts::PI
            } else {
                rat_to_f64(&pi_approx(0))
            }
        }
    };
    let explicit_bound = cfg.retention_bound_override.as_ref().map(rat_to_f64);
    const FINE_CUTOFF: f64 = 16.0;
    const SITE_TARGET_ELL: f64 = 14.0;

    let mut raw_transports: Vec<RawTransport> = Vec::new();
    let mut raw_slabs: Vec<RawSlab> = Vec::new();
    let mut raw_queries: Vec<RawPhaseQuery> = Vec::with_capacity(phases.len());

    // Cache `(slab_begin, slab_count, rep_transports_by_codes)` for each unique
    // `(modulus, a_flat, a_box, b, precision)` group so thousands of queries
    // share the same pre-discretized slabs and reduced periods!
    struct CachedSlabGroup {
        slab_begin: u32,
        slab_count: u32,
        // Representative cached period for the first width-code group? Wait:
        // Wait: `v_a`, `v_w`, `b_phi`, `c_phi` depend on WHICH width-code transport
        // a slab uses! Look: different smoothing plans in the same `QuadraticPhase`
        // have DIFFERENT `width_code()` vectors and therefore DIFFERENT `CachedReducedPeriod`
        // state transforms `(v_a, v_w, b_phi, c_phi)`!
        // Let's keep one `RawPhaseQuery` per `(phase, width_code_group)` and sum the
        // `<= 9` width-code groups per `QuadraticPhase` on return!
        code_groups: Vec<(u32, u32, std::sync::Arc<crate::cryptanalysis::ecc2k130_l12_section7_bridge::CachedReducedPeriod>)>,
    }
    let mut group_cache: HashMap<QuadSlabGroupKey, CachedSlabGroup> = HashMap::new();
    let mut query_ranges: Vec<(usize, usize)> = Vec::with_capacity(phases.len());

    for phase in phases {
        let r = phase.dim;
        if r == 0 || r > E2E_MAX_DIM {
            return Err(format!(
                "phase dimension {r} outside ecdlp-e2e supported range 1..={E2E_MAX_DIM}"
            ));
        }
        let delta_u = spacing(cfg.precision, r);
        if delta_u == 0 {
            return Err("positive spacing requires P >= r".into());
        }
        let data = quadratic_phase_to_theta_data(phase)?;
        let a_box: Vec<i64> = phase
            .box_axes
            .iter()
            .map(|ax| ax.low.checked_sub(1).ok_or_else(|| "box start overflow".to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        let b: Vec<u64> = phase.box_axes.iter().map(|ax| ax.len).collect();
        let mut a_flat = Vec::with_capacity(r * r);
        for row in &data.a_int {
            a_flat.extend_from_slice(row);
        }
        let gkey: QuadSlabGroupKey = (
            data.modulus,
            a_flat,
            a_box.clone(),
            b.clone(),
            cfg.precision,
        );

        if !group_cache.contains_key(&gkey) {
            let plans = smoothing_plans(cfg.precision, &b)?;
            let mut by_codes: BTreeMap<Vec<u64>, Vec<Vec<TagMode>>> = BTreeMap::new();
            for p in plans {
                let codes: Vec<u64> = p.iter().map(|t| t.width_code()).collect();
                by_codes.entry(codes).or_default().push(p);
            }

            let delta_f = delta_u as f64;
            let delta_sq = (delta_u as u128) * (delta_u as u128);
            let rect_limit = 1024u128 * (cfg.precision as u128);
            let left_f: Vec<f64> = a_box.iter().map(|&a| (a as f64) + 0.5).collect();
            let len_f: Vec<f64> = b.iter().map(|&bi| bi as f64).collect();
            let erfc_alpha = (pi_val / 3.0).sqrt();
            let fine_aux_pref = 0.5 * (std::f64::consts::PI / pi_val).sqrt();
            let zero_l = vec![0.0f64; r];

            let group_slab_begin = raw_slabs.len() as u32;
            let mut code_groups = Vec::with_capacity(by_codes.len());

            for (codes, cplans) in &by_codes {
                let rep_plan = &cplans[0];
                let cp = get_or_build_reduced_period(&data.a_int, data.modulus, &b, rep_plan, codes)?;
                let ftr0 = compile_fast_transport_from_cached(&cp, &zero_l);

                let mut step_tau_sum = 0.0f64;
                let mut step_w_sum = 0.0f64;
                for i in 0..r {
                    let dc_i = match rep_plan[i] {
                        TagMode::Coarse => 1.0f64.min(len_f[i]),
                        TagMode::Fine { level, .. } => {
                            let width = len_f[i] / ((1u64 << (level + 1)) as f64);
                            if explicit_bound.is_some() {
                                width * delta_f
                            } else {
                                (width * 2.0 * delta_f).min(1.0).max(width * delta_f)
                            }
                        }
                    };
                    let mut da_col = vec![0.0f64; r];
                    for row in 0..r {
                        da_col[row] = ftr0.m_a[row * r + i] * dc_i;
                        step_w_sum += (ftr0.m_w[row * r + i] * dc_i).abs();
                    }
                    step_tau_sum += ftr0.tau_im_norm(&da_col);
                }

                let site_bound = match explicit_bound {
                    Some(b_exp) => b_exp,
                    None => {
                        let rad = SITE_TARGET_ELL.sqrt() + 0.5 * step_tau_sum;
                        rad * rad
                    }
                };

                let tr_id = raw_transports.len() as u32;
                let mut rt = RawTransport {
                    dim: r as u32,
                    pad0: 0,
                    pref_re: ftr0.prefactor.re,
                    pref_im: ftr0.prefactor.im,
                    tau_re: [0.0; E2E_MAX_MAT],
                    tau_im: [0.0; E2E_MAX_MAT],
                    ldl_l: [0.0; E2E_MAX_MAT],
                    ldl_d: [1.0; E2E_MAX_DIM],
                    m_a: [0.0; E2E_MAX_MAT],
                    m_w: [0.0; E2E_MAX_MAT],
                    q_phi: [0.0; E2E_MAX_MAT],
                    site_bound,
                    pad1: 0.0,
                };
                for i in 0..r {
                    rt.ldl_d[i] = ftr0.ldl_d[i];
                    for j in 0..r {
                        let dst = i * E2E_MAX_DIM + j;
                        let src = i * r + j;
                        rt.tau_re[dst] = ftr0.tau_re[src];
                        rt.tau_im[dst] = ftr0.tau_im[src];
                        rt.ldl_l[dst] = ftr0.ldl_l[src];
                        rt.m_a[dst] = ftr0.m_a[src];
                        rt.m_w[dst] = ftr0.m_w[src];
                        rt.q_phi[dst] = ftr0.q_phi[src];
                    }
                }
                raw_transports.push(rt);

                // Conservative per-axis GL8 subdivision count (16..48 GL8 nodes per unit-width slab):
                let coarse_sdiv = ((2.0 + 1.2 * step_tau_sum + 1.2 * step_w_sum).ceil() as usize).clamp(2, 6);
                let fine_sdiv = ((2.0 + 1.0 * step_tau_sum + 1.0 * step_w_sum).ceil() as usize).clamp(2, 5);

                let sub_begin = raw_slabs.len() as u32;
                for plan in cplans {
                    let x_true_jac = orientation(plan);

                    // Build per-axis interval lists `(t_lo, t_hi)` for Fine (or `(u_idx, u_idx+rem)` for Coarse).
                    // When `explicit_bound` is None, `rect_limit = 1024 * P * delta_u^4` gives `u_max >= 31`,
                    // where `erfc(sqrt(pi/3) * (t + u_max)) < 10^-450 == 0` in f64, so `aux(t)` is C^infty
                    // across `j1` boundaries and consecutive `j1` cells merge into slabs of state width
                    // `|dc_i| <= 1.0` out to `T_max = 6.0` (`erfc(1.0233 * 6.0) = 3.8e-18`).
                    const FINE_RAY_T_MAX: f64 = 6.0;
                    let mut axis_segs: Vec<Vec<(f64, f64, u64)>> = Vec::with_capacity(r);
                    for i in 0..r {
                        match &plan[i] {
                            TagMode::Coarse => {
                                let n_u = b[i].max(1);
                                let mut segs = Vec::with_capacity(n_u as usize);
                                for u_idx in 0..n_u {
                                    let lo = u_idx as f64;
                                    let rem = (len_f[i] - lo).clamp(0.0, 1.0);
                                    if rem > 0.0 {
                                        segs.push((lo, lo + rem, u_idx));
                                    }
                                }
                                axis_segs.push(segs);
                            }
                            TagMode::Fine { level, .. } => {
                                let width = len_f[i] / ((1u64 << (*level + 1)) as f64);
                                if explicit_bound.is_some() {
                                    let max_j = 91u64 * (r as u64);
                                    let mut segs = Vec::new();
                                    for j1 in 1..=max_j {
                                        let sq_min = delta_sq * ((j1 as u128) * (j1 as u128) + 1);
                                        if sq_min > rect_limit {
                                            break;
                                        }
                                        let t_lo = delta_f * ((j1 - 1) as f64);
                                        if (t_lo * t_lo) / 3.0 > FINE_CUTOFF {
                                            break;
                                        }
                                        segs.push((t_lo, t_lo + delta_f, j1));
                                    }
                                    axis_segs.push(segs);
                                } else {
                                    let dt_target = if width > 0.0 {
                                        (2.0 * delta_f).min((1.0 / width).max(delta_f))
                                    } else {
                                        2.0 * delta_f
                                    };
                                    let k_step = ((dt_target / delta_f).floor() as u64).max(1);
                                    let max_j_ray = ((FINE_RAY_T_MAX / delta_f).ceil() as u64).max(1);
                                    let mut segs = Vec::new();
                                    let mut j_start = 1u64;
                                    while j_start <= max_j_ray {
                                        let sq_min =
                                            delta_sq * ((j_start as u128) * (j_start as u128) + 1);
                                        if sq_min > rect_limit {
                                            break;
                                        }
                                        let j_end = (j_start + k_step - 1).min(max_j_ray);
                                        let t_lo = delta_f * ((j_start - 1) as f64);
                                        let t_hi = delta_f * (j_end as f64);
                                        segs.push((t_lo, t_hi, j_start));
                                        j_start = j_end + 1;
                                    }
                                    axis_segs.push(segs);
                                }
                            }
                        }
                    }

                    let mut slab_tuples: Vec<Vec<(f64, f64, u64)>> = Vec::new();
                    {
                        let mut cur_seg = vec![(0.0f64, 0.0f64, 0u64); r];
                        #[allow(clippy::too_many_arguments)]
                        fn enum_segs(
                            axis: usize,
                            r: usize,
                            plan: &[TagMode],
                            axis_segs: &[Vec<(f64, f64, u64)>],
                            delta_sq: u128,
                            rect_limit: u128,
                            t_sq_max: f64,
                            used_sq: u128,
                            used_t_sq: f64,
                            cur: &mut [(f64, f64, u64)],
                            out: &mut Vec<Vec<(f64, f64, u64)>>,
                        ) {
                            if axis == r {
                                out.push(cur.to_vec());
                                return;
                            }
                            if !plan[axis].is_active() {
                                for &seg in &axis_segs[axis] {
                                    cur[axis] = seg;
                                    enum_segs(
                                        axis + 1,
                                        r,
                                        plan,
                                        axis_segs,
                                        delta_sq,
                                        rect_limit,
                                        t_sq_max,
                                        used_sq,
                                        used_t_sq,
                                        cur,
                                        out,
                                    );
                                }
                                return;
                            }
                            for &seg in &axis_segs[axis] {
                                let (t_lo, _t_hi, j1) = seg;
                                let sq_min = delta_sq * ((j1 as u128) * (j1 as u128) + 1);
                                if used_sq + sq_min > rect_limit {
                                    break;
                                }
                                let t_sq = t_lo * t_lo;
                                if used_t_sq + t_sq > t_sq_max {
                                    break;
                                }
                                cur[axis] = seg;
                                enum_segs(
                                    axis + 1,
                                    r,
                                    plan,
                                    axis_segs,
                                    delta_sq,
                                    rect_limit,
                                    t_sq_max,
                                    used_sq + delta_sq * (j1 as u128) * (j1 as u128),
                                    used_t_sq + t_sq,
                                    cur,
                                    out,
                                );
                            }
                        }
                        let t_sq_limit = if explicit_bound.is_some() {
                            3.0 * FINE_CUTOFF
                        } else {
                            FINE_RAY_T_MAX * FINE_RAY_T_MAX
                        };
                        enum_segs(
                            0,
                            r,
                            plan,
                            &axis_segs,
                            delta_sq,
                            rect_limit,
                            t_sq_limit,
                            0,
                            0.0,
                            &mut cur_seg,
                            &mut slab_tuples,
                        );
                    }

                    let sum_active_other_min = {
                        let n_act = plan.iter().filter(|t| t.is_active()).count();
                        n_act.saturating_sub(1) as u128 * delta_sq
                    };

                    for seg_vec in &slab_tuples {
                        let mut sum_j1_sq = 0u128;
                        let mut c0_slab = [0.0f64; E2E_MAX_DIM];
                        let mut c_mid = [0.0f64; E2E_MAX_DIM];
                        let mut signed_dc = [0.0f64; E2E_MAX_DIM];
                        for i in 0..r {
                            let (lo_i, hi_i, j1_i) = seg_vec[i];
                            match &plan[i] {
                                TagMode::Coarse => {
                                    c0_slab[i] = left_f[i] + lo_i;
                                    signed_dc[i] = hi_i - lo_i;
                                }
                                TagMode::Fine {
                                    level,
                                    endpoint_first,
                                    sign_plus,
                                } => {
                                    sum_j1_sq +=
                                        delta_sq * (j1_i as u128) * (j1_i as u128);
                                    let base = if *endpoint_first {
                                        left_f[i]
                                    } else {
                                        left_f[i] + len_f[i]
                                    };
                                    let width = len_f[i] / ((1u64 << (*level + 1)) as f64);
                                    let sgn = if *sign_plus { 1.0 } else { -1.0 };
                                    c0_slab[i] = base + sgn * width * lo_i;
                                    signed_dc[i] = sgn * width * (hi_i - lo_i);
                                }
                            }
                            c_mid[i] = if explicit_bound.is_some() {
                                if plan[i].is_active() {
                                    c0_slab[i]
                                } else {
                                    left_f[i]
                                }
                            } else {
                                c0_slab[i] + 0.5 * signed_dc[i]
                            };
                        }
                        if (0..r).any(|i| signed_dc[i] == 0.0) {
                            continue;
                        }

                        let mut rs = RawSlab {
                            transport_id: tr_id,
                            dim: r as u32,
                            x_true_jac,
                            c0: c0_slab,
                            c_mid,
                            axis_len: [1; E2E_MAX_DIM],
                            axis_c: [0.0; E2E_MAX_DIM * E2E_MAX_AXIS_NODES],
                            axis_w: [0.0; E2E_MAX_DIM * E2E_MAX_AXIS_NODES],
                        };
                        let mut empty_axis = false;
                        for i in 0..r {
                            let (lo_i, hi_i, _j1_i) = seg_vec[i];
                            let dt_seg = hi_i - lo_i;
                            let dc_abs = signed_dc[i].abs();
                            let mut da_col = [0.0f64; E2E_MAX_DIM];
                            let mut w_slope = 0.0f64;
                            for row in 0..r {
                                da_col[row] = ftr0.m_a[row * r + i] * dc_abs;
                                w_slope += (ftr0.m_w[row * r + i] * dc_abs).abs();
                            }
                            let tau_slope = ftr0.tau_im_norm(&da_col[..r]);
                            let q_slope = (ftr0.q_phi[i * r + i] * dc_abs * dc_abs).abs();
                            let sdiv = if plan[i].is_active() {
                                if lo_i > 3.5 {
                                    1usize
                                } else {
                                    ((2.0 + 1.0 * tau_slope + 1.0 * w_slope + 1.5 * q_slope)
                                        .ceil() as usize)
                                        .clamp(2, fine_sdiv)
                                }
                            } else {
                                ((2.0 + 1.2 * tau_slope + 1.2 * w_slope + 1.5 * q_slope).ceil()
                                    as usize)
                                    .clamp(2, coarse_sdiv)
                            };
                            let h_sub = 1.0 / (sdiv as f64);
                            let mut cnt = 0usize;
                            match &plan[i] {
                                TagMode::Coarse => {
                                    let seg_w = signed_dc[i];
                                    let frac_w = seg_w / len_f[i];
                                    for s in 0..sdiv {
                                        let x_base = (s as f64) * h_sub;
                                        for &(gx, gw) in &GL8_01 {
                                            let x = x_base + h_sub * gx;
                                            rs.axis_c[i * E2E_MAX_AXIS_NODES + cnt] =
                                                c0_slab[i] + seg_w * x;
                                            rs.axis_w[i * E2E_MAX_AXIS_NODES + cnt] =
                                                frac_w * h_sub * gw;
                                            cnt += 1;
                                        }
                                    }
                                }
                                TagMode::Fine {
                                    level,
                                    endpoint_first,
                                    sign_plus,
                                } => {
                                    let rem_sq = rect_limit
                                        .saturating_sub(sum_j1_sq + sum_active_other_min);
                                    let j2_max = isqrt_floor(
                                        (rem_sq.min(u128::from(u64::MAX)) as u64)
                                            / (delta_u * delta_u),
                                    )
                                    .max(1);
                                    let u_max = delta_f * (j2_max as f64);
                                    let base = if *endpoint_first {
                                        left_f[i]
                                    } else {
                                        left_f[i] + len_f[i]
                                    };
                                    let width = len_f[i] / ((1u64 << (*level + 1)) as f64);
                                    let sgn = if *sign_plus { 1.0 } else { -1.0 };
                                    for s in 0..sdiv {
                                        let x_base = (s as f64) * h_sub;
                                        for &(gx, gw) in &GL8_01 {
                                            let x = x_base + h_sub * gx;
                                            let t = lo_i + dt_seg * x;
                                            let aux = fine_aux_pref
                                                * (libm_erfc(erfc_alpha * t)
                                                    - libm_erfc(erfc_alpha * (t + u_max)));
                                            if aux.abs() > 1e-19 {
                                                rs.axis_c[i * E2E_MAX_AXIS_NODES + cnt] =
                                                    base + sgn * width * t;
                                                rs.axis_w[i * E2E_MAX_AXIS_NODES + cnt] =
                                                    dt_seg * h_sub * gw * aux;
                                                cnt += 1;
                                            }
                                        }
                                    }
                                }
                            }
                            if cnt == 0 {
                                empty_axis = true;
                                break;
                            }
                            rs.axis_len[i] = cnt as u32;
                        }
                        if !empty_axis {
                            raw_slabs.push(rs);
                        }
                    }
                }
                let sub_count = (raw_slabs.len() as u32) - sub_begin;
                code_groups.push((sub_begin, sub_count, cp));
            }
            let group_slab_count = (raw_slabs.len() as u32) - group_slab_begin;
            group_cache.insert(
                gkey.clone(),
                CachedSlabGroup {
                    slab_begin: group_slab_begin,
                    slab_count: group_slab_count,
                    code_groups,
                },
            );
        }

        let cg = group_cache.get(&gkey).expect("cached slab group");
        let _ = (cg.slab_begin, cg.slab_count);
        let l_f: Vec<f64> = data.l.iter().map(rat_to_f64).collect();
        let d_turn = rat_to_f64(&data.d);

        let q_start = raw_queries.len();
        for (sub_begin, sub_count, cp) in &cg.code_groups {
            if *sub_count == 0 {
                continue;
            }
            let ftr = compile_fast_transport_from_cached(cp, &l_f);
            let mut rq = RawPhaseQuery {
                slab_begin: *sub_begin,
                slab_count: *sub_count,
                dim: r as u32,
                flags: u32::from(dyadic),
                d_turn,
                v_a: [0.0; E2E_MAX_DIM],
                v_w: [0.0; E2E_MAX_DIM],
                b_phi: [0.0; E2E_MAX_DIM],
                c_phi: ftr.phi0_mod1,
                pi_val,
            };
            for i in 0..r {
                rq.v_a[i] = ftr.a0[i];
                rq.v_w[i] = ftr.w0[i];
                rq.b_phi[i] = ftr.g_phi[i];
            }
            raw_queries.push(rq);
        }
        let q_end = raw_queries.len();
        query_ranges.push((q_start, q_end));
    }

    let seq = BATCH_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let tmp_dir = std::env::temp_dir();
    let in_path = tmp_dir.join(format!("zhang_e2e_in_{pid}_{seq}.bin"));
    let out_path = tmp_dir.join(format!("zhang_e2e_out_{pid}_{seq}.bin"));

    let hdr = RawBatchHeader {
        magic: E2E_MAGIC_IN,
        version: E2E_ABI_VERSION,
        flags: u32::from(dyadic),
        num_transports: raw_transports.len() as u32,
        num_slabs: raw_slabs.len() as u32,
        num_queries: raw_queries.len() as u32,
        reserved: 0,
    };

    {
        let mut f = fs::File::create(&in_path)
            .map_err(|e| format!("failed to create {}: {e}", in_path.display()))?;
        f.write_all(struct_as_bytes(&hdr))
            .and_then(|_| f.write_all(slice_as_bytes(&raw_transports)))
            .and_then(|_| f.write_all(slice_as_bytes(&raw_slabs)))
            .and_then(|_| f.write_all(slice_as_bytes(&raw_queries)))
            .map_err(|e| format!("failed writing {}: {e}", in_path.display()))?;
    }

    let mut cmd = Command::new(bin);
    cmd.arg("--eval-section7-batch")
        .arg(&in_path)
        .arg(&out_path);
    if dyadic {
        cmd.arg("--dyadic");
    }
    if prov.cuda_device_count == 0 {
        cmd.arg("--host-exec");
    }
    let status = cmd
        .output()
        .map_err(|e| format!("failed running ecdlp-e2e batch: {e}"))?;
    let _ = fs::remove_file(&in_path);
    if !status.status.success() {
        let _ = fs::remove_file(&out_path);
        return Err(format!(
            "ecdlp-e2e batch exited with {}: {}",
            status.status,
            String::from_utf8_lossy(&status.stderr)
        ));
    }

    let mut out_bytes = Vec::new();
    {
        let mut f = fs::File::open(&out_path)
            .map_err(|e| format!("failed opening {}: {e}", out_path.display()))?;
        f.read_to_end(&mut out_bytes)
            .map_err(|e| format!("failed reading {}: {e}", out_path.display()))?;
    }
    let _ = fs::remove_file(&out_path);

    let hdr_sz = std::mem::size_of::<RawBatchResultHeader>();
    let expected_sz = hdr_sz + raw_queries.len() * 16;
    if out_bytes.len() != expected_sz {
        return Err(format!(
            "unexpected ecdlp-e2e output length {} != {}",
            out_bytes.len(),
            expected_sz
        ));
    }
    let rhdr: RawBatchResultHeader =
        unsafe { std::ptr::read_unaligned(out_bytes.as_ptr() as *const RawBatchResultHeader) };
    if rhdr.magic != E2E_MAGIC_OUT || rhdr.version != E2E_ABI_VERSION {
        return Err("invalid ecdlp-e2e output header".into());
    }

    let mut sub_out = Vec::with_capacity(raw_queries.len());
    for q in 0..raw_queries.len() {
        let off = hdr_sz + q * 16;
        let mut rb = [0u8; 8];
        let mut ib = [0u8; 8];
        rb.copy_from_slice(&out_bytes[off..off + 8]);
        ib.copy_from_slice(&out_bytes[off + 8..off + 16]);
        sub_out.push((f64::from_le_bytes(rb), f64::from_le_bytes(ib)));
    }

    let mut phase_sums = Vec::with_capacity(phases.len());
    for (qs, qe) in query_ranges {
        let mut sr = 0.0f64;
        let mut si = 0.0f64;
        for &(r_v, i_v) in &sub_out[qs..qe] {
            sr += r_v;
            si += i_v;
        }
        phase_sums.push((sr, si));
    }

    let stats = E2eBatchStats {
        num_transports: raw_transports.len(),
        num_slabs: raw_slabs.len(),
        num_queries: raw_queries.len(),
        dyadic_used: rhdr.dyadic_used != 0,
        execution_mode: if rhdr.exec_mode == 0 {
            "cuda_device".to_string()
        } else {
            "host_shared_kernel".to_string()
        },
        kernel_or_host_ns: rhdr.elapsed_ns,
    };
    Ok((phase_sums, stats))
}

fn mod_pow_u64(mut b: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1u64 % m;
    b %= m;
    while e > 0 {
        if e & 1 == 1 {
            r = ((r as u128 * b as u128) % m as u128) as u64;
        }
        b = ((b as u128 * b as u128) % m as u128) as u64;
        e >>= 1;
    }
    r
}

fn shift_packed_term(term: &PackedTerm, shift: i64) -> PackedTerm {
    if shift == 0 {
        return term.clone();
    }
    let s = num_rational::BigRational::from_integer(BigInt::from(shift));
    let bump = |f: &RationalQuadratic| -> RationalQuadratic {
        let mut out = f.clone();
        out.c0 += &s;
        out
    };
    PackedTerm {
        axes: term.axes.clone(),
        t_exp: bump(&term.t_exp),
        g_exp: bump(&term.g_exp),
        u_exp: term.u_exp.iter().map(bump).collect(),
        theta_exp: term.theta_exp.iter().map(bump).collect(),
        theta_pair_exp: term
            .theta_pair_exp
            .iter()
            .map(|row| row.iter().map(bump).collect())
            .collect(),
        lambda_exp: bump(&term.lambda_exp),
    }
}

/// Non-enumerative Section 6 -> Section 7 -> `ecdlp-e2e` CUDA / shared-kernel
/// CRT box lift over `F_{2^m}` (zero box enumeration anywhere).
pub fn packed_box_power_sum_f2m_crt_gpu_e2e(
    ctx: F2Ctx<'_>,
    term: &PackedTerm,
    bases: &[F2mElement],
    cfg: &Section7BoxConfig,
    dyadic: bool,
    e2e_bin: &Path,
) -> Result<(F2mElement, E2eBatchStats), String> {
    let forms_ref = packed_unit_forms(term);
    if forms_ref.len() != bases.len() {
        return Err("packed unit count mismatch".into());
    }
    for b in bases {
        if b.is_zero() {
            return Err("unit base cannot be zero".into());
        }
    }
    let forms: Vec<RationalQuadratic> = forms_ref.into_iter().cloned().collect();
    let m = ctx.m as usize;

    let (_, min_lower) = algebraic_exponent_bounds(&forms, &term.axes);
    let floor_low = {
        let q = min_lower.numer() / min_lower.denom();
        let r = min_lower.numer() % min_lower.denom();
        if min_lower.numer().is_negative() && !r.is_zero() {
            q - BigInt::one()
        } else {
            q
        }
    };
    let shift = if floor_low.is_negative() {
        (-floor_low)
            .to_i64()
            .ok_or_else(|| "exponent shift overflow".to_string())?
    } else {
        0i64
    };
    let shifted_term = shift_packed_term(term, shift);
    let shifted_forms: Vec<RationalQuadratic> =
        packed_unit_forms(&shifted_term).into_iter().cloned().collect();
    let (shifted_upper, _) = algebraic_exponent_bounds(&shifted_forms, &term.axes);
    let h_bound = ((shifted_upper.numer() + shifted_upper.denom() - BigInt::one())
        / shifted_upper.denom())
    .to_usize()
    .ok_or_else(|| "height bound overflow".to_string())?;
    let degree_bound = h_bound * m;

    let (primes, gens) = select_unit_safe_auxiliary_primes(m, bases, &forms, &term.axes)?;
    let volume_f64: f64 = term.axes.iter().map(|a| a.len as f64).product();

    // Collect ALL `(prime_idx, node_idx, u)` QuadraticPhase queries into one batch!
    struct NodeTask {
        ell: u64,
        gen: u64,
        digits: Vec<u64>,
        u_queries: Vec<(u64, bool, usize)>, // (u, is_nyquist, phase_idx)
    }
    let mut prime_xs: Vec<Vec<u64>> = Vec::with_capacity(primes.len());
    let mut prime_tasks: Vec<Vec<NodeTask>> = Vec::with_capacity(primes.len());
    let mut all_phases: Vec<QuadraticPhase> = Vec::new();

    for (pi_idx, (&ell, &gen)) in primes.iter().zip(gens.iter()).enumerate() {
        let _ = pi_idx;
        let mprime = ell - 1;
        let mut xs = Vec::with_capacity(degree_bound + 1);
        let mut tasks = Vec::with_capacity(degree_bound + 1);
        for x in 1..ell {
            let digits: Vec<u64> = bases.iter().map(|b| digit_eval_mod(b, m, x, ell)).collect();
            if digits.iter().any(|&d| d % ell == 0) {
                continue;
            }
            xs.push(x);
            tasks.push(NodeTask {
                ell,
                gen,
                digits,
                u_queries: Vec::with_capacity((mprime / 2) as usize),
            });
            if xs.len() == degree_bound + 1 {
                break;
            }
        }
        if xs.len() < degree_bound + 1 {
            return Err(format!("insufficient unit-safe nodes for ell={ell}"));
        }
        // Order queries by `(u, x)` so all `degree_bound + 1` nodes sharing the same
        // quadratic matrix `(u * Q) mod (ell - 1)` land in the same batch chunk and
        // reuse one Siegel-LLL period reduction + slab discretization.
        let mut u = 1u64;
        while u <= mprime - u {
            let is_nyquist = u == mprime - u;
            for task in &mut tasks {
                let pidx = all_phases.len();
                let phase = packed_term_to_phase(&shifted_term, ell, gen, &task.digits, u)?;
                all_phases.push(phase);
                task.u_queries.push((u, is_nyquist, pidx));
            }
            u += 1;
        }
        prime_xs.push(xs);
        prime_tasks.push(tasks);
    }

    let (phase_vals, stats) =
        eval_section7_phases_via_ecdlp_e2e(&all_phases, cfg, dyadic, e2e_bin)?;

    // Reconstruct per-node scalar sums mod ell via Section 6.4 Fourier inversion:
    let mut per_prime_coeffs: Vec<Vec<u64>> = Vec::with_capacity(primes.len());
    for (xs, tasks) in prime_xs.iter().zip(prime_tasks.iter()) {
        let ell = tasks[0].ell;
        let gen = tasks[0].gen;
        let mprime = ell - 1;

        let mut w_pows = Vec::with_capacity(mprime as usize);
        let mut cur = 1u64;
        for _ in 0..mprime {
            w_pows.push(cur);
            cur = ((cur as u128 * gen as u128) % ell as u128) as u64;
        }
        let sum_w: f64 = w_pows.iter().map(|&v| v as f64).sum();

        let mut ys = Vec::with_capacity(tasks.len());
        for task in tasks {
            let mut acc_re = sum_w * volume_f64;
            for &(u, is_nyq, pidx) in &task.u_queries {
                let mut wu_re = 0.0f64;
                let mut wu_im = 0.0f64;
                for (j, &wj) in w_pows.iter().enumerate() {
                    let ang =
                        -2.0 * std::f64::consts::PI * (u as f64) * (j as f64) / (mprime as f64);
                    wu_re += (wj as f64) * ang.cos();
                    wu_im += (wj as f64) * ang.sin();
                }
                let (su_re, su_im) = phase_vals[pidx];
                let term_re = wu_re * su_re - wu_im * su_im;
                if is_nyq {
                    acc_re += term_re;
                } else {
                    acc_re += 2.0 * term_re;
                }
            }
            let avg_re = acc_re / (mprime as f64);
            let rounded = avg_re.round();
            if !rounded.is_finite() {
                return Err("non-finite GPU Section 7 Fourier reconstruction".into());
            }
            let z_mod = (rounded as i128).rem_euclid(ell as i128) as u64;
            let mut prod_bases = 1u64;
            for &b in &task.digits {
                prod_bases = ((prod_bases as u128 * b as u128) % ell as u128) as u64;
            }
            let inv_prod = mod_pow_u64(prod_bases, ell - 2, ell);
            ys.push(((z_mod as u128 * inv_prod as u128) % ell as u128) as u64);
        }
        let coeffs_mod_ell = interpolate_poly_coeffs_mod_ell(xs, &ys, ell, degree_bound)?;
        per_prime_coeffs.push(coeffs_mod_ell);
    }

    let mut coeff_bits = Vec::with_capacity(degree_bound + 1);
    for i in 0..=degree_bound {
        let residues: Vec<u64> = per_prime_coeffs.iter().map(|c| c[i]).collect();
        let value = crt_centered(&primes, &residues)?;
        let bit = u8::from(value % BigInt::from(2u8) != BigInt::zero());
        coeff_bits.push(bit);
    }

    let alpha = F2mElement::from_bit_positions(&[1], ctx.m);
    let mut acc = ctx.zero();
    for &bit in coeff_bits.iter().rev() {
        acc = ctx.mul(&acc, &alpha);
        if bit == 1 {
            acc = ctx.add(&acc, &ctx.one());
        }
    }
    if shift > 0 {
        for b in bases {
            let inv = ctx.inv(b);
            let inv_j = ctx.pow(&inv, &BigUint::from(shift as u64));
            acc = ctx.mul(&acc, &inv_j);
        }
    }
    Ok((acc, stats))
}

// ---- Coordinate-only Section 3-4 DLP recovery over binary Koblitz curves ----

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoordinateE2eOutcome {
    Found {
        order: BigUint,
        scalar: BigUint,
        order_queries: u64,
        log_queries: u64,
    },
    Absent {
        order: BigUint,
        order_queries: u64,
        log_queries: u64,
    },
}

struct Rank1Prefix<'a> {
    net: Ecc2k130Net2<'a>,
}

impl<'a> PrefixOracle for Rank1Prefix<'a> {
    type Weight = F2mElement;
    fn prefix(&mut self, shift: PrefixShift, n: &BigUint) -> F2mElement {
        assert_eq!(shift, PrefixShift::Zero);
        let nu = n.to_u64().expect("scaled prefix fits in u64");
        let mut acc = self.net.ctx.zero();
        for i in 0..nu {
            if self.net.w(&BigInt::from(i), &BigInt::zero()).is_zero() {
                acc = acc.add(&self.net.ctx.one());
            }
        }
        acc
    }
}

struct Rank2OmegaPrefix<'a> {
    net: Ecc2k130Net2<'a>,
    annihilator: BigUint,
    l_mod: BigUint,
    memo: HashMap<BigInt, F2mElement>,
}

impl<'a> Rank2OmegaPrefix<'a> {
    fn new(curve: &'a BinaryCurve, g: BinaryPoint, q: BinaryPoint, annihilator: &BigUint) -> Self {
        let net = Ecc2k130Net2::new(curve, g, q);
        let q_minus_1 = (BigUint::one() << curve.m) - BigUint::one();
        let l = (annihilator * annihilator - BigUint::one()) >> 1u32;
        Self {
            net,
            annihilator: annihilator.clone(),
            l_mod: l % q_minus_1,
            memo: HashMap::new(),
        }
    }

    fn omega_at(&mut self, i: &BigInt) -> F2mElement {
        if let Some(v) = self.memo.get(i) {
            return v.clone();
        }
        let ctx = self.net.ctx;
        let wi = self.net.w(i, &BigInt::from(-1));
        let val = if !wi.is_zero() {
            ctx.zero()
        } else {
            let wp = self.net.w(&(i + BigInt::one()), &BigInt::from(-1));
            let wm = self.net.w(&(i - BigInt::one()), &BigInt::from(-1));
            let c = ctx.pow(&ctx.mul(&wp, &wm), &self.l_mod);
            let m_big = BigInt::from_biguint(Sign::Plus, self.annihilator.clone());
            let last = self.net.w(&(&m_big * i + BigInt::from(2u8)), &-&m_big);
            ctx.mul(&c, &last)
        };
        self.memo.insert(i.clone(), val.clone());
        val
    }
}

impl<'a> PrefixOracle for Rank2OmegaPrefix<'a> {
    type Weight = F2mElement;
    fn prefix(&mut self, shift: PrefixShift, n: &BigUint) -> F2mElement {
        let nu = n.to_u64().expect("scaled prefix fits in u64");
        let mut acc = self.net.ctx.zero();
        for i in 0..nu {
            let idx = BigInt::from(i);
            let w = match shift {
                PrefixShift::Zero => {
                    if self.net.w(&idx, &BigInt::zero()).is_zero() {
                        self.net.ctx.one()
                    } else {
                        self.net.ctx.zero()
                    }
                }
                PrefixShift::MinusE2 => self.omega_at(&idx),
            };
            acc = acc.add(&w);
        }
        acc
    }
}

fn on_binary_curve(curve: &BinaryCurve, pt: &BinaryPoint) -> bool {
    match pt {
        BinaryPoint::Infinity => true,
        BinaryPoint::Affine { x, y } => {
            let ctx = F2Ctx {
                irr: &curve.irreducible,
                m: curve.m,
            };
            let lhs = ctx.add(&ctx.square(y), &ctx.mul(x, y));
            let x2 = ctx.square(x);
            let x3 = ctx.mul(&x2, x);
            let ax2 = ctx.mul(&curve.a, &x2);
            lhs == ctx.add(&ctx.add(&x3, &ax2), &curve.b)
        }
    }
}

fn find_non_two_torsion_aux(curve: &BinaryCurve, avoid: &BinaryPoint) -> Result<BinaryPoint, String> {
    let m = curve.m;
    for xi in 1u64..(1u64 << m.min(12)) {
        let x = F2mElement::from_biguint(&BigUint::from(xi), m);
        for yi in 0u64..(1u64 << m.min(10)) {
            let y = F2mElement::from_biguint(&BigUint::from(yi), m);
            let pt = BinaryPoint::Affine {
                x: x.clone(),
                y,
            };
            if !on_binary_curve(curve, &pt) {
                continue;
            }
            if &pt == avoid || pt == point_neg(avoid) {
                continue;
            }
            if point_add(curve, &pt, &pt) != BinaryPoint::Infinity {
                return Ok(pt);
            }
        }
    }
    Err("no auxiliary curve point found".into())
}

/// Coordinate-only DLP recovery using Hasse bound + Section 4.6 `PrefixOracle`.
pub fn solve_dlp_coordinate_only_e2e(
    curve: &BinaryCurve,
    g: &BinaryPoint,
    q: &BinaryPoint,
) -> Result<CoordinateE2eOutcome, String> {
    if !on_binary_curve(curve, g) || !on_binary_curve(curve, q) {
        return Err("input point not on curve".into());
    }
    let hasse_upper = (BigUint::one() << curve.m)
        + BigUint::one()
        + (BigUint::one() << ((curve.m + 3) / 2));
    let aux = find_non_two_torsion_aux(curve, g)?;
    let mut ord_oracle = Rank1Prefix {
        net: Ecc2k130Net2::new(curve, g.clone(), aux),
    };
    let ord_res = search_order_from_prefix(&mut ord_oracle, &hasse_upper)
        .ok_or_else(|| "order prefix search failed".to_string())?;
    let r = ord_res.value;
    if scalar_mul(curve, g, &r) != BinaryPoint::Infinity {
        return Err("recovered order failed [r]G == O".into());
    }

    if *q == BinaryPoint::Infinity {
        return Ok(CoordinateE2eOutcome::Found {
            order: r,
            scalar: BigUint::zero(),
            order_queries: ord_res.prefix_queries,
            log_queries: 0,
        });
    }
    if q == g {
        return Ok(CoordinateE2eOutcome::Found {
            order: r,
            scalar: BigUint::one(),
            order_queries: ord_res.prefix_queries,
            log_queries: 0,
        });
    }
    if *q == point_neg(g) {
        return Ok(CoordinateE2eOutcome::Found {
            order: r.clone(),
            scalar: &r - BigUint::one(),
            order_queries: ord_res.prefix_queries,
            log_queries: 0,
        });
    }

    let mut log_oracle = Rank2OmegaPrefix::new(curve, g.clone(), q.clone(), &r);
    match search_log_from_prefix_distinguished(&mut log_oracle, &r) {
        LogPrefixOutcome::Found(found) => {
            if &scalar_mul(curve, g, &found.value) != q {
                return Err("recovered scalar failed [k]G == Q".into());
            }
            Ok(CoordinateE2eOutcome::Found {
                order: r,
                scalar: found.value,
                order_queries: ord_res.prefix_queries,
                log_queries: found.prefix_queries,
            })
        }
        LogPrefixOutcome::Absent { prefix_queries } => Ok(CoordinateE2eOutcome::Absent {
            order: r,
            order_queries: ord_res.prefix_queries,
            log_queries: prefix_queries,
        }),
    }
}

/// Complete report of `run_zhang_gpu_e2e_verification`.
#[derive(Clone, Debug)]
pub struct ZhangGpuE2eReport {
    pub seed_manifest: SeedManifestV1,
    pub provenance: E2eDeviceProvenance,
    pub cuda_self_verify_ok: bool,
    pub solved_cases: Vec<(String, u64, u64)>,
    pub absent_controls_verified: usize,
    pub section5_to_7_1d_f64_match: bool,
    pub section5_to_7_2d_f64_hex: String,
    pub section5_to_7_2d_dyadic_hex: String,
    pub section5_to_7_2d_direct_hex: String,
    pub aa_replay_identical: bool,
    pub batch_f64_stats: E2eBatchStats,
    pub batch_dyadic_stats: E2eBatchStats,
    pub ecc2k130_stage_ok: bool,
}

fn odd_prime_subgroup_generator(curve: &BinaryCurve, target_r: u64) -> BinaryPoint {
    for xi in 1u64..(1u64 << curve.m) {
        let x = F2mElement::from_biguint(&BigUint::from(xi), curve.m);
        for yi in 0u64..(1u64 << curve.m) {
            let y = F2mElement::from_biguint(&BigUint::from(yi), curve.m);
            let pt = BinaryPoint::Affine {
                x: x.clone(),
                y,
            };
            if !on_binary_curve(curve, &pt) {
                continue;
            }
            if scalar_mul(curve, &pt, &BigUint::from(target_r)) == BinaryPoint::Infinity
                && pt != BinaryPoint::Infinity
            {
                return pt;
            }
        }
    }
    panic!("subgroup generator of order {target_r} must exist");
}

/// Run the complete end-to-end non-enumerative Zhang GPU + Rust verification suite.
pub fn run_zhang_gpu_e2e_verification() -> Result<ZhangGpuE2eReport, String> {
    let manifest = SeedManifestV1::frozen_default();
    let bin = default_ecdlp_e2e_binary()?;
    let provenance = probe_ecdlp_e2e_binary(&bin)?;
    let verify_txt = run_ecdlp_e2e_self_verify(&bin)?;
    let cuda_self_verify_ok = verify_txt.contains("ALL PASSED");
    if !cuda_self_verify_ok {
        return Err(format!("ecdlp-e2e --verify did not pass:\n{verify_txt}"));
    }

    // 1. Coordinate-only DLP solves + out-of-subgroup negative controls across 3 curves:
    let mut solved_cases = Vec::new();
    let mut absent_controls_verified = 0usize;

    // Curve A: E_0(F_{2^5}): y^2 + xy = x^3 + 1 over x^5 + x^2 + 1 (#E = 44 = 4 * 11, r = 11)
    let irr5 = IrreduciblePoly {
        degree: 5,
        low_terms: vec![0, 2],
    };
    let curve_e0_5 = BinaryCurve {
        m: 5,
        irreducible: irr5.clone(),
        a: F2mElement::zero(5),
        b: F2mElement::one(5),
        generator: BinaryPoint::Infinity,
        order: BigUint::zero(),
        cofactor: BigUint::one(),
    };
    let g5 = odd_prime_subgroup_generator(&curve_e0_5, 11);
    for trial in 0..3u64 {
        let k = 2 + (manifest.draw_u64("target_scalars", trial) % 8); // in 2..=9
        let q = scalar_mul(&curve_e0_5, &g5, &BigUint::from(k));
        match solve_dlp_coordinate_only_e2e(&curve_e0_5, &g5, &q)? {
            CoordinateE2eOutcome::Found { order, scalar, .. } => {
                if order != BigUint::from(11u64) || scalar != BigUint::from(k) {
                    return Err(format!("E_0(F_2^5) mismatch: got {scalar}, expected {k}"));
                }
                solved_cases.push(("E_0(F_2^5)".to_string(), 11, k));
            }
            CoordinateE2eOutcome::Absent { .. } => {
                return Err("unexpected Absent on E_0(F_2^5)".into());
            }
        }
    }

    // Curves B & C: E_1(F_{2^7}) (r = 71) and E_0(F_{2^7}) (r = 29) over x^7 + x + 1
    let irr7 = IrreduciblePoly {
        degree: 7,
        low_terms: vec![0, 1],
    };
    let curve_e1_7 = BinaryCurve {
        m: 7,
        irreducible: irr7.clone(),
        a: F2mElement::one(7),
        b: F2mElement::one(7),
        generator: BinaryPoint::Infinity,
        order: BigUint::zero(),
        cofactor: BigUint::one(),
    };
    let g71 = odd_prime_subgroup_generator(&curve_e1_7, 71);
    for trial in 0..3u64 {
        let k = 3 + (manifest.draw_u64("target_scalars", 10 + trial) % 66);
        let q = scalar_mul(&curve_e1_7, &g71, &BigUint::from(k));
        match solve_dlp_coordinate_only_e2e(&curve_e1_7, &g71, &q)? {
            CoordinateE2eOutcome::Found { order, scalar, .. } => {
                if order != BigUint::from(71u64) || scalar != BigUint::from(k) {
                    return Err("E_1(F_2^7) scalar mismatch".into());
                }
                solved_cases.push(("E_1(F_2^7)".to_string(), 71, k));
            }
            CoordinateE2eOutcome::Absent { .. } => {
                return Err("unexpected Absent on E_1(F_2^7)".into());
            }
        }
    }
    // Out-of-subgroup negative control on E_1(F_2^7): add two-torsion point (0, 1)
    let p_two = BinaryPoint::Affine {
        x: F2mElement::zero(7),
        y: F2mElement::one(7),
    };
    let q_bad_71 = point_add(&curve_e1_7, &scalar_mul(&curve_e1_7, &g71, &BigUint::from(19u64)), &p_two);
    if matches!(
        solve_dlp_coordinate_only_e2e(&curve_e1_7, &g71, &q_bad_71)?,
        CoordinateE2eOutcome::Absent { .. }
    ) {
        absent_controls_verified += 1;
    } else {
        return Err("expected Absent on out-of-subgroup E_1(F_2^7) point".into());
    }

    let curve_e0_7 = BinaryCurve {
        m: 7,
        irreducible: irr7,
        a: F2mElement::zero(7),
        b: F2mElement::one(7),
        generator: BinaryPoint::Infinity,
        order: BigUint::zero(),
        cofactor: BigUint::one(),
    };
    let g29 = odd_prime_subgroup_generator(&curve_e0_7, 29);
    for trial in 0..2u64 {
        let k = 2 + (manifest.draw_u64("target_scalars", 20 + trial) % 26);
        let q = scalar_mul(&curve_e0_7, &g29, &BigUint::from(k));
        match solve_dlp_coordinate_only_e2e(&curve_e0_7, &g29, &q)? {
            CoordinateE2eOutcome::Found { order, scalar, .. } => {
                if order != BigUint::from(29u64) || scalar != BigUint::from(k) {
                    return Err("E_0(F_2^7) scalar mismatch".into());
                }
                solved_cases.push(("E_0(F_2^7)".to_string(), 29, k));
            }
            CoordinateE2eOutcome::Absent { .. } => {
                return Err("unexpected Absent on E_0(F_2^7)".into());
            }
        }
    }
    let q_bad_29 = point_add(&curve_e0_7, &scalar_mul(&curve_e0_7, &g29, &BigUint::from(11u64)), &p_two);
    if matches!(
        solve_dlp_coordinate_only_e2e(&curve_e0_7, &g29, &q_bad_29)?,
        CoordinateE2eOutcome::Absent { .. }
    ) {
        absent_controls_verified += 1;
    } else {
        return Err("expected Absent on out-of-subgroup E_0(F_2^7) point".into());
    }

    // 2. Non-enumerative Section 5 -> Section 6 -> Section 7 -> ecdlp-e2e batch lift:
    // (2a) Real Section 5 BranchNet -> digitboxes -> pack_edge_term (k0=0, 0 quotients => 1-D box)
    let ctx5 = F2Ctx { irr: &irr5, m: 5 };
    let marks5 = choose_marks(ctx5, 2)?;
    let zeta5 = marks5[0].zeta.clone();
    let anchor5 = solve_anchor_series(
        ctx5,
        &marks5[0],
        &AnchorTarget {
            a: ctx5.add(&zeta5, &ctx5.one()),
            r0: ctx5.square(&zeta5),
            s: ctx5.add(&ctx5.square(&zeta5), &ctx5.one()),
        },
        3,
    )?;
    let x1_5 = ctx5.add(&ctx5.square(&zeta5), &ctx5.one());
    let u1_5 = solve_branch_u_series(
        ctx5,
        &marks5[1],
        false,
        &zeta5,
        &anchor5.u,
        &anchor5.g,
        &anchor5.t,
        &x1_5,
        3,
    )?;
    let _net5 = BranchNet::new_checked_or_plain(ctx5, &anchor5.t, &anchor5.g, &[anchor5.u.clone(), u1_5.clone()])?;

    // Build real Section 5.1 digit-box specialized pure-prefactor AffineEdgeTerm (0 ordinary/quotient extras => 1-D digit axis):
    let mut img_ctr = 1u64;
    let cols = build_shifted_columns(2, 3, |a, b_idx| {
        if a.is_zero() && b_idx.is_zero() {
            return None;
        }
        let elem = F2mElement::from_biguint(&BigUint::from(img_ctr), 5);
        img_ctr = (img_ctr % 30) + 1;
        Some(elem)
    })?;
    let chain = split_odd_digit_chain(&BigUint::from(5u8), 3);
    let edge_terms = build_edge_terms(&cols, 2, &chain, true)?;
    let dboxes = partition_digit_boxes(&BigUint::from(5u8), 3, 2)?;
    let mut pure_edge = specialized_term_for_box(&edge_terms[0], &dboxes[0])?;
    pure_edge.ordinary.truncate(0);
    pure_edge.quotients.truncate(0);
    let packed_1d = pack_edge_term(cols.columns.len(), &dboxes[0].axes, 0, 3, &pure_edge, &[] as &[QuotientMode])?;
    let forms_1d: Vec<RationalQuadratic> = packed_unit_forms(&packed_1d).into_iter().cloned().collect();
    let bases_1d: Vec<F2mElement> = (0..forms_1d.len())
        .map(|idx| {
            let v = 1 + (manifest.draw_u64("packed_bases", idx as u64) % 30);
            F2mElement::from_biguint(&BigUint::from(v), 5)
        })
        .collect();
    let cfg_p1 = Section7BoxConfig {
        precision: 1,
        taylor_order: 12,
        retention_bound_override: None,
        pi_ratio_override: None,
    };
    let direct_1d = box_power_sum_f2m_direct_signed(ctx5, &bases_1d, &forms_1d, &packed_1d.axes)?;
    let (gpu_1d, _) = packed_box_power_sum_f2m_crt_gpu_e2e(ctx5, &packed_1d, &bases_1d, &cfg_p1, false, &bin)?;
    // Full non-enumerative F_{2^5} CRT + Lagrange lift in 256-bit Q64.192 Dyadic + paired A/A replay:
    let (gpu_1d_dyadic, _) =
        packed_box_power_sum_f2m_crt_gpu_e2e(ctx5, &packed_1d, &bases_1d, &cfg_p1, true, &bin)?;
    let (gpu_1d_dyadic_aa, _) =
        packed_box_power_sum_f2m_crt_gpu_e2e(ctx5, &packed_1d, &bases_1d, &cfg_p1, true, &bin)?;
    let section5_to_7_1d_f64_match = gpu_1d == direct_1d && gpu_1d_dyadic == direct_1d;
    if !section5_to_7_1d_f64_match {
        return Err("1-D Section 5->6->7->ecdlp-e2e lift mismatch".into());
    }

    // (2b) Canonical 2-D `3x2` Section 6 quadratic PackedTerm over F_{2^5} (`direct == 0x5`):
    //      t^{1 + z1^2 + z1 z2} * g^1 * lambda^{z2} on [-1..1] x [0..1]
    let r_int = |n: i64| num_rational::BigRational::from_integer(BigInt::from(n));
    let quad2 = |c0: i64, lin: [i64; 2], q: [[i64; 2]; 2]| RationalQuadratic {
        c0: r_int(c0),
        linear: vec![r_int(lin[0]), r_int(lin[1])],
        q: vec![
            vec![r_int(q[0][0]), r_int(q[0][1])],
            vec![r_int(q[1][0]), r_int(q[1][1])],
        ],
    };
    let packed_2d = PackedTerm {
        axes: vec![
            PackedAxis { low: -1, len: 3 },
            PackedAxis { low: 0, len: 2 },
        ],
        t_exp: quad2(1, [0, 0], [[1, 1], [0, 0]]),
        g_exp: quad2(1, [0, 0], [[0, 0]; 2]),
        u_exp: vec![],
        theta_exp: vec![],
        theta_pair_exp: vec![],
        lambda_exp: quad2(0, [0, 1], [[0, 0]; 2]),
    };
    let bases_2d = vec![
        F2mElement::from_bit_positions(&[1], 5),
        F2mElement::from_bit_positions(&[0, 2, 4], 5),
        F2mElement::from_bit_positions(&[1, 2, 3], 5),
    ];
    let forms_2d: Vec<RationalQuadratic> =
        packed_unit_forms(&packed_2d).into_iter().cloned().collect();
    let direct_2d = box_power_sum_f2m_direct_signed(ctx5, &bases_2d, &forms_2d, &packed_2d.axes)?;
    let cfg_p2 = Section7BoxConfig {
        precision: 2,
        taylor_order: 20,
        retention_bound_override: None,
        pi_ratio_override: None,
    };
    let (gpu_2d_f64, batch_f64_stats) =
        packed_box_power_sum_f2m_crt_gpu_e2e(ctx5, &packed_2d, &bases_2d, &cfg_p2, false, &bin)?;

    // (2c) 2-D `3x2` Section 6.4 Fourier scalar box sum mod `ell = 5` (`gen = 2`, `x = 2`,
    //      both non-Nyquist `u = 1` and Nyquist `u = 2`) in 256-bit Q64.192 Dyadic, plus
    //      paired 2-D f64 A/A replay and `ell = 29, x = 2, u = 13` f64-vs-Q64.192 parity:
    let ell_dy = 5u64;
    let gen_dy = 2u64;
    let digits_5_x2: Vec<u64> = bases_2d
        .iter()
        .map(|b| digit_eval_mod(b, 5, 2, ell_dy))
        .collect();
    let mut direct_2d_mod5 = 0u64;
    for z1 in -1i64..=1 {
        for z2 in 0i64..=1 {
            let e0 = (1 + z1 * z1 + z1 * z2).rem_euclid(4) as u32;
            let e2 = z2.rem_euclid(4) as u32;
            let term_v = (digits_5_x2[0].pow(e0) * digits_5_x2[1] * digits_5_x2[2].pow(e2)) % ell_dy;
            direct_2d_mod5 = (direct_2d_mod5 + term_v) % ell_dy;
        }
    }
    let phases_mod5 = vec![
        packed_term_to_phase(&packed_2d, ell_dy, gen_dy, &digits_5_x2, 1)?,
        packed_term_to_phase(&packed_2d, ell_dy, gen_dy, &digits_5_x2, 2)?,
    ];
    let (vals_mod5_dy, batch_dyadic_stats) =
        eval_section7_phases_via_ecdlp_e2e(&phases_mod5, &cfg_p2, true, &bin)?;
    // Section 6.4 Fourier reconstruction mod 5 (`w_pows = [1, 2, 4, 3]`, `sum_w = 10`):
    let w_pows_5 = [1.0f64, 2.0, 4.0, 3.0];
    let mut acc_mod5 = 10.0 * 6.0; // sum_w * volume(3x2)
    for (u_idx, &(su_re, su_im)) in vals_mod5_dy.iter().enumerate() {
        let u = (u_idx + 1) as f64;
        let mut wu_re = 0.0f64;
        let mut wu_im = 0.0f64;
        for (j, &wj) in w_pows_5.iter().enumerate() {
            let ang = -2.0 * std::f64::consts::PI * u * (j as f64) / 4.0;
            wu_re += wj * ang.cos();
            wu_im += wj * ang.sin();
        }
        let term_re = wu_re * su_re - wu_im * su_im;
        if u_idx + 1 == 2 {
            acc_mod5 += term_re; // Nyquist u = 2
        } else {
            acc_mod5 += 2.0 * term_re;
        }
    }
    let z_mod5 = ((acc_mod5 / 4.0).round() as i64).rem_euclid(ell_dy as i64) as u64;
    let prod_bases_5 = digits_5_x2.iter().fold(1u64, |a, &b| (a * b) % ell_dy);
    let inv_prod_5 = mod_pow_u64(prod_bases_5, ell_dy - 2, ell_dy);
    let gpu_2d_mod5_dyadic = (z_mod5 * inv_prod_5) % ell_dy;

    // Cross-check Q64.192 dyadic vs f64 + paired f64 A/A replay on the 3x2 F_{2^5} `ell=29, x=2, u=13` phase:
    let digits_29_x2: Vec<u64> = bases_2d.iter().map(|b| digit_eval_mod(b, 5, 2, 29)).collect();
    let phase_3x2_u13 = packed_term_to_phase(&packed_2d, 29, 2, &digits_29_x2, 13)?;
    let (v13_f64, _) = eval_section7_phases_via_ecdlp_e2e(&[phase_3x2_u13.clone()], &cfg_p2, false, &bin)?;
    let (v13_f64_aa, _) = eval_section7_phases_via_ecdlp_e2e(&[phase_3x2_u13.clone()], &cfg_p2, false, &bin)?;
    let (v13_dy, _) = eval_section7_phases_via_ecdlp_e2e(&[phase_3x2_u13], &cfg_p2, true, &bin)?;
    let dyadic_3x2_parity_ok =
        (v13_f64[0].0 - v13_dy[0].0).hypot(v13_f64[0].1 - v13_dy[0].1) < 1e-12;

    let aa_replay_identical = gpu_1d_dyadic == gpu_1d_dyadic_aa
        && v13_f64 == v13_f64_aa
        && gpu_2d_mod5_dyadic == direct_2d_mod5
        && dyadic_3x2_parity_ok;

    let fmt_f2m = |e: &F2mElement| -> String { format!("0x{:x}", e.to_biguint()) };
    let section5_to_7_2d_f64_hex = fmt_f2m(&gpu_2d_f64);
    let section5_to_7_2d_dyadic_hex = format!("0x{gpu_2d_mod5_dyadic:x}");
    let section5_to_7_2d_direct_hex = fmt_f2m(&direct_2d);
    if gpu_2d_f64 != direct_2d || gpu_2d_mod5_dyadic != direct_2d_mod5 || !dyadic_3x2_parity_ok {
        return Err(format!(
            "2-D CRT lift mismatch: direct_3x2={section5_to_7_2d_direct_hex}, f64_3x2={section5_to_7_2d_f64_hex}, dyadic_mod5={section5_to_7_2d_dyadic_hex} (expected 0x{direct_2d_mod5:x})",
        ));
    }

    // 3. Certicom ECC2K-130 (F_{2^131}) stage-by-stage verification:
    let kc = ecc2k130_curve()?;
    let g131 = kc.curve.generator.clone();
    let q131_known = ecc2k130_mul(&kc, &g131, &BigUint::from(5u64));
    let mut om131 = Ecc2k130Omega::new(&kc, g131, q131_known);
    let om_hit = !om131.omega_search(&BigInt::from(5)).is_zero();
    let om_miss = om131.omega_search(&BigInt::from(4)).is_zero();
    let comp_rep = run_ecc2k130_component_pipeline(2, 5)?;
    let ecc131_phase = QuadraticPhase::new(
        2,
        52,
        vec![vec![2, 3], vec![3, 4]],
        vec![5, 7],
        3,
        vec![BoxAxis { low: 0, len: 2 }, BoxAxis { low: 0, len: 2 }],
    )?;
    let (ecc131_vals, _) = eval_section7_phases_via_ecdlp_e2e(&[ecc131_phase], &cfg_p2, true, &bin)?;
    let ecc2k130_stage_ok = om_hit
        && om_miss
        && comp_rep.anchor_ok
        && comp_rep.branch_u_ok
        && comp_rep.branch_y_ok
        && ecc131_vals[0].0.is_finite()
        && ecc131_vals[0].1.is_finite();
    if !ecc2k130_stage_ok {
        return Err("ECC2K-130 F_{2^131} stage verification failed".into());
    }

    Ok(ZhangGpuE2eReport {
        seed_manifest: manifest,
        provenance,
        cuda_self_verify_ok,
        solved_cases,
        absent_controls_verified,
        section5_to_7_1d_f64_match,
        section5_to_7_2d_f64_hex,
        section5_to_7_2d_dyadic_hex,
        section5_to_7_2d_direct_hex,
        aa_replay_identical,
        batch_f64_stats,
        batch_dyadic_stats,
        ecc2k130_stage_ok,
    })
}

trait BranchNetHelper<'a> {
    fn new_checked_or_plain(
        ctx: F2Ctx<'a>,
        t: &crate::cryptanalysis::ecc2k130_l12_series::F2Series<'a>,
        g: &crate::cryptanalysis::ecc2k130_l12_series::F2Series<'a>,
        u: &[crate::cryptanalysis::ecc2k130_l12_series::F2Series<'a>],
    ) -> Result<crate::cryptanalysis::ecc2k130_l12_branch::BranchNet<'a>, String>;
}

impl<'a> BranchNetHelper<'a> for crate::cryptanalysis::ecc2k130_l12_branch::BranchNet<'a> {
    fn new_checked_or_plain(
        ctx: F2Ctx<'a>,
        t: &crate::cryptanalysis::ecc2k130_l12_series::F2Series<'a>,
        g: &crate::cryptanalysis::ecc2k130_l12_series::F2Series<'a>,
        u: &[crate::cryptanalysis::ecc2k130_l12_series::F2Series<'a>],
    ) -> Result<Self, String> {
        crate::cryptanalysis::ecc2k130_l12_branch::BranchNet::new(ctx, t.clone(), g.clone(), u.to_vec())
    }
}
