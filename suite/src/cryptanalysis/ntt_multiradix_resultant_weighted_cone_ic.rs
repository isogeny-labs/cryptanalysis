#![forbid(unsafe_code)]
//! Pure-Index-Calculus Round-4 Multi-Prime NTT + Newton-Reciprocal + Half-GCD Multi-Radix
//! Sylvester Resultant Engine (`|V| = 7..32`, 24-Bit Cold `[x]G = Q` Pure-IC & Real 256-Bit
//! NIST P-256 `|V| = 28`), Quasihomogeneous Pole-Weighted Multi-Radix F4 Staircase Collapse
//! (`PoleWeighted_AuxFirst` / `CurvePoleWeighted_AuxFirst`), Multi-Radix Symmetric Riemann-Roch
//! Active-Cone Replay (`Sym_RR_MultiRadix_Cone` on Real 256-Bit NIST P-256 `|V| in {7, 8, 14}`),
//! and Branch-1 `(3, 5)` `FirstCriterionOnly` Buchberger & Constructive-UNSAT Certifier.
//!
//! ## Mandatory Research Constraints Enforced Programmatically
//!
//! 1. **Strictly Ordinary Non-Special Prime-Order Curves (`j != 0, 1728`)**:
//!    Every target curve `E/F_p` (including `E_{M31} : y^2 = x^3 - 3x + 21` over `p_{M31} = 2^31 - 1`
//!    with prime order `n_{M31} = 2,147,487,637`, the `18..24`-bit P-256-congruence prime-order
//!    ladder up to `p = 16,776,367`, and real 256-bit NIST P-256 `secp256r1`) programmatically
//!    asserts `Delta(E) != 0 (mod p)`, `j(E) != 0, 1728 (mod p)`, non-2/3-isogeny via factored
//!    classical modular polynomials `Phi_2(j, {0, 1728}) != 0` and `Phi_3(j, {0, 1728}) != 0`,
//!    all-degree non-`F_p`-isogeny via Tate's Frobenius discriminant test
//!    `4p - t_E^2 notin square U 3*square`, non-supersingularity (`t_E != 0 mod p`),
//!    non-anomalous order (`#E(F_p) != p`), high MOV embedding degree (`p^k != 1 mod n` for
//!    `1 <= k <= 64`), and strict sub-square-root algebraic factor-base bounds
//!    `|B| < 0.45 * sqrt(n)`.
//! 2. **100% Pure Index Calculus (`[x]G = Q` verified)**:
//!    Factor-base construction, multi-radix `T_2`-Dickson & `G_m`-Kummer root extraction,
//!    point decomposition (2-prime & 9-prime 62-bit Montgomery DIF/DIT NTT + Garner CRT +
//!    Newton-reciprocal subproduct-tree evaluation/interpolation + Half-GCD multi-radix
//!    split-tree Sylvester/Bezout resultants, quasihomogeneous pole-weighted F4 `wdegrevlex`,
//!    and `Sym_RR_MultiRadix_Cone` / `CSE_CompressedConeSLP` Constructive Nullstellensatz replay),
//!    Preconditioned Black-Box Sparse Scalar Wiedemann + Berlekamp-Massey linear algebra modulo
//!    prime `n`, and blinded algebraic target descent execute with zero BSGS, zero Pollard `rho`
//!    or kangaroo walks, zero distinguished-point tables, zero MITM / Wagner collision trees, and
//!    zero Pohlig-Hellman subroutines.

pub use ntt_multiradix_resultant::{
    fp::{
        certify_m31_smallest_prime_order_curve, check_non_special_and_non_2_3_isogenous_mod_p,
        check_non_tate_isogenous_to_special, find_congruence_prime_near, Curve as ResultantCurveFp,
        FieldOpCounts as NttFieldOpCounts, QrBitsetTable, B_M31_SMALLEST_PRIME_ORDER,
        N_M31_PRIME_ORDER, P_M31, P_MULTIRADIX_20B,
    },
    fp256::{
        CurveP256 as ResultantCurveP256, Fp256 as ResultantFp256,
        Fp256Field as ResultantFp256Field, U256 as ResultantU256,
    },
    ic_solver::{
        solve_ecdlp_multiradix_pure_ic, PureIcSolveReceipt as ResultantPureIcSolveReceipt,
    },
    multiradix_resultant::{
        dickson_poly_1d_generic, eval_dickson_u64, sample_planted_and_random_fp,
        sample_planted_and_random_p256, verify_curve_sum_witness_fp, verify_curve_sum_witness_p256,
        HomogeneousQuadResBasis, MultiRadixQueryOutcome, MultiRadixResultantEngine,
        MultiRadixResultantStats, MultiRadixTowerFp,
        MultiRadixTowerP256 as ResultantMultiRadixTowerP256, ResultantArm,
        SymmetricSubtreeComponent,
    },
    ntt_poly::{
        generate_62bit_ntt_primes, newton_reciprocal_unit_const, product_tree_multiply,
        up_divrem_fast, up_divrem_schoolbook, up_fast_gcd, up_gcd_schoolbook, up_hgcd,
        up_mul_karatsuba, up_mul_mode, up_mul_schoolbook, CachedNttTransform, MontPrime62,
        MultiPrimeNttPlan, PolyMat2x2, PolyMulMode, PolySubproductTree, PrecomputedModulus,
        SubproductTree,
    },
};
pub use weighted_multiradix_cone::{
    buchberger_cert::{
        certify_groebner_basis, verify_unsat_unit_cert, BuchbergerCertReport, CertPruneMode,
    },
    curve_safety::{
        check_modpoly_2_3_not_0_1728, count_points_qr_bitset, sample_unsat_target, CurveFp,
        CurveSafetyCertificate,
    },
    f4_engine::{
        enumerate_staircase, extract_fp_solutions_from_gb, f4_solve_grevlex, f4_solve_wgrevlex,
        wf4_solve_cone_field, F4Config, F4Metrics, F4Result, Mono32W, StaircaseSignature,
        UnsatUnitCert,
    },
    fp256::{CurveP256 as ConeCurveP256, MultiRadixTowerP256 as ConeMultiRadixTowerP256},
    multiradix_systems::{
        build_multiradix_pkm_system, dickson_first_kind_coeffs, eval_dickson_d, format_radix_label,
        sample_planted_tuple, tower_level_pole_weights, verify_and_lift_solution_on_curve,
        BuiltPkmSystem, ControlKind, GradingKind, MultiRadixTower, PresentationKind, TowerFamily,
    },
    pure_ic::{
        run_cold_pure_ic_solve, PureIcSolveReceipt as ConePureIcSolveReceipt, PureIcSolverMode,
    },
    sym_rr_cone::{
        build_sym_rr_for_fp64_tower, build_sym_rr_for_p256_tower, compile_cse_compressed_cone,
        compile_minimal_refutation_cone, dickson_multiradix_mod_elem_sym, elem_sym_pole_weights,
        extract_curve_points_sym_rr_fp64, extract_curve_points_sym_rr_p256,
        instantiate_sym_rr_mpolys_fp64, learn_2pt_with_retry, learn_raw_f4_trace_2pt_with_ops,
        learn_raw_f4_trace_with_ops, replay_cse_cone, solve_p256_fallback_sat,
        CompiledRefutationSLP, ConeCompileStats, ConeLearnConfig, CseCompileStats,
        CseCompressedConeSLP, CseReplayWorkspace, RawF4Trace, ReplayVerdict, SymRRParametricSystem,
    },
};

/// Round 4 Track 1 (`R4_1`): Multi-Prime 62-Bit Montgomery DIF/DIT NTT + Newton-Reciprocal + Half-GCD Multi-Radix Split-Tree Sylvester Resultant Engine (`|V| = 7..32`, 24-Bit Cold Pure-IC & Real 256-Bit NIST P-256 `|V| = 28`).
pub mod ntt_multiradix_resultant {
    pub mod fp {
        //! Pure-IC Finite Field `F_p`, Honest Operation Accounting (`FieldOpCounts` including every NTT
        //! butterfly, pointwise product, CRT reconstruction, Newton-reciprocal step, and `F_p` op),
        //! Norm-One Torus `T_2(F_p)` Arbitrary-Order-`D` Roots, Cantor-Zassenhaus Root Extraction,
        //! Strictly Ordinary Non-Special Curve `E/F_p` (`j != 0, 1728`, non-2/3/Tate-isogenous),
        //! `O(p)` QR-Bitset Point Counter (ZERO BSGS / ZERO rho!), M31 Smallest-`b` Division-Polynomial
        //! Certifier, Pure-`std` `ps` RSS Sampler (`0` `unsafe`), JSON Helpers, and FIPS 180-4 SHA-256.

        use std::ops::{Add, AddAssign};
        use std::process::Command;

        pub const P_M31: u64 = (1u64 << 31) - 1; // 2,147,483,647
        pub const B_M31_SMALLEST_PRIME_ORDER: u64 = 21;
        pub const N_M31_PRIME_ORDER: u64 = 2_147_487_637;

        pub const P_MULTIRADIX_20B: u64 = 789_823; // p-1 = 2 * 3^2 * 43879, p+1 = 2^6 * 7 * 41 * 43

        /// Honest operation counter where `adds` and `muls` include 100% of BOTH base-field `(F_p)` ops
        /// AND multi-prime NTT butterfly + pointwise + Garner-CRT ops (`1 NTT mul = 1 mul`, `0` hidden ops!),
        /// while sub-counters preserve the exact breakdown between native field ops and NTT/CRT ops.
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub struct FieldOpCounts {
            pub adds: u64,
            pub muls: u64,
            pub invs: u64,
            pub ntt_butterfly_adds: u64,
            pub ntt_butterfly_muls: u64,
            pub ntt_pointwise_muls: u64,
            pub crt_adds: u64,
            pub crt_muls: u64,
        }

        impl FieldOpCounts {
            #[inline(always)]
            pub fn raw_total(&self) -> u64 {
                self.adds + self.muls + self.invs
            }

            #[inline(always)]
            pub fn native_fp_muls(&self) -> u64 {
                self.muls.saturating_sub(
                    self.ntt_butterfly_muls + self.ntt_pointwise_muls + self.crt_muls,
                )
            }

            #[inline(always)]
            pub fn ntt_total_muls(&self) -> u64 {
                self.ntt_butterfly_muls + self.ntt_pointwise_muls + self.crt_muls
            }

            /// Standard 31/64-bit prime field cost model: `1 inv = 30 muls` (`muls + 30 * invs`).
            #[inline(always)]
            pub fn equiv_muls_i30(&self) -> u64 {
                self.muls + 30 * self.invs
            }

            /// Full operations with `1 inv = 30 muls` (`adds + muls + 30 * invs`).
            #[inline(always)]
            pub fn equiv_total_i30(&self) -> u64 {
                self.adds + self.muls + 30 * self.invs
            }

            /// 256-bit NIST P-256 `pow_u256(p_256 - 2)` unweighted multiplication count (`muls + 383 * invs`,
            /// where `1 u64 NTT mul` is still charged as `1 full mul`!).
            #[inline(always)]
            pub fn equiv_muls_p256(&self) -> u64 {
                self.muls + 383 * self.invs
            }

            /// Limb-normalized 256-bit P-256 equivalent multiplications (`1 Fp256 mul = 16 u64x64 limb muls`,
            /// so `u64` NTT/CRT muls are also reported normalized by `/ 16` alongside unweighted `equiv_muls_p256`).
            #[inline(always)]
            pub fn limb_norm_equiv_muls_p256(&self) -> u64 {
                self.native_fp_muls() + self.ntt_total_muls().div_ceil(16) + 383 * self.invs
            }

            #[inline(always)]
            pub fn record_ntt_butterflies(&mut self, butterfly_adds: u64, butterfly_muls: u64) {
                self.adds += butterfly_adds;
                self.muls += butterfly_muls;
                self.ntt_butterfly_adds += butterfly_adds;
                self.ntt_butterfly_muls += butterfly_muls;
            }

            #[inline(always)]
            pub fn record_ntt_pointwise(&mut self, pw_adds: u64, pw_muls: u64) {
                self.adds += pw_adds;
                self.muls += pw_muls;
                self.ntt_butterfly_adds += pw_adds;
                self.ntt_pointwise_muls += pw_muls;
            }

            #[inline(always)]
            pub fn record_crt(&mut self, c_adds: u64, c_muls: u64) {
                self.adds += c_adds;
                self.muls += c_muls;
                self.crt_adds += c_adds;
                self.crt_muls += c_muls;
            }

            pub fn to_json(&self) -> String {
                format!(
            "{{\"adds\":{},\"muls\":{},\"invs\":{},\"native_fp_muls\":{},\"ntt_butterfly_adds\":{},\"ntt_butterfly_muls\":{},\"ntt_pointwise_muls\":{},\"crt_adds\":{},\"crt_muls\":{}}}",
            self.adds,
            self.muls,
            self.invs,
            self.native_fp_muls(),
            self.ntt_butterfly_adds,
            self.ntt_butterfly_muls,
            self.ntt_pointwise_muls,
            self.crt_adds,
            self.crt_muls
        )
            }
        }

        impl Add for FieldOpCounts {
            type Output = Self;
            #[inline(always)]
            fn add(self, rhs: Self) -> Self {
                Self {
                    adds: self.adds + rhs.adds,
                    muls: self.muls + rhs.muls,
                    invs: self.invs + rhs.invs,
                    ntt_butterfly_adds: self.ntt_butterfly_adds + rhs.ntt_butterfly_adds,
                    ntt_butterfly_muls: self.ntt_butterfly_muls + rhs.ntt_butterfly_muls,
                    ntt_pointwise_muls: self.ntt_pointwise_muls + rhs.ntt_pointwise_muls,
                    crt_adds: self.crt_adds + rhs.crt_adds,
                    crt_muls: self.crt_muls + rhs.crt_muls,
                }
            }
        }

        impl AddAssign for FieldOpCounts {
            #[inline(always)]
            fn add_assign(&mut self, rhs: Self) {
                self.adds += rhs.adds;
                self.muls += rhs.muls;
                self.invs += rhs.invs;
                self.ntt_butterfly_adds += rhs.ntt_butterfly_adds;
                self.ntt_butterfly_muls += rhs.ntt_butterfly_muls;
                self.ntt_pointwise_muls += rhs.ntt_pointwise_muls;
                self.crt_adds += rhs.crt_adds;
                self.crt_muls += rhs.crt_muls;
            }
        }

        /// Sample current process RSS in MiB using pure `std::process::Command` (`0` `unsafe`).
        pub fn current_rss_mib() -> f64 {
            let pid = std::process::id().to_string();
            let Ok(out) = Command::new("ps").args(["-o", "rss=", "-p", &pid]).output() else {
                return 0.0;
            };
            let s = String::from_utf8_lossy(&out.stdout);
            let kib: u64 = s.trim().parse().unwrap_or(0);
            ((kib as f64) / 1024.0 * 100.0).round() / 100.0
        }

        pub fn json_escape(s: &str) -> String {
            let mut out = String::with_capacity(s.len() + 2);
            out.push('"');
            for ch in s.chars() {
                match ch {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    c => out.push(c),
                }
            }
            out.push('"');
            out
        }

        #[inline(always)]
        pub fn addm(a: u64, b: u64, p: u64) -> u64 {
            let s = (a % p) + (b % p);
            if s >= p {
                s - p
            } else {
                s
            }
        }

        #[inline(always)]
        pub fn subm(a: u64, b: u64, p: u64) -> u64 {
            let a = a % p;
            let b = b % p;
            if a >= b {
                a - b
            } else {
                a + p - b
            }
        }

        #[inline(always)]
        pub fn negm(a: u64, p: u64) -> u64 {
            let r = a % p;
            if r == 0 {
                0
            } else {
                p - r
            }
        }

        #[inline(always)]
        pub fn mulm(a: u64, b: u64, p: u64) -> u64 {
            ((a as u128 * b as u128) % (p as u128)) as u64
        }

        pub fn powm(mut a: u64, mut e: u64, p: u64) -> u64 {
            let mut r = 1u64 % p;
            a %= p;
            while e > 0 {
                if e & 1 == 1 {
                    r = mulm(r, a, p);
                }
                a = mulm(a, a, p);
                e >>= 1;
            }
            r
        }

        pub fn invm(a: u64, p: u64) -> u64 {
            let a = a % p;
            assert!(a != 0, "invm: division by zero mod {p}");
            powm(a, p - 2, p)
        }

        #[derive(Clone, Copy, Debug)]
        pub struct Barrett {
            pub p: u64,
            pub m: u64,
        }

        impl Barrett {
            pub fn new(p: u64) -> Self {
                assert!(
                    (2..(1u64 << 32)).contains(&p),
                    "Barrett requires 2 <= p < 2^32"
                );
                Self {
                    p,
                    m: ((u128::from(u64::MAX) + 1) / u128::from(p)) as u64,
                }
            }

            #[inline(always)]
            pub fn reduce(self, x: u64) -> u64 {
                let q = ((u128::from(x) * u128::from(self.m)) >> 64) as u64;
                let r = x.wrapping_sub(q.wrapping_mul(self.p));
                if r >= self.p {
                    r - self.p
                } else {
                    r
                }
            }

            #[inline(always)]
            pub fn reduce_u128(self, x: u128) -> u64 {
                if self.p == P_M31 {
                    let mut s = (x & (P_M31 as u128)) + ((x >> 31) & (P_M31 as u128)) + (x >> 62);
                    s = (s & (P_M31 as u128)) + (s >> 31);
                    let s64 = s as u64;
                    let s2 = (s64 & P_M31) + (s64 >> 31);
                    if s2 >= P_M31 {
                        s2 - P_M31
                    } else {
                        s2
                    }
                } else {
                    (x % (self.p as u128)) as u64
                }
            }

            #[inline(always)]
            pub fn mul(self, a: u64, b: u64) -> u64 {
                if self.p == P_M31 {
                    let prod = a * b;
                    let s = (prod & P_M31) + (prod >> 31);
                    let s2 = (s & P_M31) + (s >> 31);
                    if s2 >= P_M31 {
                        s2 - P_M31
                    } else {
                        s2
                    }
                } else {
                    self.reduce(a * b)
                }
            }

            #[inline(always)]
            pub fn inv(self, a: u64) -> u64 {
                let mut r = 1u64;
                let mut base = a % self.p;
                assert!(base != 0, "Barrett::inv of 0");
                let mut e = self.p - 2;
                while e > 0 {
                    if e & 1 == 1 {
                        r = self.mul(r, base);
                    }
                    base = self.mul(base, base);
                    e >>= 1;
                }
                r
            }
        }

        /// Generic field interface over BOTH 31/64-bit `F_p` (`Fp64Field`) and real 256-bit `F_{p_256}` (`Fp256Field`).
        pub trait ConeField: Clone + Copy + Send + Sync + 'static {
            type Elem: Clone
                + Copy
                + PartialEq
                + Eq
                + PartialOrd
                + Ord
                + std::hash::Hash
                + std::fmt::Debug
                + Default
                + Send
                + Sync
                + 'static;

            fn zero(&self) -> Self::Elem;
            fn one(&self) -> Self::Elem;
            #[allow(clippy::wrong_self_convention)]
            fn from_u64(&self, v: u64) -> Self::Elem;
            fn is_zero(&self, a: Self::Elem) -> bool;
            fn is_one(&self, a: Self::Elem) -> bool;
            fn add(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem;
            fn sub(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem;
            fn neg(&self, a: Self::Elem) -> Self::Elem;
            fn mul(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem;
            fn inv(&self, a: Self::Elem) -> Self::Elem;

            /// Number of 62-bit NTT primes required for exact convolution over this prime field (`2` for `<=31b`, `9` for `256b`).
            fn ntt_prime_count(&self) -> usize;

            /// Convert field element to canonical `[u64; 4]` little-endian integer in `[0, p)`.
            fn to_limbs_u256(&self, a: Self::Elem) -> [u64; 4];

            /// Reduce an exact non-negative integer given by `len <= 10` little-endian `u64` limbs modulo `p`.
            fn reduce_big_limbs(&self, limbs: &[u64]) -> Self::Elem;

            /// Fast specialization for `<= 31`-bit prime fields (`Some(barrett)` on `Fp64Field`, `None` on `Fp256Field`).
            #[inline(always)]
            fn as_u64_barrett(&self) -> Option<Barrett> {
                None
            }

            #[inline(always)]
            fn to_u64_fast(&self, a: Self::Elem) -> u64 {
                self.to_limbs_u256(a)[0]
            }

            #[inline(always)]
            fn inv_mul_equiv(&self) -> usize {
                30
            }

            fn poly_roots_counted(
                &self,
                poly: &[Self::Elem],
                seed: u64,
                ops: &mut FieldOpCounts,
            ) -> Vec<Self::Elem>;
        }

        /// Montgomery's Simultaneous Batch Inversion over any `F: ConeField`:
        /// Inverts `k` elements using at most `1` field inversion and `3 * (k_nonunit - 1)` multiplications!
        #[inline]
        pub fn montgomery_batch_inv_counted<F: ConeField>(
            vals: &[F::Elem],
            out: &mut [F::Elem],
            prefix: &mut Vec<F::Elem>,
            nonunit_idxs: &mut Vec<usize>,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> bool {
            assert_eq!(vals.len(), out.len());
            if vals.is_empty() {
                return true;
            }
            let neg_one = fld.neg(fld.one());
            nonunit_idxs.clear();
            for (i, &v) in vals.iter().enumerate() {
                if fld.is_zero(v) {
                    return false;
                }
                if fld.is_one(v) {
                    out[i] = fld.one();
                } else if v == neg_one {
                    out[i] = neg_one;
                } else {
                    nonunit_idxs.push(i);
                }
            }
            let m = nonunit_idxs.len();
            if m == 0 {
                return true;
            }
            if m == 1 {
                let idx = nonunit_idxs[0];
                ops.invs += 1;
                out[idx] = fld.inv(vals[idx]);
                return true;
            }

            prefix.clear();
            prefix.reserve(m);
            let mut acc = vals[nonunit_idxs[0]];
            prefix.push(acc);
            for &idx in &nonunit_idxs[1..] {
                ops.muls += 1;
                acc = fld.mul(acc, vals[idx]);
                prefix.push(acc);
            }

            ops.invs += 1;
            let mut inv_acc = fld.inv(acc);
            for pos in (1..m).rev() {
                let idx = nonunit_idxs[pos];
                ops.muls += 2;
                out[idx] = fld.mul(inv_acc, prefix[pos - 1]);
                inv_acc = fld.mul(inv_acc, vals[idx]);
            }
            out[nonunit_idxs[0]] = inv_acc;
            true
        }

        #[derive(Clone, Copy, Debug)]
        pub struct Fp64Field {
            pub p: u64,
            pub barrett: Barrett,
        }

        impl Fp64Field {
            pub fn new(p: u64) -> Self {
                Self {
                    p,
                    barrett: Barrett::new(p),
                }
            }
        }

        impl ConeField for Fp64Field {
            type Elem = u64;

            #[inline(always)]
            fn zero(&self) -> u64 {
                0
            }

            #[inline(always)]
            fn one(&self) -> u64 {
                1
            }

            #[inline(always)]
            fn from_u64(&self, v: u64) -> u64 {
                v % self.p
            }

            #[inline(always)]
            fn is_zero(&self, a: u64) -> bool {
                a == 0
            }

            #[inline(always)]
            fn is_one(&self, a: u64) -> bool {
                a == 1
            }

            #[inline(always)]
            fn add(&self, a: u64, b: u64) -> u64 {
                let s = a + b;
                if s >= self.p {
                    s - self.p
                } else {
                    s
                }
            }

            #[inline(always)]
            fn sub(&self, a: u64, b: u64) -> u64 {
                if a >= b {
                    a - b
                } else {
                    a + self.p - b
                }
            }

            #[inline(always)]
            fn neg(&self, a: u64) -> u64 {
                if a == 0 {
                    0
                } else {
                    self.p - a
                }
            }

            #[inline(always)]
            fn mul(&self, a: u64, b: u64) -> u64 {
                self.barrett.mul(a, b)
            }

            #[inline(always)]
            fn inv(&self, a: u64) -> u64 {
                self.barrett.inv(a)
            }

            #[inline(always)]
            fn ntt_prime_count(&self) -> usize {
                2
            }

            #[inline(always)]
            fn to_limbs_u256(&self, a: u64) -> [u64; 4] {
                [a, 0, 0, 0]
            }

            #[inline(always)]
            fn reduce_big_limbs(&self, limbs: &[u64]) -> u64 {
                let p128 = self.p as u128;
                let mut rem = 0u128;
                for &w in limbs.iter().rev() {
                    rem = ((rem << 64) | (w as u128)) % p128;
                }
                rem as u64
            }

            #[inline(always)]
            fn as_u64_barrett(&self) -> Option<Barrett> {
                Some(self.barrett)
            }

            #[inline(always)]
            fn to_u64_fast(&self, a: u64) -> u64 {
                a
            }

            fn poly_roots_counted(
                &self,
                poly: &[u64],
                seed: u64,
                ops: &mut FieldOpCounts,
            ) -> Vec<u64> {
                poly_roots_fp_ops(poly, self.p, seed, ops)
            }
        }

        #[derive(Clone, Copy, Debug)]
        pub struct SplitMix64(pub u64);

        impl SplitMix64 {
            pub fn new(seed: u64) -> Self {
                Self(seed)
            }

            #[inline]
            pub fn next_u64(&mut self) -> u64 {
                self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
                let mut z = self.0;
                z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                z ^ (z >> 31)
            }

            #[inline]
            pub fn range(&mut self, lo: u64, hi: u64) -> u64 {
                assert!(lo < hi);
                let n = hi - lo;
                let zone = u64::MAX - (u64::MAX % n);
                loop {
                    let v = self.next_u64();
                    if v < zone {
                        return lo + (v % n);
                    }
                }
            }
        }

        pub fn is_prime_u64(n: u64) -> bool {
            if n < 2 {
                return false;
            }
            for p in [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
                if n == p {
                    return true;
                }
                if n.is_multiple_of(p) {
                    return false;
                }
            }
            let mut d = n - 1;
            let mut s = 0u32;
            while d.is_multiple_of(2) {
                d >>= 1;
                s += 1;
            }
            for a in [2u64, 325, 9375, 28178, 450775, 9780504, 1795265022] {
                let a = a % n;
                if a == 0 {
                    continue;
                }
                let mut x = powm(a, d, n);
                if x == 1 || x == n - 1 {
                    continue;
                }
                let mut comp = true;
                for _ in 1..s {
                    x = mulm(x, x, n);
                    if x == n - 1 {
                        comp = false;
                        break;
                    }
                }
                if comp {
                    return false;
                }
            }
            true
        }

        pub fn distinct_prime_factors(mut n: u64) -> Vec<u64> {
            let mut out = Vec::new();
            let mut d = 2u64;
            while d * d <= n {
                if n.is_multiple_of(d) {
                    out.push(d);
                    while n.is_multiple_of(d) {
                        n /= d;
                    }
                }
                d += if d == 2 { 1 } else { 2 };
            }
            if n > 1 {
                out.push(n);
            }
            out
        }

        pub fn is_perfect_square_u128(n: u128) -> bool {
            if n <= 1 {
                return true;
            }
            let mut x = 1u128 << ((128 - n.leading_zeros()).div_ceil(2));
            loop {
                let nx = (x + n / x) >> 1;
                if nx >= x {
                    break;
                }
                x = nx;
            }
            x * x == n
        }

        pub fn sqrtm(a: u64, p: u64) -> Option<u64> {
            let a = a % p;
            if a == 0 {
                return Some(0);
            }
            if p == 2 {
                return Some(a);
            }
            if powm(a, (p - 1) / 2, p) != 1 {
                return None;
            }
            if p % 4 == 3 {
                let r = powm(a, (p + 1) / 4, p);
                return Some(r.min(p - r));
            }
            let mut q = p - 1;
            let mut s = 0u32;
            while q.is_multiple_of(2) {
                q >>= 1;
                s += 1;
            }
            let mut z = 2u64;
            while powm(z, (p - 1) / 2, p) != p - 1 {
                z += 1;
            }
            let mut m = s;
            let mut c = powm(z, q, p);
            let mut t = powm(a, q, p);
            let mut r = powm(a, q.div_ceil(2), p);
            while t != 1 {
                let mut i = 1u32;
                let mut tt = mulm(t, t, p);
                while tt != 1 {
                    tt = mulm(tt, tt, p);
                    i += 1;
                }
                let b = powm(c, 1u64 << (m - i - 1), p);
                m = i;
                c = mulm(b, b, p);
                t = mulm(t, c, p);
                r = mulm(r, b, p);
            }
            Some(r.min(p - r))
        }

        /// Element `u + v*i` of `F_{p^2} = F_p[i]/(i^2 + 1)` for `p == 3 (mod 4)`.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct Fp2 {
            pub u: u64,
            pub v: u64,
        }

        impl Fp2 {
            pub const ONE: Fp2 = Fp2 { u: 1, v: 0 };

            #[inline]
            pub fn new(u: u64, v: u64, p: u64) -> Self {
                Self { u: u % p, v: v % p }
            }

            #[inline]
            pub fn mul(self, rhs: Self, p: u64) -> Self {
                let uu = mulm(self.u, rhs.u, p);
                let vv = mulm(self.v, rhs.v, p);
                let uv = mulm(self.u, rhs.v, p);
                let vu = mulm(self.v, rhs.u, p);
                Self {
                    u: subm(uu, vv, p),
                    v: addm(uv, vu, p),
                }
            }

            #[inline]
            pub fn sqr(self, p: u64) -> Self {
                self.mul(self, p)
            }

            #[inline]
            pub fn norm(self, p: u64) -> u64 {
                addm(mulm(self.u, self.u, p), mulm(self.v, self.v, p), p)
            }

            #[inline]
            pub fn trace_t2(self, p: u64) -> u64 {
                addm(self.u, self.u, p)
            }

            pub fn pow(mut self, mut e: u64, p: u64) -> Self {
                let mut r = Self::ONE;
                while e > 0 {
                    if e & 1 == 1 {
                        r = r.mul(self, p);
                    }
                    self = self.sqr(p);
                    e >>= 1;
                }
                r
            }
        }

        pub fn hilbert90_t2(g: u64, p: u64) -> Option<Fp2> {
            assert_eq!(p % 4, 3, "hilbert90_t2 requires p == 3 (mod 4)");
            let g = g % p;
            let g2 = mulm(g, g, p);
            let den = addm(1, g2, p);
            if den == 0 {
                return None;
            }
            let inv_d = invm(den, p);
            let u = mulm(subm(1, g2, p), inv_d, p);
            let v = mulm(addm(g, g, p), inv_d, p);
            let z = Fp2::new(u, v, p);
            debug_assert_eq!(z.norm(p), 1);
            Some(z)
        }

        /// Deterministic primitive `d`-th root of unity in `T_2(F_p)` for ANY `d | (p + 1)` (`p == 3 mod 4`).
        pub fn t2_primitive_d_root(p: u64, d: u64) -> Result<Fp2, String> {
            if !is_prime_u64(p) || p % 4 != 3 {
                return Err(format!("p={p} must be prime with p == 3 (mod 4)"));
            }
            if (p - 1).is_multiple_of(4) {
                return Err(format!("p={p} violates v_2(p - 1) == 1"));
            }
            if d < 2 || !(p + 1).is_multiple_of(d) {
                return Err(format!("d={d} does not divide p + 1 = {}", p + 1));
            }
            let cofactor = (p + 1) / d;
            let primes = distinct_prime_factors(d);
            for g in 1..p.min(100_000) {
                let Some(tau) = hilbert90_t2(g, p) else {
                    continue;
                };
                let z = tau.pow(cofactor, p);
                if z.pow(d, p) != Fp2::ONE {
                    continue;
                }
                if primes.iter().all(|&q| z.pow(d / q, p) != Fp2::ONE) {
                    assert_eq!(z.norm(p), 1);
                    return Ok(z);
                }
            }
            Err(format!(
                "failed to find primitive order-{d} root in T_2(F_{p})"
            ))
        }

        // ── Counted Cantor-Zassenhaus Univariate Root Finder over `F_p` ──

        fn upoly_trim(a: &mut Vec<u64>) {
            while a.last() == Some(&0) {
                a.pop();
            }
        }

        fn upoly_sub_ops(a: &[u64], b: &[u64], p: u64, ops: &mut FieldOpCounts) -> Vec<u64> {
            let mut out = vec![0u64; a.len().max(b.len())];
            out[..a.len()].copy_from_slice(a);
            for (i, &v) in b.iter().enumerate() {
                if v != 0 {
                    if out[i] == 0 {
                        out[i] = p - (v % p);
                    } else {
                        ops.adds += 1;
                        out[i] = subm(out[i], v, p);
                    }
                }
            }
            upoly_trim(&mut out);
            out
        }

        fn upoly_mul_ops(a: &[u64], b: &[u64], p: u64, ops: &mut FieldOpCounts) -> Vec<u64> {
            if a.is_empty() || b.is_empty() {
                return Vec::new();
            }
            let mut out = vec![0u64; a.len() + b.len() - 1];
            for (i, &x) in a.iter().enumerate() {
                if x == 0 {
                    continue;
                }
                for (j, &y) in b.iter().enumerate() {
                    if y == 0 {
                        continue;
                    }
                    ops.muls += 1;
                    let prod = mulm(x, y, p);
                    if out[i + j] == 0 {
                        out[i + j] = prod;
                    } else {
                        ops.adds += 1;
                        out[i + j] = addm(out[i + j], prod, p);
                    }
                }
            }
            upoly_trim(&mut out);
            out
        }

        fn upoly_divrem_ops(
            a: &[u64],
            b: &[u64],
            p: u64,
            ops: &mut FieldOpCounts,
        ) -> (Vec<u64>, Vec<u64>) {
            let mut rem = a.to_vec();
            upoly_trim(&mut rem);
            let mut den = b.to_vec();
            upoly_trim(&mut den);
            assert!(!den.is_empty(), "upoly_divrem_ops: zero divisor");
            if rem.len() < den.len() {
                return (Vec::new(), rem);
            }
            let deg_d = den.len() - 1;
            let lead_inv = if den[deg_d] == 1 {
                1
            } else {
                ops.invs += 1;
                invm(den[deg_d], p)
            };
            let mut quot = vec![0u64; rem.len() - den.len() + 1];
            while rem.len() >= den.len() {
                let shift = rem.len() - den.len();
                let lc = *rem.last().unwrap();
                let q = if lead_inv == 1 {
                    lc
                } else {
                    ops.muls += 1;
                    mulm(lc, lead_inv, p)
                };
                quot[shift] = q;
                rem.pop();
                if q != 0 {
                    for i in 0..deg_d {
                        if den[i] != 0 {
                            ops.muls += 1;
                            ops.adds += 1;
                            rem[shift + i] = subm(rem[shift + i], mulm(q, den[i], p), p);
                        }
                    }
                }
                upoly_trim(&mut rem);
            }
            upoly_trim(&mut quot);
            (quot, rem)
        }

        fn upoly_make_monic_ops(a: &mut Vec<u64>, p: u64, ops: &mut FieldOpCounts) {
            upoly_trim(a);
            if let Some(&lc) = a.last() {
                if lc != 1 {
                    ops.invs += 1;
                    let inv = invm(lc, p);
                    for c in a.iter_mut() {
                        if *c != 0 {
                            ops.muls += 1;
                            *c = mulm(*c, inv, p);
                        }
                    }
                }
            }
        }

        fn upoly_gcd_ops(
            mut a: Vec<u64>,
            mut b: Vec<u64>,
            p: u64,
            ops: &mut FieldOpCounts,
        ) -> Vec<u64> {
            upoly_trim(&mut a);
            upoly_trim(&mut b);
            while !b.is_empty() {
                let (_, r) = upoly_divrem_ops(&a, &b, p, ops);
                a = b;
                b = r;
            }
            upoly_make_monic_ops(&mut a, p, ops);
            a
        }

        fn upoly_powmod_ops(
            mut base: Vec<u64>,
            mut exp: u64,
            modulus: &[u64],
            p: u64,
            ops: &mut FieldOpCounts,
        ) -> Vec<u64> {
            base = upoly_divrem_ops(&base, modulus, p, ops).1;
            let mut acc = vec![1u64];
            while exp > 0 {
                if exp & 1 == 1 {
                    let prod = upoly_mul_ops(&acc, &base, p, ops);
                    acc = upoly_divrem_ops(&prod, modulus, p, ops).1;
                }
                exp >>= 1;
                if exp > 0 {
                    let sq = upoly_mul_ops(&base, &base, p, ops);
                    base = upoly_divrem_ops(&sq, modulus, p, ops).1;
                }
            }
            acc
        }

        pub fn poly_roots_fp_ops(
            poly: &[u64],
            p: u64,
            seed: u64,
            ops: &mut FieldOpCounts,
        ) -> Vec<u64> {
            let mut f: Vec<u64> = poly.iter().map(|&c| c % p).collect();
            upoly_make_monic_ops(&mut f, p, ops);
            if f.len() <= 1 {
                return Vec::new();
            }
            let mut roots = Vec::new();
            if f[0] == 0 {
                roots.push(0);
                while !f.is_empty() && f[0] == 0 {
                    f.remove(0);
                }
            }
            if f.len() <= 1 {
                return roots;
            }
            if f.len() == 2 {
                roots.push(negm(f[0], p));
                roots.sort_unstable();
                roots.dedup();
                return roots;
            }
            let x_poly = vec![0u64, 1u64];
            let xp = upoly_powmod_ops(x_poly.clone(), p, &f, p, ops);
            let xp_minus_x = upoly_sub_ops(&xp, &x_poly, p, ops);
            let g = upoly_gcd_ops(f, xp_minus_x, p, ops);

            let mut rng = SplitMix64::new(seed ^ p.wrapping_mul(0x517C_C1B7_2722_0A95));
            fn split_linear(
                h: Vec<u64>,
                p: u64,
                rng: &mut SplitMix64,
                ops: &mut FieldOpCounts,
                out: &mut Vec<u64>,
            ) {
                if h.len() <= 1 {
                    return;
                }
                if h.len() == 2 {
                    out.push(negm(h[0], p));
                    return;
                }
                loop {
                    let shift = rng.range(0, p);
                    let lin = vec![shift, 1u64];
                    let pw = upoly_powmod_ops(lin, (p - 1) / 2, &h, p, ops);
                    let pw_m1 = upoly_sub_ops(&pw, &[1u64], p, ops);
                    let d = upoly_gcd_ops(h.clone(), pw_m1, p, ops);
                    if d.len() > 1 && d.len() < h.len() {
                        let (q, _) = upoly_divrem_ops(&h, &d, p, ops);
                        split_linear(d, p, rng, ops, out);
                        split_linear(q, p, rng, ops, out);
                        return;
                    }
                }
            }
            split_linear(g, p, &mut rng, ops, &mut roots);
            roots.sort_unstable();
            roots.dedup();
            roots
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct AffinePt {
            pub infinity: bool,
            pub x: u64,
            pub y: u64,
        }

        impl AffinePt {
            pub const INFINITY: AffinePt = AffinePt {
                infinity: true,
                x: 0,
                y: 0,
            };

            #[inline]
            pub fn new(x: u64, y: u64) -> Self {
                Self {
                    infinity: false,
                    x,
                    y,
                }
            }
        }

        pub fn check_non_special_and_non_2_3_isogenous_mod_p(
            j_inv: u64,
            p: u64,
        ) -> Result<(), String> {
            let j = j_inv % p;
            if j == 0 || j == (1728 % p) {
                return Err(format!("excluded j-invariant j={j} in {{0, 1728}} mod {p}"));
            }
            if j == (54_000 % p) {
                return Err(format!(
                    "curve j={j} is 2-isogenous to j=0 mod {p} (Phi_2(j,0)==0)"
                ));
            }
            if j == (287_496 % p) {
                return Err(format!(
                    "curve j={j} is 2-isogenous to j=1728 mod {p} (Phi_2(j,1728)==0)"
                ));
            }
            if addm(j, 12_288_000 % p, p) == 0 {
                return Err(format!(
                    "curve j={j} is 3-isogenous to j=0 mod {p} (Phi_3(j,0)==0)"
                ));
            }
            let h36 = subm(
                subm(mulm(j, j, p), mulm(153_542_016 % p, j, p), p),
                1_790_957_481_984u64 % p,
                p,
            );
            if h36 == 0 {
                return Err(format!(
                    "curve j={j} is 3-isogenous to j=1728 mod {p} (Phi_3(j,1728)==0)"
                ));
            }
            Ok(())
        }

        pub fn check_non_tate_isogenous_to_special(p: u64, order_n: u64) -> Result<(), String> {
            let t_frob: i128 = (p as i128) + 1 - (order_n as i128);
            if t_frob == 0 || (t_frob % (p as i128)) == 0 {
                return Err(format!("supersingular curve (t_Frob={t_frob}) excluded"));
            }
            let four_p = 4i128 * (p as i128);
            let t2 = t_frob * t_frob;
            if t2 >= four_p {
                return Err(format!(
                    "order_n={order_n} outside Hasse interval for p={p}"
                ));
            }
            let cm_norm = (four_p - t2) as u128;
            if is_perfect_square_u128(cm_norm) {
                return Err(format!(
                    "Tate-isogenous to j=1728 CM class (4p - t^2 = {cm_norm} is a square)"
                ));
            }
            if cm_norm.is_multiple_of(3) && is_perfect_square_u128(cm_norm / 3) {
                return Err(format!(
                    "Tate-isogenous to j=0 CM class (4p - t^2 = {cm_norm} == 3 * square)"
                ));
            }
            Ok(())
        }

        /// Reusable `O(p)` quadratic-residue bitset table (`256 KiB` at `p = 2^24`) for exact `O(p)` point
        /// counting on `18..24`-bit primes with ZERO BSGS / ZERO Pollard rho!
        pub struct QrBitsetTable {
            pub p: u64,
            bits: Vec<u64>,
        }

        impl QrBitsetTable {
            pub fn new(p: u64) -> Self {
                assert!((3..=34_000_000).contains(&p));
                let words = ((p as usize) + 64) / 64;
                let mut bits = vec![0u64; words];
                let half = (p - 1) / 2;
                for y in 1..=half {
                    let sq = ((y * y) % p) as usize;
                    bits[sq >> 6] |= 1u64 << (sq & 63);
                }
                Self { p, bits }
            }

            pub fn count_curve_points(&self, a: u64, b: u64) -> u64 {
                let p = self.p;
                let a = a % p;
                let b = b % p;
                let mut cnt = 1u64; // point at infinity
                for x in 0..p {
                    let x2 = (x * x) % p;
                    let rhs = (((x2 * x) % p) + ((a * x) % p) + b) % p;
                    if rhs == 0 {
                        cnt += 1;
                    } else if ((self.bits[(rhs as usize) >> 6] >> (rhs & 63)) & 1) == 1 {
                        cnt += 2;
                    }
                }
                cnt
            }
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct Curve {
            pub p: u64,
            pub a: u64,
            pub b: u64,
            pub order_n: u64,
            pub j_invariant: u64,
        }

        impl Curve {
            pub fn new_ordinary_checked(
                p: u64,
                a: u64,
                b: u64,
                order_n: u64,
            ) -> Result<Self, String> {
                if p <= 37 || !is_prime_u64(p) {
                    return Err(format!("p={p} must be prime > 37"));
                }
                let a = a % p;
                let b = b % p;
                let four_a3 = mulm(4 % p, mulm(mulm(a, a, p), a, p), p);
                let twentyseven_b2 = mulm(27 % p, mulm(b, b, p), p);
                let sum_disc = addm(four_a3, twentyseven_b2, p);
                let disc = negm(mulm(16 % p, sum_disc, p), p);
                if disc == 0 {
                    return Err(format!("singular curve Delta(E) == 0 mod {p}"));
                }

                let j_inv = mulm(mulm(1728 % p, four_a3, p), invm(sum_disc, p), p);
                check_non_special_and_non_2_3_isogenous_mod_p(j_inv, p)?;

                if !is_prime_u64(order_n) {
                    return Err(format!("curve order n={order_n} is not prime"));
                }
                if order_n == p {
                    return Err(format!("anomalous curve (#E == p == {p}) excluded"));
                }
                check_non_tate_isogenous_to_special(p, order_n)?;

                if order_n > 23 {
                    let mut pk = 1u64;
                    for k in 1..=64 {
                        pk = mulm(pk, p % order_n, order_n);
                        if pk == 1 {
                            return Err(format!(
                                "low embedding degree k={k} (MOV/Frey-Ruck) excluded"
                            ));
                        }
                    }
                }

                let c = Self {
                    p,
                    a,
                    b,
                    order_n,
                    j_invariant: j_inv,
                };

                // Prime order `order_n` inside Hasse interval `(p + 1 - 2*sqrt(p), p + 1 + 2*sqrt(p))`
                // satisfies `2 * order_n > p + 1 + 2*sqrt(p)` for all `p > 37`, so verifying `[order_n]P = O`
                // for 16 independent non-identity points `P in E(F_p)` proves `#E(F_p) == order_n` unconditionally!
                let mut verified_pts = 0usize;
                for x in 1..p.min(4096) {
                    if let Some(g) = c.lift_x(x) {
                        if !g.infinity {
                            if !c.mul(g, order_n).infinity {
                                return Err(format!("[order_n]P != O at x={x} on E(F_{p})"));
                            }
                            verified_pts += 1;
                            if verified_pts >= 16 {
                                break;
                            }
                        }
                    }
                }
                if verified_pts < 16 {
                    return Err(
                        "failed to lift 16 independent Hasse-order verification points".into(),
                    );
                }
                Ok(c)
            }

            /// Find and certify the smallest-`b` prime-order ordinary curve `y^2 = x^3 - 3x + b` over `F_p`
            /// (`p <= 34,000,000`) using an `O(p)` QR-bitset point count + full programmatic curve-safety gate!
            pub fn discover_smallest_prime_order_curve(p: u64) -> Result<(Self, AffinePt), String> {
                if !is_prime_u64(p) || p <= 37 {
                    return Err(format!("p={p} must be prime > 37"));
                }
                let qr = QrBitsetTable::new(p);
                let a = p - 3;
                for b in 1..512u64 {
                    let n = qr.count_curve_points(a, b);
                    if !is_prime_u64(n) || n == p {
                        continue;
                    }
                    if let Ok(c) = Self::new_ordinary_checked(p, a, b, n) {
                        c.assert_rules();
                        let g = c.deterministic_generator(0x4EC0_2026_ECDF);
                        return Ok((c, g));
                    }
                }
                Err(format!(
                    "failed to find prime-order ordinary curve over F_{p}"
                ))
            }

            pub fn assert_rules(&self) {
                assert!(self.p > 37 && is_prime_u64(self.p));
                let four_a3 = mulm(
                    4 % self.p,
                    mulm(mulm(self.a, self.a, self.p), self.a, self.p),
                    self.p,
                );
                let sum_disc = addm(
                    four_a3,
                    mulm(27 % self.p, mulm(self.b, self.b, self.p), self.p),
                    self.p,
                );
                assert!(sum_disc != 0, "Delta(E) == 0 mod p");
                let j = mulm(
                    mulm(1728 % self.p, four_a3, self.p),
                    invm(sum_disc, self.p),
                    self.p,
                );
                assert_eq!(j, self.j_invariant);
                check_non_special_and_non_2_3_isogenous_mod_p(j, self.p)
                    .unwrap_or_else(|e| panic!("MANDATORY CURVE J/ISOGENY RULE VIOLATION: {e}"));
                assert!(is_prime_u64(self.order_n) && self.order_n != self.p);
                check_non_tate_isogenous_to_special(self.p, self.order_n)
                    .unwrap_or_else(|e| panic!("MANDATORY TATE-ISOGENY RULE VIOLATION: {e}"));
            }

            #[inline]
            pub fn rhs(&self, x: u64) -> u64 {
                let p = self.p;
                let x = x % p;
                let x2 = mulm(x, x, p);
                let x3 = mulm(x2, x, p);
                addm(addm(x3, mulm(self.a, x, p), p), self.b, p)
            }

            #[inline]
            pub fn is_on_curve(&self, pt: AffinePt) -> bool {
                if pt.infinity {
                    return true;
                }
                if pt.x >= self.p || pt.y >= self.p {
                    return false;
                }
                mulm(pt.y, pt.y, self.p) == self.rhs(pt.x)
            }

            #[inline]
            pub fn lift_x(&self, x: u64) -> Option<AffinePt> {
                let y = sqrtm(self.rhs(x), self.p)?;
                Some(AffinePt::new(x % self.p, y))
            }

            #[inline]
            pub fn neg(&self, pt: AffinePt) -> AffinePt {
                if pt.infinity {
                    pt
                } else {
                    AffinePt::new(pt.x, negm(pt.y, self.p))
                }
            }

            pub fn double(&self, pt: AffinePt) -> AffinePt {
                if pt.infinity || pt.y == 0 {
                    return AffinePt::INFINITY;
                }
                let p = self.p;
                let num = addm(mulm(3, mulm(pt.x, pt.x, p), p), self.a, p);
                let den = invm(mulm(2, pt.y, p), p);
                let lam = mulm(num, den, p);
                let x3 = subm(mulm(lam, lam, p), mulm(2, pt.x, p), p);
                let y3 = subm(mulm(lam, subm(pt.x, x3, p), p), pt.y, p);
                AffinePt::new(x3, y3)
            }

            pub fn add(&self, p1: AffinePt, p2: AffinePt) -> AffinePt {
                if p1.infinity {
                    return p2;
                }
                if p2.infinity {
                    return p1;
                }
                let p = self.p;
                if p1.x == p2.x {
                    if p1.y == p2.y {
                        return self.double(p1);
                    } else {
                        return AffinePt::INFINITY;
                    }
                }
                let lam = mulm(subm(p2.y, p1.y, p), invm(subm(p2.x, p1.x, p), p), p);
                let x3 = subm(subm(mulm(lam, lam, p), p1.x, p), p2.x, p);
                let y3 = subm(mulm(lam, subm(p1.x, x3, p), p), p1.y, p);
                AffinePt::new(x3, y3)
            }

            pub fn mul(&self, mut base: AffinePt, mut k: u64) -> AffinePt {
                let mut acc = AffinePt::INFINITY;
                while k > 0 {
                    if k & 1 == 1 {
                        acc = self.add(acc, base);
                    }
                    k >>= 1;
                    if k > 0 {
                        base = self.double(base);
                    }
                }
                acc
            }

            pub fn deterministic_generator(&self, seed: u64) -> AffinePt {
                let mut rng = SplitMix64::new(seed ^ self.p.wrapping_mul(0x9E37_79B9_7F4A_7C15));
                loop {
                    let x = rng.range(1, self.p);
                    if let Some(g) = self.lift_x(x) {
                        if !g.infinity && self.mul(g, self.order_n).infinity {
                            return g;
                        }
                    }
                }
            }
        }

        pub fn certify_m31_smallest_prime_order_curve() -> Result<(Curve, AffinePt), String> {
            let p = P_M31;
            assert!(is_prime_u64(p));
            assert_eq!(p % 12, 7);
            assert_eq!((p - 1).trailing_zeros(), 1);
            assert_eq!((p + 1).trailing_zeros(), 31);

            let a = p - 3;
            let mut ops = FieldOpCounts::default();

            for b in 1..B_M31_SMALLEST_PRIME_ORDER {
                let four_a3 = mulm(4, mulm(mulm(a, a, p), a, p), p);
                let sum_d = addm(four_a3, mulm(27, mulm(b, b, p), p), p);
                if sum_d == 0 {
                    continue;
                }
                let eb = Curve {
                    p,
                    a,
                    b,
                    order_n: 2,
                    j_invariant: 1,
                };
                let w_poly = vec![b % p, a, 0, 1];
                let psi2_sq: Vec<u64> = w_poly.iter().map(|&c| mulm(4, c, p)).collect();
                let psi3 = vec![negm(mulm(a, a, p), p), mulm(12, b, p), mulm(6, a, p), 0, 3];
                let a2 = mulm(a, a, p);
                let a3 = mulm(a2, a, p);
                let b2 = mulm(b, b, p);
                let c0_4 = negm(addm(mulm(8, b2, p), a3, p), p);
                let c1_4 = negm(mulm(4, mulm(a, b, p), p), p);
                let c2_4 = negm(mulm(5, a2, p), p);
                let c3_4 = mulm(20, b, p);
                let c4_4 = mulm(5, a, p);
                let psi4_div_psi2: Vec<u64> = vec![c0_4, c1_4, c2_4, c3_4, c4_4, 0, 1]
                    .into_iter()
                    .map(|c| mulm(2, c, p))
                    .collect();
                let psi2_4 = upoly_mul_ops(&psi2_sq, &psi2_sq, p, &mut ops);
                let term1 = upoly_mul_ops(&psi4_div_psi2, &psi2_4, p, &mut ops);
                let psi3_2 = upoly_mul_ops(&psi3, &psi3, p, &mut ops);
                let psi3_3 = upoly_mul_ops(&psi3_2, &psi3, p, &mut ops);
                let psi5 = upoly_sub_ops(&term1, &psi3_3, p, &mut ops);

                let mut certified_composite = false;
                for (ell, poly) in [(2u64, &w_poly), (3u64, &psi3), (5u64, &psi5)] {
                    let roots = poly_roots_fp_ops(poly, p, 0xD171_5104 ^ (b << 8) ^ ell, &mut ops);
                    for x0 in roots {
                        if let Some(pt) = eb.lift_x(x0) {
                            if !pt.infinity && eb.is_on_curve(pt) && eb.mul(pt, ell).infinity {
                                certified_composite = true;
                                break;
                            }
                        }
                    }
                    if certified_composite {
                        break;
                    }
                }
                if !certified_composite {
                    return Err(format!(
                        "failed to find rational 2/3/5-torsion witness for b={b}"
                    ));
                }
            }

            let curve =
                Curve::new_ordinary_checked(p, a, B_M31_SMALLEST_PRIME_ORDER, N_M31_PRIME_ORDER)?;
            curve.assert_rules();
            let gen_g = curve.deterministic_generator(0x4D33_315F_2026);
            assert!(
                !gen_g.infinity
                    && curve.is_on_curve(gen_g)
                    && curve.mul(gen_g, curve.order_n).infinity
            );
            Ok((curve, gen_g))
        }

        pub fn sha256_hex(data: &[u8]) -> String {
            const K: [u32; 64] = [
                0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
                0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
                0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
                0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
                0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
                0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
                0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
                0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
                0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
                0xc67178f2,
            ];
            let mut h: [u32; 8] = [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ];
            let bit_len = (data.len() as u64) * 8;
            let mut msg = data.to_vec();
            msg.push(0x80);
            while (msg.len() % 64) != 56 {
                msg.push(0x00);
            }
            msg.extend_from_slice(&bit_len.to_be_bytes());
            for chunk in msg.chunks_exact(64) {
                let mut w = [0u32; 64];
                for i in 0..16 {
                    w[i] = u32::from_be_bytes([
                        chunk[4 * i],
                        chunk[4 * i + 1],
                        chunk[4 * i + 2],
                        chunk[4 * i + 3],
                    ]);
                }
                for i in 16..64 {
                    let s0 =
                        w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
                    let s1 =
                        w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
                    w[i] = w[i - 16]
                        .wrapping_add(s0)
                        .wrapping_add(w[i - 7])
                        .wrapping_add(s1);
                }
                let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
                for i in 0..64 {
                    let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
                    let ch = (e & f) ^ ((!e) & g);
                    let temp1 = hh
                        .wrapping_add(s1)
                        .wrapping_add(ch)
                        .wrapping_add(K[i])
                        .wrapping_add(w[i]);
                    let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
                    let maj = (a & b) ^ (a & c) ^ (b & c);
                    let temp2 = s0.wrapping_add(maj);
                    hh = g;
                    g = f;
                    f = e;
                    e = d.wrapping_add(temp1);
                    d = c;
                    c = b;
                    b = a;
                    a = temp1.wrapping_add(temp2);
                }
                h[0] = h[0].wrapping_add(a);
                h[1] = h[1].wrapping_add(b);
                h[2] = h[2].wrapping_add(c);
                h[3] = h[3].wrapping_add(d);
                h[4] = h[4].wrapping_add(e);
                h[5] = h[5].wrapping_add(f);
                h[6] = h[6].wrapping_add(g);
                h[7] = h[7].wrapping_add(hh);
            }
            let mut out = String::with_capacity(64);
            for x in h {
                out.push_str(&format!("{x:08x}"));
            }
            out
        }

        /// Find smallest prime `p <= target_top` satisfying `p == 3 (mod 4)`, `v_2(p - 1) == 1`,
        /// `div_pp1 | (p + 1)`, and optionally `p % 12 == mod12_req`.
        pub fn find_congruence_prime_near(
            target_top: u64,
            div_pp1: u64,
            mod12_req: Option<u64>,
        ) -> u64 {
            let mut k = target_top / div_pp1;
            while k > 1 {
                let p = k * div_pp1 - 1;
                k -= 1;
                if p <= 37 || p % 4 != 3 || (p - 1).is_multiple_of(4) {
                    continue;
                }
                if let Some(m12) = mod12_req {
                    if p % 12 != m12 {
                        continue;
                    }
                }
                if is_prime_u64(p) {
                    return p;
                }
            }
            panic!("failed to find congruence prime near {target_top}");
        }
    }

    pub mod fp256 {
        //! Direct Real 256-Bit NIST P-256 (`secp256r1`) Pure-Rust Arithmetic (`[u64; 4]`, `0` `unsafe`),
        //! `Fp256Field: ConeField` (with 9-prime CRT big-limb Solinas reduction & counted Cantor-Zassenhaus),
        //! Programmatic Non-Special & Non-2/3/Tate-Isogeny Verification (`2^96 * 7 | (p_256 + 1)`),
        //! and General-Order-`D` Roots in `T_2(F_{p_256})` for Multi-Radix Fibers (`|V| in {7, 8, 14, 16, 28, 32}`).

        use std::cmp::Ordering;

        use super::fp::{distinct_prime_factors, ConeField, FieldOpCounts, SplitMix64};

        pub const P256_LIMBS: [u64; 4] = [
            0xFFFF_FFFF_FFFF_FFFF,
            0x0000_0000_FFFF_FFFF,
            0x0000_0000_0000_0000,
            0xFFFF_FFFF_0000_0001,
        ];

        pub const B256_LIMBS: [u64; 4] = [
            0x3BCE_3C3E_27D2_604B,
            0x651D_06B0_CC53_B0F6,
            0xB3EB_BD55_7698_86BC,
            0x5AC6_35D8_AA3A_93E7,
        ];

        pub const R256_LIMBS: [u64; 4] = [
            0xF3B9_CAC2_FC63_2551,
            0xBCE6_FAAD_A717_9E84,
            0xFFFF_FFFF_FFFF_FFFF,
            0xFFFF_FFFF_0000_0000,
        ];

        pub const GX256_LIMBS: [u64; 4] = [
            0xF4A1_3945_D898_C296,
            0x7703_7D81_2DEB_33A0,
            0xF8BC_E6E5_63A4_40F2,
            0x6B17_D1F2_E12C_4247,
        ];

        pub const GY256_LIMBS: [u64; 4] = [
            0xCBB6_4068_37BF_51F5,
            0x2BCE_3357_6B31_5ECE,
            0x8EE7_EB4A_7C0F_9E16,
            0x4FE3_42E2_FE1A_7F9B,
        ];

        /// `2^512 mod p_256`, precomputed from `(2^256 - p_256)^2 mod p_256` for single-mul 576-bit reduction.
        pub const TWO_POW_256_MOD_P256: [u64; 4] = [
            0x0000_0000_0000_0001,
            0xFFFF_FFFF_0000_0000,
            0xFFFF_FFFF_FFFF_FFFF,
            0x0000_0000_FFFF_FFFE,
        ];

        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub struct U256(pub [u64; 4]);

        impl PartialOrd for U256 {
            #[inline]
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }

        impl Ord for U256 {
            #[inline]
            fn cmp(&self, other: &Self) -> Ordering {
                for i in (0..4).rev() {
                    match self.0[i].cmp(&other.0[i]) {
                        Ordering::Equal => {}
                        ord => return ord,
                    }
                }
                Ordering::Equal
            }
        }

        impl U256 {
            pub const ZERO: U256 = U256([0, 0, 0, 0]);
            pub const ONE: U256 = U256([1, 0, 0, 0]);
            pub const P: U256 = U256(P256_LIMBS);
            pub const R: U256 = U256(R256_LIMBS);

            #[inline]
            pub fn from_u64(v: u64) -> Self {
                Self([v, 0, 0, 0])
            }

            #[inline]
            pub fn is_zero(self) -> bool {
                (self.0[0] | self.0[1] | self.0[2] | self.0[3]) == 0
            }

            #[inline]
            pub fn bit(self, idx: usize) -> bool {
                if idx >= 256 {
                    false
                } else {
                    ((self.0[idx >> 6] >> (idx & 63)) & 1) == 1
                }
            }

            pub fn shr1(self) -> Self {
                Self([
                    (self.0[0] >> 1) | (self.0[1] << 63),
                    (self.0[1] >> 1) | (self.0[2] << 63),
                    (self.0[2] >> 1) | (self.0[3] << 63),
                    self.0[3] >> 1,
                ])
            }

            pub fn add_raw(self, rhs: Self) -> (Self, u64) {
                let mut out = [0u64; 4];
                let mut carry = 0u128;
                for i in 0..4 {
                    let s = (self.0[i] as u128) + (rhs.0[i] as u128) + carry;
                    out[i] = s as u64;
                    carry = s >> 64;
                }
                (Self(out), carry as u64)
            }

            pub fn sub_raw(self, rhs: Self) -> (Self, u64) {
                let mut out = [0u64; 4];
                let mut borrow = 0i128;
                for i in 0..4 {
                    let d = (self.0[i] as i128) - (rhs.0[i] as i128) - borrow;
                    if d < 0 {
                        out[i] = (d + (1i128 << 64)) as u64;
                        borrow = 1;
                    } else {
                        out[i] = d as u64;
                        borrow = 0;
                    }
                }
                (Self(out), borrow as u64)
            }

            pub fn div_rem_u64_with_top(self, carry_top: u64, d: u64) -> (Self, u64) {
                assert!(d > 0);
                let mut rem = carry_top as u128;
                let mut q = [0u64; 4];
                for i in (0..4).rev() {
                    let cur = (rem << 64) | (self.0[i] as u128);
                    q[i] = (cur / (d as u128)) as u64;
                    rem = cur % (d as u128);
                }
                (Self(q), rem as u64)
            }

            pub fn to_hex(self) -> String {
                format!(
                    "0x{:016x}{:016x}{:016x}{:016x}",
                    self.0[3], self.0[2], self.0[1], self.0[0]
                )
            }
        }

        fn mulmod_u256_generic(a: U256, b: U256, m: U256) -> U256 {
            let mut acc = U256::ZERO;
            let mut cur = a;
            for i in 0..256 {
                if b.bit(i) {
                    let (s, c) = acc.add_raw(cur);
                    acc = if c != 0 || s >= m { s.sub_raw(m).0 } else { s };
                }
                let (d, c2) = cur.add_raw(cur);
                cur = if c2 != 0 || d >= m { d.sub_raw(m).0 } else { d };
            }
            acc
        }

        fn powmod_u256_generic(mut base: U256, mut exp: U256, m: U256) -> U256 {
            let mut res = U256::ONE;
            while !exp.is_zero() {
                if (exp.0[0] & 1) == 1 {
                    res = mulmod_u256_generic(res, base, m);
                }
                exp = exp.shr1();
                if !exp.is_zero() {
                    base = mulmod_u256_generic(base, base, m);
                }
            }
            res
        }

        pub fn is_probable_prime_u256(n: U256) -> bool {
            if (n.0[0] & 1) == 0 {
                return n == U256::from_u64(2);
            }
            let n_minus_1 = n.sub_raw(U256::ONE).0;
            let mut d = n_minus_1;
            let mut s = 0usize;
            while (d.0[0] & 1) == 0 {
                d = d.shr1();
                s += 1;
            }
            for &b in &[2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
                let a = U256::from_u64(b);
                let mut x = powmod_u256_generic(a, d, n);
                if x == U256::ONE || x == n_minus_1 {
                    continue;
                }
                let mut composite = true;
                for _ in 1..s {
                    x = mulmod_u256_generic(x, x, n);
                    if x == n_minus_1 {
                        composite = false;
                        break;
                    }
                }
                if composite {
                    return false;
                }
            }
            true
        }

        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct Fp256(pub U256);

        #[allow(clippy::should_implement_trait)]
        impl Fp256 {
            pub const ZERO: Fp256 = Fp256(U256::ZERO);
            pub const ONE: Fp256 = Fp256(U256::ONE);

            #[inline]
            pub fn from_u64(v: u64) -> Self {
                Self(U256::from_u64(v))
            }

            #[inline]
            pub fn is_zero(self) -> bool {
                self.0.is_zero()
            }

            #[inline]
            pub fn add(self, rhs: Self) -> Self {
                let (s, c) = self.0.add_raw(rhs.0);
                if c != 0 || s >= U256::P {
                    Self(s.sub_raw(U256::P).0)
                } else {
                    Self(s)
                }
            }

            #[inline]
            pub fn sub(self, rhs: Self) -> Self {
                if self.0 >= rhs.0 {
                    Self(self.0.sub_raw(rhs.0).0)
                } else {
                    let (d, _) = self.0.add_raw(U256::P);
                    Self(d.sub_raw(rhs.0).0)
                }
            }

            #[inline]
            pub fn neg(self) -> Self {
                if self.is_zero() {
                    Self::ZERO
                } else {
                    Self(U256::P.sub_raw(self.0).0)
                }
            }

            #[inline]
            pub fn mul(self, rhs: Self) -> Self {
                let mut prod = [0u64; 8];
                for i in 0..4 {
                    let mut carry = 0u128;
                    let xi = self.0 .0[i] as u128;
                    for j in 0..4 {
                        let t = (prod[i + j] as u128) + xi * (rhs.0 .0[j] as u128) + carry;
                        prod[i + j] = t as u64;
                        carry = t >> 64;
                    }
                    prod[i + 4] = carry as u64;
                }
                reduce_512_p256(&prod)
            }

            #[inline]
            pub fn sqr(self) -> Self {
                self.mul(self)
            }

            pub fn pow_u256(mut self, exp: U256) -> Self {
                let mut r = Self::ONE;
                for b in 0..256 {
                    if exp.bit(b) {
                        r = r.mul(self);
                    }
                    if b < 255 {
                        self = self.sqr();
                    }
                }
                r
            }

            pub fn pow_u64(mut self, mut e: u64) -> Self {
                let mut r = Self::ONE;
                while e > 0 {
                    if (e & 1) == 1 {
                        r = r.mul(self);
                    }
                    self = self.sqr();
                    e >>= 1;
                }
                r
            }

            pub fn inv(self) -> Self {
                assert!(!self.is_zero(), "Fp256::inv(0)");
                let p_minus_2 = U256::P.sub_raw(U256::from_u64(2)).0;
                self.pow_u256(p_minus_2)
            }

            pub fn sqrt(self) -> Option<Self> {
                if self.is_zero() {
                    return Some(Self::ZERO);
                }
                let exp = U256([
                    0x0000_0000_0000_0000,
                    0x0000_0000_4000_0000,
                    0x4000_0000_0000_0000,
                    0x3FFF_FFFF_C000_0000,
                ]);
                let r = self.pow_u256(exp);
                if r.sqr() == self {
                    let rn = r.neg();
                    Some(if r.0 <= rn.0 { r } else { rn })
                } else {
                    None
                }
            }
        }

        pub fn reduce_512_p256(prod: &[u64; 8]) -> Fp256 {
            let mut c = [0i128; 16];
            for i in 0..8 {
                c[2 * i] = (prod[i] as u32) as i128;
                c[2 * i + 1] = (prod[i] >> 32) as i128;
            }
            let mut w = [0i128; 8];
            w[0] = c[0] + c[8] + c[9] - c[11] - c[12] - c[13] - c[14];
            w[1] = c[1] + c[9] + c[10] - c[12] - c[13] - c[14] - c[15];
            w[2] = c[2] + c[10] + c[11] - c[13] - c[14] - c[15];
            w[3] = c[3] + 2 * c[11] + 2 * c[12] + c[13] - c[15] - c[8] - c[9];
            w[4] = c[4] + 2 * c[12] + 2 * c[13] + c[14] - c[9] - c[10];
            w[5] = c[5] + 2 * c[13] + 2 * c[14] + c[15] - c[10] - c[11];
            w[6] = c[6] + 3 * c[14] + 2 * c[15] + c[13] - c[8] - c[9];
            w[7] = c[7] + 3 * c[15] + c[8] - c[10] - c[11] - c[12] - c[13];

            let mut carry: i128 = 0;
            for slot in &mut w {
                let v = *slot + carry;
                *slot = v & 0xFFFF_FFFF;
                carry = v >> 32;
            }
            while carry != 0 {
                w[0] += carry;
                w[3] -= carry;
                w[6] -= carry;
                w[7] += carry;
                carry = 0;
                for slot in &mut w {
                    let v = *slot + carry;
                    *slot = v & 0xFFFF_FFFF;
                    carry = v >> 32;
                }
            }
            let mut u = U256([
                (w[0] as u64) | ((w[1] as u64) << 32),
                (w[2] as u64) | ((w[3] as u64) << 32),
                (w[4] as u64) | ((w[5] as u64) << 32),
                (w[6] as u64) | ((w[7] as u64) << 32),
            ]);
            while u >= U256::P {
                u = u.sub_raw(U256::P).0;
            }
            Fp256(u)
        }

        #[derive(Clone, Copy, Debug)]
        pub struct Fp256Field {
            pub two_pow_512: Fp256,
        }

        impl Default for Fp256Field {
            fn default() -> Self {
                Self::new()
            }
        }

        impl Fp256Field {
            pub fn new() -> Self {
                let two_256 = Fp256(U256(TWO_POW_256_MOD_P256));
                Self {
                    two_pow_512: two_256.sqr(),
                }
            }
        }

        fn fp256_poly_trim(a: &mut Vec<Fp256>) {
            while a.last().is_some_and(|c| c.is_zero()) {
                a.pop();
            }
        }

        fn fp256_poly_sub(a: &[Fp256], b: &[Fp256], ops: &mut FieldOpCounts) -> Vec<Fp256> {
            let mut out = vec![Fp256::ZERO; a.len().max(b.len())];
            out[..a.len()].copy_from_slice(a);
            for (i, &vb) in b.iter().enumerate() {
                if !vb.is_zero() {
                    if out[i].is_zero() {
                        out[i] = vb.neg();
                    } else {
                        ops.adds += 1;
                        out[i] = out[i].sub(vb);
                    }
                }
            }
            fp256_poly_trim(&mut out);
            out
        }

        fn fp256_poly_mul(a: &[Fp256], b: &[Fp256], ops: &mut FieldOpCounts) -> Vec<Fp256> {
            if a.is_empty() || b.is_empty() {
                return Vec::new();
            }
            let mut out = vec![Fp256::ZERO; a.len() + b.len() - 1];
            for (i, &va) in a.iter().enumerate() {
                if va.is_zero() {
                    continue;
                }
                for (j, &vb) in b.iter().enumerate() {
                    if vb.is_zero() {
                        continue;
                    }
                    ops.muls += 1;
                    let prod = va.mul(vb);
                    if out[i + j].is_zero() {
                        out[i + j] = prod;
                    } else {
                        ops.adds += 1;
                        out[i + j] = out[i + j].add(prod);
                    }
                }
            }
            fp256_poly_trim(&mut out);
            out
        }

        fn fp256_poly_divrem(
            a: &[Fp256],
            b: &[Fp256],
            ops: &mut FieldOpCounts,
        ) -> (Vec<Fp256>, Vec<Fp256>) {
            let mut rem = a.to_vec();
            fp256_poly_trim(&mut rem);
            let mut den = b.to_vec();
            fp256_poly_trim(&mut den);
            assert!(!den.is_empty());
            if rem.len() < den.len() {
                return (Vec::new(), rem);
            }
            let deg_d = den.len() - 1;
            let inv_lc = if den[deg_d] == Fp256::ONE {
                Fp256::ONE
            } else {
                ops.invs += 1;
                den[deg_d].inv()
            };
            let mut quot = vec![Fp256::ZERO; rem.len() - den.len() + 1];
            while rem.len() >= den.len() {
                let shift = rem.len() - den.len();
                let lc = *rem.last().unwrap();
                let q = if inv_lc == Fp256::ONE {
                    lc
                } else {
                    ops.muls += 1;
                    lc.mul(inv_lc)
                };
                quot[shift] = q;
                rem.pop();
                if !q.is_zero() {
                    for i in 0..deg_d {
                        if !den[i].is_zero() {
                            ops.muls += 1;
                            ops.adds += 1;
                            rem[shift + i] = rem[shift + i].sub(q.mul(den[i]));
                        }
                    }
                }
                fp256_poly_trim(&mut rem);
            }
            fp256_poly_trim(&mut quot);
            (quot, rem)
        }

        fn fp256_poly_make_monic(a: &mut Vec<Fp256>, ops: &mut FieldOpCounts) {
            fp256_poly_trim(a);
            if let Some(&lc) = a.last() {
                if lc != Fp256::ONE {
                    ops.invs += 1;
                    let inv = lc.inv();
                    for c in a.iter_mut() {
                        if !c.is_zero() {
                            ops.muls += 1;
                            *c = c.mul(inv);
                        }
                    }
                }
            }
        }

        fn fp256_poly_gcd(
            mut a: Vec<Fp256>,
            mut b: Vec<Fp256>,
            ops: &mut FieldOpCounts,
        ) -> Vec<Fp256> {
            fp256_poly_trim(&mut a);
            fp256_poly_trim(&mut b);
            while !b.is_empty() {
                let (_, r) = fp256_poly_divrem(&a, &b, ops);
                a = b;
                b = r;
            }
            fp256_poly_make_monic(&mut a, ops);
            a
        }

        fn fp256_poly_powmod(
            mut base: Vec<Fp256>,
            exp: U256,
            modulus: &[Fp256],
            ops: &mut FieldOpCounts,
        ) -> Vec<Fp256> {
            base = fp256_poly_divrem(&base, modulus, ops).1;
            let mut acc = vec![Fp256::ONE];
            for b in 0..256 {
                if exp.bit(b) {
                    let p = fp256_poly_mul(&acc, &base, ops);
                    acc = fp256_poly_divrem(&p, modulus, ops).1;
                }
                if b < 255 {
                    let sq = fp256_poly_mul(&base, &base, ops);
                    base = fp256_poly_divrem(&sq, modulus, ops).1;
                }
            }
            acc
        }

        pub fn poly_roots_fp256_counted(
            poly: &[Fp256],
            seed: u64,
            ops: &mut FieldOpCounts,
        ) -> Vec<Fp256> {
            let mut f = poly.to_vec();
            fp256_poly_make_monic(&mut f, ops);
            if f.len() <= 1 {
                return Vec::new();
            }
            let mut roots = Vec::new();
            if f[0].is_zero() {
                roots.push(Fp256::ZERO);
                while !f.is_empty() && f[0].is_zero() {
                    f.remove(0);
                }
            }
            if f.len() <= 1 {
                return roots;
            }
            if f.len() == 2 {
                roots.push(f[0].neg());
                roots.sort();
                roots.dedup();
                return roots;
            }
            let x_poly = vec![Fp256::ZERO, Fp256::ONE];
            let xp = fp256_poly_powmod(x_poly.clone(), U256::P, &f, ops);
            let diff = fp256_poly_sub(&xp, &x_poly, ops);
            let g = fp256_poly_gcd(f, diff, ops);
            let half_p = U256::P.sub_raw(U256::ONE).0.shr1();
            let mut rng = SplitMix64::new(seed ^ 0x5032_3536_CAFE_F00D);

            fn split_rec(
                h: Vec<Fp256>,
                half_p: U256,
                rng: &mut SplitMix64,
                ops: &mut FieldOpCounts,
                out: &mut Vec<Fp256>,
            ) {
                if h.len() <= 1 {
                    return;
                }
                if h.len() == 2 {
                    out.push(h[0].neg());
                    return;
                }
                loop {
                    let shift = Fp256(U256([
                        rng.next_u64(),
                        rng.next_u64(),
                        rng.next_u64(),
                        rng.next_u64() >> 2,
                    ]));
                    let lin = vec![shift, Fp256::ONE];
                    let pw = fp256_poly_powmod(lin, half_p, &h, ops);
                    let pw_m1 = fp256_poly_sub(&pw, &[Fp256::ONE], ops);
                    let d = fp256_poly_gcd(h.clone(), pw_m1, ops);
                    if d.len() > 1 && d.len() < h.len() {
                        let (q, _) = fp256_poly_divrem(&h, &d, ops);
                        split_rec(d, half_p, rng, ops, out);
                        split_rec(q, half_p, rng, ops, out);
                        return;
                    }
                }
            }
            split_rec(g, half_p, &mut rng, ops, &mut roots);
            roots.sort();
            roots.dedup();
            roots
        }

        impl ConeField for Fp256Field {
            type Elem = Fp256;

            #[inline(always)]
            fn zero(&self) -> Fp256 {
                Fp256::ZERO
            }
            #[inline(always)]
            fn one(&self) -> Fp256 {
                Fp256::ONE
            }
            #[inline(always)]
            fn from_u64(&self, v: u64) -> Fp256 {
                Fp256::from_u64(v)
            }
            #[inline(always)]
            fn is_zero(&self, a: Fp256) -> bool {
                a.is_zero()
            }
            #[inline(always)]
            fn is_one(&self, a: Fp256) -> bool {
                a == Fp256::ONE
            }
            #[inline(always)]
            fn add(&self, a: Fp256, b: Fp256) -> Fp256 {
                a.add(b)
            }
            #[inline(always)]
            fn sub(&self, a: Fp256, b: Fp256) -> Fp256 {
                a.sub(b)
            }
            #[inline(always)]
            fn neg(&self, a: Fp256) -> Fp256 {
                a.neg()
            }
            #[inline(always)]
            fn mul(&self, a: Fp256, b: Fp256) -> Fp256 {
                a.mul(b)
            }
            #[inline(always)]
            fn inv(&self, a: Fp256) -> Fp256 {
                a.inv()
            }
            #[inline(always)]
            fn ntt_prime_count(&self) -> usize {
                9
            }
            #[inline(always)]
            fn to_limbs_u256(&self, a: Fp256) -> [u64; 4] {
                a.0 .0
            }
            #[inline(always)]
            fn reduce_big_limbs(&self, limbs: &[u64]) -> Fp256 {
                let mut lo = [0u64; 8];
                let copy_lo = limbs.len().min(8);
                lo[..copy_lo].copy_from_slice(&limbs[..copy_lo]);
                let mut acc = reduce_512_p256(&lo);
                if limbs.len() > 8 && limbs[8] != 0 {
                    acc = acc.add(Fp256::from_u64(limbs[8]).mul(self.two_pow_512));
                }
                if limbs.len() > 9 {
                    let base64 = Fp256(U256([0, 1, 0, 0]));
                    let mut pow = self.two_pow_512.mul(base64);
                    for &w in &limbs[9..] {
                        if w != 0 {
                            acc = acc.add(Fp256::from_u64(w).mul(pow));
                        }
                        pow = pow.mul(base64);
                    }
                }
                acc
            }
            #[inline(always)]
            fn inv_mul_equiv(&self) -> usize {
                383
            }
            fn poly_roots_counted(
                &self,
                poly: &[Fp256],
                seed: u64,
                ops: &mut FieldOpCounts,
            ) -> Vec<Fp256> {
                poly_roots_fp256_counted(poly, seed, ops)
            }
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct Fp256_2 {
            pub u: Fp256,
            pub v: Fp256,
        }

        #[allow(clippy::should_implement_trait)]
        impl Fp256_2 {
            pub const ONE: Fp256_2 = Fp256_2 {
                u: Fp256::ONE,
                v: Fp256::ZERO,
            };
            pub fn mul(self, rhs: Self) -> Self {
                Self {
                    u: self.u.mul(rhs.u).sub(self.v.mul(rhs.v)),
                    v: self.u.mul(rhs.v).add(self.v.mul(rhs.u)),
                }
            }
            pub fn sqr(self) -> Self {
                self.mul(self)
            }
            pub fn norm(self) -> Fp256 {
                self.u.sqr().add(self.v.sqr())
            }
            pub fn trace_t2(self) -> Fp256 {
                self.u.add(self.u)
            }
            pub fn pow_u256(mut self, exp: U256) -> Self {
                let mut r = Self::ONE;
                for b in 0..256 {
                    if exp.bit(b) {
                        r = r.mul(self);
                    }
                    if b < 255 {
                        self = self.sqr();
                    }
                }
                r
            }
            pub fn pow_u64(mut self, mut e: u64) -> Self {
                let mut r = Self::ONE;
                while e > 0 {
                    if (e & 1) == 1 {
                        r = r.mul(self);
                    }
                    self = self.sqr();
                    e >>= 1;
                }
                r
            }
        }

        pub fn hilbert90_t2_p256(g: u64) -> Fp256_2 {
            let gf = Fp256::from_u64(g);
            let g2 = gf.sqr();
            let inv_d = Fp256::ONE.add(g2).inv();
            let z = Fp256_2 {
                u: Fp256::ONE.sub(g2).mul(inv_d),
                v: gf.add(gf).mul(inv_d),
            };
            assert_eq!(z.norm(), Fp256::ONE);
            z
        }

        /// Deterministic primitive `d`-th root of unity in `T_2(F_{p_256})` for ANY `d | (p_256 + 1)`.
        /// Note: `2^96 * 7 | (p_256 + 1)`, unlocking `d in {4, 7, 8, 14, 16, 28, 32, ...}`!
        pub fn t2_primitive_d_root_p256(d: u64) -> Fp256_2 {
            assert!(d >= 2);
            let (p_plus_1, carry_top) = U256::P.add_raw(U256::ONE);
            let (quot, rem) = p_plus_1.div_rem_u64_with_top(carry_top, d);
            assert_eq!(rem, 0, "d={d} does not divide p_256 + 1");
            let primes = distinct_prime_factors(d);
            for g in 1..512u64 {
                let tau = hilbert90_t2_p256(g);
                let z = tau.pow_u256(quot);
                assert_eq!(z.pow_u64(d), Fp256_2::ONE);
                if primes.iter().all(|&q| z.pow_u64(d / q) != Fp256_2::ONE) {
                    return z;
                }
            }
            panic!("failed to construct primitive order-{d} root in T_2(F_{{p_256}})");
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
        pub struct AffinePt256 {
            pub infinity: bool,
            pub x: Fp256,
            pub y: Fp256,
        }

        impl AffinePt256 {
            pub const INFINITY: AffinePt256 = AffinePt256 {
                infinity: true,
                x: Fp256::ZERO,
                y: Fp256::ZERO,
            };
            pub fn new(x: Fp256, y: Fp256) -> Self {
                Self {
                    infinity: false,
                    x,
                    y,
                }
            }
        }

        pub struct CurveP256 {
            pub a: Fp256,
            pub b: Fp256,
            pub j_invariant: Fp256,
            pub gen_g: AffinePt256,
        }

        impl CurveP256 {
            pub fn nist_p256_checked() -> Self {
                assert!(is_probable_prime_u256(U256::P), "p_256 failed Miller-Rabin");
                assert!(is_probable_prime_u256(U256::R), "n_256 failed Miller-Rabin");
                assert_eq!(P256_LIMBS[0] & 3, 3, "v_2(p_256 - 1) == 1");
                assert_eq!(P256_LIMBS[0], u64::MAX);
                assert_eq!(P256_LIMBS[1] as u32, u32::MAX, "v_2(p_256 + 1) >= 96");

                let (p_plus_1, c_top_1) = U256::P.add_raw(U256::ONE);
                assert_eq!(
                    p_plus_1.div_rem_u64_with_top(c_top_1, 7).1,
                    0,
                    "7 | (p_256 + 1)"
                );

                let a = Fp256::from_u64(3).neg();
                let b = Fp256(U256(B256_LIMBS));
                let four_a3 = Fp256::from_u64(4).mul(a.sqr().mul(a));
                let twentyseven_b2 = Fp256::from_u64(27).mul(b.sqr());
                let denom = four_a3.add(twentyseven_b2);
                let disc = Fp256::from_u64(16).mul(denom).neg();
                assert!(!disc.is_zero() && !denom.is_zero(), "NIST P-256 Delta == 0");

                let j = Fp256::from_u64(1728).mul(four_a3).mul(denom.inv());
                assert!(
                    j != Fp256::ZERO && j != Fp256::from_u64(1728),
                    "MANDATORY CHECK: NIST P-256 j in {{0, 1728}}"
                );
                assert!(j != Fp256::from_u64(54_000), "Phi_2(j, 0) == 0");
                assert!(j != Fp256::from_u64(287_496), "Phi_2(j, 1728) == 0");
                assert!(
                    j.add(Fp256::from_u64(12_288_000)) != Fp256::ZERO,
                    "Phi_3(j, 0) == 0"
                );
                let phi3_1728 = j
                    .sqr()
                    .sub(Fp256::from_u64(153_542_016).mul(j))
                    .sub(Fp256::from_u64(1_790_957_481_984));
                assert!(!phi3_1728.is_zero(), "Phi_3(j, 1728) == 0");

                assert!(U256::P != U256::R, "NIST P-256 anomalous");
                assert!(p_plus_1 != U256::R, "NIST P-256 supersingular t == 0");

                let rem_u64 = |u: U256, q: u64| -> u64 {
                    let mut r = 0u128;
                    for i in (0..4).rev() {
                        r = ((r << 64) | (u.0[i] as u128)) % (q as u128);
                    }
                    r as u64
                };
                let p_m11 = rem_u64(U256::P, 11);
                let r_m11 = rem_u64(U256::R, 11);
                let t_m11 = (p_m11 + 1 + 11 - r_m11) % 11;
                let cm_m11 = (4 * p_m11 + 121 - (t_m11 * t_m11) % 11) % 11;
                let is_sq_mod11 = (0..11u64).any(|x| (x * x) % 11 == cm_m11);
                let is_3sq_mod11 = (0..11u64).any(|x| (3 * x * x) % 11 == cm_m11);
                assert!(
                    !is_sq_mod11 && !is_3sq_mod11,
                    "MANDATORY TATE-ISOGENY CHECK FAILED on NIST P-256"
                );

                let p_mod_r = U256::P.sub_raw(U256::R).0;
                let mut pk = U256::ONE;
                for k in 1..=64 {
                    pk = mulmod_u256_generic(pk, p_mod_r, U256::R);
                    assert!(pk != U256::ONE, "NIST P-256 low embedding degree k={k}");
                }

                let g = AffinePt256::new(Fp256(U256(GX256_LIMBS)), Fp256(U256(GY256_LIMBS)));
                let c = Self {
                    a,
                    b,
                    j_invariant: j,
                    gen_g: g,
                };
                assert!(c.is_on_curve(g), "G_256 off curve");
                assert!(c.mul(g, U256::R).infinity, "[n_256]G_256 != O");
                c
            }

            pub fn rhs(&self, x: Fp256) -> Fp256 {
                x.sqr().mul(x).add(self.a.mul(x)).add(self.b)
            }

            pub fn is_on_curve(&self, pt: AffinePt256) -> bool {
                pt.infinity || pt.y.sqr() == self.rhs(pt.x)
            }

            pub fn lift_x(&self, x: Fp256) -> Option<AffinePt256> {
                let y = self.rhs(x).sqrt()?;
                Some(AffinePt256::new(x, y))
            }

            pub fn neg(&self, pt: AffinePt256) -> AffinePt256 {
                if pt.infinity {
                    pt
                } else {
                    AffinePt256::new(pt.x, pt.y.neg())
                }
            }

            pub fn double(&self, pt: AffinePt256) -> AffinePt256 {
                if pt.infinity || pt.y.is_zero() {
                    return AffinePt256::INFINITY;
                }
                let num = Fp256::from_u64(3).mul(pt.x.sqr()).add(self.a);
                let den = pt.y.add(pt.y).inv();
                let lam = num.mul(den);
                let x3 = lam.sqr().sub(pt.x.add(pt.x));
                let y3 = lam.mul(pt.x.sub(x3)).sub(pt.y);
                AffinePt256::new(x3, y3)
            }

            pub fn add(&self, p1: AffinePt256, p2: AffinePt256) -> AffinePt256 {
                if p1.infinity {
                    return p2;
                }
                if p2.infinity {
                    return p1;
                }
                if p1.x == p2.x {
                    if p1.y == p2.y {
                        return self.double(p1);
                    } else {
                        return AffinePt256::INFINITY;
                    }
                }
                let lam = p2.y.sub(p1.y).mul(p2.x.sub(p1.x).inv());
                let x3 = lam.sqr().sub(p1.x).sub(p2.x);
                let y3 = lam.mul(p1.x.sub(x3)).sub(p1.y);
                AffinePt256::new(x3, y3)
            }

            pub fn mul(&self, mut base: AffinePt256, exp: U256) -> AffinePt256 {
                let mut acc = AffinePt256::INFINITY;
                for b in 0..256 {
                    if exp.bit(b) {
                        acc = self.add(acc, base);
                    }
                    if b < 255 {
                        base = self.double(base);
                    }
                }
                acc
            }
        }

        pub fn eval_dickson_256(z: Fp256, d: usize) -> Fp256 {
            if d == 0 {
                return Fp256::from_u64(2);
            }
            if d == 1 {
                return z;
            }
            let mut d0 = Fp256::from_u64(2);
            let mut d1 = z;
            for _ in 2..=d {
                let d2 = z.mul(d1).sub(d0);
                d0 = d1;
                d1 = d2;
            }
            d1
        }
    }

    pub mod ntt_poly {
        //! Subquadratic 1D Polynomial Arithmetic Engine (`ntt_poly`, `std` only, `0` `unsafe`):
        //! - Verified 62-bit Montgomery NTT Primes (`P_i = c_i * 2^24 + 1 < 2^62`) with DIF-Forward / DIT-Inverse
        //!   Radix-2 Butterflies (`0` bit-reversal swaps, `0` 128-bit `%` inside butterflies);
        //! - 2-Prime 62-bit NTT + Garner CRT (`<= 31`-bit fields including M31) & 9-Prime 62-bit NTT + Garner CRT
        //!   (real 256-bit NIST P-256 `Fp256Field`), with 100% honest butterfly/pointwise/CRT op charging;
        //! - Recursive Karatsuba Multiplication over generic `F: ConeField`;
        //! - Newton-Iteration Formal Power-Series Reciprocals `H(Z) = rev(M)^{-1} mod Z^L` & Pre-Cached Forward
        //!   NTT Modulus Reduction (`PrecomputedModulus`);
        //! - Divide-and-Conquer Subproduct Trees (`SubproductTree`, `PolySubproductTree`), Fast Multipoint
        //!   Evaluation, and Fast Barycentric Lagrange Interpolation;
        //! - Subquadratic Half-GCD (`up_hgcd`) + Fast Euclidean GCD (`up_fast_gcd`).

        use super::fp::{
            distinct_prime_factors, invm, is_prime_u64, montgomery_batch_inv_counted, mulm, powm,
            ConeField, FieldOpCounts,
        };

        pub const KARATSUBA_CUTOFF: usize = 24;
        pub const NTT_MIN_OUT_LEN: usize = 80;
        pub const NTT_MIN_SIDE_LEN: usize = 20;
        pub const HGCD_CUTOFF: usize = 64;
        pub const MAX_NTT_LOG2: usize = 17; // up to N = 131,072

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum PolyMulMode {
            Schoolbook,
            Karatsuba,
            MultiPrimeNtt,
        }

        impl PolyMulMode {
            pub fn name(self) -> &'static str {
                match self {
                    Self::Schoolbook => "Schoolbook",
                    Self::Karatsuba => "Karatsuba",
                    Self::MultiPrimeNtt => "MultiPrimeNTT",
                }
            }
        }

        // ── Schoolbook & Generic Basic Univariate Helpers ──

        #[inline]
        pub fn up_trim<F: ConeField>(a: &mut Vec<F::Elem>, fld: &F) {
            while a.last().is_some_and(|&c| fld.is_zero(c)) {
                a.pop();
            }
        }

        pub fn up_add<F: ConeField>(
            a: &[F::Elem],
            b: &[F::Elem],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            let len = a.len().max(b.len());
            let mut out = vec![fld.zero(); len];
            out[..a.len()].copy_from_slice(a);
            for (i, &vb) in b.iter().enumerate() {
                if !fld.is_zero(vb) {
                    if fld.is_zero(out[i]) {
                        out[i] = vb;
                    } else {
                        ops.adds += 1;
                        out[i] = fld.add(out[i], vb);
                    }
                }
            }
            up_trim(&mut out, fld);
            out
        }

        pub fn up_sub<F: ConeField>(
            a: &[F::Elem],
            b: &[F::Elem],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            let len = a.len().max(b.len());
            let mut out = vec![fld.zero(); len];
            out[..a.len()].copy_from_slice(a);
            for (i, &vb) in b.iter().enumerate() {
                if !fld.is_zero(vb) {
                    if fld.is_zero(out[i]) {
                        out[i] = fld.neg(vb);
                    } else {
                        ops.adds += 1;
                        out[i] = fld.sub(out[i], vb);
                    }
                }
            }
            up_trim(&mut out, fld);
            out
        }

        pub fn up_scale<F: ConeField>(
            a: &[F::Elem],
            k: F::Elem,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            if a.is_empty() || fld.is_zero(k) {
                return Vec::new();
            }
            if fld.is_one(k) {
                return a.to_vec();
            }
            let neg_one = fld.neg(fld.one());
            if k == neg_one {
                return a.iter().map(|&c| fld.neg(c)).collect();
            }
            let mut out = Vec::with_capacity(a.len());
            for &c in a {
                if fld.is_zero(c) {
                    out.push(fld.zero());
                } else if fld.is_one(c) {
                    out.push(k);
                } else {
                    ops.muls += 1;
                    out.push(fld.mul(c, k));
                }
            }
            up_trim(&mut out, fld);
            out
        }

        pub fn up_mul_schoolbook<F: ConeField>(
            a: &[F::Elem],
            b: &[F::Elem],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            if a.is_empty() || b.is_empty() {
                return Vec::new();
            }
            let mut out = vec![fld.zero(); a.len() + b.len() - 1];
            for (i, &va) in a.iter().enumerate() {
                if fld.is_zero(va) {
                    continue;
                }
                let va_one = fld.is_one(va);
                for (j, &vb) in b.iter().enumerate() {
                    if fld.is_zero(vb) {
                        continue;
                    }
                    let prod = if va_one {
                        vb
                    } else if fld.is_one(vb) {
                        va
                    } else {
                        ops.muls += 1;
                        fld.mul(va, vb)
                    };
                    if fld.is_zero(out[i + j]) {
                        out[i + j] = prod;
                    } else {
                        ops.adds += 1;
                        out[i + j] = fld.add(out[i + j], prod);
                    }
                }
            }
            up_trim(&mut out, fld);
            out
        }

        pub fn up_mul_karatsuba<F: ConeField>(
            a: &[F::Elem],
            b: &[F::Elem],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            if a.is_empty() || b.is_empty() {
                return Vec::new();
            }
            if a.len().min(b.len()) < KARATSUBA_CUTOFF {
                return up_mul_schoolbook(a, b, fld, ops);
            }
            let mid = a.len().max(b.len()).div_ceil(2);
            let (a0, a1) = if a.len() > mid {
                (&a[..mid], &a[mid..])
            } else {
                (a, &[][..])
            };
            let (b0, b1) = if b.len() > mid {
                (&b[..mid], &b[mid..])
            } else {
                (b, &[][..])
            };

            let mut a0_trim = a0.to_vec();
            up_trim(&mut a0_trim, fld);
            let mut b0_trim = b0.to_vec();
            up_trim(&mut b0_trim, fld);

            let z0 = up_mul_karatsuba(&a0_trim, &b0_trim, fld, ops);
            let z2 = up_mul_karatsuba(a1, b1, fld, ops);
            let sum_a = up_add(&a0_trim, a1, fld, ops);
            let sum_b = up_add(&b0_trim, b1, fld, ops);
            let prod_mid = up_mul_karatsuba(&sum_a, &sum_b, fld, ops);
            let tmp = up_sub(&prod_mid, &z0, fld, ops);
            let z1 = up_sub(&tmp, &z2, fld, ops);

            let mut out = vec![fld.zero(); a.len() + b.len() - 1];
            for (i, &v) in z0.iter().enumerate() {
                out[i] = v;
            }
            for (i, &v) in z1.iter().enumerate() {
                if !fld.is_zero(v) {
                    let pos = i + mid;
                    if fld.is_zero(out[pos]) {
                        out[pos] = v;
                    } else {
                        ops.adds += 1;
                        out[pos] = fld.add(out[pos], v);
                    }
                }
            }
            for (i, &v) in z2.iter().enumerate() {
                if !fld.is_zero(v) {
                    let pos = i + 2 * mid;
                    if fld.is_zero(out[pos]) {
                        out[pos] = v;
                    } else {
                        ops.adds += 1;
                        out[pos] = fld.add(out[pos], v);
                    }
                }
            }
            up_trim(&mut out, fld);
            out
        }

        pub fn up_divrem_schoolbook<F: ConeField>(
            a: &[F::Elem],
            b: &[F::Elem],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> (Vec<F::Elem>, Vec<F::Elem>) {
            let mut rem = a.to_vec();
            up_trim(&mut rem, fld);
            let mut den = b.to_vec();
            up_trim(&mut den, fld);
            assert!(!den.is_empty(), "up_divrem_schoolbook by zero");
            if rem.len() < den.len() {
                return (Vec::new(), rem);
            }
            let deg_d = den.len() - 1;
            let lc_d = den[deg_d];
            let inv_lc = if fld.is_one(lc_d) {
                fld.one()
            } else {
                ops.invs += 1;
                fld.inv(lc_d)
            };
            let inv_is_one = fld.is_one(inv_lc);
            let mut quot = vec![fld.zero(); rem.len() - den.len() + 1];
            while rem.len() >= den.len() {
                let shift = rem.len() - den.len();
                let lc_r = *rem.last().unwrap();
                let q = if inv_is_one {
                    lc_r
                } else {
                    ops.muls += 1;
                    fld.mul(lc_r, inv_lc)
                };
                quot[shift] = q;
                rem.pop();
                if !fld.is_zero(q) {
                    let q_one = fld.is_one(q);
                    for i in 0..deg_d {
                        let di = den[i];
                        if !fld.is_zero(di) {
                            let prod = if q_one {
                                di
                            } else if fld.is_one(di) {
                                q
                            } else {
                                ops.muls += 1;
                                fld.mul(q, di)
                            };
                            if fld.is_zero(rem[shift + i]) {
                                rem[shift + i] = fld.neg(prod);
                            } else {
                                ops.adds += 1;
                                rem[shift + i] = fld.sub(rem[shift + i], prod);
                            }
                        }
                    }
                }
                up_trim(&mut rem, fld);
            }
            up_trim(&mut quot, fld);
            (quot, rem)
        }

        pub fn up_make_monic<F: ConeField>(a: &mut Vec<F::Elem>, fld: &F, ops: &mut FieldOpCounts) {
            up_trim(a, fld);
            if let Some(&lc) = a.last() {
                if !fld.is_one(lc) {
                    ops.invs += 1;
                    let inv = fld.inv(lc);
                    let n = a.len();
                    for c in &mut a[..(n - 1)] {
                        if !fld.is_zero(*c) {
                            ops.muls += 1;
                            *c = fld.mul(*c, inv);
                        }
                    }
                    a[n - 1] = fld.one();
                }
            }
        }

        pub fn up_gcd_schoolbook<F: ConeField>(
            a: &[F::Elem],
            b: &[F::Elem],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            let mut u = a.to_vec();
            let mut v = b.to_vec();
            up_trim(&mut u, fld);
            up_trim(&mut v, fld);
            while !v.is_empty() {
                let r = up_divrem_schoolbook(&u, &v, fld, ops).1;
                u = v;
                v = r;
            }
            up_make_monic(&mut u, fld, ops);
            u
        }

        pub fn up_eval<F: ConeField>(
            a: &[F::Elem],
            x: F::Elem,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> F::Elem {
            let mut acc = fld.zero();
            let mut started = false;
            for &c in a.iter().rev() {
                if started {
                    ops.muls += 1;
                    acc = fld.mul(acc, x);
                    if !fld.is_zero(c) {
                        ops.adds += 1;
                        acc = fld.add(acc, c);
                    }
                } else if !fld.is_zero(c) {
                    acc = c;
                    started = true;
                }
            }
            acc
        }

        pub fn up_deriv<F: ConeField>(
            a: &[F::Elem],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            if a.len() <= 1 {
                return Vec::new();
            }
            let mut out = Vec::with_capacity(a.len() - 1);
            for (i, &c) in a.iter().enumerate().skip(1) {
                if fld.is_zero(c) {
                    out.push(fld.zero());
                } else if i == 1 {
                    out.push(c);
                } else {
                    ops.muls += 1;
                    out.push(fld.mul(c, fld.from_u64(i as u64)));
                }
            }
            up_trim(&mut out, fld);
            out
        }

        // ── 62-Bit Montgomery NTT Primes & Multi-Prime Garner CRT Plan ──

        #[derive(Clone, Debug)]
        pub struct MontPrime62 {
            pub p: u64,
            pub p_neg_inv: u64,
            pub r2_mod_p: u64,
            pub mont_one: u64,
            pub prim_root: u64,
            /// `fwd_twiddles[s]` (`s = 0..MAX_NTT_LOG2`, `half = 1 << s`) holds `[1, w, w^2, ..., w^{half-1}]` in Montgomery form.
            pub fwd_twiddles: Vec<Vec<u64>>,
            /// `inv_twiddles[s]` (`s = 0..MAX_NTT_LOG2`, `half = 1 << s`) holds `[1, w^{-1}, ..., w^{-(half-1)}]` in Montgomery form.
            pub inv_twiddles: Vec<Vec<u64>>,
            /// `inv_n_normal[k]` (`k = 0..=MAX_NTT_LOG2`) holds `(2^k)^{-1} mod P` in NORMAL form
            /// (so `mont_mul(x_mont, inv_n_normal[k])` divides by `2^k` AND exits Montgomery form in 1 mul!).
            pub inv_n_normal: Vec<u64>,
        }

        impl MontPrime62 {
            pub fn new(p: u64) -> Self {
                assert!(
                    p > (1u64 << 61) && p < (1u64 << 62),
                    "MontPrime62 requires 2^61 < p < 2^62"
                );
                assert!(is_prime_u64(p));
                assert_eq!((p - 1) & ((1u64 << MAX_NTT_LOG2) - 1), 0);

                let mut inv = 1u64;
                for _ in 0..6 {
                    inv = inv.wrapping_mul(2u64.wrapping_sub(p.wrapping_mul(inv)));
                }
                let p_neg_inv = inv.wrapping_neg();
                assert_eq!(p.wrapping_mul(p_neg_inv), u64::MAX);

                let r_mod_p = ((1u128 << 64) % (p as u128)) as u64;
                let r2_mod_p = mulm(r_mod_p, r_mod_p, p);
                let mont_one = r_mod_p;

                let factors = distinct_prime_factors(p - 1);
                let mut prim_root = 2u64;
                while factors
                    .iter()
                    .any(|&q| powm(prim_root, (p - 1) / q, p) == 1)
                {
                    prim_root += 1;
                }

                let mut mp = Self {
                    p,
                    p_neg_inv,
                    r2_mod_p,
                    mont_one,
                    prim_root,
                    fwd_twiddles: Vec::with_capacity(MAX_NTT_LOG2),
                    inv_twiddles: Vec::with_capacity(MAX_NTT_LOG2),
                    inv_n_normal: Vec::with_capacity(MAX_NTT_LOG2 + 1),
                };

                for k in 0..=MAX_NTT_LOG2 {
                    mp.inv_n_normal.push(invm(1u64 << k, p));
                }
                for s in 0..MAX_NTT_LOG2 {
                    let half = 1usize << s;
                    let len = half << 1;
                    let w = powm(prim_root, (p - 1) / (len as u64), p);
                    let w_inv = invm(w, p);
                    let w_mont = mp.to_mont(w);
                    let w_inv_mont = mp.to_mont(w_inv);

                    let mut fwd = Vec::with_capacity(half);
                    let mut inv_t = Vec::with_capacity(half);
                    let mut cur_f = mont_one;
                    let mut cur_i = mont_one;
                    for _ in 0..half {
                        fwd.push(cur_f);
                        inv_t.push(cur_i);
                        cur_f = mp.mont_mul(cur_f, w_mont);
                        cur_i = mp.mont_mul(cur_i, w_inv_mont);
                    }
                    mp.fwd_twiddles.push(fwd);
                    mp.inv_twiddles.push(inv_t);
                }
                mp
            }

            #[inline(always)]
            pub fn add(&self, a: u64, b: u64) -> u64 {
                let s = a + b;
                if s >= self.p {
                    s - self.p
                } else {
                    s
                }
            }

            #[inline(always)]
            pub fn sub(&self, a: u64, b: u64) -> u64 {
                if a >= b {
                    a - b
                } else {
                    a + self.p - b
                }
            }

            #[inline(always)]
            pub fn mont_mul(&self, a: u64, b: u64) -> u64 {
                let t = (a as u128) * (b as u128);
                let m = (t as u64).wrapping_mul(self.p_neg_inv);
                let u = ((t + (m as u128) * (self.p as u128)) >> 64) as u64;
                if u >= self.p {
                    u - self.p
                } else {
                    u
                }
            }

            #[inline(always)]
            pub fn to_mont(&self, x: u64) -> u64 {
                self.mont_mul(x % self.p, self.r2_mod_p)
            }

            /// In-place DIF Forward NTT on Montgomery-form buffer of power-of-2 length `n = 2^k` (`0` bit-reversal).
            pub fn ntt_dif(&self, buf: &mut [u64], ops: &mut FieldOpCounts) {
                let n = buf.len();
                debug_assert!(n.is_power_of_two());
                if n <= 1 {
                    return;
                }
                let k = n.trailing_zeros() as usize;
                assert!(k <= MAX_NTT_LOG2);
                let mut b_adds = 0u64;
                let mut b_muls = 0u64;

                for s in (0..k).rev() {
                    let half = 1usize << s;
                    let step = half << 1;
                    let tw = &self.fwd_twiddles[s];
                    for base in (0..n).step_by(step) {
                        // j = 0: twiddle is 1 (0 muls!)
                        let u0 = buf[base];
                        let v0 = buf[base + half];
                        buf[base] = self.add(u0, v0);
                        buf[base + half] = self.sub(u0, v0);
                        b_adds += 2;

                        for j in 1..half {
                            let u = buf[base + j];
                            let v = buf[base + j + half];
                            buf[base + j] = self.add(u, v);
                            let diff = self.sub(u, v);
                            buf[base + j + half] = self.mont_mul(diff, tw[j]);
                            b_adds += 2;
                            b_muls += 1;
                        }
                    }
                }
                ops.record_ntt_butterflies(b_adds, b_muls);
            }

            /// In-place DIT Inverse NTT on DIF-bit-reversed Montgomery buffer, returning NATURAL-ORDER NORMAL residues in `[0, P)`!
            pub fn intt_dit_to_normal(&self, buf: &mut [u64], ops: &mut FieldOpCounts) {
                let n = buf.len();
                debug_assert!(n.is_power_of_two());
                if n == 0 {
                    return;
                }
                if n == 1 {
                    buf[0] = self.mont_mul(buf[0], 1);
                    ops.record_ntt_butterflies(0, 1);
                    return;
                }
                let k = n.trailing_zeros() as usize;
                assert!(k <= MAX_NTT_LOG2);
                let mut b_adds = 0u64;
                let mut b_muls = 0u64;

                for s in 0..k {
                    let half = 1usize << s;
                    let step = half << 1;
                    let tw = &self.inv_twiddles[s];
                    for base in (0..n).step_by(step) {
                        let u0 = buf[base];
                        let v0 = buf[base + half];
                        buf[base] = self.add(u0, v0);
                        buf[base + half] = self.sub(u0, v0);
                        b_adds += 2;

                        for j in 1..half {
                            let u = buf[base + j];
                            let v = self.mont_mul(buf[base + j + half], tw[j]);
                            buf[base + j] = self.add(u, v);
                            buf[base + j + half] = self.sub(u, v);
                            b_adds += 2;
                            b_muls += 1;
                        }
                    }
                }
                let inv_n_norm = self.inv_n_normal[k];
                for slot in buf.iter_mut() {
                    *slot = self.mont_mul(*slot, inv_n_norm);
                }
                b_muls += n as u64;
                ops.record_ntt_butterflies(b_adds, b_muls);
            }
        }

        /// Deterministically generate `count` distinct 62-bit primes `P_i = c_i * 2^24 + 1 in (2^61, 2^62)`.
        pub fn generate_62bit_ntt_primes(count: usize) -> Vec<MontPrime62> {
            let step = 1u64 << 24;
            let mut c = (((1u64 << 62) - 1) >> 24) - 1;
            let mut out = Vec::with_capacity(count);
            while out.len() < count {
                let cand = c * step + 1;
                assert!(cand > (1u64 << 61));
                if is_prime_u64(cand) {
                    out.push(MontPrime62::new(cand));
                }
                c -= 1;
            }
            out
        }

        #[derive(Clone, Debug)]
        pub struct CachedNttTransform {
            pub ntt_len: usize,
            pub freq_bins: Vec<Vec<u64>>,
        }

        #[derive(Clone, Debug)]
        pub struct MultiPrimeNttPlan {
            pub primes: Vec<MontPrime62>,
            /// For `K = 2`: `P_0^{-1} mod P_1` in normal form (used via `primes[1].to_mont` -> `mont_mul`).
            pub inv_p0_mod_p1_mont: u64,
            /// For `K >= 2`: `p_mod[i][j] = P_j % P_i` (`j < i`).
            pub p_mod: Vec<Vec<u64>>,
            /// `inv_prod_mod[i] = (\prod_{j=0}^{i-1} P_j mod P_i)^{-1} mod P_i`.
            pub inv_prod_mod: Vec<u64>,
        }

        impl MultiPrimeNttPlan {
            pub fn new(k_primes: usize) -> Self {
                assert!((2..=9).contains(&k_primes));
                let primes = generate_62bit_ntt_primes(k_primes);
                let mut p_mod = vec![Vec::new(); k_primes];
                let mut inv_prod_mod = vec![0u64; k_primes];
                for i in 1..k_primes {
                    let pi = primes[i].p;
                    let mut prod = 1u64;
                    for j in 0..i {
                        let pm = primes[j].p % pi;
                        p_mod[i].push(pm);
                        prod = mulm(prod, pm, pi);
                    }
                    inv_prod_mod[i] = invm(prod, pi);
                }
                let inv_p0_p1 = inv_prod_mod[1];
                let inv_p0_mod_p1_mont = primes[1].to_mont(inv_p0_p1);
                Self {
                    primes,
                    inv_p0_mod_p1_mont,
                    p_mod,
                    inv_prod_mod,
                }
            }

            #[inline]
            fn elem_mod_ntt_prime<F: ConeField>(
                a: F::Elem,
                mp: &MontPrime62,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> u64 {
                if fld.is_zero(a) {
                    return 0;
                }
                if fld.as_u64_barrett().is_some() {
                    ops.record_ntt_butterflies(0, 1);
                    mp.to_mont(fld.to_u64_fast(a))
                } else {
                    let limbs = fld.to_limbs_u256(a);
                    let p128 = mp.p as u128;
                    let mut rem = 0u128;
                    for i in (0..4).rev() {
                        rem = ((rem << 64) | (limbs[i] as u128)) % p128;
                    }
                    ops.record_ntt_butterflies(0, 2);
                    mp.to_mont(rem as u64)
                }
            }

            pub fn forward_transform<F: ConeField>(
                &self,
                poly: &[F::Elem],
                ntt_len: usize,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> CachedNttTransform {
                assert!(ntt_len.is_power_of_two() && poly.len() <= ntt_len);
                let mut freq_bins = Vec::with_capacity(self.primes.len());
                for mp in &self.primes {
                    let mut buf = vec![0u64; ntt_len];
                    for (idx, &c) in poly.iter().enumerate() {
                        buf[idx] = Self::elem_mod_ntt_prime(c, mp, fld, ops);
                    }
                    mp.ntt_dif(&mut buf, ops);
                    freq_bins.push(buf);
                }
                CachedNttTransform { ntt_len, freq_bins }
            }

            pub fn inverse_and_crt<F: ConeField>(
                &self,
                mut freq_bins: Vec<Vec<u64>>,
                out_len: usize,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> Vec<F::Elem> {
                for (mp, buf) in self.primes.iter().zip(freq_bins.iter_mut()) {
                    mp.intt_dit_to_normal(buf, ops);
                }

                let k_primes = self.primes.len();
                let mut out = Vec::with_capacity(out_len);

                if k_primes == 2 {
                    if let Some(barrett) = fld.as_u64_barrett() {
                        let p0 = self.primes[0].p as u128;
                        let mp1 = &self.primes[1];
                        let p1 = mp1.p;
                        for idx in 0..out_len {
                            let r0 = freq_bins[0][idx];
                            let r1 = freq_bins[1][idx];
                            let r0_m1 = if r0 >= p1 { r0 - p1 } else { r0 };
                            let diff = if r1 >= r0_m1 {
                                r1 - r0_m1
                            } else {
                                r1 + p1 - r0_m1
                            };
                            // `mont_mul(diff, to_mont(P_0^{-1} mod P_1))` computes `(diff * P_0^{-1}) mod P_1`!
                            let v1 = mp1.mont_mul(diff, self.inv_p0_mod_p1_mont);
                            let exact = (r0 as u128) + (v1 as u128) * p0;
                            let val = barrett.reduce_u128(exact);
                            out.push(fld.from_u64(val));
                        }
                        ops.record_crt(2 * (out_len as u64), 2 * (out_len as u64));
                        up_trim(&mut out, fld);
                        return out;
                    }
                }

                // General `K`-prime Garner mixed-radix CRT (`K = 9` for 256-bit NIST P-256)
                let mut v = vec![0u64; k_primes];
                let mut limbs = vec![0u64; k_primes];
                for idx in 0..out_len {
                    v[0] = freq_bins[0][idx];
                    let mut c_adds = 0u64;
                    let mut c_muls = 0u64;
                    for i in 1..k_primes {
                        let pi = self.primes[i].p;
                        let ri = freq_bins[i][idx];
                        let mut acc = v[i - 1] % pi;
                        for j in (0..(i - 1)).rev() {
                            acc = (mulm(acc, self.p_mod[i][j], pi) + (v[j] % pi)) % pi;
                            c_muls += 1;
                            c_adds += 1;
                        }
                        let diff = if ri >= acc { ri - acc } else { ri + pi - acc };
                        v[i] = mulm(diff, self.inv_prod_mod[i], pi);
                        c_muls += 1;
                        c_adds += 1;
                    }

                    limbs.fill(0);
                    limbs[0] = v[k_primes - 1];
                    let mut active = 1usize;
                    for j in (0..(k_primes - 1)).rev() {
                        let pj = self.primes[j].p as u128;
                        let mut carry = v[j] as u128;
                        for limb in limbs.iter_mut().take(active) {
                            let cur = (*limb as u128) * pj + carry;
                            *limb = cur as u64;
                            carry = cur >> 64;
                            c_muls += 1;
                            c_adds += 1;
                        }
                        if carry > 0 {
                            limbs[active] = carry as u64;
                            active += 1;
                        }
                    }
                    ops.record_crt(c_adds, c_muls);
                    if active > 8 && limbs[8] != 0 {
                        // Charge the `Fp256::mul` inside `reduce_big_limbs` when 9th limb is non-zero
                        ops.muls += 1;
                        ops.adds += 1;
                    }
                    out.push(fld.reduce_big_limbs(&limbs[..active]));
                }
                up_trim(&mut out, fld);
                out
            }

            pub fn mul_polys<F: ConeField>(
                &self,
                a: &[F::Elem],
                b: &[F::Elem],
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> Vec<F::Elem> {
                if a.is_empty() || b.is_empty() {
                    return Vec::new();
                }
                let out_len = a.len() + b.len() - 1;
                if out_len < NTT_MIN_OUT_LEN || a.len().min(b.len()) < NTT_MIN_SIDE_LEN {
                    return up_mul_karatsuba(a, b, fld, ops);
                }
                let ntt_len = out_len.next_power_of_two();
                let mut fa = self.forward_transform(a, ntt_len, fld, ops);
                if std::ptr::eq(a, b) {
                    for (mp, ba) in self.primes.iter().zip(fa.freq_bins.iter_mut()) {
                        for x in ba.iter_mut() {
                            *x = mp.mont_mul(*x, *x);
                        }
                        ops.record_ntt_pointwise(0, ntt_len as u64);
                    }
                    return self.inverse_and_crt(fa.freq_bins, out_len, fld, ops);
                }
                let fb = self.forward_transform(b, ntt_len, fld, ops);
                for ((mp, ba), bb) in self
                    .primes
                    .iter()
                    .zip(fa.freq_bins.iter_mut())
                    .zip(fb.freq_bins.iter())
                {
                    for (x, &y) in ba.iter_mut().zip(bb.iter()) {
                        *x = mp.mont_mul(*x, y);
                    }
                    ops.record_ntt_pointwise(0, ntt_len as u64);
                }
                self.inverse_and_crt(fa.freq_bins, out_len, fld, ops)
            }

            pub fn mul_with_cached<F: ConeField>(
                &self,
                a: &[F::Elem],
                cached_b: &CachedNttTransform,
                out_len: usize,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> Vec<F::Elem> {
                if a.is_empty() {
                    return Vec::new();
                }
                let ntt_len = cached_b.ntt_len;
                assert!(a.len() <= ntt_len && out_len <= ntt_len);
                let mut fa = self.forward_transform(a, ntt_len, fld, ops);
                for ((mp, ba), bb) in self
                    .primes
                    .iter()
                    .zip(fa.freq_bins.iter_mut())
                    .zip(cached_b.freq_bins.iter())
                {
                    for (x, &y) in ba.iter_mut().zip(bb.iter()) {
                        *x = mp.mont_mul(*x, y);
                    }
                    ops.record_ntt_pointwise(0, ntt_len as u64);
                }
                self.inverse_and_crt(fa.freq_bins, out_len, fld, ops)
            }

            /// Compute `a * b_cached + c * d_cached` using only 2 forward NTTs and 1 inverse NTT + CRT!
            pub fn linear_comb2_with_cached<F: ConeField>(
                &self,
                a: &[F::Elem],
                b_cached: &CachedNttTransform,
                c: &[F::Elem],
                d_cached: &CachedNttTransform,
                out_len: usize,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> Vec<F::Elem> {
                let ntt_len = b_cached.ntt_len;
                assert_eq!(ntt_len, d_cached.ntt_len);
                assert!(a.len() <= ntt_len && c.len() <= ntt_len && out_len <= ntt_len);
                let mut fa = self.forward_transform(a, ntt_len, fld, ops);
                let fc = self.forward_transform(c, ntt_len, fld, ops);
                for idx_p in 0..self.primes.len() {
                    let mp = &self.primes[idx_p];
                    let ba = &mut fa.freq_bins[idx_p];
                    let bb = &b_cached.freq_bins[idx_p];
                    let bc = &fc.freq_bins[idx_p];
                    let bd = &d_cached.freq_bins[idx_p];
                    for j in 0..ntt_len {
                        let p1 = mp.mont_mul(ba[j], bb[j]);
                        let p2 = mp.mont_mul(bc[j], bd[j]);
                        ba[j] = mp.add(p1, p2);
                    }
                    ops.record_ntt_pointwise(ntt_len as u64, 2 * (ntt_len as u64));
                }
                self.inverse_and_crt(fa.freq_bins, out_len, fld, ops)
            }
        }

        /// Unified polynomial multiplication dispatcher across `Schoolbook`, `Karatsuba`, and `MultiPrimeNtt`.
        pub fn up_mul_mode<F: ConeField>(
            a: &[F::Elem],
            b: &[F::Elem],
            mode: PolyMulMode,
            ntt: Option<&MultiPrimeNttPlan>,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            match mode {
                PolyMulMode::Schoolbook => up_mul_schoolbook(a, b, fld, ops),
                PolyMulMode::Karatsuba => up_mul_karatsuba(a, b, fld, ops),
                PolyMulMode::MultiPrimeNtt => ntt
                    .expect("MultiPrimeNttPlan required for PolyMulMode::MultiPrimeNtt")
                    .mul_polys(a, b, fld, ops),
            }
        }

        // ── Newton-Iteration Power-Series Reciprocal & Precomputed Modulus Division ──

        /// Compute `H(Z) = f(Z)^{-1} mod Z^prec` for `f(0) == 1` via quadratic Newton doubling
        /// `H_{2k} = (2 * H_k - (f mod Z^{2k}) * H_k^2) mod Z^{2k}`.
        pub fn newton_reciprocal_unit_const<F: ConeField>(
            f: &[F::Elem],
            prec: usize,
            mode: PolyMulMode,
            ntt: Option<&MultiPrimeNttPlan>,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            assert!(prec >= 1);
            assert!(
                !f.is_empty() && fld.is_one(f[0]),
                "newton_reciprocal requires f(0) == 1"
            );
            let mut h = vec![fld.one()];
            let mut k = 1usize;
            let two = fld.from_u64(2);

            while k < prec {
                let next_k = (k * 2).min(prec);
                let f_pref_len = f.len().min(next_k);
                let f_pref = &f[..f_pref_len];
                let h_sq = up_mul_mode(&h, &h, mode, ntt, fld, ops);
                let h_sq_trunc = &h_sq[..h_sq.len().min(next_k)];
                let fh2 = up_mul_mode(f_pref, h_sq_trunc, mode, ntt, fld, ops);

                let mut next_h = vec![fld.zero(); next_k];
                for (i, &hv) in h.iter().enumerate() {
                    if !fld.is_zero(hv) {
                        ops.muls += 1;
                        next_h[i] = fld.mul(two, hv);
                    }
                }
                for (i, &v) in fh2.iter().take(next_k).enumerate() {
                    if !fld.is_zero(v) {
                        if fld.is_zero(next_h[i]) {
                            next_h[i] = fld.neg(v);
                        } else {
                            ops.adds += 1;
                            next_h[i] = fld.sub(next_h[i], v);
                        }
                    }
                }
                h = next_h;
                k = next_k;
            }
            h.truncate(prec);
            up_trim(&mut h, fld);
            h
        }

        #[derive(Clone, Debug)]
        pub struct PrecomputedModulus<E: Copy + PartialEq> {
            pub modulus: Vec<E>,
            pub deg: usize,
            pub rev_m: Vec<E>,
            pub recip_prec: usize,
            pub recip_h: Vec<E>,
            pub cached_ntt_m: Option<CachedNttTransform>,
            pub cached_ntt_h: Option<CachedNttTransform>,
        }

        impl<E: Copy + PartialEq> PrecomputedModulus<E> {
            pub fn build<F: ConeField<Elem = E>>(
                modulus_in: Vec<E>,
                mode: PolyMulMode,
                ntt: Option<&MultiPrimeNttPlan>,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> Self {
                let mut modulus = modulus_in;
                up_trim(&mut modulus, fld);
                assert!(modulus.len() >= 2 && fld.is_one(*modulus.last().unwrap()));
                let deg = modulus.len() - 1;
                let mut rev_m: Vec<E> = modulus.iter().rev().copied().collect();
                up_trim(&mut rev_m, fld);

                let recip_prec = deg + 6;
                let recip_h = newton_reciprocal_unit_const(&rev_m, recip_prec, mode, ntt, fld, ops);

                let (cached_ntt_m, cached_ntt_h) =
                    if mode == PolyMulMode::MultiPrimeNtt && deg >= 24 {
                        let plan = ntt.expect("NTT plan required");
                        let ntt_len = (2 * recip_prec).next_power_of_two();
                        let cm = plan.forward_transform(&modulus, ntt_len, fld, ops);
                        let ch = plan.forward_transform(&recip_h, ntt_len, fld, ops);
                        (Some(cm), Some(ch))
                    } else {
                        (None, None)
                    };

                Self {
                    modulus,
                    deg,
                    rev_m,
                    recip_prec,
                    recip_h,
                    cached_ntt_m,
                    cached_ntt_h,
                }
            }

            pub fn divrem<F: ConeField<Elem = E>>(
                &self,
                f_in: &[E],
                mode: PolyMulMode,
                ntt: Option<&MultiPrimeNttPlan>,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> (Vec<E>, Vec<E>) {
                let mut f = f_in.to_vec();
                up_trim(&mut f, fld);
                if f.len() <= self.deg {
                    return (Vec::new(), f);
                }
                if mode == PolyMulMode::Schoolbook || self.deg <= 8 {
                    return up_divrem_schoolbook(&f, &self.modulus, fld, ops);
                }

                let n_f = f.len() - 1;
                let l = n_f - self.deg + 1;
                let mut f_rev: Vec<E> = f[(f.len() - l)..].iter().rev().copied().collect();
                up_trim(&mut f_rev, fld);

                let mut q_rev = if l <= self.recip_prec {
                    if let (PolyMulMode::MultiPrimeNtt, Some(plan), Some(ch)) =
                        (mode, ntt, &self.cached_ntt_h)
                    {
                        if l >= NTT_MIN_SIDE_LEN {
                            plan.mul_with_cached(&f_rev, ch, l, fld, ops)
                        } else {
                            let h_slice = &self.recip_h[..self.recip_h.len().min(l)];
                            up_mul_karatsuba(&f_rev, h_slice, fld, ops)
                        }
                    } else {
                        let h_slice = &self.recip_h[..self.recip_h.len().min(l)];
                        up_mul_mode(&f_rev, h_slice, mode, ntt, fld, ops)
                    }
                } else {
                    let h_ext = newton_reciprocal_unit_const(&self.rev_m, l, mode, ntt, fld, ops);
                    up_mul_mode(&f_rev, &h_ext, mode, ntt, fld, ops)
                };
                if q_rev.len() > l {
                    q_rev.truncate(l);
                }
                q_rev.resize(l, fld.zero());
                let mut quot: Vec<E> = q_rev.into_iter().rev().collect();
                up_trim(&mut quot, fld);

                // Remainder `R = F - Q * M` has `deg R < deg`, so we only need indices `0..self.deg`!
                let qm = if l <= self.recip_prec {
                    if let (PolyMulMode::MultiPrimeNtt, Some(plan), Some(cm)) =
                        (mode, ntt, &self.cached_ntt_m)
                    {
                        if quot.len() >= NTT_MIN_SIDE_LEN {
                            plan.mul_with_cached(&quot, cm, self.deg, fld, ops)
                        } else {
                            up_mul_karatsuba(&quot, &self.modulus, fld, ops)
                        }
                    } else {
                        up_mul_mode(&quot, &self.modulus, mode, ntt, fld, ops)
                    }
                } else {
                    up_mul_mode(&quot, &self.modulus, mode, ntt, fld, ops)
                };

                let mut rem = vec![fld.zero(); self.deg];
                for i in 0..self.deg {
                    let fi = f[i];
                    let qmi = qm.get(i).copied().unwrap_or_else(|| fld.zero());
                    if fld.is_zero(qmi) {
                        rem[i] = fi;
                    } else if fld.is_zero(fi) {
                        rem[i] = fld.neg(qmi);
                    } else {
                        ops.adds += 1;
                        rem[i] = fld.sub(fi, qmi);
                    }
                }
                up_trim(&mut rem, fld);
                (quot, rem)
            }

            #[inline]
            pub fn rem<F: ConeField<Elem = E>>(
                &self,
                f_in: &[E],
                mode: PolyMulMode,
                ntt: Option<&MultiPrimeNttPlan>,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> Vec<E> {
                self.divrem(f_in, mode, ntt, fld, ops).1
            }

            #[inline]
            pub fn mod_mul<F: ConeField<Elem = E>>(
                &self,
                a: &[E],
                b: &[E],
                mode: PolyMulMode,
                ntt: Option<&MultiPrimeNttPlan>,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> Vec<E> {
                let prod = up_mul_mode(a, b, mode, ntt, fld, ops);
                self.rem(&prod, mode, ntt, fld, ops)
            }
        }

        /// General fast polynomial division `a / b` (`b` not necessarily monic) via Newton reciprocal!
        pub fn up_divrem_fast<F: ConeField>(
            a_in: &[F::Elem],
            b_in: &[F::Elem],
            mode: PolyMulMode,
            ntt: Option<&MultiPrimeNttPlan>,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> (Vec<F::Elem>, Vec<F::Elem>) {
            let mut a = a_in.to_vec();
            up_trim(&mut a, fld);
            let mut b = b_in.to_vec();
            up_trim(&mut b, fld);
            assert!(!b.is_empty(), "up_divrem_fast by zero");
            if a.len() < b.len() {
                return (Vec::new(), a);
            }
            let deg_b = b.len() - 1;
            let l = a.len() - b.len() + 1;
            if mode == PolyMulMode::Schoolbook || deg_b < 24 || l < 16 {
                return up_divrem_schoolbook(&a, &b, fld, ops);
            }

            let lc_b = b[deg_b];
            let (b_monic, inv_lc_opt) = if fld.is_one(lc_b) {
                (b, None)
            } else {
                ops.invs += 1;
                let inv = fld.inv(lc_b);
                let mut bm = up_scale(&b[..deg_b], inv, fld, ops);
                bm.resize(deg_b, fld.zero());
                bm.push(fld.one());
                (bm, Some(inv))
            };

            let mut rev_m: Vec<F::Elem> = b_monic.iter().rev().copied().collect();
            up_trim(&mut rev_m, fld);
            let h = newton_reciprocal_unit_const(&rev_m, l, mode, ntt, fld, ops);

            let mut f_rev: Vec<F::Elem> = a[(a.len() - l)..].iter().rev().copied().collect();
            up_trim(&mut f_rev, fld);
            let mut q_rev = up_mul_mode(&f_rev, &h, mode, ntt, fld, ops);
            if q_rev.len() > l {
                q_rev.truncate(l);
            }
            q_rev.resize(l, fld.zero());
            let mut quot_monic: Vec<F::Elem> = q_rev.into_iter().rev().collect();
            up_trim(&mut quot_monic, fld);

            let qm = up_mul_mode(&quot_monic, &b_monic, mode, ntt, fld, ops);
            let mut rem = vec![fld.zero(); deg_b];
            for i in 0..deg_b {
                let ai = a[i];
                let qmi = qm.get(i).copied().unwrap_or_else(|| fld.zero());
                if fld.is_zero(qmi) {
                    rem[i] = ai;
                } else if fld.is_zero(ai) {
                    rem[i] = fld.neg(qmi);
                } else {
                    ops.adds += 1;
                    rem[i] = fld.sub(ai, qmi);
                }
            }
            up_trim(&mut rem, fld);

            let quot = match inv_lc_opt {
                Some(inv) => up_scale(&quot_monic, inv, fld, ops),
                None => quot_monic,
            };
            (quot, rem)
        }

        // ── Divide-and-Conquer Subproduct Trees, Fast Multipoint Eval & Fast Lagrange Interpolation ──

        #[derive(Clone, Debug)]
        struct PolyTreeNode<E: Copy + PartialEq> {
            lo: usize,
            hi: usize,
            pmod: PrecomputedModulus<E>,
            left: Option<usize>,
            right: Option<usize>,
            /// Pre-cached forward NTT of `pmod.modulus` at parent's linear-combination length (`2 * parent_deg`).
            interp_ntt: Option<CachedNttTransform>,
        }

        /// Binary subproduct tree over arbitrary monic leaf polynomials `[F_0(X), ..., F_{n-1}(X)]`.
        #[derive(Clone, Debug)]
        pub struct PolySubproductTree<E: Copy + PartialEq> {
            nodes: Vec<PolyTreeNode<E>>,
            pub root: usize,
            pub num_leaves: usize,
        }

        impl<E: Copy + PartialEq> PolySubproductTree<E> {
            pub fn build<F: ConeField<Elem = E>>(
                leaves: &[Vec<E>],
                for_interpolation: bool,
                mode: PolyMulMode,
                ntt: Option<&MultiPrimeNttPlan>,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> Self {
                assert!(!leaves.is_empty());
                let mut nodes = Vec::with_capacity(2 * leaves.len());

                #[allow(clippy::too_many_arguments)]
                fn build_rec<F: ConeField>(
                    leaves: &[Vec<F::Elem>],
                    lo: usize,
                    hi: usize,
                    for_interp: bool,
                    mode: PolyMulMode,
                    ntt: Option<&MultiPrimeNttPlan>,
                    fld: &F,
                    ops: &mut FieldOpCounts,
                    nodes: &mut Vec<PolyTreeNode<F::Elem>>,
                ) -> usize {
                    if lo + 1 == hi {
                        let pmod =
                            PrecomputedModulus::build(leaves[lo].clone(), mode, ntt, fld, ops);
                        let idx = nodes.len();
                        nodes.push(PolyTreeNode {
                            lo,
                            hi,
                            pmod,
                            left: None,
                            right: None,
                            interp_ntt: None,
                        });
                        return idx;
                    }
                    let mid = (lo + hi) / 2;
                    let l_idx = build_rec(leaves, lo, mid, for_interp, mode, ntt, fld, ops, nodes);
                    let r_idx = build_rec(leaves, mid, hi, for_interp, mode, ntt, fld, ops, nodes);
                    let prod = up_mul_mode(
                        &nodes[l_idx].pmod.modulus,
                        &nodes[r_idx].pmod.modulus,
                        mode,
                        ntt,
                        fld,
                        ops,
                    );
                    let pmod = PrecomputedModulus::build(prod, mode, ntt, fld, ops);

                    if for_interp
                        && mode == PolyMulMode::MultiPrimeNtt
                        && pmod.deg >= NTT_MIN_OUT_LEN
                    {
                        let plan = ntt.expect("NTT plan");
                        let comb_ntt_len = pmod.deg.next_power_of_two();
                        let lc = plan.forward_transform(
                            &nodes[l_idx].pmod.modulus,
                            comb_ntt_len,
                            fld,
                            ops,
                        );
                        let rc = plan.forward_transform(
                            &nodes[r_idx].pmod.modulus,
                            comb_ntt_len,
                            fld,
                            ops,
                        );
                        nodes[l_idx].interp_ntt = Some(lc);
                        nodes[r_idx].interp_ntt = Some(rc);
                    }

                    let idx = nodes.len();
                    nodes.push(PolyTreeNode {
                        lo,
                        hi,
                        pmod,
                        left: Some(l_idx),
                        right: Some(r_idx),
                        interp_ntt: None,
                    });
                    idx
                }

                let root = build_rec(
                    leaves,
                    0,
                    leaves.len(),
                    for_interpolation,
                    mode,
                    ntt,
                    fld,
                    ops,
                    &mut nodes,
                );
                Self {
                    nodes,
                    root,
                    num_leaves: leaves.len(),
                }
            }

            #[inline]
            pub fn root_modulus(&self) -> &PrecomputedModulus<E> {
                &self.nodes[self.root].pmod
            }

            /// Reduce `f(X)` modulo every leaf polynomial `F_i(X)` top-down in `O(M(D) log D)`.
            pub fn remainders_at_leaves<F: ConeField<Elem = E>>(
                &self,
                f: &[E],
                mode: PolyMulMode,
                ntt: Option<&MultiPrimeNttPlan>,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> Vec<Vec<E>> {
                let mut out = vec![Vec::new(); self.num_leaves];

                #[allow(clippy::too_many_arguments)]
                fn down_rec<F: ConeField>(
                    nodes: &[PolyTreeNode<F::Elem>],
                    u: usize,
                    cur: &[F::Elem],
                    mode: PolyMulMode,
                    ntt: Option<&MultiPrimeNttPlan>,
                    fld: &F,
                    ops: &mut FieldOpCounts,
                    out: &mut [Vec<F::Elem>],
                ) {
                    let node = &nodes[u];
                    let rem = if cur.len() > node.pmod.deg {
                        node.pmod.rem(cur, mode, ntt, fld, ops)
                    } else {
                        cur.to_vec()
                    };
                    if node.lo + 1 == node.hi {
                        out[node.lo] = rem;
                        return;
                    }
                    if rem.is_empty() {
                        return;
                    }
                    down_rec(nodes, node.left.unwrap(), &rem, mode, ntt, fld, ops, out);
                    down_rec(nodes, node.right.unwrap(), &rem, mode, ntt, fld, ops, out);
                }

                down_rec(&self.nodes, self.root, f, mode, ntt, fld, ops, &mut out);
                out
            }
        }

        /// Divide-and-conquer subproduct tree over `D` distinct scalar points `[sigma_0, ..., sigma_{D-1}]`,
        /// with Stage-0 precomputed barycentric derivative weights `w_r = M'(sigma_r)^{-1}` for zero-inversion
        /// `O(M(D) log D)` fast Lagrange interpolation!
        #[derive(Clone, Debug)]
        pub struct SubproductTree<E: Copy + PartialEq> {
            pub tree: PolySubproductTree<E>,
            pub points: Vec<E>,
            pub barycentric_inv_deriv: Vec<E>,
        }

        impl<E: Copy + PartialEq> SubproductTree<E> {
            pub fn build<F: ConeField<Elem = E>>(
                points: Vec<E>,
                mode: PolyMulMode,
                ntt: Option<&MultiPrimeNttPlan>,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> Self {
                assert!(!points.is_empty());
                let leaves: Vec<Vec<E>> = points
                    .iter()
                    .map(|&pt| vec![fld.neg(pt), fld.one()])
                    .collect();
                let tree = PolySubproductTree::build(&leaves, true, mode, ntt, fld, ops);

                let deriv = up_deriv(&tree.root_modulus().modulus, fld, ops);
                let deriv_vals = Self::eval_on_tree(&tree, &deriv, mode, ntt, fld, ops);
                let mut barycentric_inv_deriv = vec![fld.zero(); points.len()];
                let mut pref = Vec::new();
                let mut nu = Vec::new();
                let ok = montgomery_batch_inv_counted(
                    &deriv_vals,
                    &mut barycentric_inv_deriv,
                    &mut pref,
                    &mut nu,
                    fld,
                    ops,
                );
                assert!(
                    ok,
                    "SubproductTree::build requires pairwise distinct points"
                );

                Self {
                    tree,
                    points,
                    barycentric_inv_deriv,
                }
            }

            fn eval_on_tree<F: ConeField<Elem = E>>(
                tree: &PolySubproductTree<E>,
                f: &[E],
                mode: PolyMulMode,
                ntt: Option<&MultiPrimeNttPlan>,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> Vec<E> {
                let rems = tree.remainders_at_leaves(f, mode, ntt, fld, ops);
                rems.into_iter()
                    .map(|r| r.first().copied().unwrap_or_else(|| fld.zero()))
                    .collect()
            }

            #[inline]
            pub fn root_modulus(&self) -> &PrecomputedModulus<E> {
                self.tree.root_modulus()
            }

            pub fn multipoint_eval<F: ConeField<Elem = E>>(
                &self,
                f: &[E],
                mode: PolyMulMode,
                ntt: Option<&MultiPrimeNttPlan>,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> Vec<E> {
                Self::eval_on_tree(&self.tree, f, mode, ntt, fld, ops)
            }

            /// Fast Lagrange interpolation returning unique `C(S) in F[S]_{< D}` with `C(points[i]) == ys[i]`.
            pub fn lagrange_interpolate<F: ConeField<Elem = E>>(
                &self,
                ys: &[E],
                mode: PolyMulMode,
                ntt: Option<&MultiPrimeNttPlan>,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> Vec<E> {
                assert_eq!(ys.len(), self.points.len());
                let mut weights = Vec::with_capacity(ys.len());
                for (&y, &w) in ys.iter().zip(self.barycentric_inv_deriv.iter()) {
                    if fld.is_zero(y) {
                        weights.push(fld.zero());
                    } else if fld.is_one(y) {
                        weights.push(w);
                    } else {
                        ops.muls += 1;
                        weights.push(fld.mul(y, w));
                    }
                }

                fn up_rec<F: ConeField>(
                    nodes: &[PolyTreeNode<F::Elem>],
                    u: usize,
                    weights: &[F::Elem],
                    mode: PolyMulMode,
                    ntt: Option<&MultiPrimeNttPlan>,
                    fld: &F,
                    ops: &mut FieldOpCounts,
                ) -> Vec<F::Elem> {
                    let node = &nodes[u];
                    if node.lo + 1 == node.hi {
                        let c = weights[node.lo];
                        return if fld.is_zero(c) { Vec::new() } else { vec![c] };
                    }
                    let l_idx = node.left.unwrap();
                    let r_idx = node.right.unwrap();
                    let l_poly = up_rec(nodes, l_idx, weights, mode, ntt, fld, ops);
                    let r_poly = up_rec(nodes, r_idx, weights, mode, ntt, fld, ops);
                    if l_poly.is_empty() && r_poly.is_empty() {
                        return Vec::new();
                    }
                    if l_poly.is_empty() {
                        return up_mul_mode(
                            &r_poly,
                            &nodes[l_idx].pmod.modulus,
                            mode,
                            ntt,
                            fld,
                            ops,
                        );
                    }
                    if r_poly.is_empty() {
                        return up_mul_mode(
                            &l_poly,
                            &nodes[r_idx].pmod.modulus,
                            mode,
                            ntt,
                            fld,
                            ops,
                        );
                    }

                    if let (PolyMulMode::MultiPrimeNtt, Some(plan), Some(ml_ntt), Some(mr_ntt)) = (
                        mode,
                        ntt,
                        &nodes[l_idx].interp_ntt,
                        &nodes[r_idx].interp_ntt,
                    ) {
                        return plan.linear_comb2_with_cached(
                            &l_poly,
                            mr_ntt,
                            &r_poly,
                            ml_ntt,
                            node.pmod.deg,
                            fld,
                            ops,
                        );
                    }

                    let t1 = up_mul_mode(&l_poly, &nodes[r_idx].pmod.modulus, mode, ntt, fld, ops);
                    let t2 = up_mul_mode(&r_poly, &nodes[l_idx].pmod.modulus, mode, ntt, fld, ops);
                    up_add(&t1, &t2, fld, ops)
                }

                up_rec(
                    &self.tree.nodes,
                    self.tree.root,
                    &weights,
                    mode,
                    ntt,
                    fld,
                    ops,
                )
            }
        }

        /// Multiply a list of univariate polynomials `[P_0(X), ..., P_{n-1}(X)]` via a balanced binary product tree!
        pub fn product_tree_multiply<F: ConeField>(
            polys: &[Vec<F::Elem>],
            mode: PolyMulMode,
            ntt: Option<&MultiPrimeNttPlan>,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            if polys.is_empty() {
                return vec![fld.one()];
            }
            if polys.iter().any(|p| p.is_empty()) {
                return Vec::new();
            }
            fn prod_rec<F: ConeField>(
                slice: &[Vec<F::Elem>],
                mode: PolyMulMode,
                ntt: Option<&MultiPrimeNttPlan>,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> Vec<F::Elem> {
                if slice.len() == 1 {
                    return slice[0].clone();
                }
                let mid = slice.len() / 2;
                let l = prod_rec(&slice[..mid], mode, ntt, fld, ops);
                let r = prod_rec(&slice[mid..], mode, ntt, fld, ops);
                up_mul_mode(&l, &r, mode, ntt, fld, ops)
            }
            prod_rec(polys, mode, ntt, fld, ops)
        }

        // ── Subquadratic Half-GCD (`up_hgcd`) + Fast Euclidean GCD (`up_fast_gcd`) ──

        #[derive(Clone, Debug)]
        pub struct PolyMat2x2<E: Copy + PartialEq> {
            /// Represents `[[m00, m01], [m10, m11]]` with determinant `+-1` (`sign_det in {+1, -1}`),
            /// operating as `[a', b']^T = M * [a, b]^T`.
            pub m00: Vec<E>,
            pub m01: Vec<E>,
            pub m10: Vec<E>,
            pub m11: Vec<E>,
        }

        impl<E: Copy + PartialEq> PolyMat2x2<E> {
            pub fn identity<F: ConeField<Elem = E>>(fld: &F) -> Self {
                Self {
                    m00: vec![fld.one()],
                    m01: Vec::new(),
                    m10: Vec::new(),
                    m11: vec![fld.one()],
                }
            }

            /// Multiply `self * rhs`.
            pub fn mul<F: ConeField<Elem = E>>(
                &self,
                rhs: &Self,
                mode: PolyMulMode,
                ntt: Option<&MultiPrimeNttPlan>,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> Self {
                let p00_a = up_mul_mode(&self.m00, &rhs.m00, mode, ntt, fld, ops);
                let p00_b = up_mul_mode(&self.m01, &rhs.m10, mode, ntt, fld, ops);
                let m00 = up_add(&p00_a, &p00_b, fld, ops);

                let p01_a = up_mul_mode(&self.m00, &rhs.m01, mode, ntt, fld, ops);
                let p01_b = up_mul_mode(&self.m01, &rhs.m11, mode, ntt, fld, ops);
                let m01 = up_add(&p01_a, &p01_b, fld, ops);

                let p10_a = up_mul_mode(&self.m10, &rhs.m00, mode, ntt, fld, ops);
                let p10_b = up_mul_mode(&self.m11, &rhs.m10, mode, ntt, fld, ops);
                let m10 = up_add(&p10_a, &p10_b, fld, ops);

                let p11_a = up_mul_mode(&self.m10, &rhs.m01, mode, ntt, fld, ops);
                let p11_b = up_mul_mode(&self.m11, &rhs.m11, mode, ntt, fld, ops);
                let m11 = up_add(&p11_a, &p11_b, fld, ops);

                Self { m00, m01, m10, m11 }
            }

            /// Left-multiply by quotient step `[[0, 1], [1, -q]] * self`.
            pub fn step_quotient<F: ConeField<Elem = E>>(
                &self,
                q: &[E],
                mode: PolyMulMode,
                ntt: Option<&MultiPrimeNttPlan>,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> Self {
                let q_m10 = up_mul_mode(q, &self.m10, mode, ntt, fld, ops);
                let new_m10 = up_sub(&self.m00, &q_m10, fld, ops);
                let q_m11 = up_mul_mode(q, &self.m11, mode, ntt, fld, ops);
                let new_m11 = up_sub(&self.m01, &q_m11, fld, ops);
                Self {
                    m00: self.m10.clone(),
                    m01: self.m11.clone(),
                    m10: new_m10,
                    m11: new_m11,
                }
            }

            /// Apply `self * [a, b]^T`.
            pub fn apply<F: ConeField<Elem = E>>(
                &self,
                a: &[E],
                b: &[E],
                mode: PolyMulMode,
                ntt: Option<&MultiPrimeNttPlan>,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> (Vec<E>, Vec<E>) {
                let a0 = up_mul_mode(&self.m00, a, mode, ntt, fld, ops);
                let a1 = up_mul_mode(&self.m01, b, mode, ntt, fld, ops);
                let out_a = up_add(&a0, &a1, fld, ops);

                let b0 = up_mul_mode(&self.m10, a, mode, ntt, fld, ops);
                let b1 = up_mul_mode(&self.m11, b, mode, ntt, fld, ops);
                let out_b = up_add(&b0, &b1, fld, ops);
                (out_a, out_b)
            }
        }

        #[inline]
        fn poly_deg<E>(p: &[E]) -> Option<usize> {
            if p.is_empty() {
                None
            } else {
                Some(p.len() - 1)
            }
        }

        /// Exact Half-GCD (`Modern Computer Algebra` Alg. 11.6):
        /// Given `deg(a) > deg(b)` (`a` non-empty), let `n = deg(a)` and `m = n.div_ceil(2)`.
        /// Returns unimodular `M` such that `(c, d) = M * (a, b)` satisfies `deg(c) >= m > deg(d)`
        /// (where `deg(0) = -infty < m`).
        pub fn up_hgcd<F: ConeField>(
            a: &[F::Elem],
            b: &[F::Elem],
            mode: PolyMulMode,
            ntt: Option<&MultiPrimeNttPlan>,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> PolyMat2x2<F::Elem> {
            let n = a.len() - 1;
            let m = n.div_ceil(2);
            if poly_deg(b).is_none_or(|db| db < m) {
                return PolyMat2x2::identity(fld);
            }

            if n < HGCD_CUTOFF {
                let mut r0 = a.to_vec();
                let mut r1 = b.to_vec();
                let mut mat = PolyMat2x2::identity(fld);
                while poly_deg(&r1).is_some_and(|d1| d1 >= m) {
                    let (q, r2) = up_divrem_schoolbook(&r0, &r1, fld, ops);
                    mat = mat.step_quotient(&q, PolyMulMode::Schoolbook, None, fld, ops);
                    r0 = r1;
                    r1 = r2;
                }
                return mat;
            }

            let k1 = n / 2; // m = n - k1
            let a_hi = &a[k1..];
            let b_hi = if b.len() > k1 { &b[k1..] } else { &[][..] };
            let r_mat = up_hgcd(a_hi, b_hi, mode, ntt, fld, ops);
            let (a_p, b_p) = r_mat.apply(a, b, mode, ntt, fld, ops);

            if poly_deg(&b_p).is_none_or(|db| db < m) {
                return r_mat;
            }

            let (q, c_poly) = up_divrem_fast(&a_p, &b_p, mode, ntt, fld, ops);
            let m1_mat = r_mat.step_quotient(&q, mode, ntt, fld, ops);
            if poly_deg(&c_poly).is_none_or(|dc| dc < m) {
                return m1_mat;
            }

            let ell = b_p.len() - 1;
            debug_assert!(ell > m && ell < 2 * m);
            let k2 = 2 * m - ell;
            let b_hi2 = &b_p[k2..];
            let c_hi2 = if c_poly.len() > k2 {
                &c_poly[k2..]
            } else {
                &[][..]
            };
            let s_mat = up_hgcd(b_hi2, c_hi2, mode, ntt, fld, ops);
            s_mat.mul(&m1_mat, mode, ntt, fld, ops)
        }

        /// Subquadratic `O(M(D) log D)` monic GCD over `F[X]` using `up_hgcd` + `up_divrem_fast`!
        pub fn up_fast_gcd<F: ConeField>(
            a_in: &[F::Elem],
            b_in: &[F::Elem],
            mode: PolyMulMode,
            ntt: Option<&MultiPrimeNttPlan>,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            if mode == PolyMulMode::Schoolbook {
                return up_gcd_schoolbook(a_in, b_in, fld, ops);
            }
            let mut u = a_in.to_vec();
            let mut v = b_in.to_vec();
            up_trim(&mut u, fld);
            up_trim(&mut v, fld);
            if u.len() < v.len() {
                std::mem::swap(&mut u, &mut v);
            }

            while v.len() > HGCD_CUTOFF {
                if u.len() == v.len() {
                    let (_, r) = up_divrem_fast(&u, &v, mode, ntt, fld, ops);
                    u = v;
                    v = r;
                    continue;
                }
                let n = u.len() - 1;
                let m = n.div_ceil(2);
                let dv = v.len() - 1;
                if dv < m {
                    let (_, r) = up_divrem_fast(&u, &v, mode, ntt, fld, ops);
                    u = v;
                    v = r;
                    continue;
                }
                let mat = up_hgcd(&u, &v, mode, ntt, fld, ops);
                let (mut u2, mut v2) = mat.apply(&u, &v, mode, ntt, fld, ops);
                if u2.len() < v2.len() {
                    std::mem::swap(&mut u2, &mut v2);
                }
                if v2.is_empty() {
                    u = u2;
                    v = v2;
                    break;
                }
                let (_, r) = up_divrem_fast(&u2, &v2, mode, ntt, fld, ops);
                u = v2;
                v = r;
            }

            while !v.is_empty() {
                let r = if u.len() >= 2 * HGCD_CUTOFF && v.len() >= 24 {
                    up_divrem_fast(&u, &v, mode, ntt, fld, ops).1
                } else {
                    up_divrem_schoolbook(&u, &v, fld, ops).1
                };
                u = v;
                v = r;
            }
            up_make_monic(&mut u, fld, ops);
            u
        }
    }

    pub mod multiradix_resultant {
        //! Generalized Multi-Radix Split-Tree Sylvester / Bezout Resultant Engine (`multiradix_resultant`,
        //! `std` only, `0` `unsafe`):
        //! - Supports arbitrary finite algebraic factor-base fibers `V subset F_p` defined by multi-radix
        //!   Dickson towers `D_{d_{L-1}}(... D_{d_0}(z_0)) = c_top` (`|V| in {7, 8, 12, 14, 16, 28, 32}`,
        //!   including BOTH symmetric even-paired fibers AND non-paired odd-radix fibers such as `Radix_(7)`
        //!   and mixed `Radix_(2,7)`, `Radix_(4,7)`, `Radix_(2,2,3)`!).
        //! - Implements three pure-algebraic elimination arms with 100% honest op-count charging and
        //!   100% bit-exact resultant polynomial, GCD root, and curve-sum parity:
        //!   1. `Frozen_R3_Schoolbook_Resultant` (`O(D^2)` schoolbook mul/divrem/PRS/Newton-interp/GCD)
        //!   2. `Karatsuba_NewtonRecip_Resultant` (`O(D^{1.585})` Karatsuba + precomputed Newton-reciprocal
        //!      quotient division + divide-and-conquer subproduct trees)
        //!   3. `NTT_NewtonRecip_HalfGCD_Resultant` (2-Prime 62-bit NTT on `<=31b` fields & 9-Prime 62-bit
        //!      NTT on 256-bit NIST P-256 + pre-cached forward NTTs of `M_k, H_k` + subproduct trees + Half-GCD!)

        use std::collections::BTreeMap;
        use std::time::{Duration, Instant};

        use super::fp::{
            addm, hilbert90_t2, montgomery_batch_inv_counted, mulm, subm, t2_primitive_d_root,
            AffinePt, ConeField, Curve, FieldOpCounts, Fp2, SplitMix64,
        };
        use super::fp256::{
            eval_dickson_256, hilbert90_t2_p256, t2_primitive_d_root_p256, AffinePt256, CurveP256,
            Fp256, Fp256_2,
        };
        use super::ntt_poly::{
            product_tree_multiply, up_add, up_divrem_schoolbook, up_eval, up_fast_gcd,
            up_gcd_schoolbook, up_make_monic, up_mul_schoolbook, up_scale, up_sub, up_trim,
            MultiPrimeNttPlan, PolyMulMode, PolySubproductTree, PrecomputedModulus, SubproductTree,
        };

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum ResultantArm {
            FrozenR3Schoolbook,
            KaratsubaNewtonRecip,
            NttNewtonRecipHalfGcd,
        }

        impl ResultantArm {
            pub fn name(self) -> &'static str {
                match self {
                    Self::FrozenR3Schoolbook => "Frozen_R3_Schoolbook_Resultant",
                    Self::KaratsubaNewtonRecip => "Karatsuba_NewtonRecip_Resultant",
                    Self::NttNewtonRecipHalfGcd => "NTT_NewtonRecip_HalfGCD_Resultant",
                }
            }

            pub fn poly_mode(self) -> PolyMulMode {
                match self {
                    Self::FrozenR3Schoolbook => PolyMulMode::Schoolbook,
                    Self::KaratsubaNewtonRecip => PolyMulMode::Karatsuba,
                    Self::NttNewtonRecipHalfGcd => PolyMulMode::MultiPrimeNtt,
                }
            }
        }

        pub fn format_radix_label(radices: &[usize]) -> String {
            let parts: Vec<String> = radices.iter().map(|d| d.to_string()).collect();
            format!("Radix_({})", parts.join(","))
        }

        /// First-kind Dickson polynomial `D_d(Z, 1)` over generic `F: ConeField`:
        /// `D_0(Z) = 2`, `D_1(Z) = Z`, `D_k(Z) = Z * D_{k-1}(Z) - D_{k-2}(Z)`.
        pub fn dickson_poly_1d_generic<F: ConeField>(
            d: usize,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            if d == 0 {
                return vec![fld.from_u64(2)];
            }
            if d == 1 {
                return vec![fld.zero(), fld.one()];
            }
            let mut prev2 = vec![fld.from_u64(2)];
            let mut prev1 = vec![fld.zero(), fld.one()];
            for deg in 2..=d {
                let mut cur = vec![fld.zero(); deg + 1];
                cur[1..].copy_from_slice(&prev1);
                for (i, &c) in prev2.iter().enumerate() {
                    if !fld.is_zero(c) {
                        if fld.is_zero(cur[i]) {
                            cur[i] = fld.neg(c);
                        } else {
                            ops.adds += 1;
                            cur[i] = fld.sub(cur[i], c);
                        }
                    }
                }
                up_trim(&mut cur, fld);
                prev2 = prev1;
                prev1 = cur;
            }
            prev1
        }

        pub fn eval_dickson_u64(z: u64, d: usize, p: u64) -> u64 {
            if d == 0 {
                return 2 % p;
            }
            if d == 1 {
                return z % p;
            }
            let mut d0 = 2 % p;
            let mut d1 = z % p;
            for _ in 2..=d {
                let d2 = subm(mulm(z, d1, p), d0, p);
                d0 = d1;
                d1 = d2;
            }
            d1
        }

        /// Multi-radix `T_2(F_p)` Dickson fiber `D_{d_{L-1}}(... D_{d_0}(z_0)) = c_top` over 64-bit `F_p`.
        #[derive(Clone, Debug)]
        pub struct MultiRadixTowerFp {
            pub p: u64,
            pub radices: Vec<usize>,
            pub alpha: u64,
            pub beta: u64,
            pub c_top: u64,
            pub z0_roots: Vec<u64>,
            pub x_set: Vec<u64>,
        }

        impl MultiRadixTowerFp {
            pub fn total_v(&self) -> usize {
                self.radices.iter().copied().product()
            }

            pub fn shape_label(&self) -> String {
                format_radix_label(&self.radices)
            }

            pub fn build(
                p: u64,
                radices: Vec<usize>,
                gamma0: Fp2,
                alpha: u64,
                beta: u64,
            ) -> Result<Self, String> {
                if radices.is_empty() || radices.iter().any(|&d| d < 2) {
                    return Err("radices must be non-empty with d >= 2".into());
                }
                let total_d: usize = radices.iter().copied().product();
                if p % 4 != 3 || !(p + 1).is_multiple_of(total_d as u64) {
                    return Err(format!("D={total_d} must divide p + 1 = {}", p + 1));
                }
                let alpha = alpha % p;
                let beta = beta % p;
                if alpha == 0 || gamma0.norm(p) != 1 {
                    return Err("invalid alpha or gamma0 norm".into());
                }
                let omega = t2_primitive_d_root(p, total_d as u64)?;
                let top = gamma0.pow(total_d as u64, p);
                if top == Fp2::ONE || top == Fp2::new(p - 1, 0, p) || top.v == 0 {
                    return Err("ramified DicksonT2 fiber c_top == +-2".into());
                }
                let c_top = top.trace_t2(p);
                let mut z0_roots = Vec::with_capacity(total_d);
                let mut x_set = Vec::with_capacity(total_d);
                let mut cur = gamma0;
                for _ in 0..total_d {
                    let z0 = cur.trace_t2(p);
                    z0_roots.push(z0);
                    x_set.push(addm(mulm(alpha, z0, p), beta, p));
                    cur = cur.mul(omega, p);
                }
                z0_roots.sort_unstable();
                z0_roots.dedup();
                x_set.sort_unstable();
                x_set.dedup();
                if z0_roots.len() != total_d || x_set.len() != total_d {
                    return Err(format!(
                        "DicksonT2 V collapsed: {} != {total_d}",
                        x_set.len()
                    ));
                }
                for &z0 in &z0_roots {
                    let mut cur_z = z0;
                    for &d in &radices {
                        cur_z = eval_dickson_u64(cur_z, d, p);
                    }
                    assert_eq!(cur_z, c_top, "Multi-radix Dickson composition check failed");
                }
                Ok(Self {
                    p,
                    radices,
                    alpha,
                    beta,
                    c_top,
                    z0_roots,
                    x_set,
                })
            }

            pub fn find_good_for_curve(curve: &Curve, radices: Vec<usize>) -> Result<Self, String> {
                curve.assert_rules();
                let p = curve.p;
                let total_d: usize = radices.iter().copied().product();
                let mut best: Option<(usize, Self)> = None;
                for g_seed in 1..192u64 {
                    let Some(gamma0) = hilbert90_t2(g_seed, p) else {
                        continue;
                    };
                    let top = gamma0.pow(total_d as u64, p);
                    if top == Fp2::ONE || top == Fp2::new(p - 1, 0, p) || top.v == 0 {
                        continue;
                    }
                    for alpha in [1u64, 2, 3, 5, 7] {
                        if alpha >= p {
                            continue;
                        }
                        for beta in 0..p.min(384) {
                            let Ok(tw) = Self::build(p, radices.clone(), gamma0, alpha, beta)
                            else {
                                continue;
                            };
                            let lifts = tw.factor_base_lifts(curve).len();
                            if lifts == total_d {
                                return Ok(tw);
                            }
                            if total_d >= 28 && lifts >= total_d - 2 {
                                return Ok(tw);
                            }
                            if best.as_ref().is_none_or(|(bl, _)| lifts > *bl) {
                                best = Some((lifts, tw));
                            }
                        }
                    }
                }
                best.map(|(_, tw)| tw)
                    .ok_or_else(|| format!("no valid T_2-Dickson D={total_d} tower over F_{p}"))
            }

            pub fn build_nested_binary_m31(
                curve: &Curve,
                t_max: usize,
            ) -> Result<BTreeMap<usize, Self>, String> {
                curve.assert_rules();
                let p = curve.p;
                let mut chosen = None;
                'search: for g_seed in 1..96u64 {
                    let Some(gamma0) = hilbert90_t2(g_seed, p) else {
                        continue;
                    };
                    let top = gamma0.pow(1u64 << t_max, p);
                    if top == Fp2::ONE || top == Fp2::new(p - 1, 0, p) || top.u == 0 || top.v == 0 {
                        continue;
                    }
                    for alpha in [1u64, 2, 3, 5, 7] {
                        for beta in 0..512u64 {
                            let Ok(tw3) = Self::build(p, vec![2; 3], gamma0, alpha, beta) else {
                                continue;
                            };
                            if tw3.factor_base_lifts(curve).len() < 8 {
                                continue;
                            }
                            let l4 = if t_max >= 4 {
                                Self::build(p, vec![2; 4], gamma0, alpha, beta)
                                    .map(|t4| t4.factor_base_lifts(curve).len())
                                    .unwrap_or(0)
                            } else {
                                16
                            };
                            if l4 >= 14 {
                                chosen = Some((gamma0, alpha, beta));
                                break 'search;
                            }
                        }
                    }
                }
                let (gamma0, alpha, beta) = chosen
                    .ok_or_else(|| format!("failed to build nested binary towers on F_{p}"))?;
                let mut out = BTreeMap::new();
                for t in 2..=t_max {
                    out.insert(t, Self::build(p, vec![2; t], gamma0, alpha, beta)?);
                }
                Ok(out)
            }

            pub fn factor_base_lifts(&self, curve: &Curve) -> Vec<AffinePt> {
                curve.assert_rules();
                assert_eq!(curve.p, self.p);
                let mut pts: Vec<AffinePt> = self
                    .x_set
                    .iter()
                    .filter_map(|&x| curve.lift_x(x))
                    .filter(|pt| !pt.infinity && pt.y != 0)
                    .collect();
                pts.sort();
                pts
            }
        }

        /// Multi-radix `T_2(F_{p_256})` Dickson fiber directly over real 256-bit NIST P-256 (`secp256r1`).
        #[derive(Clone, Debug)]
        pub struct MultiRadixTowerP256 {
            pub radices: Vec<usize>,
            pub alpha: Fp256,
            pub beta: Fp256,
            pub c_top: Fp256,
            pub z0_roots: Vec<Fp256>,
            pub x_set: Vec<Fp256>,
            pub lifts: Vec<AffinePt256>,
        }

        impl MultiRadixTowerP256 {
            pub fn total_v(&self) -> usize {
                self.radices.iter().copied().product()
            }

            pub fn shape_label(&self) -> String {
                format_radix_label(&self.radices)
            }

            pub fn build(
                curve: &CurveP256,
                radices: Vec<usize>,
                gamma0: Fp256_2,
                alpha: Fp256,
                beta: Fp256,
            ) -> Result<Self, String> {
                assert!(!radices.is_empty() && radices.iter().all(|&d| d >= 2));
                let total_d: usize = radices.iter().copied().product();
                let omega = t2_primitive_d_root_p256(total_d as u64);
                let top = gamma0.pow_u64(total_d as u64);
                if top == Fp256_2::ONE
                    || top
                        == (Fp256_2 {
                            u: Fp256::ONE.neg(),
                            v: Fp256::ZERO,
                        })
                    || top.v.is_zero()
                {
                    return Err("ramified P-256 DicksonT2 fiber".into());
                }
                let c_top = top.trace_t2();
                let mut z0_roots = Vec::with_capacity(total_d);
                let mut x_set = Vec::with_capacity(total_d);
                let mut cur = gamma0;
                for _ in 0..total_d {
                    let z0 = cur.trace_t2();
                    let x = alpha.mul(z0).add(beta);
                    z0_roots.push(z0);
                    x_set.push(x);
                    cur = cur.mul(omega);
                }
                z0_roots.sort();
                z0_roots.dedup();
                x_set.sort();
                x_set.dedup();
                if z0_roots.len() != total_d || x_set.len() != total_d {
                    return Err("P-256 DicksonT2 fiber collapsed".into());
                }
                for &z0 in &z0_roots {
                    let mut cur_z = z0;
                    for &d in &radices {
                        cur_z = eval_dickson_256(cur_z, d);
                    }
                    assert_eq!(cur_z, c_top, "P-256 multi-radix Dickson composition failed");
                }
                let mut lifts: Vec<AffinePt256> = x_set
                    .iter()
                    .filter_map(|&x| curve.lift_x(x))
                    .filter(|pt| !pt.infinity && !pt.y.is_zero())
                    .collect();
                lifts.sort();
                Ok(Self {
                    radices,
                    alpha,
                    beta,
                    c_top,
                    z0_roots,
                    x_set,
                    lifts,
                })
            }

            pub fn find_good_for_p256(curve: &CurveP256, radices: Vec<usize>) -> Self {
                let total_d: usize = radices.iter().copied().product();
                let gamma0 = hilbert90_t2_p256(5);
                let alpha = Fp256::ONE;
                let mut best: Option<Self> = None;
                for beta_u64 in 0..2048u64 {
                    let beta = Fp256::from_u64(beta_u64);
                    let Ok(tw) = Self::build(curve, radices.clone(), gamma0, alpha, beta) else {
                        continue;
                    };
                    if tw.lifts.len() == total_d || (total_d >= 16 && tw.lifts.len() >= total_d - 2)
                    {
                        return tw;
                    }
                    if best.as_ref().is_none_or(|b| tw.lifts.len() > b.lifts.len()) {
                        best = Some(tw);
                    }
                }
                best.expect("valid P-256 multi-radix tower")
            }
        }

        // ── Planted Non-Degenerate SAT & Random UNSAT Samplers (`Fp` and Real 256-Bit `P-256`) ──

        fn check_balanced_subtree_fp(curve: &Curve, slice: &[AffinePt]) -> Option<AffinePt> {
            if slice.len() == 1 {
                let p = slice[0];
                return (!p.infinity && p.y != 0).then_some(p);
            }
            let mid = slice.len().div_ceil(2);
            let ql = check_balanced_subtree_fp(curve, &slice[..mid])?;
            let qr = check_balanced_subtree_fp(curve, &slice[mid..])?;
            if ql.x == qr.x && ql.y != qr.y {
                return None;
            }
            let s = curve.add(ql, qr);
            (!s.infinity).then_some(s)
        }

        pub fn sample_planted_and_random_fp(
            curve: &Curve,
            gen_g: AffinePt,
            tower: &MultiRadixTowerFp,
            m: usize,
            n_planted: usize,
            n_random: usize,
            seed: u64,
        ) -> (Vec<(AffinePt, Vec<AffinePt>)>, Vec<AffinePt>) {
            curve.assert_rules();
            let lifts = tower.factor_base_lifts(curve);
            assert!(
                lifts.len() >= m,
                "factor base lifts {} < m={m} on {}",
                lifts.len(),
                tower.shape_label()
            );
            let mut rng = SplitMix64::new(
                seed ^ ((m as u64) << 40) ^ ((tower.total_v() as u64) << 16) ^ curve.p,
            );

            let mut planted = Vec::with_capacity(n_planted);
            let mut attempts = 0usize;
            while planted.len() < n_planted && attempts < n_planted * 512 + 2048 {
                attempts += 1;
                let mut idxs: Vec<usize> = (0..lifts.len()).collect();
                for i in (1..idxs.len()).rev() {
                    let j = rng.range(0, (i + 1) as u64) as usize;
                    idxs.swap(i, j);
                }
                let mut pts = Vec::with_capacity(m);
                for &id in &idxs[..m] {
                    let mut pt = lifts[id];
                    if (rng.next_u64() & 1) == 1 {
                        pt = curve.neg(pt);
                    }
                    pts.push(pt);
                }
                let mid = m.div_ceil(2);
                let Some(ql) = check_balanced_subtree_fp(curve, &pts[..mid]) else {
                    continue;
                };
                let Some(qr) = check_balanced_subtree_fp(curve, &pts[mid..]) else {
                    continue;
                };
                if ql.x == qr.x && ql.y != qr.y {
                    continue;
                }
                let r = curve.add(ql, qr);
                if r.infinity
                    || r.y == 0
                    || ql.x == r.x
                    || qr.x == r.x
                    || tower.x_set.binary_search(&r.x).is_ok()
                {
                    continue;
                }
                planted.push((r, pts));
            }
            assert_eq!(planted.len(), n_planted);

            let mut random_pts = Vec::with_capacity(n_random);
            while random_pts.len() < n_random {
                let k = rng.range(2, curve.order_n - 1);
                let pt = curve.mul(gen_g, k);
                if !pt.infinity && pt.y != 0 && tower.x_set.binary_search(&pt.x).is_err() {
                    random_pts.push(pt);
                }
            }
            (planted, random_pts)
        }

        fn check_balanced_subtree_p256(
            curve: &CurveP256,
            slice: &[AffinePt256],
        ) -> Option<AffinePt256> {
            if slice.len() == 1 {
                let p = slice[0];
                return (!p.infinity && !p.y.is_zero()).then_some(p);
            }
            let mid = slice.len().div_ceil(2);
            let ql = check_balanced_subtree_p256(curve, &slice[..mid])?;
            let qr = check_balanced_subtree_p256(curve, &slice[mid..])?;
            if ql.x == qr.x && ql.y != qr.y {
                return None;
            }
            let s = curve.add(ql, qr);
            (!s.infinity).then_some(s)
        }

        pub fn sample_planted_and_random_p256(
            curve: &CurveP256,
            tower: &MultiRadixTowerP256,
            m: usize,
            n_planted: usize,
            n_random: usize,
            seed: u64,
        ) -> (Vec<(AffinePt256, Vec<AffinePt256>)>, Vec<AffinePt256>) {
            assert!(
                tower.lifts.len() >= m,
                "P-256 lifts {} < m={m}",
                tower.lifts.len()
            );
            let mut rng = SplitMix64::new(
                seed ^ ((m as u64) << 40) ^ ((tower.total_v() as u64) << 16) ^ 0x5032_3536,
            );
            let mut planted = Vec::with_capacity(n_planted);
            let mut attempts = 0usize;
            while planted.len() < n_planted && attempts < n_planted * 512 + 2048 {
                attempts += 1;
                let mut idxs: Vec<usize> = (0..tower.lifts.len()).collect();
                for i in (1..idxs.len()).rev() {
                    let j = rng.range(0, (i + 1) as u64) as usize;
                    idxs.swap(i, j);
                }
                let mut pts = Vec::with_capacity(m);
                for &id in &idxs[..m] {
                    let mut pt = tower.lifts[id];
                    if (rng.next_u64() & 1) == 1 {
                        pt = curve.neg(pt);
                    }
                    pts.push(pt);
                }
                let mid = m.div_ceil(2);
                let Some(ql) = check_balanced_subtree_p256(curve, &pts[..mid]) else {
                    continue;
                };
                let Some(qr) = check_balanced_subtree_p256(curve, &pts[mid..]) else {
                    continue;
                };
                if ql.x == qr.x && ql.y != qr.y {
                    continue;
                }
                let r = curve.add(ql, qr);
                if r.infinity
                    || r.y.is_zero()
                    || ql.x == r.x
                    || qr.x == r.x
                    || tower.x_set.binary_search(&r.x).is_ok()
                {
                    continue;
                }
                planted.push((r, pts));
            }
            assert_eq!(planted.len(), n_planted);

            let mut random_pts = Vec::with_capacity(n_random);
            let mut cur = curve.mul(
                curve.gen_g,
                super::fp256::U256([rng.next_u64() | 1, rng.next_u64(), 0, 0]),
            );
            let step = curve.mul(
                curve.gen_g,
                super::fp256::U256([0x9E37_79B9_7F4A_7C15, 0x1234_5678, 0, 0]),
            );
            while random_pts.len() < n_random {
                cur = curve.add(cur, step);
                if !cur.infinity && !cur.y.is_zero() && tower.x_set.binary_search(&cur.x).is_err() {
                    random_pts.push(cur);
                }
            }
            (planted, random_pts)
        }

        // ── Schoolbook Resultant & Newton Interpolation Helpers for `Frozen_R3_Schoolbook_Resultant` ──

        #[inline]
        fn elem_pow<F: ConeField>(
            mut base: F::Elem,
            mut exp: usize,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> F::Elem {
            if exp == 0 || fld.is_one(base) {
                return fld.one();
            }
            let mut r = fld.one();
            while exp > 0 {
                if (exp & 1) == 1 {
                    ops.muls += 1;
                    r = fld.mul(r, base);
                }
                exp >>= 1;
                if exp > 0 {
                    ops.muls += 1;
                    base = fld.mul(base, base);
                }
            }
            r
        }

        pub fn up_resultant_frac_schoolbook<F: ConeField>(
            a_in: &[F::Elem],
            b_in: &[F::Elem],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> (F::Elem, F::Elem) {
            let mut a = a_in.to_vec();
            let mut b = b_in.to_vec();
            up_trim(&mut a, fld);
            up_trim(&mut b, fld);
            if a.is_empty() || b.is_empty() {
                return (fld.zero(), fld.one());
            }
            let mut num_scale = fld.one();
            let mut den_scale = fld.one();

            while b.len() > 1 {
                let m = a.len() - 1;
                let n = b.len() - 1;
                if m < n {
                    if ((m & 1) & (n & 1)) == 1 {
                        num_scale = fld.neg(num_scale);
                    }
                    std::mem::swap(&mut a, &mut b);
                    continue;
                }
                let b_lc = b[n];
                let b_lc_one = fld.is_one(b_lc);
                let mut actual_scales = 0usize;
                while a.len() >= b.len() {
                    let shift = a.len() - b.len();
                    let a_lc = *a.last().unwrap();
                    a.pop();
                    if !b_lc_one {
                        for val in a.iter_mut() {
                            if !fld.is_zero(*val) {
                                ops.muls += 1;
                                *val = fld.mul(*val, b_lc);
                            }
                        }
                    }
                    let a_lc_one = fld.is_one(a_lc);
                    for i in 0..n {
                        let bi = b[i];
                        if !fld.is_zero(bi) {
                            let prod = if a_lc_one {
                                bi
                            } else if fld.is_one(bi) {
                                a_lc
                            } else {
                                ops.muls += 1;
                                fld.mul(a_lc, bi)
                            };
                            if fld.is_zero(a[shift + i]) {
                                a[shift + i] = fld.neg(prod);
                            } else {
                                ops.adds += 1;
                                a[shift + i] = fld.sub(a[shift + i], prod);
                            }
                        }
                    }
                    actual_scales += 1;
                    up_trim(&mut a, fld);
                }
                if a.is_empty() {
                    return (fld.zero(), fld.one());
                }
                let k = a.len() - 1;
                if ((m & 1) & (n & 1)) == 1 {
                    num_scale = fld.neg(num_scale);
                }
                if !b_lc_one {
                    let exp = (m as isize) - (k as isize) - ((actual_scales * n) as isize);
                    if exp > 0 {
                        let pw = elem_pow(b_lc, exp as usize, fld, ops);
                        ops.muls += 1;
                        num_scale = fld.mul(num_scale, pw);
                    } else if exp < 0 {
                        let pw = elem_pow(b_lc, (-exp) as usize, fld, ops);
                        ops.muls += 1;
                        den_scale = fld.mul(den_scale, pw);
                    }
                }
                std::mem::swap(&mut a, &mut b);
            }

            let m = a.len() - 1;
            let b0 = b[0];
            let pw = elem_pow(b0, m, fld, ops);
            let num = if fld.is_one(num_scale) {
                pw
            } else if fld.is_one(pw) {
                num_scale
            } else {
                ops.muls += 1;
                fld.mul(num_scale, pw)
            };
            (num, den_scale)
        }

        pub fn newton_interpolate_1d_schoolbook<F: ConeField>(
            xs: &[F::Elem],
            ys: &[F::Elem],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            let n = xs.len();
            assert_eq!(n, ys.len());
            if n == 0 {
                return Vec::new();
            }
            let mut dd = ys.to_vec();
            let mut diffs = Vec::with_capacity(n);
            let mut inv_diffs = Vec::with_capacity(n);
            let mut prefix = Vec::new();
            let mut nonunit = Vec::new();

            for step in 1..n {
                diffs.clear();
                for i in step..n {
                    ops.adds += 1;
                    diffs.push(fld.sub(xs[i], xs[i - step]));
                }
                inv_diffs.resize(diffs.len(), fld.zero());
                let ok = montgomery_batch_inv_counted(
                    &diffs,
                    &mut inv_diffs,
                    &mut prefix,
                    &mut nonunit,
                    fld,
                    ops,
                );
                assert!(ok, "duplicate x in newton_interpolate_1d_schoolbook");
                for i in (step..n).rev() {
                    ops.adds += 1;
                    let num = fld.sub(dd[i], dd[i - 1]);
                    ops.muls += 1;
                    dd[i] = fld.mul(num, inv_diffs[i - step]);
                }
            }

            let mut poly = vec![dd[n - 1]];
            for i in (0..(n - 1)).rev() {
                let xi = xs[i];
                let mut nxt = vec![fld.zero(); poly.len() + 1];
                nxt[1..].copy_from_slice(&poly);
                if !fld.is_zero(xi) {
                    for (k, &c) in poly.iter().enumerate() {
                        if !fld.is_zero(c) {
                            ops.muls += 1;
                            let prod = fld.mul(c, xi);
                            if fld.is_zero(nxt[k]) {
                                nxt[k] = fld.neg(prod);
                            } else {
                                ops.adds += 1;
                                nxt[k] = fld.sub(nxt[k], prod);
                            }
                        }
                    }
                }
                if !fld.is_zero(dd[i]) {
                    if fld.is_zero(nxt[0]) {
                        nxt[0] = dd[i];
                    } else {
                        ops.adds += 1;
                        nxt[0] = fld.add(nxt[0], dd[i]);
                    }
                }
                up_trim(&mut nxt, fld);
                poly = nxt;
            }
            up_trim(&mut poly, fld);
            poly
        }

        // ── Exact Symbolic & Scalar Semaev `S_3, S_4` Evaluators & Bezout Determinants (`d in 1..=4`) ──

        fn eval_semaev_s3_coeffs_u<F: ConeField>(
            x1: F::Elem,
            x2: F::Elem,
            curve_a: F::Elem,
            curve_b: F::Elem,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            let two = fld.from_u64(2);
            let four = fld.from_u64(4);
            let diff = fld.sub(x1, x2);
            let c2 = fld.mul(diff, diff);
            let sum = fld.add(x1, x2);
            let prod = fld.mul(x1, x2);
            let inner = fld.add(fld.mul(sum, fld.add(prod, curve_a)), fld.mul(two, curve_b));
            let c1 = fld.neg(fld.mul(two, inner));
            let pma = fld.sub(prod, curve_a);
            let c0 = fld.sub(fld.mul(pma, pma), fld.mul(fld.mul(four, curve_b), sum));
            ops.adds += 6;
            ops.muls += 8;
            let mut out = vec![c0, c1, c2];
            up_trim(&mut out, fld);
            out
        }

        /// Evaluate `S_4(x1, x2, x3, U)` in `F[U]` (`deg <= 4`) via `2 x 2` Bezout elimination of `W`
        /// between `S_3(x1, x2, W)` (scalar quadratic in `W`) and `S_3(x3, U, W)` (quadratic in `W, U`)!
        fn eval_semaev_s4_coeffs_u<F: ConeField>(
            x1: F::Elem,
            x2: F::Elem,
            x3: F::Elem,
            curve_a: F::Elem,
            curve_b: F::Elem,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            let f = eval_semaev_s3_coeffs_u(x1, x2, curve_a, curve_b, fld, ops);
            let f0 = f.first().copied().unwrap_or_else(|| fld.zero());
            let f1 = f.get(1).copied().unwrap_or_else(|| fld.zero());
            let f2 = f.get(2).copied().unwrap_or_else(|| fld.zero());

            let two = fld.from_u64(2);
            let four = fld.from_u64(4);
            let two_b = fld.mul(two, curve_b);
            let four_b = fld.mul(four, curve_b);
            let neg_two = fld.neg(two);
            ops.muls += 2;

            // g_2(U) = (U - x3)^2 = x3^2 - 2*x3*U + U^2
            let g2 = vec![fld.mul(x3, x3), fld.neg(fld.mul(two, x3)), fld.one()];
            // g_1(U) = -2 * ((U + x3)*(x3*U + a) + 2b) = -2 * ((a*x3 + 2b) + (x3^2 + a)*U + x3*U^2)
            let x3_sq = g2[0];
            let g1_0 = fld.mul(neg_two, fld.add(fld.mul(curve_a, x3), two_b));
            let g1_1 = fld.mul(neg_two, fld.add(x3_sq, curve_a));
            let g1_2 = fld.mul(neg_two, x3);
            let g1 = vec![g1_0, g1_1, g1_2];
            // g_0(U) = (x3*U - a)^2 - 4b*(U + x3) = (a^2 - 4b*x3) - (2*a*x3 + 4b)*U + x3^2*U^2
            let g0_0 = fld.sub(fld.mul(curve_a, curve_a), fld.mul(four_b, x3));
            let g0_1 = fld.neg(fld.add(fld.mul(two, fld.mul(curve_a, x3)), four_b));
            let g0_2 = x3_sq;
            let g0 = vec![g0_0, g0_1, g0_2];
            ops.muls += 11;
            ops.adds += 5;

            // B_21 = f2*g1 - f1*g2, B_20 = f2*g0 - f0*g2, B_10 = f1*g0 - f0*g1
            let fg1 = up_scale(&g1, f2, fld, ops);
            let fg2 = up_scale(&g2, f1, fld, ops);
            let b21 = up_sub(&fg1, &fg2, fld, ops);

            let h0 = up_scale(&g0, f2, fld, ops);
            let h2 = up_scale(&g2, f0, fld, ops);
            let b20 = up_sub(&h0, &h2, fld, ops);

            let k0 = up_scale(&g0, f1, fld, ops);
            let k1 = up_scale(&g1, f0, fld, ops);
            let b10 = up_sub(&k0, &k1, fld, ops);

            let p1 = up_mul_schoolbook(&b20, &b20, fld, ops);
            let p2 = up_mul_schoolbook(&b10, &b21, fld, ops);
            up_sub(&p1, &p2, fld, ops)
        }

        /// Scalar `d x d` Bezout resultant `Res_U(monic_f, rem_g) = (-1)^{d(d-1)/2} det B_{d x d}` (`d in 1..=4`).
        fn bezout_resultant_monic_scalar<F: ConeField>(
            monic_tail: &[F::Elem],
            rem_g: &[F::Elem],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> F::Elem {
            let d = monic_tail.len();
            assert!((1..=4).contains(&d));
            let f_c = |idx: usize| -> F::Elem {
                if idx == d {
                    fld.one()
                } else {
                    monic_tail[idx]
                }
            };
            let g_c =
                |idx: usize| -> F::Elem { rem_g.get(idx).copied().unwrap_or_else(|| fld.zero()) };
            if d == 1 {
                return g_c(0);
            }
            let bracket = |i: usize, j: usize, ops: &mut FieldOpCounts| -> F::Elem {
                let fi = f_c(i);
                let fj = f_c(j);
                let gi = g_c(i);
                let gj = g_c(j);
                let t1 = if fld.is_one(fi) {
                    gj
                } else if fld.is_zero(fi) || fld.is_zero(gj) {
                    fld.zero()
                } else {
                    ops.muls += 1;
                    fld.mul(fi, gj)
                };
                let t2 = if fld.is_one(fj) {
                    gi
                } else if fld.is_zero(fj) || fld.is_zero(gi) {
                    fld.zero()
                } else {
                    ops.muls += 1;
                    fld.mul(fj, gi)
                };
                ops.adds += 1;
                fld.sub(t1, t2)
            };

            if d == 2 {
                let b21 = bracket(2, 1, ops);
                let b20 = bracket(2, 0, ops);
                let b10 = bracket(1, 0, ops);
                ops.muls += 2;
                ops.adds += 1;
                return fld.sub(fld.mul(b20, b20), fld.mul(b10, b21));
            }

            let mut b_mat = [[fld.zero(); 4]; 4];
            for i in 1..=d {
                for j in 0..i {
                    let br = bracket(i, j, ops);
                    if !fld.is_zero(br) {
                        for k in j..i {
                            let c_idx = i + j - 1 - k;
                            if fld.is_zero(b_mat[k][c_idx]) {
                                b_mat[k][c_idx] = br;
                            } else {
                                ops.adds += 1;
                                b_mat[k][c_idx] = fld.add(b_mat[k][c_idx], br);
                            }
                        }
                    }
                }
            }

            if d == 3 {
                // Sarrus 3x3 determinant, negated by `(-1)^{3*2/2} = -1` for exact `Res_U` parity!
                let m01 = fld.sub(
                    fld.mul(b_mat[1][1], b_mat[2][2]),
                    fld.mul(b_mat[1][2], b_mat[2][1]),
                );
                let m02 = fld.sub(
                    fld.mul(b_mat[1][0], b_mat[2][2]),
                    fld.mul(b_mat[1][2], b_mat[2][0]),
                );
                let m03 = fld.sub(
                    fld.mul(b_mat[1][0], b_mat[2][1]),
                    fld.mul(b_mat[1][1], b_mat[2][0]),
                );
                let det = fld.add(
                    fld.sub(fld.mul(b_mat[0][0], m01), fld.mul(b_mat[0][1], m02)),
                    fld.mul(b_mat[0][2], m03),
                );
                ops.muls += 9;
                ops.adds += 5;
                return fld.neg(det);
            }

            // d == 4 (`(-1)^{4*3/2} = +1`): 18-mul Laplace 2x2 cofactor determinant
            let minor2 =
                |r0: usize, r1: usize, c0: usize, c1: usize, ops: &mut FieldOpCounts| -> F::Elem {
                    ops.muls += 2;
                    ops.adds += 1;
                    fld.sub(
                        fld.mul(b_mat[r0][c0], b_mat[r1][c1]),
                        fld.mul(b_mat[r0][c1], b_mat[r1][c0]),
                    )
                };
            let m01 = minor2(0, 1, 0, 1, ops);
            let m02 = minor2(0, 1, 0, 2, ops);
            let m03 = minor2(0, 1, 0, 3, ops);
            let m12 = minor2(0, 1, 1, 2, ops);
            let m13 = minor2(0, 1, 1, 3, ops);
            let m23 = minor2(0, 1, 2, 3, ops);

            let n01 = minor2(2, 3, 0, 1, ops);
            let n02 = minor2(2, 3, 0, 2, ops);
            let n03 = minor2(2, 3, 0, 3, ops);
            let n12 = minor2(2, 3, 1, 2, ops);
            let n13 = minor2(2, 3, 1, 3, ops);
            let n23 = minor2(2, 3, 2, 3, ops);

            ops.muls += 6;
            ops.adds += 5;
            let mut det = fld.sub(fld.mul(m01, n23), fld.mul(m02, n13));
            det = fld.add(det, fld.mul(m03, n12));
            det = fld.add(det, fld.mul(m12, n03));
            det = fld.sub(det, fld.mul(m13, n02));
            fld.add(det, fld.mul(m23, n01))
        }

        /// Quotient-ring `d x d` Bezout resultant `Res_U(monic_f, rem_g) mod e_mod(S)` for `Frozen_R3_Schoolbook`!
        fn bezout_resultant_monic_quotient_schoolbook<F: ConeField>(
            monic_tail: &[Vec<F::Elem>],
            rem_g: &[Vec<F::Elem>],
            e_mod: &[F::Elem],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            let d = monic_tail.len();
            assert!((1..=4).contains(&d));
            if d == 1 {
                return rem_g.first().cloned().unwrap_or_default();
            }
            let one_p = vec![fld.one()];
            let f_coeff = |idx: usize| -> &[F::Elem] {
                if idx == d {
                    &one_p
                } else {
                    &monic_tail[idx]
                }
            };
            let g_coeff = |idx: usize| -> &[F::Elem] {
                if idx < rem_g.len() {
                    &rem_g[idx]
                } else {
                    &[]
                }
            };
            let mod_mul = |a: &[F::Elem], b: &[F::Elem], ops: &mut FieldOpCounts| -> Vec<F::Elem> {
                let p = up_mul_schoolbook(a, b, fld, ops);
                up_divrem_schoolbook(&p, e_mod, fld, ops).1
            };
            let bracket = |i: usize, j: usize, ops: &mut FieldOpCounts| -> Vec<F::Elem> {
                let t1 = mod_mul(f_coeff(i), g_coeff(j), ops);
                let t2 = mod_mul(f_coeff(j), g_coeff(i), ops);
                up_sub(&t1, &t2, fld, ops)
            };

            if d == 2 {
                let b21 = bracket(2, 1, ops);
                let b20 = bracket(2, 0, ops);
                let b10 = bracket(1, 0, ops);
                let p1 = mod_mul(&b20, &b20, ops);
                let p2 = mod_mul(&b10, &b21, ops);
                return up_sub(&p1, &p2, fld, ops);
            }

            let mut b_mat: [[Vec<F::Elem>; 4]; 4] =
                std::array::from_fn(|_| std::array::from_fn(|_| Vec::new()));
            for i in 1..=d {
                for j in 0..i {
                    let br = bracket(i, j, ops);
                    if !br.is_empty() {
                        for k in j..i {
                            let c_idx = i + j - 1 - k;
                            b_mat[k][c_idx] = up_add(&b_mat[k][c_idx], &br, fld, ops);
                        }
                    }
                }
            }

            if d == 3 {
                let minor =
                    |r0: usize, r1: usize, c0: usize, c1: usize, ops: &mut FieldOpCounts| {
                        let p1 = mod_mul(&b_mat[r0][c0], &b_mat[r1][c1], ops);
                        let p2 = mod_mul(&b_mat[r0][c1], &b_mat[r1][c0], ops);
                        up_sub(&p1, &p2, fld, ops)
                    };
                let m01 = minor(1, 2, 1, 2, ops);
                let m02 = minor(1, 2, 0, 2, ops);
                let m03 = minor(1, 2, 0, 1, ops);
                let t0 = mod_mul(&b_mat[0][0], &m01, ops);
                let t1 = mod_mul(&b_mat[0][1], &m02, ops);
                let t2 = mod_mul(&b_mat[0][2], &m03, ops);
                let det = up_add(&up_sub(&t0, &t1, fld, ops), &t2, fld, ops);
                return up_scale(&det, fld.neg(fld.one()), fld, ops);
            }

            let minor2 = |r0: usize, r1: usize, c0: usize, c1: usize, ops: &mut FieldOpCounts| {
                let p1 = mod_mul(&b_mat[r0][c0], &b_mat[r1][c1], ops);
                let p2 = mod_mul(&b_mat[r0][c1], &b_mat[r1][c0], ops);
                up_sub(&p1, &p2, fld, ops)
            };
            let m01 = minor2(0, 1, 0, 1, ops);
            let m02 = minor2(0, 1, 0, 2, ops);
            let m03 = minor2(0, 1, 0, 3, ops);
            let m12 = minor2(0, 1, 1, 2, ops);
            let m13 = minor2(0, 1, 1, 3, ops);
            let m23 = minor2(0, 1, 2, 3, ops);

            let n01 = minor2(2, 3, 0, 1, ops);
            let n02 = minor2(2, 3, 0, 2, ops);
            let n03 = minor2(2, 3, 0, 3, ops);
            let n12 = minor2(2, 3, 1, 2, ops);
            let n13 = minor2(2, 3, 1, 3, ops);
            let n23 = minor2(2, 3, 2, 3, ops);

            let t1 = mod_mul(&m01, &n23, ops);
            let t2 = mod_mul(&m02, &n13, ops);
            let t3 = mod_mul(&m03, &n12, ops);
            let t4 = mod_mul(&m12, &n03, ops);
            let t5 = mod_mul(&m13, &n02, ops);
            let t6 = mod_mul(&m23, &n01, ops);

            let mut det = up_sub(&t1, &t2, fld, ops);
            det = up_add(&det, &t3, fld, ops);
            det = up_add(&det, &t4, fld, ops);
            det = up_sub(&det, &t5, fld, ops);
            up_add(&det, &t6, fld, ops)
        }

        /// Homogeneous degree-`d` polynomial in `(Y_0, Y_1, Y_2)` representing
        /// `Res_U(U^d + sum_{j=0}^{d-1} f_j(S) U^j, Y_2 U^2 + Y_1 U + Y_0) = det(Y_0 I_d + Y_1 C_F + Y_2 C_F^2)`
        /// with coefficients in `Q_R = F[S] / (M_R(S))`!
        #[derive(Clone, Debug)]
        pub struct HomogeneousQuadResBasis<E: Copy + PartialEq> {
            /// Each entry is `([e0, e1, e2], coeff_poly_in_S)` with `e0 + e1 + e2 == d_u`.
            terms: Vec<([u8; 3], Vec<E>)>,
        }

        fn build_companion_res_basis<F: ConeField>(
            monic_tail: &[Vec<F::Elem>],
            pmod: &PrecomputedModulus<F::Elem>,
            mode: PolyMulMode,
            ntt: Option<&MultiPrimeNttPlan>,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> HomogeneousQuadResBasis<F::Elem> {
            let d = monic_tail.len();
            assert!((1..=4).contains(&d));
            type Sym3<E> = BTreeMap<[u8; 3], Vec<E>>;

            let sym_add =
                |a: &Sym3<F::Elem>, b: &Sym3<F::Elem>, ops: &mut FieldOpCounts| -> Sym3<F::Elem> {
                    let mut out = a.clone();
                    for (&e, pb) in b {
                        let nv = match out.get(&e) {
                            Some(pa) => up_add(pa, pb, fld, ops),
                            None => pb.clone(),
                        };
                        if nv.is_empty() {
                            out.remove(&e);
                        } else {
                            out.insert(e, nv);
                        }
                    }
                    out
                };
            let sym_sub =
                |a: &Sym3<F::Elem>, b: &Sym3<F::Elem>, ops: &mut FieldOpCounts| -> Sym3<F::Elem> {
                    let mut out = a.clone();
                    for (&e, pb) in b {
                        let nv = match out.get(&e) {
                            Some(pa) => up_sub(pa, pb, fld, ops),
                            None => up_scale(pb, fld.neg(fld.one()), fld, ops),
                        };
                        if nv.is_empty() {
                            out.remove(&e);
                        } else {
                            out.insert(e, nv);
                        }
                    }
                    out
                };
            let sym_mul =
                |a: &Sym3<F::Elem>, b: &Sym3<F::Elem>, ops: &mut FieldOpCounts| -> Sym3<F::Elem> {
                    let mut out: Sym3<F::Elem> = BTreeMap::new();
                    for (&ea, pa) in a {
                        for (&eb, pb) in b {
                            let prod = pmod.mod_mul(pa, pb, mode, ntt, fld, ops);
                            if prod.is_empty() {
                                continue;
                            }
                            let e = [ea[0] + eb[0], ea[1] + eb[1], ea[2] + eb[2]];
                            let nv = match out.get(&e) {
                                Some(cur) => up_add(cur, &prod, fld, ops),
                                None => prod,
                            };
                            if nv.is_empty() {
                                out.remove(&e);
                            } else {
                                out.insert(e, nv);
                            }
                        }
                    }
                    out
                };

            // Build `d x d` companion matrix `C_F` over `Q_R`
            let mut c1: Vec<Vec<Vec<F::Elem>>> = vec![vec![Vec::new(); d]; d];
            for i in 0..d {
                if i + 1 < d {
                    c1[i + 1][i] = vec![fld.one()];
                }
                if !monic_tail[i].is_empty() {
                    c1[i][d - 1] = up_scale(&monic_tail[i], fld.neg(fld.one()), fld, ops);
                }
            }
            let mut c2: Vec<Vec<Vec<F::Elem>>> = vec![vec![Vec::new(); d]; d];
            for i in 0..d {
                for k in 0..d {
                    if c1[i][k].is_empty() {
                        continue;
                    }
                    for j in 0..d {
                        if c1[k][j].is_empty() {
                            continue;
                        }
                        let prod = pmod.mod_mul(&c1[i][k], &c1[k][j], mode, ntt, fld, ops);
                        c2[i][j] = up_add(&c2[i][j], &prod, fld, ops);
                    }
                }
            }

            let mut mat: Vec<Vec<Sym3<F::Elem>>> = vec![vec![BTreeMap::new(); d]; d];
            for i in 0..d {
                for j in 0..d {
                    if i == j {
                        mat[i][j].insert([1, 0, 0], vec![fld.one()]);
                    }
                    if !c1[i][j].is_empty() {
                        mat[i][j].insert([0, 1, 0], c1[i][j].clone());
                    }
                    if !c2[i][j].is_empty() {
                        mat[i][j].insert([0, 0, 1], c2[i][j].clone());
                    }
                }
            }

            let det_map = match d {
                1 => mat[0][0].clone(),
                2 => {
                    let p1 = sym_mul(&mat[0][0], &mat[1][1], ops);
                    let p2 = sym_mul(&mat[0][1], &mat[1][0], ops);
                    sym_sub(&p1, &p2, ops)
                }
                3 => {
                    let minor = |c0: usize, c1: usize, ops: &mut FieldOpCounts| {
                        let p1 = sym_mul(&mat[1][c0], &mat[2][c1], ops);
                        let p2 = sym_mul(&mat[1][c1], &mat[2][c0], ops);
                        sym_sub(&p1, &p2, ops)
                    };
                    let m0 = minor(1, 2, ops);
                    let m1 = minor(0, 2, ops);
                    let m2 = minor(0, 1, ops);
                    let t0 = sym_mul(&mat[0][0], &m0, ops);
                    let t1 = sym_mul(&mat[0][1], &m1, ops);
                    let t2 = sym_mul(&mat[0][2], &m2, ops);
                    sym_add(&sym_sub(&t0, &t1, ops), &t2, ops)
                }
                4 => {
                    let minor2 =
                        |r0: usize, r1: usize, c0: usize, c1: usize, ops: &mut FieldOpCounts| {
                            let p1 = sym_mul(&mat[r0][c0], &mat[r1][c1], ops);
                            let p2 = sym_mul(&mat[r0][c1], &mat[r1][c0], ops);
                            sym_sub(&p1, &p2, ops)
                        };
                    let m01 = minor2(0, 1, 0, 1, ops);
                    let m02 = minor2(0, 1, 0, 2, ops);
                    let m03 = minor2(0, 1, 0, 3, ops);
                    let m12 = minor2(0, 1, 1, 2, ops);
                    let m13 = minor2(0, 1, 1, 3, ops);
                    let m23 = minor2(0, 1, 2, 3, ops);

                    let n01 = minor2(2, 3, 0, 1, ops);
                    let n02 = minor2(2, 3, 0, 2, ops);
                    let n03 = minor2(2, 3, 0, 3, ops);
                    let n12 = minor2(2, 3, 1, 2, ops);
                    let n13 = minor2(2, 3, 1, 3, ops);
                    let n23 = minor2(2, 3, 2, 3, ops);

                    let t1 = sym_mul(&m01, &n23, ops);
                    let t2 = sym_mul(&m02, &n13, ops);
                    let t3 = sym_mul(&m03, &n12, ops);
                    let t4 = sym_mul(&m12, &n03, ops);
                    let t5 = sym_mul(&m13, &n02, ops);
                    let t6 = sym_mul(&m23, &n01, ops);

                    let mut acc = sym_sub(&t1, &t2, ops);
                    acc = sym_add(&acc, &t3, ops);
                    acc = sym_add(&acc, &t4, ops);
                    acc = sym_sub(&acc, &t5, ops);
                    sym_add(&acc, &t6, ops)
                }
                _ => unreachable!(),
            };

            HomogeneousQuadResBasis {
                terms: det_map.into_iter().collect(),
            }
        }

        // ── Multi-Radix 1D Symmetric Subtree Component & Engine ──

        #[derive(Clone, Debug)]
        pub struct SymmetricSubtreeComponent<E: Copy + PartialEq> {
            pub k: usize,
            pub d_u: usize,
            /// Monic 1D symmetric subtree divisor polynomial `M_k(S)` (`deg = D_k`, e.g., `C(|V|, k)`).
            pub elim_m: Vec<E>,
            /// Elementary symmetric polynomials `[s_1(S), ..., s_k(S)]` in `F[S]_{< D_k}`.
            pub s_hats: Vec<Vec<E>>,
            /// Monic Semaev subtree polynomial `U^{d_u} + sum_{j=0}^{d_u - 1} f_j(S) U^j` (`monic_tail = [f_0, ..., f_{d_u - 1}]`).
            pub monic_semaev_tail: Vec<Vec<E>>,
            /// For `KaratsubaNewtonRecip` & `NttNewtonRecipHalfGcd`:
            /// Subproduct tree `T_k` of `M_k(S)` (with Newton reciprocals, cached NTTs, and barycentric weights).
            pub s_tree: Option<SubproductTree<E>>,
            /// Homogeneous companion-resultant basis in `Q_R` for Stage-A `K_R(S_R; U_L)`.
            pub right_res_basis: Option<HomogeneousQuadResBasis<E>>,
            /// Leaf monic polynomials `F_L(sigma_l; U_L)` (`deg = d_u`) + univariate tree `U_L` for Stage-B remaindering.
            pub left_leaf_polys_u: Vec<Vec<E>>,
            pub left_u_tree: Option<PolySubproductTree<E>>,
        }

        #[derive(Clone, Debug)]
        pub struct MultiRadixResultantStats {
            pub arm_name: &'static str,
            pub shape_label: String,
            pub radices: Vec<usize>,
            pub v_size: usize,
            pub m: usize,
            pub m_left: usize,
            pub m_right: usize,
            pub deg_m_left: usize,
            pub deg_m_right: usize,
            pub right_deg_ul_bound: usize,
            pub setup_ops: FieldOpCounts,
            pub setup_ms: f64,
        }

        #[derive(Clone, Debug)]
        pub struct MultiRadixResultantEngine<F: ConeField> {
            pub fld: F,
            pub arm: ResultantArm,
            pub ntt_plan: Option<MultiPrimeNttPlan>,
            pub curve_a: F::Elem,
            pub curve_b: F::Elem,
            pub alpha: F::Elem,
            pub beta: F::Elem,
            pub c_top: F::Elem,
            pub radices: Vec<usize>,
            pub m: usize,
            pub m_left: usize,
            pub m_right: usize,
            pub left_comps: Vec<SymmetricSubtreeComponent<F::Elem>>,
            pub right_comps: Vec<SymmetricSubtreeComponent<F::Elem>>,
            pub right_deg_ul_bound: usize,
            pub stats: MultiRadixResultantStats,
        }

        #[derive(Clone, Debug)]
        pub struct MultiRadixQueryOutcome<E: Copy + PartialEq> {
            pub timed_out: bool,
            pub g_r_ul: Vec<E>,
            pub c_elim_first: Vec<E>,
            pub g_hit_first: Vec<E>,
            pub candidate_x_tuples: Vec<Vec<E>>,
            pub actual_g_r_deg: usize,
            pub max_gcd_deg: usize,
            pub query_ops: FieldOpCounts,
        }

        /// Extract `V_z = {z_0 in F : D_{d_{L-1}}(... D_{d_0}(z_0)) = c_top}` purely algebraically by
        /// Cantor-Zassenhaus root extraction down the multi-radix Dickson tower (100% charged in `ops`!).
        fn extract_dickson_fiber_roots_counted<F: ConeField>(
            radices: &[usize],
            c_top: F::Elem,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            let mut current_targets = vec![c_top];
            for (lvl_rev, &d) in radices.iter().rev().enumerate() {
                let d_poly = dickson_poly_1d_generic(d, fld, ops);
                let mut next_targets = Vec::with_capacity(current_targets.len() * d);
                for (idx, &rhs) in current_targets.iter().enumerate() {
                    let mut eq = d_poly.clone();
                    if eq.is_empty() {
                        eq.push(fld.neg(rhs));
                    } else {
                        ops.adds += 1;
                        eq[0] = fld.sub(eq[0], rhs);
                    }
                    up_trim(&mut eq, fld);
                    let seed = 0xD1CC_5040_2026u64
                        ^ ((lvl_rev as u64) << 24)
                        ^ ((d as u64) << 12)
                        ^ (idx as u64);
                    let roots = fld.poly_roots_counted(&eq, seed, ops);
                    next_targets.extend(roots);
                }
                current_targets = next_targets;
            }
            current_targets.sort();
            current_targets.dedup();
            let expected: usize = radices.iter().copied().product();
            assert_eq!(
                current_targets.len(),
                expected,
                "Algebraic multi-radix Dickson root cascade expected {expected} roots, got {}",
                current_targets.len()
            );
            current_targets
        }

        /// Partition raw subset records `(s_vec, monic_tail)` into 1 (generically) or more collision-free
        /// separating coordinates `S = s_1 + kappa_2 s_2 + kappa_3 s_3`!
        fn partition_collision_free_subsets<F: ConeField>(
            k: usize,
            subsets: Vec<(Vec<F::Elem>, Vec<F::Elem>)>,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<(Vec<F::Elem>, Vec<Vec<F::Elem>>, Vec<Vec<F::Elem>>)> {
            if subsets.is_empty() {
                return Vec::new();
            }
            if k == 1 {
                let mut pts = Vec::with_capacity(subsets.len());
                let mut s1 = Vec::with_capacity(subsets.len());
                let mut f0 = Vec::with_capacity(subsets.len());
                for (sv, fv) in subsets {
                    pts.push(sv[0]);
                    s1.push(sv[0]);
                    f0.push(fv[0]);
                }
                return vec![(pts, vec![s1], vec![f0])];
            }

            let mut remaining = subsets;
            let mut groups = Vec::new();
            let mut kappa_seed = 1u64;

            while !remaining.is_empty() {
                let n_rem = remaining.len();
                let mut chosen_sigmas: Option<Vec<F::Elem>> = None;

                // Deterministic collision-free linear form search:
                // For k == 2: `S = s_1 + c2 * s_2` (`c2 = 1, 2, ...`, incrementing by `+ s_2` per step!).
                // For k == 3: outer `c2 in 1..=16`, inner `c3` incrementing by `+ s_3` per step (`0` extra muls per inner step!).
                if k == 2 {
                    let mut cur_s: Vec<F::Elem> = remaining.iter().map(|(sv, _)| sv[0]).collect();
                    for _try_c2 in 1..=256u64 {
                        for (idx, (sv, _)) in remaining.iter().enumerate() {
                            if !fld.is_zero(sv[1]) {
                                ops.adds += 1;
                                cur_s[idx] = fld.add(cur_s[idx], sv[1]);
                            }
                        }
                        let mut sorted = cur_s.clone();
                        sorted.sort();
                        if sorted.windows(2).all(|w| w[0] != w[1]) {
                            chosen_sigmas = Some(cur_s);
                            break;
                        }
                    }
                } else {
                    'outer3: for c2_u64 in 1..=24u64 {
                        let c2 = fld.from_u64(kappa_seed.wrapping_add(c2_u64 - 1));
                        let mut cur_s: Vec<F::Elem> = Vec::with_capacity(n_rem);
                        for (sv, _) in &remaining {
                            ops.muls += 1;
                            ops.adds += 1;
                            cur_s.push(fld.add(sv[0], fld.mul(c2, sv[1])));
                        }
                        for _try_c3 in 1..=192u64 {
                            for (idx, (sv, _)) in remaining.iter().enumerate() {
                                if !fld.is_zero(sv[2]) {
                                    ops.adds += 1;
                                    cur_s[idx] = fld.add(cur_s[idx], sv[2]);
                                }
                            }
                            let mut sorted = cur_s.clone();
                            sorted.sort();
                            if sorted.windows(2).all(|w| w[0] != w[1]) {
                                chosen_sigmas = Some(cur_s);
                                break 'outer3;
                            }
                        }
                    }
                }

                if let Some(sigmas) = chosen_sigmas {
                    let d_u = remaining[0].1.len();
                    let mut s_cols = vec![Vec::with_capacity(n_rem); k];
                    let mut f_cols = vec![Vec::with_capacity(n_rem); d_u];
                    for (sv, fv) in remaining {
                        for j in 0..k {
                            s_cols[j].push(sv[j]);
                        }
                        for j in 0..d_u {
                            f_cols[j].push(fv[j]);
                        }
                    }
                    groups.push((sigmas, s_cols, f_cols));
                    break;
                }

                // Fallback when `p` is tiny (`D_k` near/above birthday threshold of `p`):
                // Greedily extract maximal distinct-sigma batch and peel colliding residuals into next component!
                let c2 = fld.from_u64(kappa_seed + 7);
                let c3 = fld.from_u64(kappa_seed + 19);
                kappa_seed += 31;
                let d_u = remaining[0].1.len();
                let mut seen = BTreeMap::new();
                let mut sigmas = Vec::new();
                let mut s_cols = vec![Vec::new(); k];
                let mut f_cols = vec![Vec::new(); d_u];
                let mut spill = Vec::new();

                for (sv, fv) in remaining {
                    let mut sig = sv[0];
                    if k >= 2 {
                        ops.muls += 1;
                        ops.adds += 1;
                        sig = fld.add(sig, fld.mul(c2, sv[1]));
                    }
                    if k >= 3 {
                        ops.muls += 1;
                        ops.adds += 1;
                        sig = fld.add(sig, fld.mul(c3, sv[2]));
                    }
                    if seen.insert(sig, ()).is_none() {
                        sigmas.push(sig);
                        for j in 0..k {
                            s_cols[j].push(sv[j]);
                        }
                        for j in 0..d_u {
                            f_cols[j].push(fv[j]);
                        }
                    } else {
                        spill.push((sv, fv));
                    }
                }
                groups.push((sigmas, s_cols, f_cols));
                remaining = spill;
            }
            groups
        }

        #[allow(clippy::too_many_arguments)]
        fn build_symmetric_components<F: ConeField>(
            k: usize,
            z_roots: &[F::Elem],
            curve_a: F::Elem,
            curve_b: F::Elem,
            alpha: F::Elem,
            beta: F::Elem,
            need_left: bool,
            need_right: bool,
            arm: ResultantArm,
            ntt: Option<&MultiPrimeNttPlan>,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<SymmetricSubtreeComponent<F::Elem>> {
            let n = z_roots.len();
            assert!((1..=3).contains(&k) && n >= k);
            let x_roots: Vec<F::Elem> = z_roots
                .iter()
                .map(|&z| {
                    ops.muls += 1;
                    ops.adds += 1;
                    fld.add(fld.mul(alpha, z), beta)
                })
                .collect();

            // Group raw `(s_vec, raw_semaev_u)` by exact `U`-degree `d_u` (`1` for k=1, `2` for k=2, `4` generically for k=3)
            let mut by_du: BTreeMap<usize, Vec<(Vec<F::Elem>, Vec<F::Elem>)>> = BTreeMap::new();

            if k == 1 {
                for i in 0..n {
                    let raw_u = vec![fld.neg(x_roots[i]), fld.one()];
                    by_du.entry(1).or_default().push((vec![z_roots[i]], raw_u));
                }
            } else if k == 2 {
                for i in 0..n {
                    for j in (i + 1)..n {
                        ops.adds += 1;
                        ops.muls += 1;
                        let s1 = fld.add(z_roots[i], z_roots[j]);
                        let s2 = fld.mul(z_roots[i], z_roots[j]);
                        let raw_u = eval_semaev_s3_coeffs_u(
                            x_roots[i], x_roots[j], curve_a, curve_b, fld, ops,
                        );
                        assert!(raw_u.len() >= 2);
                        by_du
                            .entry(raw_u.len() - 1)
                            .or_default()
                            .push((vec![s1, s2], raw_u));
                    }
                }
            } else {
                for i in 0..n {
                    for j in (i + 1)..n {
                        ops.adds += 1;
                        ops.muls += 1;
                        let sum_ij = fld.add(z_roots[i], z_roots[j]);
                        let prod_ij = fld.mul(z_roots[i], z_roots[j]);
                        for l in (j + 1)..n {
                            ops.adds += 2;
                            ops.muls += 2;
                            let s1 = fld.add(sum_ij, z_roots[l]);
                            let s2 = fld.add(prod_ij, fld.mul(sum_ij, z_roots[l]));
                            let s3 = fld.mul(prod_ij, z_roots[l]);
                            let raw_u = eval_semaev_s4_coeffs_u(
                                x_roots[i], x_roots[j], x_roots[l], curve_a, curve_b, fld, ops,
                            );
                            assert!(raw_u.len() >= 2);
                            by_du
                                .entry(raw_u.len() - 1)
                                .or_default()
                                .push((vec![s1, s2, s3], raw_u));
                        }
                    }
                }
            }

            let poly_mode = arm.poly_mode();
            let mut comps = Vec::new();

            for (d_u, raw_records) in by_du.into_iter().rev() {
                // Batch-invert all leading `U^{d_u}` coefficients in ONE Montgomery batch inversion!
                let lcs: Vec<F::Elem> = raw_records.iter().map(|(_, u)| u[d_u]).collect();
                let mut inv_lcs = vec![fld.zero(); lcs.len()];
                let mut pref = Vec::new();
                let mut nu = Vec::new();
                let ok =
                    montgomery_batch_inv_counted(&lcs, &mut inv_lcs, &mut pref, &mut nu, fld, ops);
                assert!(ok, "leading U^{d_u} coefficient must be non-zero");

                let monic_records: Vec<(Vec<F::Elem>, Vec<F::Elem>)> = raw_records
                    .into_iter()
                    .zip(inv_lcs)
                    .map(|((sv, u), inv_lc)| {
                        let mut tail = Vec::with_capacity(d_u);
                        for &c in &u[..d_u] {
                            if fld.is_zero(c) {
                                tail.push(fld.zero());
                            } else if fld.is_one(inv_lc) {
                                tail.push(c);
                            } else {
                                ops.muls += 1;
                                tail.push(fld.mul(c, inv_lc));
                            }
                        }
                        (sv, tail)
                    })
                    .collect();

                let part_groups = partition_collision_free_subsets(k, monic_records, fld, ops);
                for (sigmas, s_cols, f_cols) in part_groups {
                    if arm == ResultantArm::FrozenR3Schoolbook {
                        let mut elim_m = vec![fld.one()];
                        for &sig in &sigmas {
                            let lin = vec![fld.neg(sig), fld.one()];
                            elim_m = up_mul_schoolbook(&elim_m, &lin, fld, ops);
                        }
                        let s_hats: Vec<Vec<F::Elem>> = s_cols
                            .iter()
                            .map(|ys| newton_interpolate_1d_schoolbook(&sigmas, ys, fld, ops))
                            .collect();
                        let monic_semaev_tail: Vec<Vec<F::Elem>> = f_cols
                            .iter()
                            .map(|ys| newton_interpolate_1d_schoolbook(&sigmas, ys, fld, ops))
                            .collect();

                        comps.push(SymmetricSubtreeComponent {
                            k,
                            d_u,
                            elim_m,
                            s_hats,
                            monic_semaev_tail,
                            s_tree: None,
                            right_res_basis: None,
                            left_leaf_polys_u: Vec::new(),
                            left_u_tree: None,
                        });
                    } else {
                        let s_tree =
                            SubproductTree::build(sigmas.clone(), poly_mode, ntt, fld, ops);
                        let elim_m = s_tree.root_modulus().modulus.clone();
                        let s_hats: Vec<Vec<F::Elem>> = s_cols
                            .iter()
                            .map(|ys| s_tree.lagrange_interpolate(ys, poly_mode, ntt, fld, ops))
                            .collect();
                        let monic_semaev_tail: Vec<Vec<F::Elem>> = f_cols
                            .iter()
                            .map(|ys| s_tree.lagrange_interpolate(ys, poly_mode, ntt, fld, ops))
                            .collect();

                        let right_res_basis = if need_right {
                            Some(build_companion_res_basis(
                                &monic_semaev_tail,
                                s_tree.root_modulus(),
                                poly_mode,
                                ntt,
                                fld,
                                ops,
                            ))
                        } else {
                            None
                        };

                        let (left_leaf_polys_u, left_u_tree) = if need_left {
                            // Build univariate subproduct tree `U_L` over `F_L(sigma_l; U_L)` (`deg = d_u`)
                            // evaluated down `T_L` purely from `monic_semaev_tail`!
                            let eval_cols: Vec<Vec<F::Elem>> = monic_semaev_tail
                                .iter()
                                .map(|fj| s_tree.multipoint_eval(fj, poly_mode, ntt, fld, ops))
                                .collect();
                            let n_pts = sigmas.len();
                            let mut leaf_polys = Vec::with_capacity(n_pts);
                            for idx in 0..n_pts {
                                let mut lp = Vec::with_capacity(d_u + 1);
                                for col in &eval_cols {
                                    lp.push(col[idx]);
                                }
                                lp.push(fld.one());
                                leaf_polys.push(lp);
                            }
                            let u_tree = PolySubproductTree::build(
                                &leaf_polys,
                                false,
                                poly_mode,
                                ntt,
                                fld,
                                ops,
                            );
                            (leaf_polys, Some(u_tree))
                        } else {
                            (Vec::new(), None)
                        };

                        comps.push(SymmetricSubtreeComponent {
                            k,
                            d_u,
                            elim_m,
                            s_hats,
                            monic_semaev_tail,
                            s_tree: Some(s_tree),
                            right_res_basis,
                            left_leaf_polys_u,
                            left_u_tree,
                        });
                    }
                }
            }
            comps
        }

        impl<F: ConeField> MultiRadixResultantEngine<F> {
            #[allow(clippy::too_many_arguments)]
            pub fn build(
                fld: F,
                arm: ResultantArm,
                curve_a: F::Elem,
                curve_b: F::Elem,
                alpha: F::Elem,
                beta: F::Elem,
                c_top: F::Elem,
                radices: Vec<usize>,
                m: usize,
            ) -> Self {
                assert!(
                    (3..=6).contains(&m),
                    "MultiRadixResultantEngine supports m in 3..=6"
                );
                let t0 = Instant::now();
                let m_left = m.div_ceil(2);
                let m_right = m - m_left;
                let mut setup_ops = FieldOpCounts::default();

                let ntt_plan = if arm == ResultantArm::NttNewtonRecipHalfGcd {
                    Some(MultiPrimeNttPlan::new(fld.ntt_prime_count()))
                } else {
                    None
                };

                let z_roots =
                    extract_dickson_fiber_roots_counted(&radices, c_top, &fld, &mut setup_ops);
                let v_size = z_roots.len();

                let (left_comps, right_comps) = if m_left == m_right {
                    let both = build_symmetric_components(
                        m_left,
                        &z_roots,
                        curve_a,
                        curve_b,
                        alpha,
                        beta,
                        true,
                        true,
                        arm,
                        ntt_plan.as_ref(),
                        &fld,
                        &mut setup_ops,
                    );
                    (both.clone(), both)
                } else {
                    let lc = build_symmetric_components(
                        m_left,
                        &z_roots,
                        curve_a,
                        curve_b,
                        alpha,
                        beta,
                        true,
                        false,
                        arm,
                        ntt_plan.as_ref(),
                        &fld,
                        &mut setup_ops,
                    );
                    let rc = build_symmetric_components(
                        m_right,
                        &z_roots,
                        curve_a,
                        curve_b,
                        alpha,
                        beta,
                        false,
                        true,
                        arm,
                        ntt_plan.as_ref(),
                        &fld,
                        &mut setup_ops,
                    );
                    (lc, rc)
                };

                let deg_m_left: usize = left_comps.iter().map(|c| c.elim_m.len() - 1).sum();
                let deg_m_right: usize = right_comps.iter().map(|c| c.elim_m.len() - 1).sum();
                let right_deg_ul_bound: usize = right_comps
                    .iter()
                    .map(|c| 2 * c.d_u * (c.elim_m.len() - 1))
                    .sum();

                let setup_ms = t0.elapsed().as_secs_f64() * 1000.0;
                let stats = MultiRadixResultantStats {
                    arm_name: arm.name(),
                    shape_label: format_radix_label(&radices),
                    radices: radices.clone(),
                    v_size,
                    m,
                    m_left,
                    m_right,
                    deg_m_left,
                    deg_m_right,
                    right_deg_ul_bound,
                    setup_ops,
                    setup_ms,
                };

                Self {
                    fld,
                    arm,
                    ntt_plan,
                    curve_a,
                    curve_b,
                    alpha,
                    beta,
                    c_top,
                    radices,
                    m,
                    m_left,
                    m_right,
                    left_comps,
                    right_comps,
                    right_deg_ul_bound,
                    stats,
                }
            }

            pub fn solve_abscissae_at_xr(&self, x_r: F::Elem) -> MultiRadixQueryOutcome<F::Elem> {
                self.solve_abscissae_at_xr_with_budget(x_r, None)
            }

            pub fn solve_abscissae_at_xr_with_budget(
                &self,
                x_r: F::Elem,
                budget: Option<Duration>,
            ) -> MultiRadixQueryOutcome<F::Elem> {
                let start = Instant::now();
                let fld = &self.fld;
                let mut ops = FieldOpCounts::default();

                if self.arm == ResultantArm::FrozenR3Schoolbook {
                    return self.solve_schoolbook_at_xr(x_r, budget, start, &mut ops);
                }

                let poly_mode = self.arm.poly_mode();
                let ntt = self.ntt_plan.as_ref();
                let two = fld.from_u64(2);
                let four = fld.from_u64(4);
                let two_b = fld.mul(two, self.curve_b);
                let four_b = fld.mul(four, self.curve_b);
                let neg_two = fld.neg(two);
                ops.muls += 2;

                // ── Stage A: Build scalar root quadratics `g_0(U_L), g_1(U_L), g_2(U_L) in F[U_L]` ──
                // `S_3(U_L, x_R, U_R) = g_2(U_L) U_R^2 + g_1(U_L) U_R + g_0(U_L)`:
                let xr_sq = fld.mul(x_r, x_r);
                let g2_ul = vec![xr_sq, fld.neg(fld.mul(two, x_r)), fld.one()];
                let g1_ul = vec![
                    fld.mul(neg_two, fld.add(fld.mul(self.curve_a, x_r), two_b)),
                    fld.mul(neg_two, fld.add(xr_sq, self.curve_a)),
                    fld.mul(neg_two, x_r),
                ];
                let g0_ul = vec![
                    fld.sub(fld.mul(self.curve_a, self.curve_a), fld.mul(four_b, x_r)),
                    fld.neg(fld.add(fld.mul(two, fld.mul(self.curve_a, x_r)), four_b)),
                    xr_sq,
                ];
                ops.muls += 11;
                ops.adds += 5;

                let mut comp_g_polys = Vec::with_capacity(self.right_comps.len());
                for rc in &self.right_comps {
                    let d_r = rc.d_u;
                    let s_tree_r = rc.s_tree.as_ref().unwrap();
                    let basis = rc.right_res_basis.as_ref().unwrap();

                    // Precompute powers `g0^e, g1^e, g2^e` (`e <= d_r <= 4`) in `F[U_L]`
                    let mut p0 = vec![vec![fld.one()]];
                    let mut p1 = vec![vec![fld.one()]];
                    let mut p2 = vec![vec![fld.one()]];
                    for e in 1..=d_r {
                        p0.push(up_mul_schoolbook(&p0[e - 1], &g0_ul, fld, &mut ops));
                        p1.push(up_mul_schoolbook(&p1[e - 1], &g1_ul, fld, &mut ops));
                        p2.push(up_mul_schoolbook(&p2[e - 1], &g2_ul, fld, &mut ops));
                    }

                    // Assemble `K_R(S_R; U_L) = sum_{l=0}^{2*d_r} k_l(S_R) U_L^l in Q_R[U_L]`
                    let deg_k_ul = 2 * d_r;
                    let d_comp = rc.elim_m.len() - 1;
                    let mut k_coeffs_s: Vec<Vec<F::Elem>> =
                        (0..=deg_k_ul).map(|_| vec![fld.zero(); d_comp]).collect();

                    for &([e0, e1, e2], ref coeff_s) in &basis.terms {
                        let g01 =
                            up_mul_schoolbook(&p0[e0 as usize], &p1[e1 as usize], fld, &mut ops);
                        let g012 = up_mul_schoolbook(&g01, &p2[e2 as usize], fld, &mut ops);
                        for (l, &scalar_ul) in g012.iter().enumerate() {
                            if fld.is_zero(scalar_ul) {
                                continue;
                            }
                            let row = &mut k_coeffs_s[l];
                            let s_one = fld.is_one(scalar_ul);
                            for (idx_s, &cs) in coeff_s.iter().enumerate() {
                                if fld.is_zero(cs) {
                                    continue;
                                }
                                let term = if s_one {
                                    cs
                                } else if fld.is_one(cs) {
                                    scalar_ul
                                } else {
                                    ops.muls += 1;
                                    fld.mul(scalar_ul, cs)
                                };
                                if fld.is_zero(row[idx_s]) {
                                    row[idx_s] = term;
                                } else {
                                    ops.adds += 1;
                                    row[idx_s] = fld.add(row[idx_s], term);
                                }
                            }
                        }
                    }
                    for row in &mut k_coeffs_s {
                        up_trim(row, fld);
                    }

                    // Multipoint-evaluate `k_0(S_R), ..., k_{2*d_r}(S_R)` down `T_R` via Newton-reciprocal + NTT/Karatsuba!
                    let evals_by_l: Vec<Vec<F::Elem>> = k_coeffs_s
                        .iter()
                        .map(|kl| s_tree_r.multipoint_eval(kl, poly_mode, ntt, fld, &mut ops))
                        .collect();

                    let mut leaf_ul_polys = Vec::with_capacity(d_comp);
                    for r_idx in 0..d_comp {
                        let mut poly_ul = Vec::with_capacity(deg_k_ul + 1);
                        for eval_col in &evals_by_l {
                            poly_ul.push(eval_col[r_idx]);
                        }
                        up_trim(&mut poly_ul, fld);
                        leaf_ul_polys.push(poly_ul);
                    }

                    let g_comp =
                        product_tree_multiply(&leaf_ul_polys, poly_mode, ntt, fld, &mut ops);
                    comp_g_polys.push(g_comp);
                }

                let mut g_r_ul =
                    product_tree_multiply(&comp_g_polys, poly_mode, ntt, fld, &mut ops);
                let actual_g_r_deg = g_r_ul.len().saturating_sub(1);
                up_make_monic(&mut g_r_ul, fld, &mut ops);

                if g_r_ul.is_empty() {
                    return MultiRadixQueryOutcome {
                        timed_out: false,
                        g_r_ul,
                        c_elim_first: Vec::new(),
                        g_hit_first: Vec::new(),
                        candidate_x_tuples: Vec::new(),
                        actual_g_r_deg: 0,
                        max_gcd_deg: 0,
                        query_ops: ops,
                    };
                }

                // ── Stage B: Divide-and-Conquer Remainder Tree on `U_L` + Leaf Bezout + Fast Lagrange + Half-GCD ──
                let mut max_gcd_deg = 0usize;
                let mut hits_by_comp: Vec<(usize, Vec<F::Elem>)> = Vec::new();
                let mut c_elim_first = Vec::new();
                let mut g_hit_first = Vec::new();

                for (lc_idx, lc) in self.left_comps.iter().enumerate() {
                    let s_tree_l = lc.s_tree.as_ref().unwrap();
                    let u_tree_l = lc.left_u_tree.as_ref().unwrap();
                    let rems_at_leaves =
                        u_tree_l.remainders_at_leaves(&g_r_ul, poly_mode, ntt, fld, &mut ops);

                    let mut c_vals = Vec::with_capacity(rems_at_leaves.len());
                    for (ell_idx, rem_ul) in rems_at_leaves.iter().enumerate() {
                        let f_tail = &lc.left_leaf_polys_u[ell_idx][..lc.d_u];
                        let cv = bezout_resultant_monic_scalar(f_tail, rem_ul, fld, &mut ops);
                        c_vals.push(cv);
                    }

                    let c_elim_w =
                        s_tree_l.lagrange_interpolate(&c_vals, poly_mode, ntt, fld, &mut ops);
                    let g_hit = up_fast_gcd(&lc.elim_m, &c_elim_w, poly_mode, ntt, fld, &mut ops);
                    if lc_idx == 0 {
                        c_elim_first = c_elim_w;
                        g_hit_first = g_hit.clone();
                    }
                    let g_deg = g_hit.len().saturating_sub(1);
                    max_gcd_deg = max_gcd_deg.max(g_deg);
                    if g_deg >= 1 {
                        hits_by_comp.push((lc_idx, g_hit));
                    }
                }

                if hits_by_comp.is_empty() {
                    return MultiRadixQueryOutcome {
                        timed_out: false,
                        g_r_ul,
                        c_elim_first,
                        g_hit_first,
                        candidate_x_tuples: Vec::new(),
                        actual_g_r_deg,
                        max_gcd_deg: 0,
                        query_ops: ops,
                    };
                }

                let candidate_x_tuples =
                    self.extract_sat_backsub(x_r, &g_r_ul, hits_by_comp, poly_mode, &mut ops);

                MultiRadixQueryOutcome {
                    timed_out: false,
                    g_r_ul,
                    c_elim_first,
                    g_hit_first,
                    candidate_x_tuples,
                    actual_g_r_deg,
                    max_gcd_deg,
                    query_ops: ops,
                }
            }

            fn solve_schoolbook_at_xr(
                &self,
                x_r: F::Elem,
                budget: Option<Duration>,
                start: Instant,
                ops: &mut FieldOpCounts,
            ) -> MultiRadixQueryOutcome<F::Elem> {
                let fld = &self.fld;
                let two = fld.from_u64(2);
                let four = fld.from_u64(4);
                let two_b = fld.mul(two, self.curve_b);
                let four_b = fld.mul(four, self.curve_b);
                ops.muls += 2;

                // Stage A (`Frozen_R3_Schoolbook`): evaluate `Res_{S_R}(M_R, K_R(.; xi))` at `deg_ul + 1` points
                // via fraction-free PRS + Montgomery-batched Newton interpolation!
                let need_pts = self.right_deg_ul_bound + 1;
                let mut xi_list = Vec::with_capacity(need_pts);
                let mut g0_raw = Vec::with_capacity(need_pts);
                let mut g1_raw = Vec::with_capacity(need_pts);
                let mut g2_raw = Vec::with_capacity(need_pts);

                let mut cand = 1u64;
                while xi_list.len() < need_pts {
                    let xi = fld.from_u64(cand);
                    cand += 1;
                    ops.adds += 1;
                    let diff = fld.sub(xi, x_r);
                    if fld.is_zero(diff) {
                        continue;
                    }
                    ops.muls += 1;
                    let g2 = fld.mul(diff, diff);

                    ops.adds += 1;
                    let sum = fld.add(xi, x_r);
                    ops.muls += 1;
                    let prod = fld.mul(xi, x_r);
                    ops.adds += 1;
                    let p_plus_a = fld.add(prod, self.curve_a);
                    ops.muls += 1;
                    let inner1 = fld.mul(sum, p_plus_a);
                    ops.adds += 1;
                    let inner = fld.add(inner1, two_b);
                    ops.muls += 1;
                    let g1 = fld.neg(fld.mul(two, inner));

                    ops.adds += 1;
                    let p_minus_a = fld.sub(prod, self.curve_a);
                    ops.muls += 2;
                    let pma2 = fld.mul(p_minus_a, p_minus_a);
                    let fb_sum = fld.mul(four_b, sum);
                    ops.adds += 1;
                    let g0 = fld.sub(pma2, fb_sum);

                    xi_list.push(xi);
                    g0_raw.push(g0);
                    g1_raw.push(g1);
                    g2_raw.push(g2);
                }

                let mut inv_g2 = vec![fld.zero(); need_pts];
                let mut pref = Vec::new();
                let mut nonunit = Vec::new();
                let ok = montgomery_batch_inv_counted(
                    &g2_raw,
                    &mut inv_g2,
                    &mut pref,
                    &mut nonunit,
                    fld,
                    ops,
                );
                assert!(ok);

                let mut tot_nums = Vec::with_capacity(need_pts);
                let mut tot_dens = Vec::with_capacity(need_pts);

                for idx in 0..need_pts {
                    if (idx & 15) == 0 && budget.is_some_and(|b| start.elapsed() > b) {
                        return MultiRadixQueryOutcome {
                            timed_out: true,
                            g_r_ul: Vec::new(),
                            c_elim_first: Vec::new(),
                            g_hit_first: Vec::new(),
                            candidate_x_tuples: Vec::new(),
                            actual_g_r_deg: 0,
                            max_gcd_deg: 0,
                            query_ops: *ops,
                        };
                    }
                    let ig2 = inv_g2[idx];
                    ops.muls += 2;
                    let bg1 = fld.mul(g1_raw[idx], ig2);
                    let bg0 = fld.mul(g0_raw[idx], ig2);

                    let mut acc_num = fld.one();
                    let mut acc_den = fld.one();

                    for rc in &self.right_comps {
                        let d_u_r = rc.d_u;
                        let d_comp = rc.elim_m.len() - 1;
                        let mut r_ur: Vec<Vec<F::Elem>> = Vec::with_capacity(d_u_r + 1);
                        r_ur.extend(rc.monic_semaev_tail.iter().cloned());
                        r_ur.push(vec![fld.one()]);

                        while r_ur.len() >= 3 {
                            let shift = r_ur.len() - 3;
                            let top = r_ur.pop().unwrap();
                            if !top.is_empty() {
                                if !fld.is_zero(bg1) {
                                    let s1 = up_scale(&top, bg1, fld, ops);
                                    r_ur[shift + 1] = up_sub(&r_ur[shift + 1], &s1, fld, ops);
                                }
                                if !fld.is_zero(bg0) {
                                    let s0 = up_scale(&top, bg0, fld, ops);
                                    r_ur[shift] = up_sub(&r_ur[shift], &s0, fld, ops);
                                }
                            }
                        }
                        let a0 = r_ur.first().cloned().unwrap_or_default();
                        let a1 = r_ur.get(1).cloned().unwrap_or_default();

                        let a0_sq = up_divrem_schoolbook(
                            &up_mul_schoolbook(&a0, &a0, fld, ops),
                            &rc.elim_m,
                            fld,
                            ops,
                        )
                        .1;
                        let mut kw = a0_sq;
                        if !a1.is_empty() {
                            if !fld.is_zero(bg1) && !a0.is_empty() {
                                let a0a1 = up_divrem_schoolbook(
                                    &up_mul_schoolbook(&a0, &a1, fld, ops),
                                    &rc.elim_m,
                                    fld,
                                    ops,
                                )
                                .1;
                                let t_mid = up_scale(&a0a1, bg1, fld, ops);
                                kw = up_sub(&kw, &t_mid, fld, ops);
                            }
                            if !fld.is_zero(bg0) {
                                let a1_sq = up_divrem_schoolbook(
                                    &up_mul_schoolbook(&a1, &a1, fld, ops),
                                    &rc.elim_m,
                                    fld,
                                    ops,
                                )
                                .1;
                                let t_end = up_scale(&a1_sq, bg0, fld, ops);
                                kw = up_add(&kw, &t_end, fld, ops);
                            }
                        }

                        let (rn, rd) = up_resultant_frac_schoolbook(&rc.elim_m, &kw, fld, ops);
                        if fld.is_zero(rn) {
                            acc_num = fld.zero();
                            acc_den = fld.one();
                            break;
                        }
                        let g2_pow = elem_pow(g2_raw[idx], d_u_r * d_comp, fld, ops);
                        ops.muls += 3;
                        acc_num = fld.mul(acc_num, fld.mul(rn, g2_pow));
                        acc_den = fld.mul(acc_den, rd);
                    }
                    tot_nums.push(acc_num);
                    tot_dens.push(acc_den);
                }

                let mut inv_tot_dens = vec![fld.zero(); need_pts];
                let ok2 = montgomery_batch_inv_counted(
                    &tot_dens,
                    &mut inv_tot_dens,
                    &mut pref,
                    &mut nonunit,
                    fld,
                    ops,
                );
                assert!(ok2);
                let ys_ul: Vec<F::Elem> = tot_nums
                    .into_iter()
                    .zip(inv_tot_dens)
                    .map(|(nm, id)| {
                        if fld.is_zero(nm) {
                            fld.zero()
                        } else {
                            ops.muls += 1;
                            fld.mul(nm, id)
                        }
                    })
                    .collect();
                let mut g_r_ul = newton_interpolate_1d_schoolbook(&xi_list, &ys_ul, fld, ops);
                let actual_g_r_deg = g_r_ul.len().saturating_sub(1);
                up_make_monic(&mut g_r_ul, fld, ops);

                if g_r_ul.is_empty() {
                    return MultiRadixQueryOutcome {
                        timed_out: false,
                        g_r_ul,
                        c_elim_first: Vec::new(),
                        g_hit_first: Vec::new(),
                        candidate_x_tuples: Vec::new(),
                        actual_g_r_deg: 0,
                        max_gcd_deg: 0,
                        query_ops: *ops,
                    };
                }

                // Stage B (`Frozen_R3_Schoolbook`): Horner quotient reduction + Bezout det + Euclidean GCD
                let mut max_gcd_deg = 0usize;
                let mut hits_by_comp = Vec::new();
                let mut c_elim_first = Vec::new();
                let mut g_hit_first = Vec::new();

                for (lc_idx, lc) in self.left_comps.iter().enumerate() {
                    let d_l = lc.d_u;
                    let mut rem_u: Vec<Vec<F::Elem>> = vec![Vec::new(); d_l];
                    for (step_idx, &g_coeff) in g_r_ul.iter().rev().enumerate() {
                        if (step_idx & 31) == 0 && budget.is_some_and(|b| start.elapsed() > b) {
                            return MultiRadixQueryOutcome {
                                timed_out: true,
                                g_r_ul: Vec::new(),
                                c_elim_first: Vec::new(),
                                g_hit_first: Vec::new(),
                                candidate_x_tuples: Vec::new(),
                                actual_g_r_deg,
                                max_gcd_deg: 0,
                                query_ops: *ops,
                            };
                        }
                        let top = rem_u.pop().unwrap();
                        rem_u.insert(
                            0,
                            if fld.is_zero(g_coeff) {
                                Vec::new()
                            } else {
                                vec![g_coeff]
                            },
                        );
                        if !top.is_empty() {
                            for j in 0..d_l {
                                if !lc.monic_semaev_tail[j].is_empty() {
                                    let prod =
                                        up_mul_schoolbook(&top, &lc.monic_semaev_tail[j], fld, ops);
                                    let r_mod = up_divrem_schoolbook(&prod, &lc.elim_m, fld, ops).1;
                                    rem_u[j] = up_sub(&rem_u[j], &r_mod, fld, ops);
                                }
                            }
                        }
                    }

                    let c_elim_w = bezout_resultant_monic_quotient_schoolbook(
                        &lc.monic_semaev_tail,
                        &rem_u,
                        &lc.elim_m,
                        fld,
                        ops,
                    );
                    let g_hit = up_gcd_schoolbook(&lc.elim_m, &c_elim_w, fld, ops);
                    if lc_idx == 0 {
                        c_elim_first = c_elim_w;
                        g_hit_first = g_hit.clone();
                    }
                    let g_deg = g_hit.len().saturating_sub(1);
                    max_gcd_deg = max_gcd_deg.max(g_deg);
                    if g_deg >= 1 {
                        hits_by_comp.push((lc_idx, g_hit));
                    }
                }

                if hits_by_comp.is_empty() {
                    return MultiRadixQueryOutcome {
                        timed_out: false,
                        g_r_ul,
                        c_elim_first,
                        g_hit_first,
                        candidate_x_tuples: Vec::new(),
                        actual_g_r_deg,
                        max_gcd_deg: 0,
                        query_ops: *ops,
                    };
                }

                let candidate_x_tuples = self.extract_sat_backsub(
                    x_r,
                    &g_r_ul,
                    hits_by_comp,
                    PolyMulMode::Schoolbook,
                    ops,
                );

                MultiRadixQueryOutcome {
                    timed_out: false,
                    g_r_ul,
                    c_elim_first,
                    g_hit_first,
                    candidate_x_tuples,
                    actual_g_r_deg,
                    max_gcd_deg,
                    query_ops: *ops,
                }
            }

            fn extract_sat_backsub(
                &self,
                x_r: F::Elem,
                g_r_ul: &[F::Elem],
                hits_by_comp: Vec<(usize, Vec<F::Elem>)>,
                poly_mode: PolyMulMode,
                ops: &mut FieldOpCounts,
            ) -> Vec<Vec<F::Elem>> {
                let fld = &self.fld;
                let ntt = self.ntt_plan.as_ref();
                let two = fld.from_u64(2);
                let four = fld.from_u64(4);
                let two_b = fld.mul(two, self.curve_b);
                let four_b = fld.mul(four, self.curve_b);
                ops.muls += 2;

                let mut candidate_x_tuples = Vec::new();
                for (lc_idx, g_hit) in hits_by_comp {
                    let lc = &self.left_comps[lc_idx];
                    let w_roots =
                        fld.poly_roots_counted(&g_hit, 0x5117_2026 ^ (lc_idx as u64), ops);
                    for w_l in w_roots {
                        let s_vals_l: Vec<F::Elem> = lc
                            .s_hats
                            .iter()
                            .map(|sh| up_eval(sh, w_l, fld, ops))
                            .collect();
                        let mut m_poly_l = vec![fld.zero(); self.m_left + 1];
                        m_poly_l[self.m_left] = fld.one();
                        for (idx, &sv) in s_vals_l.iter().enumerate() {
                            let pos = self.m_left - 1 - idx;
                            m_poly_l[pos] = if (idx & 1) == 0 { fld.neg(sv) } else { sv };
                        }
                        let z_roots_l = fld.poly_roots_counted(&m_poly_l, 0x1EF7_2026, ops);
                        if z_roots_l.len() != self.m_left {
                            continue;
                        }

                        // Build monic `f_L(w_L; U_L)` (`deg = lc.d_u <= 4`) and take `gcd` with `G_R(U_L)`
                        let mut f_ul_at_wl: Vec<F::Elem> = lc
                            .monic_semaev_tail
                            .iter()
                            .map(|cw| up_eval(cw, w_l, fld, ops))
                            .collect();
                        f_ul_at_wl.push(fld.one());
                        let g_rem = up_divrem_schoolbook(g_r_ul, &f_ul_at_wl, fld, ops).1;
                        let g_ul = up_gcd_schoolbook(&f_ul_at_wl, &g_rem, fld, ops);
                        let ul_roots = fld.poly_roots_counted(&g_ul, 0xABCD_2026, ops);

                        for ul_val in ul_roots {
                            let diff_ux = fld.sub(ul_val, x_r);
                            let sum_ux = fld.add(ul_val, x_r);
                            let prod_ux = fld.mul(ul_val, x_r);
                            let q2 = fld.mul(diff_ux, diff_ux);
                            let q1 = fld.neg(fld.mul(
                                two,
                                fld.add(fld.mul(sum_ux, fld.add(prod_ux, self.curve_a)), two_b),
                            ));
                            let pma = fld.sub(prod_ux, self.curve_a);
                            let q0 = fld.sub(fld.mul(pma, pma), fld.mul(four_b, sum_ux));
                            ops.muls += 6;
                            ops.adds += 6;
                            let mut ur_quad = vec![q0, q1, q2];
                            up_trim(&mut ur_quad, fld);
                            let ur_roots = fld.poly_roots_counted(&ur_quad, 0x9876_2026, ops);

                            for ur_val in ur_roots {
                                for (rc_idx, rc) in self.right_comps.iter().enumerate() {
                                    // Evaluate `F_R(w; ur_val) = ur_val^{d_u} + sum_{j=0}^{d_u-1} f_j(w) ur_val^j`
                                    let mut eval_ur_w = vec![fld.one()];
                                    for cw in rc.monic_semaev_tail.iter().rev() {
                                        eval_ur_w = up_scale(&eval_ur_w, ur_val, fld, ops);
                                        eval_ur_w = up_add(&eval_ur_w, cw, fld, ops);
                                    }
                                    let g_wr = up_fast_gcd(
                                        &rc.elim_m, &eval_ur_w, poly_mode, ntt, fld, ops,
                                    );
                                    if g_wr.len() <= 1 {
                                        continue;
                                    }
                                    let wr_roots = fld.poly_roots_counted(
                                        &g_wr,
                                        0x4321_2026 ^ (rc_idx as u64),
                                        ops,
                                    );
                                    for w_r in wr_roots {
                                        let s_vals_r: Vec<F::Elem> = rc
                                            .s_hats
                                            .iter()
                                            .map(|sh| up_eval(sh, w_r, fld, ops))
                                            .collect();
                                        let mut m_poly_r = vec![fld.zero(); self.m_right + 1];
                                        m_poly_r[self.m_right] = fld.one();
                                        for (idx, &sv) in s_vals_r.iter().enumerate() {
                                            let pos = self.m_right - 1 - idx;
                                            m_poly_r[pos] =
                                                if (idx & 1) == 0 { fld.neg(sv) } else { sv };
                                        }
                                        let z_roots_r =
                                            fld.poly_roots_counted(&m_poly_r, 0x7777_2026, ops);
                                        if z_roots_r.len() != self.m_right {
                                            continue;
                                        }
                                        let mut x_tuple = Vec::with_capacity(self.m);
                                        for &zl in &z_roots_l {
                                            ops.muls += 1;
                                            ops.adds += 1;
                                            x_tuple
                                                .push(fld.add(fld.mul(self.alpha, zl), self.beta));
                                        }
                                        for &zr in &z_roots_r {
                                            ops.muls += 1;
                                            ops.adds += 1;
                                            x_tuple
                                                .push(fld.add(fld.mul(self.alpha, zr), self.beta));
                                        }
                                        x_tuple.sort();
                                        candidate_x_tuples.push(x_tuple);
                                    }
                                }
                            }
                        }
                    }
                }
                candidate_x_tuples.sort();
                candidate_x_tuples.dedup();
                candidate_x_tuples
            }
        }

        /// Verify on `E(F_p)` that at least one recovered `m`-tuple `[x_1, ..., x_m]` lifts to factor-base
        /// points `(P_1, ..., P_m)` satisfying `sum_{i=1}^m (+- P_i) == target`!
        pub fn verify_curve_sum_witness_fp(
            curve: &Curve,
            candidate_x_tuples: &[Vec<u64>],
            target: AffinePt,
            m: usize,
        ) -> bool {
            for tup in candidate_x_tuples {
                if tup.len() != m {
                    continue;
                }
                let mut lifts = Vec::with_capacity(m);
                let mut ok = true;
                for &x in tup {
                    if let Some(pt) = curve.lift_x(x) {
                        lifts.push(pt);
                    } else {
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    continue;
                }
                for mask in 0..(1u64 << m) {
                    let mut acc = AffinePt::INFINITY;
                    for (j, &pt) in lifts.iter().enumerate() {
                        let spt = if ((mask >> j) & 1) == 1 {
                            curve.neg(pt)
                        } else {
                            pt
                        };
                        acc = curve.add(acc, spt);
                    }
                    if acc == target {
                        return true;
                    }
                }
            }
            false
        }

        /// Verify on real 256-bit NIST P-256 `E(F_{p_256})` that `sum_{i=1}^m (+- P_i) == target`!
        pub fn verify_curve_sum_witness_p256(
            curve: &CurveP256,
            candidate_x_tuples: &[Vec<Fp256>],
            target: AffinePt256,
            m: usize,
        ) -> bool {
            for tup in candidate_x_tuples {
                if tup.len() != m {
                    continue;
                }
                let mut lifts = Vec::with_capacity(m);
                let mut ok = true;
                for &x in tup {
                    if let Some(pt) = curve.lift_x(x) {
                        lifts.push(pt);
                    } else {
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    continue;
                }
                for mask in 0..(1u64 << m) {
                    let mut acc = AffinePt256::INFINITY;
                    for (j, &pt) in lifts.iter().enumerate() {
                        let spt = if ((mask >> j) & 1) == 1 {
                            curve.neg(pt)
                        } else {
                            pt
                        };
                        acc = curve.add(acc, spt);
                    }
                    if acc == target {
                        return true;
                    }
                }
            }
            false
        }
    }

    pub mod ic_solver {
        //! Experiment 3 — Pure Index Calculus End-to-End Cold ECDLP Solver (`[x]G = Q` mod prime `n`,
        //! `std` only, `0` `unsafe`):
        //! - Strictly ordinary non-special curves (`j != 0, 1728`, non-2/3/Tate-isogenous, prime order `n != p`,
        //!   MOV `k > 64`), enforcing `|B^{+-}| < 0.45 * sqrt(n)` programmatically on every solve!
        //! - 100% Cold Stage Accounting:
        //!   * Stage 0: Factor-base construction + `MultiRadixResultantEngine::build` (subproduct trees,
        //!     Newton reciprocals, pre-cached forward NTTs — 100% charged in `total_cold_ops` & `total_cold_ms`!)
        //!   * Stage 1: Pure-algebraic relation collection via `MultiRadixResultantEngine`
        //!   * Stage 2: Preconditioned Black-Box Sparse Scalar Wiedemann + Berlekamp-Massey over `Z/nZ`
        //!   * Stage 3: Cold algebraic target descent on `Q + [w]G` + `[x]G == Q` verification!
        //! - ZERO BSGS, ZERO Pollard rho/kangaroo, ZERO MITM group tables, ZERO Pohlig-Hellman!

        use std::collections::{BTreeMap, HashMap};
        use std::time::{Duration, Instant};

        use super::fp::{
            addm, invm, json_escape, mulm, negm, subm, AffinePt, Curve, FieldOpCounts, Fp64Field,
            SplitMix64,
        };
        use super::multiradix_resultant::{
            MultiRadixResultantEngine, MultiRadixTowerFp, ResultantArm,
        };

        #[derive(Clone, Debug)]
        pub struct PureIcSolveReceipt {
            pub record_type: &'static str,
            pub experiment: String,
            pub pair_id: String,
            pub prime_bits: u32,
            pub status: String,
            pub solver_arm: String,
            pub shape_label: String,
            pub radices: Vec<usize>,
            pub p: u64,
            pub curve_a: u64,
            pub curve_b: u64,
            pub j_invariant: u64,
            pub order_n: u64,
            pub m: usize,
            pub v_size: usize,
            pub deg_m_left: usize,
            pub deg_m_right: usize,
            pub fb_canon_size: usize,
            pub fb_signed_size: usize,
            pub fb_gate_limit: f64,
            pub fb_gate_passed: bool,
            pub secret_x: u64,
            pub recovered_x: u64,
            pub verified_xg_eq_q: bool,
            pub stage0_ops: FieldOpCounts,
            pub stage0_ms: f64,
            pub rel_queries: usize,
            pub rel_hits: usize,
            pub rel_ops: FieldOpCounts,
            pub rel_ms: f64,
            pub wiedemann_krylov_iters: usize,
            pub wiedemann_restarts: usize,
            pub wiedemann_ops: FieldOpCounts,
            pub wiedemann_ms: f64,
            pub descent_queries: usize,
            pub descent_ops: FieldOpCounts,
            pub descent_ms: f64,
            pub total_cold_ops: FieldOpCounts,
            pub total_cold_equiv_muls_i30: u64,
            pub total_cold_equiv_ops_i30: u64,
            pub total_cold_ms: f64,
        }

        impl PureIcSolveReceipt {
            pub fn to_jsonl(&self) -> String {
                let rad_str: Vec<String> = self.radices.iter().map(|d| d.to_string()).collect();
                format!(
            "{{\"record_type\":{},\"experiment\":{},\"pair_id\":{},\"prime_bits\":{},\"status\":{},\"solver_arm\":{},\"shape_label\":{},\"radices\":[{}],\"p\":{},\"curve_a\":{},\"curve_b\":{},\"j_invariant\":{},\"order_n\":{},\"m\":{},\"v_size\":{},\"deg_m_left\":{},\"deg_m_right\":{},\"fb_canon_size\":{},\"fb_signed_size\":{},\"fb_gate_limit\":{:.4},\"fb_gate_passed\":{},\"secret_x\":{},\"recovered_x\":{},\"verified_xg_eq_q\":{},\"stage0_ops\":{},\"stage0_ms\":{:.3},\"rel_queries\":{},\"rel_hits\":{},\"rel_ops\":{},\"rel_ms\":{:.3},\"wiedemann_krylov_iters\":{},\"wiedemann_restarts\":{},\"wiedemann_ops\":{},\"wiedemann_ms\":{:.3},\"descent_queries\":{},\"descent_ops\":{},\"descent_ms\":{:.3},\"total_cold_ops\":{},\"total_cold_equiv_muls_i30\":{},\"total_cold_equiv_ops_i30\":{},\"total_cold_ms\":{:.3}}}",
            json_escape(self.record_type),
            json_escape(&self.experiment),
            json_escape(&self.pair_id),
            self.prime_bits,
            json_escape(&self.status),
            json_escape(&self.solver_arm),
            json_escape(&self.shape_label),
            rad_str.join(","),
            self.p,
            self.curve_a,
            self.curve_b,
            self.j_invariant,
            self.order_n,
            self.m,
            self.v_size,
            self.deg_m_left,
            self.deg_m_right,
            self.fb_canon_size,
            self.fb_signed_size,
            self.fb_gate_limit,
            self.fb_gate_passed,
            self.secret_x,
            self.recovered_x,
            self.verified_xg_eq_q,
            self.stage0_ops.to_json(),
            self.stage0_ms,
            self.rel_queries,
            self.rel_hits,
            self.rel_ops.to_json(),
            self.rel_ms,
            self.wiedemann_krylov_iters,
            self.wiedemann_restarts,
            self.wiedemann_ops.to_json(),
            self.wiedemann_ms,
            self.descent_queries,
            self.descent_ops.to_json(),
            self.descent_ms,
            self.total_cold_ops.to_json(),
            self.total_cold_equiv_muls_i30,
            self.total_cold_equiv_ops_i30,
            self.total_cold_ms
        )
            }
        }

        pub fn berlekamp_massey_mod_n(seq: &[u64], n: u64, ops: &mut FieldOpCounts) -> Vec<u64> {
            let mut c = vec![1u64];
            let mut b = vec![1u64];
            let mut l = 0usize;
            let mut m_step = 1usize;
            let mut b_disc = 1u64;

            for idx in 0..seq.len() {
                let mut d = seq[idx] % n;
                for i in 1..=l {
                    if c[i] != 0 && seq[idx - i] != 0 {
                        ops.muls += 1;
                        ops.adds += 1;
                        d = addm(d, mulm(c[i], seq[idx - i], n), n);
                    }
                }
                if d == 0 {
                    m_step += 1;
                } else if 2 * l <= idx {
                    let t_prev = c.clone();
                    let need_len = c.len().max(b.len() + m_step);
                    c.resize(need_len, 0);
                    ops.invs += 1;
                    ops.muls += 1;
                    let coef = mulm(d, invm(b_disc, n), n);
                    for (bi_idx, &bv) in b.iter().enumerate() {
                        if bv != 0 {
                            ops.muls += 1;
                            ops.adds += 1;
                            c[bi_idx + m_step] = subm(c[bi_idx + m_step], mulm(coef, bv, n), n);
                        }
                    }
                    l = idx + 1 - l;
                    b = t_prev;
                    b_disc = d;
                    m_step = 1;
                } else {
                    let need_len = c.len().max(b.len() + m_step);
                    c.resize(need_len, 0);
                    ops.invs += 1;
                    ops.muls += 1;
                    let coef = mulm(d, invm(b_disc, n), n);
                    for (bi_idx, &bv) in b.iter().enumerate() {
                        if bv != 0 {
                            ops.muls += 1;
                            ops.adds += 1;
                            c[bi_idx + m_step] = subm(c[bi_idx + m_step], mulm(coef, bv, n), n);
                        }
                    }
                    m_step += 1;
                }
            }
            while c.len() > 1 && *c.last().unwrap() == 0 {
                c.pop();
            }
            c
        }

        pub fn sparse_wiedemann_solve_mod_n(
            rows: &[Vec<(usize, u64)>],
            rhs: &[u64],
            b_cols: usize,
            n: u64,
            seed: u64,
        ) -> Result<(Vec<u64>, usize, usize, FieldOpCounts), String> {
            assert_eq!(rows.len(), rhs.len());
            assert!(b_cols >= 1 && rows.len() >= b_cols);

            let mut rng = SplitMix64::new(seed ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let mut ops = FieldOpCounts::default();
            let mut total_krylov = 0usize;

            let apply_w =
                |v: &[u64], d1: &[u64], d2: &[u64], ops_cnt: &mut FieldOpCounts| -> Vec<u64> {
                    let mut out = vec![0u64; b_cols];
                    for (r_idx, r_entries) in rows.iter().enumerate() {
                        let mut dot = 0u64;
                        for &(col, val) in r_entries {
                            if v[col] != 0 && val != 0 {
                                ops_cnt.muls += 1;
                                ops_cnt.adds += 1;
                                dot = addm(dot, mulm(val, v[col], n), n);
                            }
                        }
                        if dot != 0 {
                            ops_cnt.muls += 1;
                            let scaled = mulm(d1[r_idx], dot, n);
                            for &(col, val) in r_entries {
                                if val != 0 {
                                    ops_cnt.muls += 1;
                                    ops_cnt.adds += 1;
                                    out[col] = addm(out[col], mulm(val, scaled, n), n);
                                }
                            }
                        }
                    }
                    for c in 0..b_cols {
                        if out[c] != 0 {
                            ops_cnt.muls += 1;
                            out[c] = mulm(d2[c], out[c], n);
                        }
                    }
                    out
                };

            for restart in 0..24usize {
                let d1: Vec<u64> = (0..rows.len()).map(|_| rng.range(1, n)).collect();
                let d2: Vec<u64> = (0..b_cols).map(|_| rng.range(1, n)).collect();
                let u_proj: Vec<u64> = (0..b_cols).map(|_| rng.range(1, n)).collect();

                let mut b_vec = vec![0u64; b_cols];
                for (r_idx, r_entries) in rows.iter().enumerate() {
                    if rhs[r_idx] == 0 {
                        continue;
                    }
                    ops.muls += 1;
                    let dr = mulm(d1[r_idx], rhs[r_idx] % n, n);
                    for &(col, val) in r_entries {
                        ops.muls += 1;
                        ops.adds += 1;
                        b_vec[col] = addm(b_vec[col], mulm(val, dr, n), n);
                    }
                }
                for c in 0..b_cols {
                    ops.muls += 1;
                    b_vec[c] = mulm(d2[c], b_vec[c], n);
                }

                let k_len = 2 * b_cols + 2;
                let mut seq = Vec::with_capacity(k_len);
                let mut cur = b_vec.clone();
                for step in 0..k_len {
                    let mut proj = 0u64;
                    for c in 0..b_cols {
                        ops.muls += 1;
                        ops.adds += 1;
                        proj = addm(proj, mulm(u_proj[c], cur[c], n), n);
                    }
                    seq.push(proj);
                    if step + 1 < k_len {
                        cur = apply_w(&cur, &d1, &d2, &mut ops);
                        total_krylov += 1;
                    }
                }

                let c_poly = berlekamp_massey_mod_n(&seq, n, &mut ops);
                let deg_l = c_poly.len() - 1;
                if deg_l == 0 || c_poly[deg_l] == 0 {
                    continue;
                }

                ops.invs += 1;
                let neg_inv_cl = negm(invm(c_poly[deg_l], n), n);
                let mut y = vec![0u64; b_cols];
                let mut wj_b = b_vec;
                for j in 0..deg_l {
                    let coeff = c_poly[deg_l - 1 - j];
                    if coeff != 0 {
                        for c in 0..b_cols {
                            ops.muls += 1;
                            ops.adds += 1;
                            y[c] = addm(y[c], mulm(coeff, wj_b[c], n), n);
                        }
                    }
                    if j + 1 < deg_l {
                        wj_b = apply_w(&wj_b, &d1, &d2, &mut ops);
                        total_krylov += 1;
                    }
                }
                for c in 0..b_cols {
                    ops.muls += 1;
                    y[c] = mulm(y[c], neg_inv_cl, n);
                }

                let ok = rows.iter().zip(rhs).all(|(r_entries, &target_u)| {
                    let mut sum = 0u64;
                    for &(col, val) in r_entries {
                        sum = addm(sum, mulm(val, y[col], n), n);
                    }
                    sum == (target_u % n)
                });
                if ok {
                    return Ok((y, total_krylov, restart, ops));
                }
            }
            Err("Sparse Wiedemann failed to converge after 24 random preconditioners".into())
        }

        fn decompose_point_via_resultant(
            eng: &MultiRadixResultantEngine<Fp64Field>,
            curve: &Curve,
            fb_index_by_x: &HashMap<u64, (usize, AffinePt)>,
            target: AffinePt,
            m: usize,
        ) -> (Option<Vec<(usize, u64)>>, FieldOpCounts) {
            if target.infinity || target.y == 0 || fb_index_by_x.contains_key(&target.x) {
                return (None, FieldOpCounts::default());
            }
            let out = eng.solve_abscissae_at_xr(target.x % curve.p);
            let mut ops = out.query_ops;
            if out.candidate_x_tuples.is_empty() {
                return (None, ops);
            }
            let n = curve.order_n;
            for x_tup in &out.candidate_x_tuples {
                if x_tup.len() != m {
                    continue;
                }
                let mut fb_pts = Vec::with_capacity(m);
                let mut all_in_fb = true;
                for &xi in x_tup {
                    if let Some(&pair) = fb_index_by_x.get(&xi) {
                        fb_pts.push(pair);
                    } else {
                        all_in_fb = false;
                        break;
                    }
                }
                if !all_in_fb {
                    continue;
                }
                for mask in 0..(1u64 << m) {
                    let mut acc = AffinePt::INFINITY;
                    for (j, &(_, canon_pt)) in fb_pts.iter().enumerate() {
                        let pt = if ((mask >> j) & 1) == 1 {
                            curve.neg(canon_pt)
                        } else {
                            canon_pt
                        };
                        if !acc.infinity {
                            ops.adds += 6;
                            ops.muls += 2;
                            ops.invs += 1;
                        }
                        acc = curve.add(acc, pt);
                    }
                    if acc == target {
                        let mut row_map: BTreeMap<usize, u64> = BTreeMap::new();
                        for (j, &(fb_idx, _)) in fb_pts.iter().enumerate() {
                            let coeff = if ((mask >> j) & 1) == 1 { n - 1 } else { 1 };
                            let slot = row_map.entry(fb_idx).or_insert(0);
                            *slot = addm(*slot, coeff, n);
                        }
                        let sparse_row: Vec<(usize, u64)> =
                            row_map.into_iter().filter(|&(_, v)| v != 0).collect();
                        if !sparse_row.is_empty() {
                            return (Some(sparse_row), ops);
                        }
                    }
                }
            }
            (None, ops)
        }

        struct IncrementalRankTracker {
            pivots: HashMap<usize, Vec<(usize, u64)>>,
            n: u64,
        }

        impl IncrementalRankTracker {
            fn new(n: u64) -> Self {
                Self {
                    pivots: HashMap::new(),
                    n,
                }
            }
            fn rank(&self) -> usize {
                self.pivots.len()
            }
            fn try_insert(&mut self, row: &[(usize, u64)]) -> bool {
                let n = self.n;
                let mut work: BTreeMap<usize, u64> = row.iter().copied().collect();
                loop {
                    work.retain(|_, v| *v % n != 0);
                    let Some(&lead_col) = work.keys().next() else {
                        return false;
                    };
                    if let Some(piv) = self.pivots.get(&lead_col) {
                        let f = work[&lead_col];
                        for &(c, pv) in piv {
                            let cur = work.get(&c).copied().unwrap_or(0);
                            let nxt = subm(cur, mulm(f, pv, n), n);
                            if nxt == 0 {
                                work.remove(&c);
                            } else {
                                work.insert(c, nxt);
                            }
                        }
                    } else {
                        let inv = invm(work[&lead_col], n);
                        let norm_row: Vec<(usize, u64)> = work
                            .into_iter()
                            .map(|(c, v)| (c, mulm(v, inv, n)))
                            .collect();
                        self.pivots.insert(lead_col, norm_row);
                        return true;
                    }
                }
            }
        }

        #[allow(clippy::too_many_arguments)]
        pub fn solve_ecdlp_multiradix_pure_ic(
            experiment: &str,
            pair_id: &str,
            arm: ResultantArm,
            curve: &Curve,
            gen_g: AffinePt,
            tower: &MultiRadixTowerFp,
            m: usize,
            secret_x: u64,
            seed: u64,
            wall_budget: Option<Duration>,
        ) -> Result<PureIcSolveReceipt, String> {
            let t_total = Instant::now();
            curve.assert_rules();
            assert!(!gen_g.infinity && curve.is_on_curve(gen_g));
            let n = curve.order_n;
            assert!(secret_x > 0 && secret_x < n);
            let target_q = curve.mul(gen_g, secret_x);
            assert!(!target_q.infinity && curve.is_on_curve(target_q));

            // Stage 0: Factor-base lifting + MultiRadixResultantEngine build (100% charged!)
            let t_s0 = Instant::now();
            let b_plus = tower.factor_base_lifts(curve);
            let b_len = b_plus.len();
            let signed_fb_len = 2 * b_len;
            let gate_limit = 0.45 * (n as f64).sqrt();
            let gate_passed =
                (signed_fb_len as f64) < gate_limit && (tower.total_v() as f64) < gate_limit;
            assert!(
        gate_passed,
        "MANDATORY FACTOR-BASE GATE VIOLATION: |B^{{+-}}|={signed_fb_len}, |V|={} must be < 0.45*sqrt(n)={gate_limit:.2}",
        tower.total_v()
    );
            if b_len < m {
                return Err(format!("factor base |B^+|={b_len} < m={m}"));
            }

            let mut fb_index_by_x = HashMap::with_capacity(b_len);
            for (idx, &pt) in b_plus.iter().enumerate() {
                fb_index_by_x.insert(pt.x, (idx, pt));
            }

            let fld = Fp64Field::new(curve.p);
            let eng = MultiRadixResultantEngine::build(
                fld,
                arm,
                curve.a,
                curve.b,
                tower.alpha,
                tower.beta,
                tower.c_top,
                tower.radices.clone(),
                m,
            );
            let mut stage0_ops = eng.stats.setup_ops;
            // Charge factor-base x -> y square-root / RHS checks honestly (`~35 muls` per abscissa)
            stage0_ops.muls += (tower.total_v() as u64) * 35;
            stage0_ops.adds += (tower.total_v() as u64) * 3;
            let stage0_ms = t_s0.elapsed().as_secs_f64() * 1000.0;

            // Stage 1: Cold Algebraic Relation Collection
            let t_rel = Instant::now();
            let mut rng = SplitMix64::new(seed ^ 0x1C50_2026_D1C5);
            let target_rels = b_len + 4;
            let mut rows: Vec<Vec<(usize, u64)>> = Vec::with_capacity(target_rels);
            let mut rhs_u: Vec<u64> = Vec::with_capacity(target_rels);
            let mut rank_tracker = IncrementalRankTracker::new(n);

            let mut rel_queries = 0usize;
            let mut rel_hits = 0usize;
            let mut rel_ops = FieldOpCounts::default();

            while rank_tracker.rank() < b_len || rows.len() < target_rels {
                if let Some(bgt) = wall_budget {
                    if t_total.elapsed() > bgt {
                        let total_cold_ops = stage0_ops + rel_ops;
                        let total_cold_ms = t_total.elapsed().as_secs_f64() * 1000.0;
                        return Ok(PureIcSolveReceipt {
                            record_type: "exp3_pure_ic_solve",
                            experiment: experiment.to_string(),
                            pair_id: pair_id.to_string(),
                            prime_bits: 64 - curve.p.leading_zeros(),
                            status: "timeout_wall_budget".to_string(),
                            solver_arm: format!("{}_PureIC", arm.name()),
                            shape_label: tower.shape_label(),
                            radices: tower.radices.clone(),
                            p: curve.p,
                            curve_a: curve.a,
                            curve_b: curve.b,
                            j_invariant: curve.j_invariant,
                            order_n: n,
                            m,
                            v_size: tower.total_v(),
                            deg_m_left: eng.stats.deg_m_left,
                            deg_m_right: eng.stats.deg_m_right,
                            fb_canon_size: b_len,
                            fb_signed_size: signed_fb_len,
                            fb_gate_limit: gate_limit,
                            fb_gate_passed: gate_passed,
                            secret_x,
                            recovered_x: 0,
                            verified_xg_eq_q: false,
                            stage0_ops,
                            stage0_ms,
                            rel_queries,
                            rel_hits,
                            rel_ops,
                            rel_ms: t_rel.elapsed().as_secs_f64() * 1000.0,
                            wiedemann_krylov_iters: 0,
                            wiedemann_restarts: 0,
                            wiedemann_ops: FieldOpCounts::default(),
                            wiedemann_ms: 0.0,
                            descent_queries: 0,
                            descent_ops: FieldOpCounts::default(),
                            descent_ms: 0.0,
                            total_cold_ops,
                            total_cold_equiv_muls_i30: total_cold_ops.equiv_muls_i30(),
                            total_cold_equiv_ops_i30: total_cold_ops.equiv_total_i30(),
                            total_cold_ms,
                        });
                    }
                }
                if rel_queries > 500_000 {
                    return Err(format!(
                        "relation collection exceeded 500k queries (rank={}/{b_len})",
                        rank_tracker.rank()
                    ));
                }
                let u_k = rng.range(1, n);
                let r_pt = curve.mul(gen_g, u_k);
                rel_queries += 1;
                let (decomp_opt, q_ops) =
                    decompose_point_via_resultant(&eng, curve, &fb_index_by_x, r_pt, m);
                rel_ops += q_ops;
                if let Some(s_row) = decomp_opt {
                    rel_hits += 1;
                    let indep = rank_tracker.try_insert(&s_row);
                    if indep || rows.len() < target_rels {
                        rows.push(s_row);
                        rhs_u.push(u_k);
                    }
                }
            }
            let rel_ms = t_rel.elapsed().as_secs_f64() * 1000.0;

            // Stage 2: Preconditioned Black-Box Sparse Scalar Wiedemann + Berlekamp-Massey mod `n`
            let t_la = Instant::now();
            let (fb_logs, krylov_iters, restarts, wiedemann_ops) =
                sparse_wiedemann_solve_mod_n(&rows, &rhs_u, b_len, n, seed ^ 0xB1AC_CB0C)?;
            for (j, &y_j) in fb_logs.iter().enumerate() {
                if curve.mul(gen_g, y_j) != b_plus[j] {
                    return Err(format!("Wiedemann factor-base log check failed at j={j}"));
                }
            }
            let wiedemann_ms = t_la.elapsed().as_secs_f64() * 1000.0;

            // Stage 3: Cold Algebraic Target Descent + `[x]G == Q` Verification
            let t_desc = Instant::now();
            let mut descent_queries = 0usize;
            let mut descent_ops = FieldOpCounts::default();

            let recovered_x = loop {
                if let Some(bgt) = wall_budget {
                    if t_total.elapsed() > bgt {
                        let total_cold_ops = stage0_ops + rel_ops + wiedemann_ops + descent_ops;
                        let total_cold_ms = t_total.elapsed().as_secs_f64() * 1000.0;
                        return Ok(PureIcSolveReceipt {
                            record_type: "exp3_pure_ic_solve",
                            experiment: experiment.to_string(),
                            pair_id: pair_id.to_string(),
                            prime_bits: 64 - curve.p.leading_zeros(),
                            status: "timeout_wall_budget_in_descent".to_string(),
                            solver_arm: format!("{}_PureIC", arm.name()),
                            shape_label: tower.shape_label(),
                            radices: tower.radices.clone(),
                            p: curve.p,
                            curve_a: curve.a,
                            curve_b: curve.b,
                            j_invariant: curve.j_invariant,
                            order_n: n,
                            m,
                            v_size: tower.total_v(),
                            deg_m_left: eng.stats.deg_m_left,
                            deg_m_right: eng.stats.deg_m_right,
                            fb_canon_size: b_len,
                            fb_signed_size: signed_fb_len,
                            fb_gate_limit: gate_limit,
                            fb_gate_passed: gate_passed,
                            secret_x,
                            recovered_x: 0,
                            verified_xg_eq_q: false,
                            stage0_ops,
                            stage0_ms,
                            rel_queries,
                            rel_hits,
                            rel_ops,
                            rel_ms,
                            wiedemann_krylov_iters: krylov_iters,
                            wiedemann_restarts: restarts,
                            wiedemann_ops,
                            wiedemann_ms,
                            descent_queries,
                            descent_ops,
                            descent_ms: t_desc.elapsed().as_secs_f64() * 1000.0,
                            total_cold_ops,
                            total_cold_equiv_muls_i30: total_cold_ops.equiv_muls_i30(),
                            total_cold_equiv_ops_i30: total_cold_ops.equiv_total_i30(),
                            total_cold_ms,
                        });
                    }
                }
                if descent_queries > 250_000 {
                    return Err("algebraic target descent exceeded 250k queries".into());
                }
                let w = rng.range(0, n);
                let blinded = curve.add(target_q, curve.mul(gen_g, w));
                descent_queries += 1;
                let (decomp_opt, q_ops) =
                    decompose_point_via_resultant(&eng, curve, &fb_index_by_x, blinded, m);
                descent_ops += q_ops;
                if let Some(s_row) = decomp_opt {
                    let mut sum_log = 0u64;
                    for &(idx, coeff) in &s_row {
                        sum_log = addm(sum_log, mulm(coeff, fb_logs[idx], n), n);
                    }
                    break subm(sum_log, w, n);
                }
            };
            let descent_ms = t_desc.elapsed().as_secs_f64() * 1000.0;

            let check_pt = curve.mul(gen_g, recovered_x);
            let verified_xg_eq_q = check_pt == target_q && recovered_x == secret_x;
            assert!(
        verified_xg_eq_q,
        "END-TO-END ECDLP VERIFICATION FAILED: recovered_x={recovered_x} != secret_x={secret_x}"
    );

            let total_cold_ms = t_total.elapsed().as_secs_f64() * 1000.0;
            let total_cold_ops = stage0_ops + rel_ops + wiedemann_ops + descent_ops;

            Ok(PureIcSolveReceipt {
                record_type: "exp3_pure_ic_solve",
                experiment: experiment.to_string(),
                pair_id: pair_id.to_string(),
                prime_bits: 64 - curve.p.leading_zeros(),
                status: "verified_xg_eq_q".to_string(),
                solver_arm: format!("{}_PureIC", arm.name()),
                shape_label: tower.shape_label(),
                radices: tower.radices.clone(),
                p: curve.p,
                curve_a: curve.a,
                curve_b: curve.b,
                j_invariant: curve.j_invariant,
                order_n: n,
                m,
                v_size: tower.total_v(),
                deg_m_left: eng.stats.deg_m_left,
                deg_m_right: eng.stats.deg_m_right,
                fb_canon_size: b_len,
                fb_signed_size: signed_fb_len,
                fb_gate_limit: gate_limit,
                fb_gate_passed: gate_passed,
                secret_x,
                recovered_x,
                verified_xg_eq_q,
                stage0_ops,
                stage0_ms,
                rel_queries,
                rel_hits,
                rel_ops,
                rel_ms,
                wiedemann_krylov_iters: krylov_iters,
                wiedemann_restarts: restarts,
                wiedemann_ops,
                wiedemann_ms,
                descent_queries,
                descent_ops,
                descent_ms,
                total_cold_ops,
                total_cold_equiv_muls_i30: total_cold_ops.equiv_muls_i30(),
                total_cold_equiv_ops_i30: total_cold_ops.equiv_total_i30(),
                total_cold_ms,
            })
        }
    }
}

/// Round 4 Track 2 (`R4_2`): Quasihomogeneous Pole-Weighted Multi-Radix F4 Staircase Collapse (`PoleWeighted_AuxFirst` / `CurvePoleWeighted_AuxFirst`), Multi-Radix Symmetric Riemann-Roch Active-Cone Replay (`Sym_RR_MultiRadix_Cone`), and `FirstCriterionOnly` Buchberger Certifier.
pub mod weighted_multiradix_cone {
    pub mod buchberger_cert {
        //! 100% `FirstCriterionOnly` Weighted & Unweighted Buchberger S-Polynomial Certifier
        //! & Constructive `1 in I` UNSAT Replay Verifier (`buchberger_cert`, `std` only, `0` `unsafe`).

        use std::cell::RefCell;
        use std::cmp::Ordering;
        use std::collections::{BTreeMap, BinaryHeap};
        use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering as AtomicOrd};
        use std::time::Instant;

        use super::f4_engine::{
            mpoly_to_gpoly, DenseAccU128, FastMap, GPoly, Mono32W, UnsatUnitCert, MAX_VARS,
        };
        use super::fp::{Barrett, MPoly};
        use super::json_sha::{max_worker_threads, JsonObj};

        #[derive(Clone, Debug, Default)]
        pub struct BuchbergerCertReport {
            pub buchberger_certified: bool,
            pub is_minimal_and_tail_reduced: bool,
            pub all_inputs_reduce_to_zero: bool,
            pub unsat_replay_verified: bool,
            pub unsat_comb_terms: usize,
            pub unsat_intermediate_steps_checked: usize,
            pub prune_mode: String,
            pub basis_size: usize,
            pub total_pairs: usize,
            pub pairs_coprime_skipped: usize,
            pub pairs_chain_skipped: usize,
            pub pairs_spoly_reduced: usize,
            pub spoly_nonzero_remainders: usize,
            pub cert_field_ops: u64,
            pub cert_ms: f64,
        }

        impl BuchbergerCertReport {
            pub fn to_json_obj(&self) -> JsonObj {
                let mut o = JsonObj::new();
                o.bool("buchberger_certified", self.buchberger_certified)
                    .bool(
                        "is_minimal_and_tail_reduced",
                        self.is_minimal_and_tail_reduced,
                    )
                    .bool("all_inputs_reduce_to_zero", self.all_inputs_reduce_to_zero)
                    .bool("unsat_replay_verified", self.unsat_replay_verified)
                    .usize("unsat_comb_terms", self.unsat_comb_terms)
                    .usize(
                        "unsat_intermediate_steps_checked",
                        self.unsat_intermediate_steps_checked,
                    )
                    .str("prune_mode", &self.prune_mode)
                    .usize("basis_size", self.basis_size)
                    .usize("total_pairs", self.total_pairs)
                    .usize("pairs_coprime_skipped", self.pairs_coprime_skipped)
                    .usize("pairs_chain_skipped", self.pairs_chain_skipped)
                    .usize("pairs_spoly_reduced", self.pairs_spoly_reduced)
                    .usize("spoly_nonzero_remainders", self.spoly_nonzero_remainders)
                    .u64("cert_field_ops", self.cert_field_ops)
                    .f64("cert_ms", self.cert_ms);
                o
            }
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum CertPruneMode {
            FirstCriterionOnly,
        }

        thread_local! {
            static TLS_DIV_BUF: RefCell<(FastMap<Mono32W, u32>, BinaryHeap<Mono32W>)> =
                RefCell::new((FastMap::default(), BinaryHeap::new()));
            static TLS_CERT_ACC: RefCell<DenseAccU128> = RefCell::new(DenseAccU128::new());
        }

        struct IndexedGb<'a> {
            gb: &'a [GPoly],
            lms: Vec<Mono32W>,
            tail_coeffs: Vec<Vec<u32>>,
            buckets: Vec<Vec<(usize, u32, u32, u32)>>,
            active_words: usize,
            fp: Barrett,
        }

        impl<'a> IndexedGb<'a> {
            fn new(gb: &'a [GPoly], n_vars: usize, p: u64) -> Self {
                let active_words = Mono32W::active_words_for(n_vars);
                let fp = Barrett::new(p);
                let lms: Vec<Mono32W> = gb.iter().map(|g| g[0].0).collect();
                let tail_coeffs: Vec<Vec<u32>> = gb
                    .iter()
                    .map(|g| g[1..].iter().map(|&(_, c)| c).collect())
                    .collect();
                let mut buckets: Vec<Vec<(usize, u32, u32, u32)>> = vec![Vec::new(); MAX_VARS];
                for (i, lm) in lms.iter().enumerate() {
                    if lm.supp != 0 {
                        let anchor = 31 - (lm.supp.leading_zeros() as usize);
                        buckets[anchor].push((i, lm.supp, lm.wdeg, lm.udeg));
                    }
                }
                for b in &mut buckets {
                    b.sort_by_key(|x| (x.2, x.3, x.0));
                }
                Self {
                    gb,
                    lms,
                    tail_coeffs,
                    buckets,
                    active_words,
                    fp,
                }
            }

            #[inline(always)]
            fn find_divisor(&self, m: &Mono32W) -> Option<usize> {
                let m_supp = m.supp;
                let m_wdeg = m.wdeg;
                let m_udeg = m.udeg;
                let mut rem = m_supp;
                while rem != 0 {
                    let v = 31 - (rem.leading_zeros() as usize);
                    rem &= !(1u32 << v);
                    for &(idx, g_supp, g_wdeg, g_udeg) in &self.buckets[v] {
                        if g_wdeg > m_wdeg {
                            break;
                        }
                        if g_udeg <= m_udeg
                            && (g_supp & !m_supp) == 0
                            && self.lms[idx].divides(m, self.active_words)
                        {
                            return Some(idx);
                        }
                    }
                }
                None
            }

            fn reduces_poly_to_zero(&self, poly: &GPoly, ops: &mut u64) -> bool {
                if poly.is_empty() {
                    return true;
                }
                let p = self.fp.p as u32;
                TLS_DIV_BUF.with(|cell| {
                    let mut borrow = cell.borrow_mut();
                    let (map, heap) = &mut *borrow;
                    map.clear();
                    heap.clear();
                    for &(m, c) in poly {
                        let c = c % p;
                        if c != 0 {
                            map.insert(m, c);
                            heap.push(m);
                        }
                    }
                    self.drain_to_zero(map, heap, ops)
                })
            }

            fn spoly_reduces_to_zero(
                &self,
                i: usize,
                j: usize,
                lcm: Mono32W,
                ops: &mut u64,
            ) -> bool {
                let p = self.fp.p as u32;
                let aw = self.active_words;
                let mi = lcm.div_exact(self.lms[i], aw);
                let mj = lcm.div_exact(self.lms[j], aw);
                let gi_tail = &self.gb[i][1..];
                let gj_tail = &self.gb[j][1..];
                if gi_tail.is_empty() && gj_tail.is_empty() {
                    return true;
                }

                TLS_DIV_BUF.with(|cell| {
                    let mut borrow = cell.borrow_mut();
                    let (map, heap) = &mut *borrow;
                    map.clear();
                    heap.clear();

                    for &(m, c) in gi_tail {
                        let nm = m.mul(mi, aw);
                        map.insert(nm, c);
                        heap.push(nm);
                    }
                    for &(m, c) in gj_tail {
                        let nm = m.mul(mj, aw);
                        let neg_c = p - c;
                        match map.get_mut(&nm) {
                            Some(slot) => {
                                let s = *slot + neg_c;
                                *slot = if s >= p { s - p } else { s };
                            }
                            None => {
                                map.insert(nm, neg_c);
                                heap.push(nm);
                            }
                        }
                    }
                    self.drain_to_zero(map, heap, ops)
                })
            }

            #[inline]
            fn drain_to_zero(
                &self,
                map: &mut FastMap<Mono32W, u32>,
                heap: &mut BinaryHeap<Mono32W>,
                ops: &mut u64,
            ) -> bool {
                let p = self.fp.p as u32;
                let aw = self.active_words;
                while let Some(lm) = heap.pop() {
                    let Some(lc) = map.remove(&lm) else { continue };
                    if lc == 0 {
                        continue;
                    }
                    let Some(red_idx) = self.find_divisor(&lm) else {
                        map.clear();
                        heap.clear();
                        return false;
                    };
                    let red = &self.gb[red_idx];
                    if red.len() > 1 {
                        let mult = lm.div_exact(self.lms[red_idx], aw);
                        let neg = p - lc;
                        for &(rm, rc) in &red[1..] {
                            let v = self.fp.mul(neg as u64, rc as u64) as u32;
                            if v != 0 {
                                *ops += 1;
                                let nm = rm.mul(mult, aw);
                                match map.get_mut(&nm) {
                                    Some(slot) => {
                                        let s = *slot + v;
                                        *slot = if s >= p { s - p } else { s };
                                    }
                                    None => {
                                        map.insert(nm, v);
                                        heap.push(nm);
                                    }
                                }
                            }
                        }
                    }
                }
                true
            }

            fn reduce_pair_batch_macaulay(
                &self,
                batch: &[(usize, usize, Mono32W)],
                nonzero_rem: &AtomicUsize,
                total_ops: &AtomicU64,
                n_threads: usize,
            ) {
                const NONE: u32 = u32::MAX;
                const IS_FREE_BIT: u32 = 0x8000_0000;
                const MAX_MEMO_NNZ: usize = 30_000_000;

                let aw = self.active_words;
                let fp = self.fp;
                let p_u32 = fp.p as u32;

                let mut mono_map: FastMap<Mono32W, u32> = FastMap::default();
                let mut monos: Vec<Mono32W> = Vec::new();
                let mut done: Vec<bool> = Vec::new();
                let mut queue: Vec<u32> = Vec::new();
                let mut raw_ids: Vec<u32> = Vec::new();

                let intern = |m: Mono32W,
                              mono_map: &mut FastMap<Mono32W, u32>,
                              monos: &mut Vec<Mono32W>,
                              done: &mut Vec<bool>,
                              queue: &mut Vec<u32>|
                 -> u32 {
                    if let Some(&id) = mono_map.get(&m) {
                        id
                    } else {
                        let id = monos.len() as u32;
                        mono_map.insert(m, id);
                        monos.push(m);
                        done.push(false);
                        queue.push(id);
                        id
                    }
                };

                let mut seed_tail_cache: FastMap<(u32, Mono32W), (u32, u32)> = FastMap::default();
                let mut pair_slices: Vec<(usize, u32, u32, usize, u32, u32)> =
                    Vec::with_capacity(batch.len());

                for &(i, j, lcm) in batch {
                    let mi = lcm.div_exact(self.lms[i], aw);
                    let (si, li) = *seed_tail_cache.entry((i as u32, mi)).or_insert_with(|| {
                        let st = raw_ids.len() as u32;
                        for &(tm, _) in &self.gb[i][1..] {
                            let id = intern(
                                tm.mul(mi, aw),
                                &mut mono_map,
                                &mut monos,
                                &mut done,
                                &mut queue,
                            );
                            raw_ids.push(id);
                        }
                        (st, (self.gb[i].len() - 1) as u32)
                    });

                    let mj = lcm.div_exact(self.lms[j], aw);
                    let (sj, lj) = *seed_tail_cache.entry((j as u32, mj)).or_insert_with(|| {
                        let st = raw_ids.len() as u32;
                        for &(tm, _) in &self.gb[j][1..] {
                            let id = intern(
                                tm.mul(mj, aw),
                                &mut mono_map,
                                &mut monos,
                                &mut done,
                                &mut queue,
                            );
                            raw_ids.push(id);
                        }
                        (st, (self.gb[j].len() - 1) as u32)
                    });

                    pair_slices.push((i, si, li, j, sj, lj));
                }
                drop(seed_tail_cache);

                let mut red_rows: Vec<(u32, u32, u32, u32)> = Vec::new();
                let mut q_head = 0usize;
                while q_head < queue.len() {
                    let id = queue[q_head];
                    q_head += 1;
                    if done[id as usize] {
                        continue;
                    }
                    done[id as usize] = true;
                    let mono = monos[id as usize];
                    if let Some(g_idx) = self.find_divisor(&mono) {
                        let tlen = self.gb[g_idx].len() - 1;
                        let st = raw_ids.len() as u32;
                        if tlen > 0 {
                            let mult = mono.div_exact(self.lms[g_idx], aw);
                            for &(tm, _) in &self.gb[g_idx][1..] {
                                let tid = intern(
                                    tm.mul(mult, aw),
                                    &mut mono_map,
                                    &mut monos,
                                    &mut done,
                                    &mut queue,
                                );
                                raw_ids.push(tid);
                            }
                        }
                        red_rows.push((id, g_idx as u32, st, tlen as u32));
                    }
                }
                drop(mono_map);
                drop(done);
                drop(queue);

                let n_cols = monos.len();
                if n_cols == 0 {
                    return;
                }

                let mut col_order: Vec<(u32, u32)> = monos
                    .iter()
                    .enumerate()
                    .map(|(id, m)| (u32::MAX - m.wdeg, id as u32))
                    .collect();
                col_order.sort_unstable_by(|a, b| match a.0.cmp(&b.0) {
                    Ordering::Equal => monos[b.1 as usize].cmp_wgrevlex(&monos[a.1 as usize], aw),
                    ord => ord,
                });
                drop(monos);

                let mut col_of_id = vec![0u32; n_cols];
                for (col, &(_, id)) in col_order.iter().enumerate() {
                    col_of_id[id as usize] = col as u32;
                }
                drop(col_order);

                for id in &mut raw_ids {
                    *id = col_of_id[*id as usize];
                }

                let mut col_dispatch = vec![NONE; n_cols];
                for (r_idx, &(lead_id, _, _, _)) in red_rows.iter().enumerate() {
                    let lc = col_of_id[lead_id as usize] as usize;
                    col_dispatch[lc] = r_idx as u32;
                }
                drop(col_of_id);

                let mut n_free = 0usize;
                for slot in &mut col_dispatch {
                    if *slot == NONE {
                        *slot = IS_FREE_BIT | (n_free as u32);
                        n_free += 1;
                    }
                }
                if n_free == 0 {
                    return;
                }

                let mut rem_ranges: Vec<(u32, u32)> = vec![(0, 0); n_cols];
                let mut rem_fcs: Vec<u32> = Vec::new();
                let mut rem_vals: Vec<u32> = Vec::new();
                let mut memo_ok = true;
                let mut build_ops = 0u64;

                {
                    let mut b_acc = DenseAccU128::new();
                    b_acc.prepare(n_free);
                    for c in (0..n_cols).rev() {
                        let tag = col_dispatch[c];
                        if (tag & IS_FREE_BIT) != 0 {
                            let st = rem_fcs.len() as u32;
                            rem_fcs.push(tag & !IS_FREE_BIT);
                            rem_vals.push(1);
                            rem_ranges[c] = (st, st + 1);
                        } else {
                            let (_, g_idx_u32, tst, tlen) = red_rows[tag as usize];
                            if tlen == 0 {
                                rem_ranges[c] = (0, 0);
                                continue;
                            }
                            let tcols = &raw_ids[(tst as usize)..(tst as usize + tlen as usize)];
                            let tcoeffs = &self.tail_coeffs[g_idx_u32 as usize];
                            for (&tc_u32, &tv) in tcols.iter().zip(tcoeffs.iter()) {
                                let (rs, re) = rem_ranges[tc_u32 as usize];
                                if rs < re {
                                    let mul = p_u32 - tv;
                                    b_acc.add_mul_zip(
                                        mul,
                                        &rem_fcs[(rs as usize)..(re as usize)],
                                        &rem_vals[(rs as usize)..(re as usize)],
                                    );
                                    build_ops += (re - rs) as u64;
                                }
                            }
                            let st = rem_fcs.len() as u32;
                            if b_acc.min_col < b_acc.max_col_excl {
                                for fc in b_acc.min_col..b_acc.max_col_excl {
                                    let raw = b_acc.vals[fc];
                                    if raw != 0 {
                                        b_acc.vals[fc] = 0;
                                        let f = fp.reduce_u128(raw);
                                        if f != 0 {
                                            rem_fcs.push(fc as u32);
                                            rem_vals.push(f);
                                        }
                                    }
                                }
                                b_acc.min_col = usize::MAX;
                                b_acc.max_col_excl = 0;
                            }
                            let en = rem_fcs.len() as u32;
                            rem_ranges[c] = (st, en);
                            if rem_fcs.len() > MAX_MEMO_NNZ {
                                memo_ok = false;
                                break;
                            }
                        }
                    }
                }
                total_ops.fetch_add(build_ops, AtomicOrd::Relaxed);

                let run_slice = |ps_slice: &[(usize, u32, u32, usize, u32, u32)]| {
                    if memo_ok {
                        for &(gi, si, li, gj, sj, lj) in ps_slice {
                            if li == 0 && lj == 0 {
                                continue;
                            }
                            TLS_CERT_ACC.with(|cell| {
                                let mut acc = cell.borrow_mut();
                                acc.prepare(n_free);
                                let mut lops = 0u64;

                                let cols_i = &raw_ids[(si as usize)..(si as usize + li as usize)];
                                let coeffs_i = &self.tail_coeffs[gi];
                                for (&c_u32, &v) in cols_i.iter().zip(coeffs_i.iter()) {
                                    let (rs, re) = rem_ranges[c_u32 as usize];
                                    if rs < re {
                                        acc.add_mul_zip(
                                            v,
                                            &rem_fcs[(rs as usize)..(re as usize)],
                                            &rem_vals[(rs as usize)..(re as usize)],
                                        );
                                        lops += (re - rs) as u64;
                                    }
                                }
                                let cols_j = &raw_ids[(sj as usize)..(sj as usize + lj as usize)];
                                let coeffs_j = &self.tail_coeffs[gj];
                                for (&c_u32, &v) in cols_j.iter().zip(coeffs_j.iter()) {
                                    let (rs, re) = rem_ranges[c_u32 as usize];
                                    if rs < re {
                                        let neg_v = p_u32 - v;
                                        acc.add_mul_zip(
                                            neg_v,
                                            &rem_fcs[(rs as usize)..(re as usize)],
                                            &rem_vals[(rs as usize)..(re as usize)],
                                        );
                                        lops += (re - rs) as u64;
                                    }
                                }
                                let mut has_nz = false;
                                if acc.min_col < acc.max_col_excl {
                                    for fc in acc.min_col..acc.max_col_excl {
                                        let raw = acc.vals[fc];
                                        if raw != 0 {
                                            acc.vals[fc] = 0;
                                            if fp.reduce_u128(raw) != 0 {
                                                has_nz = true;
                                            }
                                        }
                                    }
                                    acc.min_col = usize::MAX;
                                    acc.max_col_excl = 0;
                                }
                                if has_nz {
                                    nonzero_rem.fetch_add(1, AtomicOrd::Relaxed);
                                }
                                total_ops.fetch_add(lops, AtomicOrd::Relaxed);
                            });
                        }
                    } else {
                        for &(gi, si, li, gj, sj, lj) in ps_slice {
                            if li == 0 && lj == 0 {
                                continue;
                            }
                            TLS_CERT_ACC.with(|cell| {
                                let mut acc = cell.borrow_mut();
                                acc.prepare(n_cols);
                                let mut lops = 0u64;
                                acc.add_mul_zip(
                                    1,
                                    &raw_ids[(si as usize)..(si as usize + li as usize)],
                                    &self.tail_coeffs[gi],
                                );
                                for (&c_u32, &v) in raw_ids
                                    [(sj as usize)..(sj as usize + lj as usize)]
                                    .iter()
                                    .zip(self.tail_coeffs[gj].iter())
                                {
                                    acc.add_single(c_u32 as usize, p_u32 - v);
                                }
                                let mut ok = true;
                                let mut c = acc.min_col;
                                while c < acc.max_col_excl {
                                    let raw = acc.vals[c];
                                    if raw != 0 {
                                        acc.vals[c] = 0;
                                        let f = fp.reduce_u128(raw);
                                        if f != 0 {
                                            let tag = col_dispatch[c];
                                            if (tag & IS_FREE_BIT) != 0 {
                                                ok = false;
                                                acc.min_col = c + 1;
                                                acc.clear_dirty();
                                                break;
                                            } else {
                                                let (_, g_idx_u32, tst, tlen) =
                                                    red_rows[tag as usize];
                                                if tlen > 0 {
                                                    let tcols = &raw_ids[(tst as usize)
                                                        ..(tst as usize + tlen as usize)];
                                                    let tcoeffs =
                                                        &self.tail_coeffs[g_idx_u32 as usize];
                                                    acc.add_mul_zip(p_u32 - f, tcols, tcoeffs);
                                                    lops += tlen as u64;
                                                }
                                            }
                                        }
                                    }
                                    c += 1;
                                }
                                acc.min_col = usize::MAX;
                                acc.max_col_excl = 0;
                                if !ok {
                                    nonzero_rem.fetch_add(1, AtomicOrd::Relaxed);
                                }
                                total_ops.fetch_add(lops, AtomicOrd::Relaxed);
                            });
                        }
                    }
                };

                if n_threads >= 2 && pair_slices.len() >= 128 {
                    let mid = pair_slices.len() / 2;
                    let (left_ps, right_ps) = pair_slices.split_at(mid);
                    std::thread::scope(|s| {
                        let h = s.spawn(|| run_slice(right_ps));
                        run_slice(left_ps);
                        h.join().expect("cert thread panicked");
                    });
                } else {
                    run_slice(&pair_slices);
                }
            }
        }

        pub fn verify_unsat_unit_cert(
            unsat_cert: Option<&UnsatUnitCert>,
            n_vars: usize,
            p: u64,
        ) -> (bool, usize, usize, u64) {
            let Some(cert) = unsat_cert else {
                return (false, 0, 0, 0);
            };
            if !cert.all_intermediate_steps_verified || cert.final_comb.is_empty() {
                return (
                    false,
                    cert.final_comb.len(),
                    cert.intermediate_steps_checked,
                    0,
                );
            }
            let aw = Mono32W::active_words_for(n_vars);
            let fp = Barrett::new(p);
            let p_u32 = p as u32;
            let mut poly_acc: FastMap<Mono32W, u32> = FastMap::default();
            let mut ops = 0u64;

            for &(poly_uid, mult, coeff) in &cert.final_comb {
                let c = coeff % p_u32;
                if c == 0 {
                    continue;
                }
                let gpoly = &cert.unique_polys[poly_uid];
                for &(tm, tc) in gpoly {
                    let prod_c = fp.mul(c as u64, tc as u64) as u32;
                    ops += 1;
                    if prod_c != 0 {
                        let nm = tm.mul(mult, aw);
                        let slot = poly_acc.entry(nm).or_insert(0);
                        let s = *slot + prod_c;
                        *slot = if s >= p_u32 { s - p_u32 } else { s };
                    }
                }
            }
            poly_acc.retain(|_, &mut v| v != 0);
            let one_m = Mono32W::one();
            let ok = poly_acc.len() == 1 && poly_acc.get(&one_m).copied() == Some(1);
            (
                ok,
                cert.final_comb.len(),
                cert.intermediate_steps_checked,
                ops,
            )
        }

        pub fn certify_groebner_basis(
            input_eqs: &[MPoly],
            gb: &[GPoly],
            unsat_cert: Option<&UnsatUnitCert>,
            weights: &[u32],
            p: u64,
            _mode: CertPruneMode,
        ) -> BuchbergerCertReport {
            let t0 = Instant::now();
            let n_vars = weights.len();
            let aw = Mono32W::active_words_for(n_vars);
            let mut weights_padded = [0u32; MAX_VARS];
            for (i, &w) in weights.iter().enumerate() {
                weights_padded[i] = w;
            }
            let m_len = gb.len();
            let total_pairs = m_len.saturating_mul(m_len.saturating_sub(1)) / 2;
            let n_threads = max_worker_threads();

            if gb.is_empty() {
                let all_zero = input_eqs
                    .iter()
                    .all(|f| f.terms.values().all(|&c| c % p == 0));
                return BuchbergerCertReport {
                    buchberger_certified: all_zero,
                    is_minimal_and_tail_reduced: all_zero,
                    all_inputs_reduce_to_zero: all_zero,
                    unsat_replay_verified: false,
                    unsat_comb_terms: 0,
                    unsat_intermediate_steps_checked: 0,
                    prune_mode: "empty".into(),
                    basis_size: 0,
                    total_pairs: 0,
                    pairs_coprime_skipped: 0,
                    pairs_chain_skipped: 0,
                    pairs_spoly_reduced: 0,
                    spoly_nonzero_remainders: 0,
                    cert_field_ops: 0,
                    cert_ms: t0.elapsed().as_secs_f64() * 1e3,
                };
            }

            if gb.len() == 1 && gb[0].len() == 1 && gb[0][0].0.udeg == 0 && gb[0][0].1 == 1 {
                let (replay_ok, comb_terms, steps_chk, ops) =
                    verify_unsat_unit_cert(unsat_cert, n_vars, p);
                return BuchbergerCertReport {
                    buchberger_certified: replay_ok,
                    is_minimal_and_tail_reduced: true,
                    all_inputs_reduce_to_zero: true,
                    unsat_replay_verified: replay_ok,
                    unsat_comb_terms: comb_terms,
                    unsat_intermediate_steps_checked: steps_chk,
                    prune_mode: "constructive_1_in_I_replay".into(),
                    basis_size: 1,
                    total_pairs: 0,
                    pairs_coprime_skipped: 0,
                    pairs_chain_skipped: 0,
                    pairs_spoly_reduced: 0,
                    spoly_nonzero_remainders: 0,
                    cert_field_ops: ops,
                    cert_ms: t0.elapsed().as_secs_f64() * 1e3,
                };
            }

            let mut is_reduced = true;
            'red_chk: for (i, gi) in gb.iter().enumerate() {
                if gi.is_empty() || gi[0].1 != 1 || gi[0].0.udeg == 0 {
                    is_reduced = false;
                    break;
                }
                for w in gi.windows(2) {
                    if w[0].0.cmp_wgrevlex(&w[1].0, aw) != Ordering::Greater || w[1].1 == 0 {
                        is_reduced = false;
                        break 'red_chk;
                    }
                }
                for &(tm, _) in gi {
                    for (j, gj) in gb.iter().enumerate() {
                        if i != j && gj[0].0.divides(&tm, aw) {
                            is_reduced = false;
                            break 'red_chk;
                        }
                    }
                }
            }

            let idx_gb = IndexedGb::new(gb, n_vars, p);
            let total_ops = AtomicU64::new(0);

            let mut inputs_ok = true;
            for f in input_eqs {
                let gf = mpoly_to_gpoly(f, weights, p, aw);
                let mut local_ops = 0u64;
                if !idx_gb.reduces_poly_to_zero(&gf, &mut local_ops) {
                    inputs_ok = false;
                    total_ops.fetch_add(local_ops, AtomicOrd::Relaxed);
                    break;
                }
                total_ops.fetch_add(local_ops, AtomicOrd::Relaxed);
            }

            let mut pairs_coprime = 0usize;
            let mut pairs_to_reduce: Vec<(usize, usize, Mono32W)> = Vec::new();
            for i in 0..m_len {
                let lmi = idx_gb.lms[i];
                for j in (i + 1)..m_len {
                    let lmj = idx_gb.lms[j];
                    if (lmi.supp & lmj.supp) == 0 {
                        pairs_coprime += 1;
                    } else {
                        pairs_to_reduce.push((i, j, lmi.lcm(&lmj, &weights_padded, aw)));
                    }
                }
            }

            let pairs_spoly_reduced = pairs_to_reduce.len();
            let pairs_chain_skipped = 0usize;

            let nonzero_rem = AtomicUsize::new(0);
            if pairs_to_reduce.len() >= 512 {
                let mut by_wdeg: BTreeMap<u32, Vec<(usize, usize, Mono32W)>> = BTreeMap::new();
                for pr in pairs_to_reduce {
                    by_wdeg.entry(pr.2.wdeg).or_default().push(pr);
                }
                for (_wd, grp) in by_wdeg {
                    for batch in grp.chunks(32_768) {
                        idx_gb.reduce_pair_batch_macaulay(
                            batch,
                            &nonzero_rem,
                            &total_ops,
                            n_threads,
                        );
                    }
                }
            } else if n_threads >= 2 && pairs_to_reduce.len() >= 128 {
                let mid = pairs_to_reduce.len() / 2;
                let (l_slice, r_slice) = pairs_to_reduce.split_at(mid);
                std::thread::scope(|s| {
                    let h = s.spawn(|| {
                        let mut lops = 0u64;
                        for &(i, j, lcm) in r_slice {
                            if !idx_gb.spoly_reduces_to_zero(i, j, lcm, &mut lops) {
                                nonzero_rem.fetch_add(1, AtomicOrd::Relaxed);
                            }
                        }
                        total_ops.fetch_add(lops, AtomicOrd::Relaxed);
                    });
                    let mut lops = 0u64;
                    for &(i, j, lcm) in l_slice {
                        if !idx_gb.spoly_reduces_to_zero(i, j, lcm, &mut lops) {
                            nonzero_rem.fetch_add(1, AtomicOrd::Relaxed);
                        }
                    }
                    total_ops.fetch_add(lops, AtomicOrd::Relaxed);
                    h.join().expect("cert thread panicked");
                });
            } else {
                let mut local_ops = 0u64;
                for &(i, j, lcm) in &pairs_to_reduce {
                    if !idx_gb.spoly_reduces_to_zero(i, j, lcm, &mut local_ops) {
                        nonzero_rem.fetch_add(1, AtomicOrd::Relaxed);
                    }
                }
                total_ops.fetch_add(local_ops, AtomicOrd::Relaxed);
            }

            let spoly_nonzero = nonzero_rem.load(AtomicOrd::Relaxed);
            let certified = is_reduced && inputs_ok && spoly_nonzero == 0;

            BuchbergerCertReport {
                buchberger_certified: certified,
                is_minimal_and_tail_reduced: is_reduced,
                all_inputs_reduce_to_zero: inputs_ok,
                unsat_replay_verified: false,
                unsat_comb_terms: 0,
                unsat_intermediate_steps_checked: 0,
                prune_mode: "buchberger_first_criterion_only".into(),
                basis_size: m_len,
                total_pairs,
                pairs_coprime_skipped: pairs_coprime,
                pairs_chain_skipped,
                pairs_spoly_reduced,
                spoly_nonzero_remainders: spoly_nonzero,
                cert_field_ops: total_ops.load(AtomicOrd::Relaxed),
                cert_ms: t0.elapsed().as_secs_f64() * 1e3,
            }
        }
    }

    pub mod curve_safety {
        //! Mandatory Programmatic Curve-Safety Assertions & Zero-BSGS Point Counting (`CurveFp`):
        //! - Asserts `p > 3` is prime;
        //! - Asserts `Delta(E) != 0 (mod p)` and `j(E) != 0, 1728 (mod p)`;
        //! - Asserts non-2-isogenous and non-3-isogenous over `F_p_bar` to `j in {0, 1728}` via
        //!   classical modular polynomials `Phi_2(j, 0), Phi_2(j, 1728), Phi_3(j, 0), Phi_3(j, 1728) != 0 (mod p)`;
        //! - Asserts non-Tate-isogenous of ANY degree over `F_p` to `j in {0, 1728}` via Frobenius discriminant
        //!   `D_pos = 4p - t_E^2` (`t_E != 0`, `D_pos` not a square, `D_pos` not `3 * square`);
        //! - Asserts non-supersingular (`t_E != 0 mod p`), non-anomalous (`n != p`), high embedding degree
        //!   (`p^k != 1 mod n` for `1 <= k <= min(n-2, 64)`), and strictly prime order `n = #E(F_p)`!
        //! - Uses `O(p)` addition-only quadratic-residue bitset for `#E(F_p)` (ZERO BSGS / Pollard / Kangaroo!).

        use super::fp::{
            addm, invm, is_perfect_square_u128, is_prime_u64, mod_i128, mulm, negm, sqrtm, subm,
        };
        use super::json_sha::JsonObj;

        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
        pub struct AffinePt {
            pub infinity: bool,
            pub x: u64,
            pub y: u64,
        }

        impl AffinePt {
            pub const INFINITY: AffinePt = AffinePt {
                infinity: true,
                x: 0,
                y: 0,
            };

            pub fn new(x: u64, y: u64) -> Self {
                Self {
                    infinity: false,
                    x,
                    y,
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct CurveSafetyCertificate {
            pub p: u64,
            pub a: u64,
            pub b: u64,
            pub delta_mod_p: u64,
            pub j_invariant: u64,
            pub order_n: u64,
            pub trace_t: i64,
            pub frob_disc_abs: u128,
            pub delta_nonzero: bool,
            pub j_not_0_or_1728: bool,
            pub non_2_3_modpoly_isogenous_to_0_1728: bool,
            pub non_tate_fp_isogenous_to_0_1728: bool,
            pub non_supersingular: bool,
            pub non_anomalous: bool,
            pub prime_order: bool,
            pub embedding_deg_gt_64: bool,
        }

        impl CurveSafetyCertificate {
            pub fn to_json_obj(&self) -> JsonObj {
                let mut o = JsonObj::new();
                o.u64("p", self.p)
                    .u64("a", self.a)
                    .u64("b", self.b)
                    .u64("delta_mod_p", self.delta_mod_p)
                    .u64("j_invariant", self.j_invariant)
                    .u64("order_n", self.order_n)
                    .i64("trace_t", self.trace_t)
                    .bool("delta_nonzero", self.delta_nonzero)
                    .bool("j_not_0_or_1728", self.j_not_0_or_1728)
                    .bool(
                        "non_2_3_modpoly_isogenous_to_0_1728",
                        self.non_2_3_modpoly_isogenous_to_0_1728,
                    )
                    .bool(
                        "non_tate_fp_isogenous_to_0_1728",
                        self.non_tate_fp_isogenous_to_0_1728,
                    )
                    .bool("non_supersingular", self.non_supersingular)
                    .bool("non_anomalous", self.non_anomalous)
                    .bool("prime_order", self.prime_order)
                    .bool("embedding_deg_gt_64", self.embedding_deg_gt_64);
                o
            }
        }

        #[derive(Clone, Debug)]
        pub struct CurveFp {
            pub p: u64,
            pub a: u64,
            pub b: u64,
            pub j_invariant: u64,
            pub order_n: u64,
            pub trace_t: i64,
            pub cert: CurveSafetyCertificate,
        }

        pub fn count_points_qr_bitset(p: u64, a: u64, b: u64) -> u64 {
            assert!(
                (5..=5_000_000).contains(&p),
                "QR bitset point count sized for p <= 5,000,000"
            );
            let pu = p as usize;
            let mut qr_words = vec![0u64; pu.div_ceil(64)];
            let half = (p - 1) / 2;
            let mut sq = 1u64;
            let mut step = 3u64 % p;
            for _ in 1..=half {
                qr_words[(sq as usize) >> 6] |= 1u64 << (sq & 63);
                sq += step;
                if sq >= p {
                    sq -= p;
                }
                step += 2;
                if step >= p {
                    step -= p;
                }
            }

            let a = a % p;
            let b = b % p;
            let mut count = 1u64;
            for x in 0..p {
                let x2 = mulm(x, x, p);
                let rhs = addm(mulm(addm(x2, a, p), x, p), b, p);
                if rhs == 0 {
                    count += 1;
                } else if ((qr_words[(rhs as usize) >> 6] >> (rhs & 63)) & 1) == 1 {
                    count += 2;
                }
            }
            count
        }

        pub fn check_modpoly_2_3_not_0_1728(j: u64, p: u64) -> bool {
            let j = j % p;
            let r_phi2_0 = subm(j, 54_000 % p, p);
            let r_phi2_1728_a = subm(j, 1_728 % p, p);
            let r_phi2_1728_b = subm(j, 287_496 % p, p);
            let r_phi3_0_a = j;
            let r_phi3_0_b = addm(j, 12_288_000 % p, p);
            let j2 = mulm(j, j, p);
            let c1 = mulm(mod_i128(153_542_016, p), j, p);
            let c0 = mod_i128(1_790_957_481_984, p);
            let r_phi3_1728 = subm(subm(j2, c1, p), c0, p);

            r_phi2_0 != 0
                && r_phi2_1728_a != 0
                && r_phi2_1728_b != 0
                && r_phi3_0_a != 0
                && r_phi3_0_b != 0
                && r_phi3_1728 != 0
        }

        impl CurveFp {
            pub fn new_checked(p: u64, a: u64, b: u64) -> Result<Self, String> {
                Self::new_checked_with_known_order(p, a, b, None)
            }

            pub fn new_checked_with_known_order(
                p: u64,
                a: u64,
                b: u64,
                known_order_n: Option<u64>,
            ) -> Result<Self, String> {
                if p <= 3 || !is_prime_u64(p) {
                    return Err(format!("p={p} is not a prime > 3"));
                }
                let a = a % p;
                let b = b % p;
                let four_a3 = mulm(4 % p, mulm(a, mulm(a, a, p), p), p);
                let twentyseven_b2 = mulm(27 % p, mulm(b, b, p), p);
                let denom = addm(four_a3, twentyseven_b2, p);
                let delta = negm(mulm(16 % p, denom, p), p);
                if delta == 0 || denom == 0 {
                    return Err(format!("singular curve Delta == 0 mod {p}"));
                }
                let j = mulm(mulm(1728 % p, four_a3, p), invm(denom, p), p);
                if j == 0 || j == (1728 % p) {
                    return Err(format!("excluded j-invariant j={j} in {{0, 1728}} mod {p}"));
                }
                if !check_modpoly_2_3_not_0_1728(j, p) {
                    return Err(format!(
                        "curve j={j} is 2- or 3-isogenous to j in {{0, 1728}} mod {p}"
                    ));
                }

                let order_n = match known_order_n {
                    Some(n) => n,
                    None => count_points_qr_bitset(p, a, b),
                };
                if !is_prime_u64(order_n) {
                    return Err(format!("group order #E(F_{p}) = {order_n} is not prime"));
                }
                let trace_t = (p as i64) + 1 - (order_n as i64);
                if trace_t == 0 || trace_t.unsigned_abs().is_multiple_of(p) {
                    return Err(format!("supersingular curve t_E = {trace_t} mod {p}"));
                }
                if order_n == p {
                    return Err(format!("anomalous curve #E(F_{p}) = p = {p}"));
                }
                let four_p = 4u128 * (p as u128);
                let t2 = (trace_t as i128 * trace_t as i128) as u128;
                if t2 >= four_p {
                    return Err(format!("Hasse bound violation: t^2={t2} >= 4p={four_p}"));
                }
                let d_pos = four_p - t2;
                if is_perfect_square_u128(d_pos)
                    || (d_pos.is_multiple_of(3) && is_perfect_square_u128(d_pos / 3))
                {
                    return Err(format!(
                        "Tate F_p-isogenous to j in {{0, 1728}}: D_pos = 4p - t^2 = {d_pos}"
                    ));
                }

                let k_max = (order_n.saturating_sub(2)).min(64);
                let mut pk = 1u64;
                for k in 1..=k_max {
                    pk = mulm(pk, p % order_n, order_n);
                    if pk == 1 {
                        return Err(format!(
                            "low MOV embedding degree k={k} <= 64 (n={order_n})"
                        ));
                    }
                }

                let cert = CurveSafetyCertificate {
                    p,
                    a,
                    b,
                    delta_mod_p: delta,
                    j_invariant: j,
                    order_n,
                    trace_t,
                    frob_disc_abs: d_pos,
                    delta_nonzero: true,
                    j_not_0_or_1728: true,
                    non_2_3_modpoly_isogenous_to_0_1728: true,
                    non_tate_fp_isogenous_to_0_1728: true,
                    non_supersingular: true,
                    non_anomalous: true,
                    prime_order: true,
                    embedding_deg_gt_64: true,
                };
                let c = Self {
                    p,
                    a,
                    b,
                    j_invariant: j,
                    order_n,
                    trace_t,
                    cert,
                };
                c.assert_rules();
                if known_order_n.is_some() {
                    let g = c.first_generator();
                    assert!(c.mul(g, order_n).infinity, "known_order_n failed [n]G == O");
                }
                Ok(c)
            }

            pub fn assert_rules(&self) {
                assert!(self.p > 3 && is_prime_u64(self.p));
                let four_a3 = mulm(
                    4 % self.p,
                    mulm(self.a, mulm(self.a, self.a, self.p), self.p),
                    self.p,
                );
                let twentyseven_b2 = mulm(27 % self.p, mulm(self.b, self.b, self.p), self.p);
                let denom = addm(four_a3, twentyseven_b2, self.p);
                assert!(denom != 0, "MANDATORY RULE VIOLATION: Delta(E) == 0");
                let j = mulm(
                    mulm(1728 % self.p, four_a3, self.p),
                    invm(denom, self.p),
                    self.p,
                );
                assert!(
                    j != 0 && j != (1728 % self.p),
                    "MANDATORY RULE VIOLATION: j(E) in {{0, 1728}}"
                );
                assert!(
                    check_modpoly_2_3_not_0_1728(j, self.p),
                    "MANDATORY RULE VIOLATION: 2/3-isogenous to j in {{0, 1728}}"
                );
                assert!(self.trace_t != 0, "MANDATORY RULE VIOLATION: supersingular");
                assert!(
                    self.order_n != self.p,
                    "MANDATORY RULE VIOLATION: anomalous"
                );
                assert!(
                    is_prime_u64(self.order_n),
                    "MANDATORY RULE VIOLATION: order_n not prime"
                );
                let d_pos = 4u128 * (self.p as u128) - ((self.trace_t as i128).pow(2) as u128);
                assert!(
                    !(is_perfect_square_u128(d_pos)
                        || d_pos.is_multiple_of(3) && is_perfect_square_u128(d_pos / 3)),
                    "MANDATORY RULE VIOLATION: Tate-isogenous to j in {{0, 1728}}"
                );
            }

            pub fn find_a_minus_3_curve(p: u64, b_start: u64) -> Result<(Self, AffinePt), String> {
                let a = subm(0, 3 % p, p);
                for b in b_start.max(1)..p {
                    if let Ok(curve) = Self::new_checked(p, a, b) {
                        let gen_g = curve.first_generator();
                        return Ok((curve, gen_g));
                    }
                }
                Err(format!(
                    "no safe prime-order y^2 = x^3 - 3x + b curve found over F_{p}"
                ))
            }

            /// Find the first prime `p >= p_min` (`p <= p_max`) satisfying `divisor | (p + 1)`
            /// together with its smallest-`b` ordinary prime-order `y^2 = x^3 - 3x + b` curve.
            pub fn find_p_plus_1_divisible_curve(
                p_min: u64,
                p_max: u64,
                divisor: u64,
            ) -> Result<(Self, AffinePt), String> {
                let k_start = (p_min + 1).div_ceil(divisor).max(1);
                let k_end = (p_max + 1) / divisor;
                for k in k_start..=k_end {
                    let cand_p = k * divisor - 1;
                    if cand_p >= p_min && cand_p <= p_max && is_prime_u64(cand_p) {
                        if let Ok(pair) = Self::find_a_minus_3_curve(cand_p, 1) {
                            return Ok(pair);
                        }
                    }
                }
                Err(format!(
            "no prime p in [{p_min}..{p_max}] with {divisor} | (p + 1) and safe prime-order curve"
        ))
            }

            #[inline]
            pub fn rhs(&self, x: u64) -> u64 {
                let x = x % self.p;
                addm(
                    mulm(addm(mulm(x, x, self.p), self.a, self.p), x, self.p),
                    self.b,
                    self.p,
                )
            }

            pub fn is_on_curve(&self, pt: AffinePt) -> bool {
                pt.infinity || mulm(pt.y, pt.y, self.p) == self.rhs(pt.x)
            }

            pub fn lift_x(&self, x: u64) -> Option<AffinePt> {
                let y = sqrtm(self.rhs(x), self.p)?;
                Some(AffinePt::new(x % self.p, y))
            }

            pub fn first_generator(&self) -> AffinePt {
                self.assert_rules();
                for x in 1..self.p {
                    if let Some(pt) = self.lift_x(x) {
                        if pt.y != 0 {
                            assert!(self.mul(pt, self.order_n).infinity, "[n]G != O");
                            return pt;
                        }
                    }
                }
                panic!("no generator found on E(F_{})", self.p);
            }

            pub fn neg(&self, pt: AffinePt) -> AffinePt {
                if pt.infinity {
                    pt
                } else {
                    AffinePt::new(pt.x, negm(pt.y, self.p))
                }
            }

            pub fn double(&self, pt: AffinePt) -> AffinePt {
                if pt.infinity || pt.y == 0 {
                    return AffinePt::INFINITY;
                }
                let num = addm(
                    mulm(3 % self.p, mulm(pt.x, pt.x, self.p), self.p),
                    self.a,
                    self.p,
                );
                let den = invm(addm(pt.y, pt.y, self.p), self.p);
                let lam = mulm(num, den, self.p);
                let x3 = subm(mulm(lam, lam, self.p), addm(pt.x, pt.x, self.p), self.p);
                let y3 = subm(mulm(lam, subm(pt.x, x3, self.p), self.p), pt.y, self.p);
                AffinePt::new(x3, y3)
            }

            pub fn add(&self, p1: AffinePt, p2: AffinePt) -> AffinePt {
                if p1.infinity {
                    return p2;
                }
                if p2.infinity {
                    return p1;
                }
                if p1.x == p2.x {
                    if p1.y == p2.y {
                        return self.double(p1);
                    } else {
                        return AffinePt::INFINITY;
                    }
                }
                let lam = mulm(
                    subm(p2.y, p1.y, self.p),
                    invm(subm(p2.x, p1.x, self.p), self.p),
                    self.p,
                );
                let x3 = subm(subm(mulm(lam, lam, self.p), p1.x, self.p), p2.x, self.p);
                let y3 = subm(mulm(lam, subm(p1.x, x3, self.p), self.p), p1.y, self.p);
                AffinePt::new(x3, y3)
            }

            pub fn mul(&self, mut base: AffinePt, mut k: u64) -> AffinePt {
                let mut acc = AffinePt::INFINITY;
                while k > 0 {
                    if (k & 1) == 1 {
                        acc = self.add(acc, base);
                    }
                    base = self.double(base);
                    k >>= 1;
                }
                acc
            }
        }

        /// Deterministic non-planted generic target sampler on `curve` (`y_R != 0`, `x_R not in V`).
        pub fn sample_unsat_target(
            curve: &CurveFp,
            gen_g: AffinePt,
            tower: &super::multiradix_systems::MultiRadixTower,
            seed: u64,
        ) -> AffinePt {
            let mut rng = super::fp::SplitMix64::new(seed ^ 0x554E_5341_5430 ^ curve.p);
            for _ in 0..2048 {
                let k = rng.range(2, curve.order_n);
                let pt = curve.mul(gen_g, k);
                if !pt.infinity && pt.y != 0 && tower.v_abscissae.binary_search(&pt.x).is_err() {
                    return pt;
                }
            }
            panic!("failed to sample generic target on F_{}", curve.p);
        }
    }

    pub mod f4_engine {
        //! Unified Packed-Sparse Quasihomogeneous Pole-Weighted & Unweighted `wdegrevlex` F4 Engine (`f4_engine`):
        //! - Zero external dependencies (`std` only, `0` `unsafe`);
        //! - 48-Byte SWAR `u8`-Packed `Mono32W` (`wdeg: u32`, `udeg: u32`, `supp: u32`, `words: [u64; 4]`):
        //!   * Supports arbitrary positive pole-weight vectors `weights: &[u32]` AND standard unweighted `grevlex`
        //!     (`weights = [1, ..., 1]`, where `wdeg == udeg` makes `cmp_wgrevlex` bit-for-bit identical to `grevlex`);
        //!   * 8-variable parallel SWAR `mul`, `div_exact`, `cmp_wgrevlex`, and branchless 3-instruction `divides`;
        //! - Faugère Exact Pivot-Reducer Split (`r_best -> red_rows_meta`) so `free_cols` contains 100% strictly
        //!   irreducible monomials outside `<LM(G)>`;
        //! - Reference-Counted Bottom-Up `A^{-1} B` Reducer Schur Pre-Elimination (`memo_free[r] in Span(free_cols)`):
        //!   computes each reachable upper-triangular reducer's free-column normal form ONCE bottom-up (recycling
        //!   internal DAG nodes immediately when `red_parent_uses[r] == 0 && direct_pair_uses[r] == 0`, with an
        //!   `800 MiB` soft cap seamlessly falling back to `DenseAccU128`), eliminating redundant `100,000+`-row
        //!   reducer DAG traversals on deep binary towers like `(3, 5)` and `(2, 10)`;
        //! - 2-Thread `std::thread::scope` Parallel Row Reduction honoring `RAYON_NUM_THREADS=2`;
        //! - `O(piv_nnz)` 1D-Adjoint RREF Certificate Back-Substitution + Constructive `1 in I` `UnsatUnitCert`;
        //! - Quotient-Staircase Signature & Exact Variety Extraction (`extract_fp_solutions_from_gb`), plus
        //!   Generic `ConeField` Cold Weighted F4 (`wf4_solve_cone_field`) for 256-Bit NIST P-256 SAT Fallback!

        use std::cell::RefCell;
        use std::cmp::Ordering;
        use std::collections::{BTreeMap, HashMap, HashSet};
        use std::hash::{BuildHasherDefault, Hash, Hasher};
        use std::sync::atomic::{AtomicBool, AtomicU64, Ordering as AtomicOrd};
        use std::time::{Duration, Instant};

        use super::fp::{
            addm, powm, subm, Barrett, ConeField, FieldOpCounts, MPoly, SplitMix64, UPolyFp,
        };
        use super::json_sha::{max_worker_threads, ThrottledRssMonitor};

        pub const MAX_VARS: usize = 32;
        pub const WORDS: usize = 8;
        const SWAR_HI: u64 = 0x8000_8000_8000_8000;
        const SWAR_7F: u64 = 0x7FFF_7FFF_7FFF_7FFF;

        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub struct Mono32W {
            pub wdeg: u32,
            pub udeg: u32,
            pub supp: u32,
            pub words: [u64; WORDS],
        }

        #[derive(Default, Clone, Copy)]
        pub struct FastHasher(u64);
        impl Hasher for FastHasher {
            #[inline]
            fn write(&mut self, bytes: &[u8]) {
                for &b in bytes {
                    self.0 = self.0.wrapping_mul(0x0100_0000_01b3) ^ (b as u64);
                }
            }
            #[inline]
            fn write_u64(&mut self, i: u64) {
                if self.0 == 0 {
                    self.0 = i;
                } else {
                    self.0 = self.0.rotate_left(23).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ i;
                }
            }
            #[inline]
            fn write_usize(&mut self, i: usize) {
                self.0 = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ self.0.rotate_left(19);
            }
            #[inline]
            fn finish(&self) -> u64 {
                self.0
            }
        }

        pub type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<FastHasher>>;
        pub type FastSet<K> = HashSet<K, BuildHasherDefault<FastHasher>>;

        const WORD_MIX: [u64; WORDS] = [
            0x9E37_79B9_7F4A_7C15,
            0xBF58_476D_1CE4_E5B9,
            0x94D0_49BB_1331_11EB,
            0xD6E8_FEB8_6659_FD93,
            0xA076_1D64_78BD_642F,
            0xE703_7ED1_A0B4_28DB,
            0x8EBC_6AF0_9C88_C6E3,
            0x5899_65CC_7537_4CC3,
        ];

        #[inline(always)]
        pub fn word_hash_contrib(k: usize, w: u64) -> u64 {
            w.wrapping_mul(WORD_MIX[k]).rotate_left(31)
        }

        #[inline(always)]
        pub fn finalize_mono_hash(word_sum: u64, wdeg: u32, udeg: u32, supp: u32) -> u64 {
            let mut h = word_sum
                ^ (((wdeg as u64) << 32) | (udeg as u64))
                ^ ((supp as u64).wrapping_mul(0x517C_C1B7_2722_0A95));
            h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            h ^ (h >> 31)
        }

        #[inline(always)]
        pub fn swar_nonzero_u16_mask(w: u64) -> u32 {
            if w == 0 {
                0
            } else {
                let hi = ((w + SWAR_7F) & SWAR_HI) >> 15;
                ((hi | (hi >> 15) | (hi >> 30) | (hi >> 45)) & 0xF) as u32
            }
        }

        impl Hash for Mono32W {
            #[inline(always)]
            fn hash<H: Hasher>(&self, state: &mut H) {
                state.write_u64(self.fast_hash());
            }
        }

        impl Mono32W {
            #[inline(always)]
            pub fn active_words_for(n_vars: usize) -> usize {
                assert!(n_vars <= MAX_VARS, "n_vars={n_vars} > {MAX_VARS}");
                n_vars.div_ceil(4).max(1)
            }

            #[inline(always)]
            pub fn one() -> Self {
                Self::default()
            }

            #[inline(always)]
            pub fn word_hash_sum(&self, active_words: usize) -> u64 {
                let mut s = 0u64;
                for k in 0..active_words {
                    let w = self.words[k];
                    if w != 0 {
                        s = s.wrapping_add(word_hash_contrib(k, w));
                    }
                }
                s
            }

            #[inline(always)]
            pub fn fast_hash(&self) -> u64 {
                finalize_mono_hash(self.word_hash_sum(WORDS), self.wdeg, self.udeg, self.supp)
            }

            pub fn from_exps(exps: &[u16], weights: &[u32]) -> Self {
                assert!(exps.len() <= MAX_VARS, "n_vars={} > {MAX_VARS}", exps.len());
                assert_eq!(exps.len(), weights.len());
                let mut words = [0u64; WORDS];
                let mut wdeg = 0u64;
                let mut udeg = 0u32;
                let mut supp = 0u32;
                for (i, &e) in exps.iter().enumerate() {
                    if e != 0 {
                        assert!(
                            e <= 32_767,
                            "exponent {e} > 32767 exceeds SWAR u16 lane limit"
                        );
                        words[i >> 2] |= (e as u64) << ((i & 3) * 16);
                        udeg += e as u32;
                        wdeg += (e as u64) * (weights[i] as u64);
                        supp |= 1u32 << i;
                    }
                }
                assert!(wdeg <= u32::MAX as u64, "wdeg overflow u32");
                Self {
                    wdeg: wdeg as u32,
                    udeg,
                    supp,
                    words,
                }
            }

            pub fn var(i: usize, weight: u32) -> Self {
                assert!(i < MAX_VARS);
                let mut words = [0u64; WORDS];
                words[i >> 2] = 1u64 << ((i & 3) * 16);
                Self {
                    wdeg: weight,
                    udeg: 1,
                    supp: 1u32 << i,
                    words,
                }
            }

            pub fn to_exps(&self, n_vars: usize) -> Vec<u16> {
                (0..n_vars).map(|i| self.exp(i)).collect()
            }

            #[inline(always)]
            pub fn exp(&self, i: usize) -> u16 {
                ((self.words[i >> 2] >> ((i & 3) * 16)) & 0xFFFF) as u16
            }

            #[inline(always)]
            pub fn eq_active(&self, other: &Self, active_words: usize) -> bool {
                self.wdeg == other.wdeg
                    && self.udeg == other.udeg
                    && self.supp == other.supp
                    && self.words[..active_words] == other.words[..active_words]
            }

            #[inline(always)]
            pub fn mul(self, rhs: Self, active_words: usize) -> Self {
                let wdeg = self.wdeg + rhs.wdeg;
                let udeg = self.udeg + rhs.udeg;
                let supp = self.supp | rhs.supp;
                let mut words = [0u64; WORDS];
                for k in 0..active_words {
                    let s = self.words[k] + rhs.words[k];
                    debug_assert!((s & SWAR_HI) == 0, "SWAR u16 lane overflow in Mono32W::mul");
                    words[k] = s;
                }
                Self {
                    wdeg,
                    udeg,
                    supp,
                    words,
                }
            }

            #[inline(always)]
            pub fn div_exact(self, divisor: Self, active_words: usize) -> Self {
                let mut words = [0u64; WORDS];
                let mut supp = 0u32;
                for k in 0..active_words {
                    let w = self.words[k] - divisor.words[k];
                    words[k] = w;
                    supp |= swar_nonzero_u16_mask(w) << (k * 4);
                }
                Self {
                    wdeg: self.wdeg - divisor.wdeg,
                    udeg: self.udeg - divisor.udeg,
                    supp,
                    words,
                }
            }

            #[inline(always)]
            pub fn divides(&self, target: &Self, active_words: usize) -> bool {
                if (self.supp & !target.supp) != 0
                    || self.wdeg > target.wdeg
                    || self.udeg > target.udeg
                {
                    return false;
                }
                for k in 0..active_words {
                    if (((target.words[k] | SWAR_HI) - self.words[k]) & SWAR_HI) != SWAR_HI {
                        return false;
                    }
                }
                true
            }

            #[inline(always)]
            pub fn lcm(
                &self,
                rhs: &Self,
                weights_padded: &[u32; MAX_VARS],
                active_words: usize,
            ) -> Self {
                let mut words = [0u64; WORDS];
                let mut udeg = 0u32;
                let mut wdeg = 0u64;
                for k in 0..active_words {
                    let wa = self.words[k];
                    let wb = rhs.words[k];
                    let comb = wa | wb;
                    if comb == 0 {
                        continue;
                    }
                    let base = k * 4;
                    let mut w = 0u64;
                    for b in 0..4 {
                        let sh = b * 16;
                        let ea = (wa >> sh) & 0xFFFF;
                        let eb = (wb >> sh) & 0xFFFF;
                        let m = ea.max(eb);
                        if m != 0 {
                            w |= m << sh;
                            udeg += m as u32;
                            wdeg += m * (weights_padded[base + b] as u64);
                        }
                    }
                    words[k] = w;
                }
                Self {
                    wdeg: wdeg as u32,
                    udeg,
                    supp: self.supp | rhs.supp,
                    words,
                }
            }

            #[inline(always)]
            pub fn lcm_equals(&self, rhs: &Self, target: &Self, active_words: usize) -> bool {
                if (self.supp | rhs.supp) != target.supp {
                    return false;
                }
                for k in 0..active_words {
                    let wa = self.words[k];
                    let wb = rhs.words[k];
                    let wt = target.words[k];
                    if wa == 0 {
                        if wb != wt {
                            return false;
                        }
                    } else if wb == 0 {
                        if wa != wt {
                            return false;
                        }
                    } else {
                        for b in 0..4 {
                            let sh = b * 16;
                            let ea = (wa >> sh) & 0xFFFF;
                            let eb = (wb >> sh) & 0xFFFF;
                            let et = (wt >> sh) & 0xFFFF;
                            if ea.max(eb) != et {
                                return false;
                            }
                        }
                    }
                }
                true
            }

            /// Quasihomogeneous Weighted Grevlex (`x_0 > x_1 > ... > x_{n-1}`):
            /// Larger `wdeg` first; ties broken by SMALLER exponent in the highest-index differing variable.
            #[inline(always)]
            pub fn cmp_wgrevlex(&self, other: &Self, active_words: usize) -> Ordering {
                match self.wdeg.cmp(&other.wdeg) {
                    Ordering::Equal => {}
                    ord => return ord,
                }
                for k in (0..active_words).rev() {
                    let wa = self.words[k];
                    let wb = other.words[k];
                    if wa != wb {
                        return wb.cmp(&wa);
                    }
                }
                Ordering::Equal
            }
        }

        impl PartialOrd for Mono32W {
            #[inline(always)]
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }

        impl Ord for Mono32W {
            #[inline(always)]
            fn cmp(&self, other: &Self) -> Ordering {
                self.cmp_wgrevlex(other, WORDS)
            }
        }

        pub type GPoly = Vec<(Mono32W, u32)>;

        pub fn mpoly_to_gpoly(f: &MPoly, weights: &[u32], p: u64, active_words: usize) -> GPoly {
            let fp = Barrett::new(p);
            let mut out: GPoly = f
                .terms
                .iter()
                .filter_map(|(e, &c)| {
                    let v = (c % p) as u32;
                    (v != 0).then(|| (Mono32W::from_exps(e, weights), v))
                })
                .collect();
            normalise_gpoly(&mut out, fp, active_words);
            out
        }

        pub fn gpoly_to_mpoly(f: &GPoly, n_vars: usize) -> MPoly {
            let mut out = MPoly::zero(n_vars);
            for &(m, c) in f {
                if c != 0 {
                    out.terms.insert(m.to_exps(n_vars), c as u64);
                }
            }
            out
        }

        pub fn normalise_gpoly(out: &mut GPoly, fp: Barrett, active_words: usize) {
            let p = fp.p as u32;
            out.retain(|(_, c)| !c.is_multiple_of(p));
            out.sort_unstable_by(|(a, _), (b, _)| b.cmp_wgrevlex(a, active_words));
            out.dedup_by(|later, kept| {
                if later.0.eq_active(&kept.0, active_words) {
                    let s = kept.1 + (later.1 % p);
                    kept.1 = if s >= p { s - p } else { s };
                    true
                } else {
                    false
                }
            });
            out.retain(|(_, c)| *c != 0);
            if !out.is_empty() && out[0].1 != 1 {
                let inv = fp.inv(out[0].1 as u64);
                out[0].1 = 1;
                for (_, c) in &mut out[1..] {
                    *c = fp.mul(*c as u64, inv) as u32;
                }
            }
        }

        // ── Delayed-Reduction `u128` Dense Strip Accumulator (`DenseAccU128`) ──

        pub struct DenseAccU128 {
            pub vals: Vec<u128>,
            pub min_col: usize,
            pub max_col_excl: usize,
        }

        impl DenseAccU128 {
            pub fn new() -> Self {
                Self {
                    vals: Vec::new(),
                    min_col: usize::MAX,
                    max_col_excl: 0,
                }
            }

            #[inline]
            pub fn clear_dirty(&mut self) {
                if self.min_col < self.max_col_excl {
                    let end = self.max_col_excl.min(self.vals.len());
                    if self.min_col < end {
                        self.vals[self.min_col..end].fill(0);
                    }
                }
                self.min_col = usize::MAX;
                self.max_col_excl = 0;
            }

            #[inline]
            pub fn prepare(&mut self, n_cols: usize) {
                self.clear_dirty();
                let need = n_cols.max(16);
                if self.vals.len() < need {
                    self.vals.resize(need.next_power_of_two(), 0);
                }
            }

            #[inline(always)]
            pub fn add_single(&mut self, col: usize, val: u32) {
                if val == 0 {
                    return;
                }
                self.vals[col] += val as u128;
                if col < self.min_col {
                    self.min_col = col;
                }
                if col + 1 > self.max_col_excl {
                    self.max_col_excl = col + 1;
                }
            }

            #[inline(always)]
            pub fn add_mul_zip(&mut self, mul: u32, cols: &[u32], coeffs: &[u32]) {
                if cols.is_empty() || mul == 0 {
                    return;
                }
                let c0 = cols[0] as usize;
                let c_last = cols[cols.len() - 1] as usize;
                let lo = c0.min(c_last);
                let hi = c0.max(c_last) + 1;
                if lo < self.min_col {
                    self.min_col = lo;
                }
                if hi > self.max_col_excl {
                    self.max_col_excl = hi;
                }
                let vals = self.vals.as_mut_slice();
                if mul == 1 {
                    for (&c_u32, &v) in cols.iter().zip(coeffs) {
                        vals[c_u32 as usize] += v as u128;
                    }
                } else {
                    let m64 = mul as u64;
                    for (&c_u32, &v) in cols.iter().zip(coeffs) {
                        vals[c_u32 as usize] += ((v as u64) * m64) as u128;
                    }
                }
            }
        }

        impl Default for DenseAccU128 {
            fn default() -> Self {
                Self::new()
            }
        }

        thread_local! {
            static TLS_DENSE_ACC: RefCell<(DenseAccU128, DenseAccU128)> =
                RefCell::new((DenseAccU128::new(), DenseAccU128::new()));
        }

        // ── Generational Open-Addressed Monomial Interner ──

        pub struct MonoInterner {
            slots: Vec<(u64, u32, u32)>,
            cur_gen: u32,
        }

        impl MonoInterner {
            pub fn with_capacity(cap_pow2: usize) -> Self {
                let cap = cap_pow2.next_power_of_two().max(1024);
                Self {
                    slots: vec![(0, 0, 0); cap],
                    cur_gen: 1,
                }
            }

            #[inline]
            pub fn begin_round(&mut self) {
                self.cur_gen = self.cur_gen.wrapping_add(1);
                if self.cur_gen == 0 {
                    self.slots.fill((0, 0, 0));
                    self.cur_gen = 1;
                }
            }

            #[cold]
            fn grow(&mut self, monos: &[Mono32W], active_words: usize) {
                let new_cap = (self.slots.len() * 2).max(2048);
                self.slots = vec![(0, 0, 0); new_cap];
                self.cur_gen = 1;
                let mask = new_cap - 1;
                for (id, m) in monos.iter().enumerate() {
                    let h =
                        finalize_mono_hash(m.word_hash_sum(active_words), m.wdeg, m.udeg, m.supp);
                    let mut slot = (h as usize) & mask;
                    while self.slots[slot].1 == 1 {
                        slot = (slot + 1) & mask;
                    }
                    self.slots[slot] = (h, 1, id as u32);
                }
            }

            #[inline(always)]
            pub fn intern_with_hash(
                &mut self,
                m: &Mono32W,
                h: u64,
                active_words: usize,
                monos: &mut Vec<Mono32W>,
                done: &mut Vec<bool>,
                queue: &mut Vec<u32>,
            ) -> u32 {
                if (monos.len() + 1) * 2 > self.slots.len() {
                    self.grow(monos, active_words);
                }
                let g = self.cur_gen;
                let mask = self.slots.len() - 1;
                let mut slot = (h as usize) & mask;
                loop {
                    let (sh, sg, sid) = self.slots[slot];
                    if sg != g {
                        let id = monos.len() as u32;
                        self.slots[slot] = (h, g, id);
                        monos.push(*m);
                        done.push(false);
                        queue.push(id);
                        return id;
                    }
                    if sh == h && monos[sid as usize].eq_active(m, active_words) {
                        return sid;
                    }
                    slot = (slot + 1) & mask;
                }
            }
        }

        pub struct CompactBasisPoly {
            monos: Vec<Mono32W>,
            word_hashes: Vec<u64>,
        }

        impl CompactBasisPoly {
            pub fn from_gpoly(f: &GPoly, active_words: usize) -> Self {
                let mut monos = Vec::with_capacity(f.len());
                let mut word_hashes = Vec::with_capacity(f.len());
                for &(m, _) in f {
                    monos.push(m);
                    word_hashes.push(m.word_hash_sum(active_words));
                }
                monos.shrink_to_fit();
                word_hashes.shrink_to_fit();
                Self { monos, word_hashes }
            }

            #[inline]
            pub fn len(&self) -> usize {
                self.monos.len()
            }

            #[inline]
            pub fn is_empty(&self) -> bool {
                self.monos.is_empty()
            }

            #[inline]
            pub fn free_memory(&mut self) {
                self.monos = Vec::new();
                self.word_hashes = Vec::new();
            }

            pub fn to_gpoly(&self, coeffs: &[u32]) -> GPoly {
                assert_eq!(self.monos.len(), coeffs.len());
                self.monos
                    .iter()
                    .copied()
                    .zip(coeffs.iter().copied())
                    .collect()
            }

            #[inline(always)]
            pub fn push_multiplied_ids(
                &self,
                mult: Mono32W,
                active_words: usize,
                interner: &mut MonoInterner,
                monos: &mut Vec<Mono32W>,
                done: &mut Vec<bool>,
                queue: &mut Vec<u32>,
                raw_col_ids: &mut Vec<u32>,
            ) {
                raw_col_ids.reserve(self.monos.len());
                if mult.udeg == 0 {
                    for (&tm, &wh) in self.monos.iter().zip(&self.word_hashes) {
                        let h = finalize_mono_hash(wh, tm.wdeg, tm.udeg, tm.supp);
                        let id =
                            interner.intern_with_hash(&tm, h, active_words, monos, done, queue);
                        raw_col_ids.push(id);
                    }
                    return;
                }
                for &tm in &self.monos {
                    let prod = tm.mul(mult, active_words);
                    let h = finalize_mono_hash(
                        prod.word_hash_sum(active_words),
                        prod.wdeg,
                        prod.udeg,
                        prod.supp,
                    );
                    let id = interner.intern_with_hash(&prod, h, active_words, monos, done, queue);
                    raw_col_ids.push(id);
                }
            }
        }

        #[derive(Clone, Copy, Debug)]
        pub struct CritPair {
            pub seq: u64,
            pub i: usize,
            pub j: usize,
            pub lcm: Mono32W,
        }

        /// Bucketed Gebauer-Möller critical-pair update with dominated-LM retirement (`wdeg` + `udeg` aware).
        #[allow(clippy::too_many_arguments)]
        pub fn gm_update(
            h: Mono32W,
            lms: &[Mono32W],
            pairs: &mut Vec<CritPair>,
            pair_refcnt: &mut [u32],
            alive: &mut [bool],
            k: usize,
            weights_padded: &[u32; MAX_VARS],
            active_words: usize,
            div_buckets: &mut [Vec<(usize, u32, u32, u32)>],
        ) -> Vec<(usize, Mono32W)> {
            let h_supp = h.supp;

            let mut w = 0usize;
            for r in 0..pairs.len() {
                let pr = pairs[r];
                let drop_it = (h_supp & !pr.lcm.supp) == 0
                    && h.wdeg <= pr.lcm.wdeg
                    && h.udeg <= pr.lcm.udeg
                    && h.divides(&pr.lcm, active_words)
                    && !lms[pr.i].lcm_equals(&h, &pr.lcm, active_words)
                    && !lms[pr.j].lcm_equals(&h, &pr.lcm, active_words);
                if drop_it {
                    pair_refcnt[pr.i] -= 1;
                    pair_refcnt[pr.j] -= 1;
                } else {
                    pairs[w] = pr;
                    w += 1;
                }
            }
            pairs.truncate(w);

            let mut cand: Vec<(u32, u32, usize, u32, bool, Mono32W)> = Vec::new();
            for i in 0..k {
                if alive[i] {
                    let s = lms[i].supp | h_supp;
                    let coprime = (lms[i].supp & h_supp) == 0;
                    let l = if coprime {
                        lms[i].mul(h, active_words)
                    } else {
                        lms[i].lcm(&h, weights_padded, active_words)
                    };
                    cand.push((l.wdeg, l.udeg, i, s, coprime, l));
                }
            }
            // Retire `i` whose LM is divisible by `h` ONLY AFTER forming the critical pair `(i, k)`!
            // Otherwise `g_i` would be silently deleted from the ideal without ever reducing `g_i` by `g_k`.
            for i in 0..k {
                if alive[i] && h.divides(&lms[i], active_words) {
                    alive[i] = false;
                }
            }
            cand.sort_unstable_by(|a, b| {
                a.0.cmp(&b.0)
                    .then_with(|| a.1.cmp(&b.1))
                    .then_with(|| (b.4 as u8).cmp(&(a.4 as u8)))
                    .then_with(|| a.2.cmp(&b.2))
            });

            let m = cand.len();
            let mut kept = vec![true; m];
            if m > 0 {
                for b in div_buckets.iter_mut() {
                    b.clear();
                }
                let mut grp_start = 0usize;
                while grp_start < m {
                    let g_wdeg = cand[grp_start].0;
                    let g_udeg = cand[grp_start].1;
                    let mut grp_end = grp_start + 1;
                    while grp_end < m && cand[grp_end].0 == g_wdeg && cand[grp_end].1 == g_udeg {
                        grp_end += 1;
                    }
                    for a in grp_start..grp_end {
                        if !cand[a].4 {
                            let has_later_dup = ((a + 1)..grp_end)
                                .any(|b| cand[b].5.eq_active(&cand[a].5, active_words));
                            if has_later_dup {
                                kept[a] = false;
                                continue;
                            }
                            let a_supp = cand[a].3;
                            let mut rem = a_supp;
                            'outer: while rem != 0 {
                                let v = rem.trailing_zeros() as usize;
                                rem &= rem - 1;
                                for &(b, b_supp, b_wdeg, b_udeg) in &div_buckets[v] {
                                    if (b_supp & !a_supp) == 0
                                        && b_wdeg <= g_wdeg
                                        && b_udeg < g_udeg
                                        && cand[b].5.divides(&cand[a].5, active_words)
                                    {
                                        kept[a] = false;
                                        break 'outer;
                                    }
                                }
                            }
                        }
                    }
                    for a in grp_start..grp_end {
                        if kept[a]
                            && !((a + 1)..grp_end)
                                .any(|b| kept[b] && cand[b].5.eq_active(&cand[a].5, active_words))
                        {
                            let a_supp = cand[a].3;
                            let anchor = 31 - (a_supp.leading_zeros() as usize);
                            div_buckets[anchor].push((a, a_supp, g_wdeg, g_udeg));
                        }
                    }
                    grp_start = grp_end;
                }
            }

            cand.into_iter()
                .zip(kept)
                .filter_map(|((_, _, i, _, cp, l), keep)| (!cp && keep).then_some((i, l)))
                .collect()
        }

        // ── Config, Metrics, & Constructive `1 in I` UNSAT Replay Certificate ──

        #[derive(Clone, Debug)]
        pub struct F4Config {
            pub max_wdegree: u32,
            pub max_cols_cap: usize,
            pub max_nnz_cap: usize,
            pub max_pivot_nnz_cap: usize,
            pub max_rss_bytes: u64,
            pub budget: Option<Duration>,
            pub parallel_la: bool,
            pub use_bottom_up_schur: bool,
            pub record_unsat_cert: bool,
        }

        impl Default for F4Config {
            fn default() -> Self {
                Self {
                    max_wdegree: 100_000_000,
                    max_cols_cap: 2_500_000,
                    max_nnz_cap: 900_000_000,
                    max_pivot_nnz_cap: 350_000_000,
                    max_rss_bytes: 4_800 * 1024 * 1024, // < 4.8 GiB soft guard (strictly < 5.2 GiB target)
                    budget: Some(Duration::from_secs(180)),
                    parallel_la: true,
                    use_bottom_up_schur: true,
                    record_unsat_cert: true,
                }
            }
        }

        #[derive(Clone, Debug, Default)]
        pub struct F4Metrics {
            pub wdegree_reached: u32,
            pub udegree_reached: u32,
            pub steps: usize,
            pub max_rows: usize,
            pub max_cols: usize,
            pub max_free_cols: usize,
            pub max_nnz: usize,
            pub max_pivot_nnz: usize,
            pub total_macaulay_rows: usize,
            pub schur_memo_reducers: usize,
            pub f4_field_ops: u64,
            pub inv_count: u64,
            pub wall_ms: f64,
            pub peak_rss_mib: f64,
            pub inconsistent: bool,
            pub timed_out: bool,
            pub capped: bool,
            pub cap_reason: String,
            pub basis_size_inserted: usize,
            pub basis_size_reduced: usize,
        }

        #[derive(Clone, Debug)]
        pub struct UnsatUnitCert {
            pub all_intermediate_steps_verified: bool,
            pub intermediate_steps_checked: usize,
            pub unique_polys: Vec<GPoly>,
            pub final_comb: Vec<(usize, Mono32W, u32)>,
        }

        pub struct F4Result {
            pub basis: Vec<GPoly>,
            pub metrics: F4Metrics,
            pub unsat_cert: Option<UnsatUnitCert>,
        }

        struct ReducedPairRow {
            cols: Vec<u32>,
            coeffs: Vec<u32>,
            piv_ops: Vec<(u32, u32)>,
        }

        struct MemoFreeTail {
            fcs: Vec<u32>,
            vals: Vec<u32>,
        }

        #[allow(clippy::too_many_arguments)]
        fn reconstruct_poly_combination(
            pair_alphas: &[(u32, u32)],
            pair_rows_meta: &[(u32, u32, u32, Mono32W)],
            red_rows_meta: &[(u32, u32, u32, Mono32W)],
            raw_col_ids: &[u32],
            col_dispatch: &[u32],
            basis_coeffs: &[Vec<u32>],
            n_cols: usize,
            fp: Barrett,
            acc: &mut DenseAccU128,
        ) -> (FastMap<(u32, Mono32W), u32>, Vec<(u32, u32)>) {
            const IS_FREE_BIT: u32 = 0x8000_0000;
            let p_u32 = fp.p as u32;
            acc.prepare(n_cols);
            let mut comb: FastMap<(u32, Mono32W), u32> = FastMap::default();

            for &(pr_idx_u32, alpha) in pair_alphas {
                if alpha == 0 {
                    continue;
                }
                let (b_idx, start, len, mult) = pair_rows_meta[pr_idx_u32 as usize];
                let cols = &raw_col_ids[(start as usize)..(start as usize + len as usize)];
                let coeffs = &basis_coeffs[b_idx as usize];
                acc.add_mul_zip(alpha, cols, coeffs);
                let entry = comb.entry((b_idx, mult)).or_insert(0);
                let s = *entry + alpha;
                *entry = if s >= p_u32 { s - p_u32 } else { s };
            }

            let mut free_residual: Vec<(u32, u32)> = Vec::new();
            let mut c = acc.min_col;
            while c < acc.max_col_excl {
                let raw = acc.vals[c];
                if raw != 0 {
                    acc.vals[c] = 0;
                    let f = fp.reduce_u128(raw);
                    if f != 0 {
                        let tag = col_dispatch[c];
                        if (tag & IS_FREE_BIT) != 0 {
                            free_residual.push((tag & !IS_FREE_BIT, f));
                        } else {
                            let (rb_idx, rstart, rlen, rmult) = red_rows_meta[tag as usize];
                            let beta = p_u32 - f;
                            let rcols = &raw_col_ids
                                [(rstart as usize + 1)..(rstart as usize + rlen as usize)];
                            let rcoeffs = &basis_coeffs[rb_idx as usize][1..];
                            acc.add_mul_zip(beta, rcols, rcoeffs);
                            let entry = comb.entry((rb_idx, rmult)).or_insert(0);
                            let s = *entry + beta;
                            *entry = if s >= p_u32 { s - p_u32 } else { s };
                        }
                    }
                }
                c += 1;
            }
            acc.min_col = usize::MAX;
            acc.max_col_excl = 0;
            comb.retain(|_, &mut v| v != 0);
            (comb, free_residual)
        }

        fn unroll_piv_history_to_pairs(
            init_piv_weights: &[(u32, u32)],
            extra_pair_term: Option<(u32, u32)>,
            piv_origin_pair: &[u32],
            piv_lead_scale: &[u32],
            piv_history: &[Vec<(u32, u32)>],
            fp: Barrett,
        ) -> Vec<(u32, u32)> {
            let n_piv = piv_origin_pair.len();
            let p = fp.p;
            let mut w_piv = vec![0u64; n_piv];
            for &(pidx, w) in init_piv_weights {
                w_piv[pidx as usize] = addm(w_piv[pidx as usize], w as u64, p);
            }
            let mut pair_map: FastMap<u32, u64> = FastMap::default();
            if let Some((pr, w)) = extra_pair_term {
                pair_map.insert(pr, (w as u64) % p);
            }
            for pidx in (0..n_piv).rev() {
                let wp = w_piv[pidx];
                if wp == 0 {
                    continue;
                }
                let scaled = fp.mul(wp, piv_lead_scale[pidx] as u64);
                let orig = piv_origin_pair[pidx];
                let slot = pair_map.entry(orig).or_insert(0);
                *slot = addm(*slot, scaled, p);
                for &(prev_pidx, mul_u32) in &piv_history[pidx] {
                    let add_w = fp.mul(scaled, mul_u32 as u64);
                    w_piv[prev_pidx as usize] = addm(w_piv[prev_pidx as usize], add_w, p);
                }
            }
            pair_map
                .into_iter()
                .filter_map(|(k, v)| (v % p != 0).then_some((k, (v % p) as u32)))
                .collect()
        }

        pub fn f4_solve_wgrevlex(
            eqs: &[MPoly],
            weights: &[u32],
            p: u64,
            cfg: &F4Config,
        ) -> F4Result {
            let n_vars = weights.len();
            let aw = Mono32W::active_words_for(n_vars);
            let gpolys: Vec<GPoly> = eqs
                .iter()
                .map(|f| mpoly_to_gpoly(f, weights, p, aw))
                .filter(|g| !g.is_empty())
                .collect();
            f4_wgrevlex_core(&gpolys, weights, p, cfg)
        }

        pub fn f4_solve_grevlex(eqs: &[MPoly], n_vars: usize, p: u64, cfg: &F4Config) -> F4Result {
            let weights = vec![1u32; n_vars];
            f4_solve_wgrevlex(eqs, &weights, p, cfg)
        }

        pub fn f4_wgrevlex_core(
            input: &[GPoly],
            weights: &[u32],
            p: u64,
            cfg: &F4Config,
        ) -> F4Result {
            let t0 = Instant::now();
            let deadline = cfg.budget.map(|b| t0 + b);
            let mut rss_mon = ThrottledRssMonitor::new(1500);
            let fp = Barrett::new(p);
            let p_u32 = p as u32;
            let n_vars = weights.len();
            let active_words = Mono32W::active_words_for(n_vars);
            let n_threads = if cfg.parallel_la {
                max_worker_threads()
            } else {
                1
            };

            let mut weights_padded = [0u32; MAX_VARS];
            for (i, &w) in weights.iter().enumerate() {
                assert!(w >= 1, "all pole weights must be >= 1");
                weights_padded[i] = w;
            }

            let mut metrics = F4Metrics::default();

            let mut basis: Vec<CompactBasisPoly> = Vec::new();
            let mut basis_coeffs: Vec<Vec<u32>> = Vec::new();
            let mut lms: Vec<Mono32W> = Vec::new();
            let mut alive: Vec<bool> = Vec::new();
            let mut pair_refcnt: Vec<u32> = Vec::new();
            let mut pairs: Vec<CritPair> = Vec::new();
            let mut next_pair_seq = 0u64;
            let mut pairs_dirty = false;
            let mut gm_div_buckets: Vec<Vec<(usize, u32, u32, u32)>> = vec![Vec::new(); MAX_VARS];

            let add_poly = |f: GPoly,
                            basis: &mut Vec<CompactBasisPoly>,
                            basis_coeffs: &mut Vec<Vec<u32>>,
                            lms: &mut Vec<Mono32W>,
                            alive: &mut Vec<bool>,
                            pair_refcnt: &mut Vec<u32>,
                            pairs: &mut Vec<CritPair>,
                            next_seq: &mut u64,
                            pairs_dirty: &mut bool,
                            div_buckets: &mut [Vec<(usize, u32, u32, u32)>],
                            metrics: &mut F4Metrics| {
                let k = basis.len();
                let h = f[0].0;
                let new_p = gm_update(
                    h,
                    lms,
                    pairs,
                    pair_refcnt,
                    alive,
                    k,
                    &weights_padded,
                    active_words,
                    div_buckets,
                );
                pair_refcnt.push(0);
                for (i, l) in new_p {
                    if l.wdeg <= cfg.max_wdegree {
                        pair_refcnt[i] += 1;
                        pair_refcnt[k] += 1;
                        let seq = *next_seq;
                        *next_seq += 1;
                        pairs.push(CritPair {
                            seq,
                            i,
                            j: k,
                            lcm: l,
                        });
                        *pairs_dirty = true;
                    } else {
                        metrics.capped = true;
                        if metrics.cap_reason.is_empty() {
                            metrics.cap_reason =
                                format!("pair wdeg {} > max_wdegree {}", l.wdeg, cfg.max_wdegree);
                        }
                    }
                }
                lms.push(h);
                let mut coeffs: Vec<u32> = f.iter().map(|&(_, c)| c).collect();
                coeffs.shrink_to_fit();
                basis_coeffs.push(coeffs);
                basis.push(CompactBasisPoly::from_gpoly(&f, active_words));
                alive.push(true);
            };

            let mut sorted_in: Vec<GPoly> =
                input.iter().filter(|f| !f.is_empty()).cloned().collect();
            sorted_in.sort_by(|a, b| a[0].0.cmp_wgrevlex(&b[0].0, active_words));

            for mut f in sorted_in {
                normalise_gpoly(&mut f, fp, active_words);
                if f.is_empty() {
                    continue;
                }
                if f[0].0.udeg == 0 {
                    metrics.inconsistent = true;
                    metrics.basis_size_reduced = 1;
                    metrics.basis_size_inserted = 1;
                    metrics.wall_ms = t0.elapsed().as_secs_f64() * 1e3;
                    metrics.peak_rss_mib = rss_mon.peak_mib_final();
                    let unsat_cert = cfg.record_unsat_cert.then(|| UnsatUnitCert {
                        all_intermediate_steps_verified: true,
                        intermediate_steps_checked: 0,
                        unique_polys: vec![f],
                        final_comb: vec![(0, Mono32W::one(), 1)],
                    });
                    return F4Result {
                        basis: vec![vec![(Mono32W::one(), 1)]],
                        metrics,
                        unsat_cert,
                    };
                }
                add_poly(
                    f,
                    &mut basis,
                    &mut basis_coeffs,
                    &mut lms,
                    &mut alive,
                    &mut pair_refcnt,
                    &mut pairs,
                    &mut next_pair_seq,
                    &mut pairs_dirty,
                    &mut gm_div_buckets,
                    &mut metrics,
                );
            }

            for idx in 0..basis.len() {
                if !alive[idx] && pair_refcnt[idx] == 0 {
                    basis[idx].free_memory();
                    basis_coeffs[idx] = Vec::new();
                }
            }

            let total_ops = AtomicU64::new(0);
            let mut inv_count = 0u64;
            let mut interner = MonoInterner::with_capacity(4096);
            let mut monos: Vec<Mono32W> = Vec::with_capacity(4096);
            let mut done: Vec<bool> = Vec::with_capacity(4096);
            let mut queue: Vec<u32> = Vec::with_capacity(4096);
            let mut selected: Vec<CritPair> = Vec::new();
            let mut lcm_groups: FastMap<Mono32W, Vec<(usize, Mono32W)>> = FastMap::default();
            let mut init_red_seeds: Vec<(usize, Mono32W)> = Vec::new();
            let mut pair_seeds: Vec<(usize, Mono32W)> = Vec::new();
            let mut lm_buckets: Vec<Vec<(usize, u32, u32, u32)>> = vec![Vec::new(); MAX_VARS];
            let mut lms_dirty = true;

            let mut red_rows_meta: Vec<(u32, u32, u32, Mono32W)> = Vec::new();
            let mut pair_rows_meta: Vec<(u32, u32, u32, Mono32W)> = Vec::new();
            let mut raw_col_ids: Vec<u32> = Vec::new();
            let mut col_order: Vec<(u32, u32)> = Vec::new();
            let mut col_of_id: Vec<u32> = Vec::new();
            let mut col_dispatch: Vec<u32> = Vec::new();
            let mut free_cols: Vec<u32> = Vec::new();

            let mut pivot_at_free: Vec<u32> = Vec::new();
            let mut piv_ranges: Vec<(u32, u32)> = Vec::new();
            let mut piv_cols: Vec<u32> = Vec::new();
            let mut piv_coeffs: Vec<u32> = Vec::new();
            let mut piv_origin_pair: Vec<u32> = Vec::new();
            let mut piv_lead_scale: Vec<u32> = Vec::new();
            let mut piv_history: Vec<Vec<(u32, u32)>> = Vec::new();

            let mut serial_free_acc = DenseAccU128::new();
            let mut schur_free_acc = DenseAccU128::new();
            let mut rref_acc = DenseAccU128::new();
            let mut cert_acc = DenseAccU128::new();
            let mut freivalds_rng = SplitMix64::new(0xF4E1_7A1D_2026_1213 ^ p);

            let mut all_steps_cert_ok = true;
            let mut steps_cert_checked = 0usize;

            const NONE: u32 = u32::MAX;
            const IS_FREE_BIT: u32 = 0x8000_0000;
            const MAX_LIVE_MEMO_ENTRIES: usize = 45_000_000; // ~360 MiB soft cap on Schur memo buffers

            while !pairs.is_empty() {
                if deadline.is_some_and(|dl| Instant::now() >= dl) {
                    metrics.timed_out = true;
                    break;
                }
                let rss_now = rss_mon.sample_bytes();
                if rss_now > cfg.max_rss_bytes {
                    metrics.capped = true;
                    metrics.cap_reason = format!(
                        "RSS {} MiB exceeded {} MiB guard",
                        rss_now / (1024 * 1024),
                        cfg.max_rss_bytes / (1024 * 1024)
                    );
                    break;
                }

                if pairs_dirty {
                    pairs.sort_by(|a, b| {
                        b.lcm.wdeg.cmp(&a.lcm.wdeg).then_with(|| b.seq.cmp(&a.seq))
                    });
                    pairs_dirty = false;
                }

                let d = pairs.last().unwrap().lcm.wdeg;
                metrics.wdegree_reached = metrics.wdegree_reached.max(d);

                selected.clear();
                while pairs.last().is_some_and(|pr| pr.lcm.wdeg == d) {
                    selected.push(pairs.pop().unwrap());
                }

                // Faugère exact pivot-reducer split
                lcm_groups.clear();
                for pr in &selected {
                    let entry = lcm_groups.entry(pr.lcm).or_default();
                    for &idx in &[pr.i, pr.j] {
                        if !entry.iter().any(|&(b, _)| b == idx) {
                            let m = pr.lcm.div_exact(lms[idx], active_words);
                            entry.push((idx, m));
                        }
                    }
                }
                init_red_seeds.clear();
                pair_seeds.clear();
                for (_lcm_m, grp) in lcm_groups.drain() {
                    let mut best_k = 0usize;
                    let mut best_key = (basis[grp[0].0].len(), grp[0].0);
                    for (k, &(idx, _)) in grp.iter().enumerate().skip(1) {
                        let key = (basis[idx].len(), idx);
                        if key < best_key {
                            best_key = key;
                            best_k = k;
                        }
                    }
                    init_red_seeds.push(grp[best_k]);
                    for (k, &item) in grp.iter().enumerate() {
                        if k != best_k {
                            pair_seeds.push(item);
                        }
                    }
                }
                init_red_seeds.sort_unstable_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
                pair_seeds.sort_unstable_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

                if lms_dirty {
                    for b in &mut lm_buckets {
                        b.clear();
                    }
                    for i in 0..basis.len() {
                        if alive[i] {
                            let s = lms[i].supp;
                            let anchor = 31 - (s.leading_zeros() as usize);
                            lm_buckets[anchor].push((i, s, lms[i].wdeg, lms[i].udeg));
                        }
                    }
                    lms_dirty = false;
                }

                interner.begin_round();
                monos.clear();
                done.clear();
                queue.clear();
                red_rows_meta.clear();
                pair_rows_meta.clear();
                raw_col_ids.clear();

                for &(idx, mult) in &init_red_seeds {
                    let poly = &basis[idx];
                    let start = raw_col_ids.len() as u32;
                    poly.push_multiplied_ids(
                        mult,
                        active_words,
                        &mut interner,
                        &mut monos,
                        &mut done,
                        &mut queue,
                        &mut raw_col_ids,
                    );
                    let lead_id = raw_col_ids[start as usize] as usize;
                    done[lead_id] = true;
                    red_rows_meta.push((idx as u32, start, poly.len() as u32, mult));
                }

                for &(idx, mult) in &pair_seeds {
                    let poly = &basis[idx];
                    let start = raw_col_ids.len() as u32;
                    poly.push_multiplied_ids(
                        mult,
                        active_words,
                        &mut interner,
                        &mut monos,
                        &mut done,
                        &mut queue,
                        &mut raw_col_ids,
                    );
                    pair_rows_meta.push((idx as u32, start, poly.len() as u32, mult));
                }

                let mut hit_cap = false;
                let mut hit_timeout = false;
                let mut q_head = 0usize;
                while q_head < queue.len() {
                    if (q_head & 1023) == 0 {
                        if deadline.is_some_and(|dl| Instant::now() >= dl) {
                            hit_timeout = true;
                            break;
                        }
                        let rss_q = rss_mon.sample_bytes();
                        if monos.len() > cfg.max_cols_cap
                            || raw_col_ids.len() > cfg.max_nnz_cap
                            || rss_q > cfg.max_rss_bytes
                        {
                            hit_cap = true;
                            metrics.cap_reason = format!(
                                "symbolic cap (cols={}, nnz={}, rss_mib={})",
                                monos.len(),
                                raw_col_ids.len(),
                                rss_q / (1024 * 1024)
                            );
                            break;
                        }
                    }
                    let id = queue[q_head];
                    q_head += 1;
                    if done[id as usize] {
                        continue;
                    }
                    done[id as usize] = true;
                    let red_opt = {
                        let mono = &monos[id as usize];
                        let m_supp = mono.supp;
                        let mut best_b = usize::MAX;
                        let mut best_len = usize::MAX;
                        let mut rem = m_supp;
                        while rem != 0 {
                            let v = 31 - (rem.leading_zeros() as usize);
                            rem &= !(1u32 << v);
                            for &(i, s, wd, ud) in &lm_buckets[v] {
                                if (s & !m_supp) == 0
                                    && wd <= mono.wdeg
                                    && ud <= mono.udeg
                                    && (basis[i].len() < best_len
                                        || (basis[i].len() == best_len && i < best_b))
                                    && lms[i].divides(mono, active_words)
                                {
                                    best_b = i;
                                    best_len = basis[i].len();
                                }
                            }
                        }
                        (best_b != usize::MAX)
                            .then(|| (best_b, mono.div_exact(lms[best_b], active_words)))
                    };
                    if let Some((b_idx, mult)) = red_opt {
                        let poly = &basis[b_idx];
                        let start = raw_col_ids.len() as u32;
                        poly.push_multiplied_ids(
                            mult,
                            active_words,
                            &mut interner,
                            &mut monos,
                            &mut done,
                            &mut queue,
                            &mut raw_col_ids,
                        );
                        red_rows_meta.push((b_idx as u32, start, poly.len() as u32, mult));
                    }
                }

                let total_nnz = raw_col_ids.len();
                let n_rows = red_rows_meta.len() + pair_rows_meta.len();
                if hit_timeout {
                    metrics.max_rows = metrics.max_rows.max(n_rows);
                    metrics.max_cols = metrics.max_cols.max(monos.len());
                    metrics.max_nnz = metrics.max_nnz.max(total_nnz);
                    metrics.timed_out = true;
                    break;
                }
                if hit_cap || monos.len() > cfg.max_cols_cap || total_nnz > cfg.max_nnz_cap {
                    if metrics.cap_reason.is_empty() {
                        metrics.cap_reason =
                            format!("symbolic cap (cols={}, nnz={total_nnz})", monos.len());
                    }
                    metrics.max_rows = metrics.max_rows.max(n_rows);
                    metrics.max_cols = metrics.max_cols.max(monos.len());
                    metrics.max_nnz = metrics.max_nnz.max(total_nnz);
                    metrics.capped = true;
                    break;
                }

                let n_cols = monos.len();
                col_order.clear();
                col_order.reserve(n_cols);
                for (id, m) in monos.iter().enumerate() {
                    metrics.udegree_reached = metrics.udegree_reached.max(m.udeg);
                    col_order.push((u32::MAX - m.wdeg, id as u32));
                }

                col_order.sort_unstable_by(|a, b| match a.0.cmp(&b.0) {
                    Ordering::Equal => {
                        monos[b.1 as usize].cmp_wgrevlex(&monos[a.1 as usize], active_words)
                    }
                    ord => ord,
                });

                col_of_id.clear();
                col_of_id.resize(n_cols, 0);
                for (col, &(_, id)) in col_order.iter().enumerate() {
                    col_of_id[id as usize] = col as u32;
                }
                for id in &mut raw_col_ids {
                    *id = col_of_id[*id as usize];
                }

                col_dispatch.clear();
                col_dispatch.resize(n_cols, NONE);
                for (k, &(_, start, _, _)) in red_rows_meta.iter().enumerate() {
                    let lc = raw_col_ids[start as usize] as usize;
                    debug_assert_eq!(col_dispatch[lc], NONE);
                    col_dispatch[lc] = k as u32;
                }

                free_cols.clear();
                for c in 0..n_cols {
                    if col_dispatch[c] == NONE {
                        let fc = free_cols.len() as u32;
                        col_dispatch[c] = IS_FREE_BIT | fc;
                        free_cols.push(c as u32);
                    }
                }
                let n_free = free_cols.len();
                let n_red = red_rows_meta.len();

                metrics.steps += 1;
                metrics.total_macaulay_rows += n_rows;
                metrics.max_rows = metrics.max_rows.max(n_rows);
                metrics.max_cols = metrics.max_cols.max(n_cols);
                metrics.max_free_cols = metrics.max_free_cols.max(n_free);
                metrics.max_nnz = metrics.max_nnz.max(total_nnz);

                // ── Reference-Counted Bottom-Up `A^{-1} B` Reducer Schur Pre-Elimination ──
                let mut memo_free: Vec<Option<MemoFreeTail>> = Vec::new();
                let use_schur = cfg.use_bottom_up_schur
                    && n_free > 0
                    && pair_rows_meta.len() >= 8
                    && n_red >= 64;

                if use_schur {
                    memo_free.resize_with(n_red, || None);
                    let mut red_order: Vec<u32> = (0..n_red as u32).collect();
                    red_order.sort_unstable_by_key(|&r| {
                        raw_col_ids[red_rows_meta[r as usize].1 as usize]
                    });

                    let mut reachable = vec![false; n_red];
                    let mut direct_pair_uses = vec![0u32; n_red];
                    let mut red_parent_uses = vec![0u32; n_red];

                    for &(_, start, len, _) in &pair_rows_meta {
                        for &c in &raw_col_ids[(start as usize)..(start as usize + len as usize)] {
                            let tag = col_dispatch[c as usize];
                            if (tag & IS_FREE_BIT) == 0 {
                                reachable[tag as usize] = true;
                                direct_pair_uses[tag as usize] += 1;
                            }
                        }
                    }
                    for &r_u32 in &red_order {
                        let r = r_u32 as usize;
                        if !reachable[r] {
                            continue;
                        }
                        let (_, rstart, rlen, _) = red_rows_meta[r];
                        for &c in
                            &raw_col_ids[(rstart as usize + 1)..(rstart as usize + rlen as usize)]
                        {
                            let tag = col_dispatch[c as usize];
                            if (tag & IS_FREE_BIT) == 0 {
                                reachable[tag as usize] = true;
                                red_parent_uses[tag as usize] += 1;
                            }
                        }
                    }

                    let mut live_memo_entries = 0usize;
                    let mut schur_ops = 0u64;

                    for &r_u32 in red_order.iter().rev() {
                        let r = r_u32 as usize;
                        if !reachable[r] {
                            continue;
                        }
                        if deadline.is_some_and(|dl| Instant::now() >= dl) {
                            metrics.timed_out = true;
                            break;
                        }
                        if live_memo_entries >= MAX_LIVE_MEMO_ENTRIES
                            || rss_mon.sample_bytes() > cfg.max_rss_bytes
                        {
                            // Leave remaining ancestors unmemoized; `col_acc` will seamlessly use all memoized descendants!
                            continue;
                        }
                        let (rb_idx, rstart, rlen, _) = red_rows_meta[r];
                        let r_cols =
                            &raw_col_ids[(rstart as usize + 1)..(rstart as usize + rlen as usize)];
                        let r_coeffs = &basis_coeffs[rb_idx as usize][1..];

                        let all_children_memo = r_cols.iter().all(|&c| {
                            let tag = col_dispatch[c as usize];
                            (tag & IS_FREE_BIT) != 0 || memo_free[tag as usize].is_some()
                        });
                        if !all_children_memo {
                            continue;
                        }

                        schur_free_acc.prepare(n_free);
                        for (&c_u32, &rc) in r_cols.iter().zip(r_coeffs) {
                            if rc == 0 {
                                continue;
                            }
                            let neg_rc = p_u32 - rc;
                            let tag = col_dispatch[c_u32 as usize];
                            if (tag & IS_FREE_BIT) != 0 {
                                schur_free_acc.add_single((tag & !IS_FREE_BIT) as usize, neg_rc);
                            } else {
                                let child = tag as usize;
                                let cm = memo_free[child].as_ref().unwrap();
                                schur_free_acc.add_mul_zip(neg_rc, &cm.fcs, &cm.vals);
                                schur_ops += cm.fcs.len() as u64;
                            }
                        }

                        let mut fcs = Vec::new();
                        let mut vals = Vec::new();
                        let mut fc = schur_free_acc.min_col;
                        while fc < schur_free_acc.max_col_excl {
                            let raw = schur_free_acc.vals[fc];
                            if raw != 0 {
                                schur_free_acc.vals[fc] = 0;
                                let v = fp.reduce_u128(raw);
                                if v != 0 {
                                    fcs.push(fc as u32);
                                    vals.push(v);
                                }
                            }
                            fc += 1;
                        }
                        schur_free_acc.min_col = usize::MAX;
                        schur_free_acc.max_col_excl = 0;

                        live_memo_entries += fcs.len();
                        memo_free[r] = Some(MemoFreeTail { fcs, vals });
                        metrics.schur_memo_reducers += 1;

                        // Decrement parent references on children and immediately free internal-only children!
                        for &c_u32 in r_cols {
                            let tag = col_dispatch[c_u32 as usize];
                            if (tag & IS_FREE_BIT) == 0 {
                                let child = tag as usize;
                                red_parent_uses[child] -= 1;
                                if red_parent_uses[child] == 0 && direct_pair_uses[child] == 0 {
                                    if let Some(old) = memo_free[child].take() {
                                        live_memo_entries =
                                            live_memo_entries.saturating_sub(old.fcs.len());
                                    }
                                }
                            }
                        }
                    }
                    total_ops.fetch_add(schur_ops, AtomicOrd::Relaxed);
                    if metrics.timed_out {
                        break;
                    }
                }

                pivot_at_free.clear();
                pivot_at_free.resize(n_free, NONE);
                piv_ranges.clear();
                piv_cols.clear();
                piv_coeffs.clear();
                piv_origin_pair.clear();
                piv_lead_scale.clear();
                piv_history.clear();

                let abort_flag = AtomicBool::new(false);
                let hit_mem_cap = AtomicBool::new(false);
                let mut found_unit_cert_comb: Option<Vec<(u32, u32)>> = None;
                let mut found_unit = false;
                const CHUNK: usize = 64;

                let pair_indexed: Vec<(usize, (u32, u32, u32, Mono32W))> =
                    pair_rows_meta.iter().copied().enumerate().collect();

                for chunk in pair_indexed.chunks(CHUNK) {
                    if piv_ranges.len() == n_free || n_free == 0 || found_unit {
                        break;
                    }
                    if deadline.is_some_and(|dl| Instant::now() >= dl) {
                        abort_flag.store(true, AtomicOrd::Relaxed);
                        break;
                    }
                    let rss_c = rss_mon.sample_bytes();
                    if piv_cols.len() > cfg.max_pivot_nnz_cap || rss_c > cfg.max_rss_bytes {
                        hit_mem_cap.store(true, AtomicOrd::Relaxed);
                        metrics.cap_reason = format!(
                            "Schur pivot guard (pivot_nnz={}, n_free={}, rss_mib={})",
                            piv_cols.len(),
                            n_free,
                            rss_c / (1024 * 1024)
                        );
                        break;
                    }

                    let reduce_one = |&(pr_idx, (b_idx, start, len, _)): &(
                        usize,
                        (u32, u32, u32, Mono32W),
                    )|
                     -> Option<(usize, ReducedPairRow)> {
                        if abort_flag.load(AtomicOrd::Relaxed) {
                            return None;
                        }
                        if len == 0 {
                            return Some((
                                pr_idx,
                                ReducedPairRow {
                                    cols: Vec::new(),
                                    coeffs: Vec::new(),
                                    piv_ops: Vec::new(),
                                },
                            ));
                        }
                        let r_cols =
                            &raw_col_ids[(start as usize)..(start as usize + len as usize)];
                        let r_coeffs = &basis_coeffs[b_idx as usize];
                        TLS_DENSE_ACC.with(|cell| {
                            let mut borrow = cell.borrow_mut();
                            let (col_acc, free_acc) = &mut *borrow;
                            free_acc.prepare(n_free);

                            let mut local_ops = 0u64;
                            let mut step_checks = 0usize;
                            let mut used_col_acc = false;

                            if !memo_free.is_empty() {
                                for (&c_u32, &rc) in r_cols.iter().zip(r_coeffs) {
                                    if rc == 0 {
                                        continue;
                                    }
                                    let c = c_u32 as usize;
                                    let tag = col_dispatch[c];
                                    if (tag & IS_FREE_BIT) != 0 {
                                        free_acc.add_single((tag & !IS_FREE_BIT) as usize, rc);
                                    } else if let Some(ref mf) = memo_free[tag as usize] {
                                        free_acc.add_mul_zip(rc, &mf.fcs, &mf.vals);
                                        local_ops += mf.fcs.len() as u64;
                                    } else {
                                        if !used_col_acc {
                                            col_acc.prepare(n_cols);
                                            used_col_acc = true;
                                        }
                                        col_acc.add_single(c, rc);
                                    }
                                }
                            } else {
                                col_acc.prepare(n_cols);
                                used_col_acc = true;
                                col_acc.add_mul_zip(1, r_cols, r_coeffs);
                            }

                            if used_col_acc {
                                let mut c = col_acc.min_col;
                                while c < col_acc.max_col_excl {
                                    let raw = col_acc.vals[c];
                                    if raw != 0 {
                                        col_acc.vals[c] = 0;
                                        step_checks += 1;
                                        if (step_checks & 4095) == 0
                                            && deadline.is_some_and(|dl| Instant::now() >= dl)
                                        {
                                            abort_flag.store(true, AtomicOrd::Relaxed);
                                            col_acc.min_col = c + 1;
                                            col_acc.clear_dirty();
                                            free_acc.clear_dirty();
                                            return None;
                                        }
                                        let f = fp.reduce_u128(raw);
                                        if f != 0 {
                                            let tag = col_dispatch[c];
                                            if (tag & IS_FREE_BIT) != 0 {
                                                free_acc
                                                    .add_single((tag & !IS_FREE_BIT) as usize, f);
                                            } else if let Some(Some(ref mf)) =
                                                memo_free.get(tag as usize)
                                            {
                                                free_acc.add_mul_zip(f, &mf.fcs, &mf.vals);
                                                local_ops += mf.fcs.len() as u64;
                                            } else {
                                                let (rb_idx, rstart, rlen, _) =
                                                    red_rows_meta[tag as usize];
                                                let red_cols = &raw_col_ids[(rstart as usize + 1)
                                                    ..(rstart as usize + rlen as usize)];
                                                let red_coeffs =
                                                    &basis_coeffs[rb_idx as usize][1..];
                                                col_acc.add_mul_zip(
                                                    p_u32 - f,
                                                    red_cols,
                                                    red_coeffs,
                                                );
                                                local_ops += red_cols.len() as u64;
                                            }
                                        }
                                    }
                                    c += 1;
                                }
                                col_acc.min_col = usize::MAX;
                                col_acc.max_col_excl = 0;
                            }

                            let mut out_cols = Vec::new();
                            let mut out_coeffs = Vec::new();
                            let mut piv_ops = Vec::new();
                            let mut fc = free_acc.min_col;
                            while fc < free_acc.max_col_excl {
                                let raw = free_acc.vals[fc];
                                if raw != 0 {
                                    free_acc.vals[fc] = 0;
                                    step_checks += 1;
                                    if (step_checks & 4095) == 0
                                        && deadline.is_some_and(|dl| Instant::now() >= dl)
                                    {
                                        abort_flag.store(true, AtomicOrd::Relaxed);
                                        free_acc.min_col = fc + 1;
                                        free_acc.clear_dirty();
                                        return None;
                                    }
                                    let f = fp.reduce_u128(raw);
                                    if f != 0 {
                                        let pidx = pivot_at_free[fc];
                                        if pidx != NONE {
                                            let (ps, pe) = piv_ranges[pidx as usize];
                                            let pcols = &piv_cols[(ps as usize + 1)..(pe as usize)];
                                            let pcoeffs =
                                                &piv_coeffs[(ps as usize + 1)..(pe as usize)];
                                            let mul = p_u32 - f;
                                            free_acc.add_mul_zip(mul, pcols, pcoeffs);
                                            if cfg.record_unsat_cert {
                                                piv_ops.push((pidx, mul));
                                            }
                                            local_ops += pcols.len() as u64;
                                        } else {
                                            out_cols.push(fc as u32);
                                            out_coeffs.push(f);
                                        }
                                    }
                                }
                                fc += 1;
                            }
                            free_acc.min_col = usize::MAX;
                            free_acc.max_col_excl = 0;
                            total_ops.fetch_add(local_ops, AtomicOrd::Relaxed);
                            if out_cols.is_empty() {
                                piv_ops.clear();
                            }
                            Some((
                                pr_idx,
                                ReducedPairRow {
                                    cols: out_cols,
                                    coeffs: out_coeffs,
                                    piv_ops,
                                },
                            ))
                        })
                    };

                    let use_par_chunk = n_threads >= 2
                        && chunk.len() >= 8
                        && n_cols >= 1_024
                        && (total_nnz >= 100_000
                            || piv_cols.len() >= 50_000
                            || !memo_free.is_empty());

                    let chunk_res: Vec<Option<(usize, ReducedPairRow)>> = if use_par_chunk {
                        let mid = chunk.len() / 2;
                        let (left_slice, right_slice) = chunk.split_at(mid);
                        std::thread::scope(|s| {
                            let h_right =
                                s.spawn(|| right_slice.iter().map(reduce_one).collect::<Vec<_>>());
                            let mut out: Vec<Option<(usize, ReducedPairRow)>> =
                                left_slice.iter().map(reduce_one).collect();
                            let right_out = h_right.join().expect("F4 worker thread panicked");
                            out.extend(right_out);
                            out
                        })
                    } else {
                        chunk.iter().map(reduce_one).collect()
                    };

                    if abort_flag.load(AtomicOrd::Relaxed) {
                        break;
                    }

                    let pivots_before = piv_ranges.len();
                    let mut serial_ops = 0u64;
                    for opt_item in chunk_res {
                        let Some((pr_idx, mut rrow)) = opt_item else {
                            continue;
                        };
                        if rrow.cols.is_empty() {
                            continue;
                        }
                        if piv_ranges.len() > pivots_before
                            && rrow
                                .cols
                                .iter()
                                .any(|&fc| pivot_at_free[fc as usize] != NONE)
                        {
                            serial_free_acc.prepare(n_free);
                            serial_free_acc.add_mul_zip(1, &rrow.cols, &rrow.coeffs);
                            rrow.cols.clear();
                            rrow.coeffs.clear();
                            let mut fc = serial_free_acc.min_col;
                            while fc < serial_free_acc.max_col_excl {
                                let raw = serial_free_acc.vals[fc];
                                if raw != 0 {
                                    serial_free_acc.vals[fc] = 0;
                                    let f = fp.reduce_u128(raw);
                                    if f != 0 {
                                        let pidx = pivot_at_free[fc];
                                        if pidx != NONE {
                                            let (ps, pe) = piv_ranges[pidx as usize];
                                            let pcols = &piv_cols[(ps as usize + 1)..(pe as usize)];
                                            let pcoeffs =
                                                &piv_coeffs[(ps as usize + 1)..(pe as usize)];
                                            let mul = p_u32 - f;
                                            serial_free_acc.add_mul_zip(mul, pcols, pcoeffs);
                                            if cfg.record_unsat_cert {
                                                rrow.piv_ops.push((pidx, mul));
                                            }
                                            serial_ops += pcols.len() as u64;
                                        } else {
                                            rrow.cols.push(fc as u32);
                                            rrow.coeffs.push(f);
                                        }
                                    }
                                }
                                fc += 1;
                            }
                            serial_free_acc.min_col = usize::MAX;
                            serial_free_acc.max_col_excl = 0;
                            if rrow.cols.is_empty() {
                                continue;
                            }
                        }

                        let lead_fc = rrow.cols[0] as usize;
                        let lead_val = rrow.coeffs[0];
                        let inv = if lead_val == 1 {
                            1u32
                        } else {
                            inv_count += 1;
                            let inv64 = fp.inv(lead_val as u64);
                            rrow.coeffs[0] = 1;
                            for coeff in &mut rrow.coeffs[1..] {
                                *coeff = fp.mul(*coeff as u64, inv64) as u32;
                            }
                            serial_ops += (rrow.coeffs.len() - 1) as u64;
                            inv64 as u32
                        };

                        let orig_col = free_cols[lead_fc] as usize;
                        let mono_id = col_order[orig_col].1 as usize;
                        if monos[mono_id].udeg == 0 {
                            found_unit = true;
                            if cfg.record_unsat_cert {
                                let scaled_piv_ops: Vec<(u32, u32)> = rrow
                                    .piv_ops
                                    .iter()
                                    .map(|&(pidx, m)| (pidx, fp.mul(m as u64, inv as u64) as u32))
                                    .collect();
                                found_unit_cert_comb = Some(unroll_piv_history_to_pairs(
                                    &scaled_piv_ops,
                                    Some((pr_idx as u32, inv)),
                                    &piv_origin_pair,
                                    &piv_lead_scale,
                                    &piv_history,
                                    fp,
                                ));
                            }
                            break;
                        }

                        let new_pidx = piv_ranges.len() as u32;
                        let ps = piv_cols.len() as u32;
                        piv_cols.extend_from_slice(&rrow.cols);
                        piv_coeffs.extend_from_slice(&rrow.coeffs);
                        let pe = piv_cols.len() as u32;
                        piv_ranges.push((ps, pe));
                        pivot_at_free[lead_fc] = new_pidx;
                        if cfg.record_unsat_cert {
                            piv_origin_pair.push(pr_idx as u32);
                            piv_lead_scale.push(inv);
                            piv_history.push(rrow.piv_ops);
                        }

                        if (new_pidx & 63) == 0 && rss_mon.sample_bytes() > cfg.max_rss_bytes {
                            hit_mem_cap.store(true, AtomicOrd::Relaxed);
                            metrics.cap_reason = "Schur pivot RSS guard".to_string();
                            break;
                        }
                        if piv_ranges.len() == n_free {
                            break;
                        }
                    }
                    total_ops.fetch_add(serial_ops, AtomicOrd::Relaxed);
                    if hit_mem_cap.load(AtomicOrd::Relaxed) {
                        break;
                    }
                }

                drop(memo_free);
                metrics.max_pivot_nnz = metrics.max_pivot_nnz.max(piv_cols.len());

                if abort_flag.load(AtomicOrd::Relaxed) {
                    metrics.timed_out = true;
                    break;
                }
                if hit_mem_cap.load(AtomicOrd::Relaxed) {
                    metrics.capped = true;
                    break;
                }

                if found_unit {
                    let unsat_cert = if let Some(ref unit_pair_alphas) = found_unit_cert_comb {
                        let (step_comb, free_res) = reconstruct_poly_combination(
                            unit_pair_alphas,
                            &pair_rows_meta,
                            &red_rows_meta,
                            &raw_col_ids,
                            &col_dispatch,
                            &basis_coeffs,
                            n_cols,
                            fp,
                            &mut cert_acc,
                        );
                        let unit_fc = col_dispatch[n_cols - 1] & !IS_FREE_BIT;
                        let step_ok = free_res.len() == 1 && free_res[0] == (unit_fc, 1);
                        all_steps_cert_ok &= step_ok;
                        steps_cert_checked += 1;

                        let mut poly_id_map: FastMap<u32, usize> = FastMap::default();
                        let mut unique_polys: Vec<GPoly> = Vec::new();
                        let mut final_comb: Vec<(usize, Mono32W, u32)> =
                            Vec::with_capacity(step_comb.len());
                        for ((b_idx, mult), coeff) in step_comb {
                            if coeff == 0 {
                                continue;
                            }
                            let uid = *poly_id_map.entry(b_idx).or_insert_with(|| {
                                let id = unique_polys.len();
                                let bi = b_idx as usize;
                                unique_polys.push(basis[bi].to_gpoly(&basis_coeffs[bi]));
                                id
                            });
                            final_comb.push((uid, mult, coeff));
                        }
                        final_comb
                            .sort_unstable_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
                        Some(UnsatUnitCert {
                            all_intermediate_steps_verified: all_steps_cert_ok,
                            intermediate_steps_checked: steps_cert_checked,
                            unique_polys,
                            final_comb,
                        })
                    } else {
                        None
                    };

                    metrics.inconsistent = true;
                    metrics.f4_field_ops = total_ops.load(AtomicOrd::Relaxed);
                    metrics.inv_count = inv_count;
                    metrics.basis_size_inserted = basis.len() + 1;
                    metrics.basis_size_reduced = 1;
                    metrics.wall_ms = t0.elapsed().as_secs_f64() * 1e3;
                    metrics.peak_rss_mib = rss_mon.peak_mib_final();
                    return F4Result {
                        basis: vec![vec![(Mono32W::one(), 1)]],
                        metrics,
                        unsat_cert,
                    };
                }

                // Bottom-up RREF across all pivots in `piv_ranges` (every pivot in `free_cols` is productive!)
                let n_piv = piv_ranges.len();
                if n_piv > 0 {
                    let mut order: Vec<u32> = (0..n_piv as u32).collect();
                    order.sort_unstable_by_key(|&pidx| {
                        piv_cols[piv_ranges[pidx as usize].0 as usize]
                    });

                    let mut rref_rows: Vec<(Vec<u32>, Vec<u32>)> =
                        vec![(Vec::new(), Vec::new()); n_piv];
                    // Also record RREF elimination edges `(child_pidx, neg_v)` for 1D-adjoint step verification!
                    let mut rref_edges: Vec<Vec<(u32, u32)>> = if cfg.record_unsat_cert {
                        vec![Vec::new(); n_piv]
                    } else {
                        Vec::new()
                    };
                    let mut rref_ops = 0u64;

                    for &pidx_u32 in order.iter().rev() {
                        let pidx = pidx_u32 as usize;
                        let (ps, pe) = piv_ranges[pidx];
                        let lead_fc = piv_cols[ps as usize];
                        rref_acc.prepare(n_free);
                        let mut edges = Vec::new();
                        for idx in (ps as usize + 1)..(pe as usize) {
                            let fc = piv_cols[idx] as usize;
                            let v = piv_coeffs[idx];
                            if v == 0 {
                                continue;
                            }
                            let p2 = pivot_at_free[fc];
                            if p2 == NONE {
                                rref_acc.add_single(fc, v);
                            } else {
                                let neg_v = p_u32 - v;
                                if cfg.record_unsat_cert {
                                    edges.push((p2, neg_v));
                                }
                                let (ref r2_cols, ref r2_coeffs) = rref_rows[p2 as usize];
                                rref_acc.add_mul_zip(neg_v, &r2_cols[1..], &r2_coeffs[1..]);
                                rref_ops += (r2_cols.len() - 1) as u64;
                            }
                        }
                        let mut out_c = vec![lead_fc];
                        let mut out_v = vec![1u32];
                        let mut fc = rref_acc.min_col;
                        while fc < rref_acc.max_col_excl {
                            let raw = rref_acc.vals[fc];
                            if raw != 0 {
                                rref_acc.vals[fc] = 0;
                                let f = fp.reduce_u128(raw);
                                if f != 0 {
                                    out_c.push(fc as u32);
                                    out_v.push(f);
                                }
                            }
                            fc += 1;
                        }
                        rref_acc.min_col = usize::MAX;
                        rref_acc.max_col_excl = 0;
                        rref_rows[pidx] = (out_c, out_v);
                        if cfg.record_unsat_cert {
                            rref_edges[pidx] = edges;
                        }
                    }
                    total_ops.fetch_add(rref_ops, AtomicOrd::Relaxed);

                    // O(1)-memory 1-pass inductive Freivalds batch step verification BEFORE dead-basis GC!
                    if cfg.record_unsat_cert {
                        let rand_weights: Vec<u32> = (0..n_piv)
                            .map(|_| (freivalds_rng.range(1, p)) as u32)
                            .collect();

                        let mut adj_rref = vec![0u64; n_piv];
                        for (pidx, &rw) in rand_weights.iter().enumerate() {
                            adj_rref[pidx] = rw as u64;
                        }
                        for &pidx_u32 in &order {
                            let pidx = pidx_u32 as usize;
                            let w_here = adj_rref[pidx];
                            if w_here == 0 {
                                continue;
                            }
                            for &(child_p2, neg_v) in &rref_edges[pidx] {
                                let add_w = fp.mul(w_here, neg_v as u64);
                                adj_rref[child_p2 as usize] =
                                    addm(adj_rref[child_p2 as usize], add_w, p);
                            }
                        }
                        let batch_piv_weights: Vec<(u32, u32)> = adj_rref
                            .iter()
                            .enumerate()
                            .filter_map(|(i, &w)| (w != 0).then_some((i as u32, w as u32)))
                            .collect();
                        let batch_pair_alphas = unroll_piv_history_to_pairs(
                            &batch_piv_weights,
                            None,
                            &piv_origin_pair,
                            &piv_lead_scale,
                            &piv_history,
                            fp,
                        );
                        let (_batch_comb, batch_free_res) = reconstruct_poly_combination(
                            &batch_pair_alphas,
                            &pair_rows_meta,
                            &red_rows_meta,
                            &raw_col_ids,
                            &col_dispatch,
                            &basis_coeffs,
                            n_cols,
                            fp,
                            &mut cert_acc,
                        );
                        serial_free_acc.prepare(n_free);
                        for (pidx, &rw) in rand_weights.iter().enumerate() {
                            let (ref rc, ref rv) = rref_rows[pidx];
                            serial_free_acc.add_mul_zip(rw, rc, rv);
                        }
                        let mut expected_free = Vec::new();
                        let mut fc = serial_free_acc.min_col;
                        while fc < serial_free_acc.max_col_excl {
                            let raw = serial_free_acc.vals[fc];
                            if raw != 0 {
                                serial_free_acc.vals[fc] = 0;
                                let f = fp.reduce_u128(raw);
                                if f != 0 {
                                    expected_free.push((fc as u32, f));
                                }
                            }
                            fc += 1;
                        }
                        serial_free_acc.min_col = usize::MAX;
                        serial_free_acc.max_col_excl = 0;
                        all_steps_cert_ok &= batch_free_res == expected_free;
                        steps_cert_checked += 1;
                    }

                    // Now safe to decrement `pair_refcnt` on `selected` before inserting new basis elements
                    for pr in &selected {
                        pair_refcnt[pr.i] -= 1;
                        pair_refcnt[pr.j] -= 1;
                    }

                    // Insert smallest LM first (`order.rev()`)
                    for &pidx_u32 in order.iter().rev() {
                        let pidx = pidx_u32 as usize;
                        let (ref rcols, ref rvals) = rref_rows[pidx];
                        let mut new_gpoly: GPoly = Vec::with_capacity(rcols.len());
                        for (&fc_u32, &v) in rcols.iter().zip(rvals) {
                            let orig_col = free_cols[fc_u32 as usize] as usize;
                            let mono_id = col_order[orig_col].1 as usize;
                            new_gpoly.push((monos[mono_id], v));
                        }
                        add_poly(
                            new_gpoly,
                            &mut basis,
                            &mut basis_coeffs,
                            &mut lms,
                            &mut alive,
                            &mut pair_refcnt,
                            &mut pairs,
                            &mut next_pair_seq,
                            &mut pairs_dirty,
                            &mut gm_div_buckets,
                            &mut metrics,
                        );
                        lms_dirty = true;
                    }
                } else {
                    for pr in &selected {
                        pair_refcnt[pr.i] -= 1;
                        pair_refcnt[pr.j] -= 1;
                    }
                }

                for idx in 0..basis.len() {
                    if !alive[idx] && pair_refcnt[idx] == 0 && !basis[idx].is_empty() {
                        basis[idx].free_memory();
                        basis_coeffs[idx] = Vec::new();
                    }
                }
            }

            metrics.f4_field_ops = total_ops.load(AtomicOrd::Relaxed);
            metrics.inv_count = inv_count;
            metrics.basis_size_inserted = basis.len();

            if metrics.timed_out || metrics.capped {
                metrics.wall_ms = t0.elapsed().as_secs_f64() * 1e3;
                metrics.peak_rss_mib = rss_mon.peak_mib_final();
                return F4Result {
                    basis: Vec::new(),
                    metrics,
                    unsat_cert: None,
                };
            }

            // Minimalize & tail-reduce final alive basis into canonical reduced Gröbner basis `G_red`
            let mut min_polys: Vec<GPoly> = (0..basis.len())
                .filter(|&i| alive[i])
                .map(|i| basis[i].to_gpoly(&basis_coeffs[i]))
                .collect();
            min_polys.sort_by(|a, b| a[0].0.cmp_wgrevlex(&b[0].0, active_words));

            // Strict minimalization pass
            let mut keep_min = vec![true; min_polys.len()];
            for i in 0..min_polys.len() {
                for j in 0..min_polys.len() {
                    if i != j
                        && keep_min[j]
                        && min_polys[j][0].0.divides(&min_polys[i][0].0, active_words)
                        && (!min_polys[i][0]
                            .0
                            .eq_active(&min_polys[j][0].0, active_words)
                            || j < i)
                    {
                        keep_min[i] = false;
                        break;
                    }
                }
            }
            let mut red_gb: Vec<GPoly> = min_polys
                .into_iter()
                .zip(keep_min)
                .filter_map(|(g, k)| k.then_some(g))
                .collect();
            red_gb.sort_by(|a, b| a[0].0.cmp_wgrevlex(&b[0].0, active_words));

            // Bottom-up exact tail reduction of `red_gb`
            let mut tail_ops = 0u64;
            for idx in 0..red_gb.len() {
                if red_gb[idx].len() <= 1 {
                    continue;
                }
                let lead = red_gb[idx][0];
                let mut work_map: BTreeMap<Mono32W, u32> = BTreeMap::new();
                for &(m, c) in &red_gb[idx][1..] {
                    work_map.insert(m, c);
                }
                let mut out_tail: Vec<(Mono32W, u32)> = Vec::new();
                while let Some((&m, &c)) = work_map.iter().next_back() {
                    work_map.remove(&m);
                    if c == 0 {
                        continue;
                    }
                    let mut div_j = None;
                    for j in 0..idx {
                        if red_gb[j][0].0.divides(&m, active_words) {
                            div_j = Some(j);
                            break;
                        }
                    }
                    if let Some(j) = div_j {
                        let mult = m.div_exact(red_gb[j][0].0, active_words);
                        let neg_c = p_u32 - c;
                        for &(rm, rc) in &red_gb[j][1..] {
                            let add_v = fp.mul(neg_c as u64, rc as u64) as u32;
                            if add_v != 0 {
                                tail_ops += 1;
                                let nm = rm.mul(mult, active_words);
                                let slot = work_map.entry(nm).or_insert(0);
                                let s = *slot + add_v;
                                *slot = if s >= p_u32 { s - p_u32 } else { s };
                                if *slot == 0 {
                                    work_map.remove(&nm);
                                }
                            }
                        }
                    } else {
                        out_tail.push((m, c));
                    }
                }
                let mut full = Vec::with_capacity(1 + out_tail.len());
                full.push(lead);
                full.extend(out_tail);
                red_gb[idx] = full;
            }

            metrics.f4_field_ops += tail_ops;
            metrics.basis_size_reduced = red_gb.len();
            metrics.wall_ms = t0.elapsed().as_secs_f64() * 1e3;
            metrics.peak_rss_mib = rss_mon.peak_mib_final();

            F4Result {
                basis: red_gb,
                metrics,
                unsat_cert: None,
            }
        }

        // ── Zero-Dimensional Quotient-Staircase Dimension, Weighted Hilbert Signature & Variety Extraction ──

        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct StaircaseSignature {
            pub qdim: usize,
            /// Weighted Hilbert counts `wdeg -> count_of_staircase_monomials`
            pub weighted_hilbert: Vec<(u32, usize)>,
        }

        /// Enumerate the exact monomial staircase `S = {m : not divisible by any LM(g), g in gb}`
        /// for a 0-dimensional reduced Gröbner basis `gb` (`qdim <= max_qdim`).
        pub fn enumerate_staircase(
            gb: &[GPoly],
            n_vars: usize,
            weights: &[u32],
            max_qdim: usize,
        ) -> Option<(Vec<Mono32W>, StaircaseSignature)> {
            if gb.is_empty() {
                return None;
            }
            let aw = Mono32W::active_words_for(n_vars);
            if gb.len() == 1 && gb[0][0].0.udeg == 0 {
                return Some((
                    Vec::new(),
                    StaircaseSignature {
                        qdim: 0,
                        weighted_hilbert: Vec::new(),
                    },
                ));
            }
            let lms: Vec<Mono32W> = gb.iter().map(|g| g[0].0).collect();
            // Check 0-dimensionality: each variable `v` must have a pure power `x_v^{d_v}` among `lms`
            for v in 0..n_vars {
                let mask = 1u32 << v;
                if !lms.iter().any(|m| m.supp == mask) {
                    return None;
                }
            }

            let mut seen: FastSet<Mono32W> = FastSet::default();
            let mut basis_monos: Vec<Mono32W> = Vec::new();
            let mut q_idx = 0usize;
            let one = Mono32W::one();
            seen.insert(one);
            basis_monos.push(one);

            while q_idx < basis_monos.len() {
                let cur = basis_monos[q_idx];
                q_idx += 1;
                for v in 0..n_vars {
                    let nxt = cur.mul(Mono32W::var(v, weights[v]), aw);
                    if seen.contains(&nxt) {
                        continue;
                    }
                    if !lms.iter().any(|lm| lm.divides(&nxt, aw)) {
                        if basis_monos.len() >= max_qdim {
                            return None;
                        }
                        seen.insert(nxt);
                        basis_monos.push(nxt);
                    }
                }
            }
            basis_monos.sort_unstable_by(|a, b| a.cmp_wgrevlex(b, aw));
            let mut wh_map: BTreeMap<u32, usize> = BTreeMap::new();
            for m in &basis_monos {
                *wh_map.entry(m.wdeg).or_insert(0) += 1;
            }
            let sig = StaircaseSignature {
                qdim: basis_monos.len(),
                weighted_hilbert: wh_map.into_iter().collect(),
            };
            Some((basis_monos, sig))
        }

        /// Normal form of `mono` modulo `gb` expressed over `stair_map: FastMap<Mono32W, usize>`.
        fn normal_form_on_staircase(
            mono: Mono32W,
            gb: &[GPoly],
            stair_map: &FastMap<Mono32W, usize>,
            aw: usize,
            fp: Barrett,
            ops: &mut u64,
        ) -> Vec<(usize, u32)> {
            if let Some(&idx) = stair_map.get(&mono) {
                return vec![(idx, 1)];
            }
            let p_u32 = fp.p as u32;
            let mut work: BTreeMap<Mono32W, u32> = BTreeMap::new();
            work.insert(mono, 1);
            let mut rem_vec: Vec<(usize, u32)> = Vec::new();

            while let Some((&m, &c)) = work.iter().next_back() {
                work.remove(&m);
                if c == 0 {
                    continue;
                }
                if let Some(&s_idx) = stair_map.get(&m) {
                    rem_vec.push((s_idx, c));
                    continue;
                }
                let mut found = None;
                for (j, g) in gb.iter().enumerate() {
                    if g[0].0.divides(&m, aw) {
                        found = Some(j);
                        break;
                    }
                }
                let j =
                    found.expect("0-dim staircase normal form must divide non-staircase monomial");
                let mult = m.div_exact(gb[j][0].0, aw);
                let neg_c = p_u32 - c;
                for &(rm, rc) in &gb[j][1..] {
                    let add_v = fp.mul(neg_c as u64, rc as u64) as u32;
                    if add_v != 0 {
                        *ops += 1;
                        let nm = rm.mul(mult, aw);
                        let slot = work.entry(nm).or_insert(0);
                        let s = *slot + add_v;
                        *slot = if s >= p_u32 { s - p_u32 } else { s };
                        if *slot == 0 {
                            work.remove(&nm);
                        }
                    }
                }
            }
            rem_vec
        }

        /// Extract all `F_p`-rational solutions `v in F_p^{n_vars}` of a 0-dimensional reduced Gröbner basis `gb`
        /// via quotient multiplication-operator minimal polynomials + Cantor-Zassenhaus root extraction +
        /// back-substitution branching (ZERO brute-force point search!).
        pub fn extract_fp_solutions_from_gb(
            gb: &[GPoly],
            n_vars: usize,
            weights: &[u32],
            p: u64,
            ops: &mut u64,
        ) -> (usize, Vec<Vec<u64>>) {
            let Some((stair, sig)) = enumerate_staircase(gb, n_vars, weights, 4096) else {
                return (0, Vec::new());
            };
            let d = sig.qdim;
            if d == 0 {
                return (0, Vec::new());
            }
            let aw = Mono32W::active_words_for(n_vars);
            let fp = Barrett::new(p);
            let mut stair_map: FastMap<Mono32W, usize> = FastMap::default();
            for (idx, &m) in stair.iter().enumerate() {
                stair_map.insert(m, idx);
            }

            // For each variable `v` that is NOT purely linearly eliminated (`x_v - poly(later)`),
            // compute the minimal polynomial of `M_{x_v}` on the `d`-dimensional quotient algebra `A = F_p[x]/I`
            // via Krylov sequence `[1, x_v, x_v^2, ..., x_v^d]` + Gaussian linear dependency!
            let mut linear_elim: Vec<Option<usize>> = vec![None; n_vars];
            for (g_idx, g) in gb.iter().enumerate() {
                let lm = g[0].0;
                if lm.udeg == 1 {
                    let v = lm.supp.trailing_zeros() as usize;
                    // Check tail only depends on variables `> v` (or any variables without `v`)
                    if g[1..]
                        .iter()
                        .all(|(tm, _)| (tm.supp & ((1u32 << (v + 1)) - 1)) == 0)
                    {
                        linear_elim[v] = Some(g_idx);
                    }
                }
            }

            let mut cand_roots_per_var: Vec<Vec<u64>> = vec![Vec::new(); n_vars];
            for v in (0..n_vars).rev() {
                if linear_elim[v].is_some() {
                    continue;
                }
                // Build sparse multiplication column `M_v[:, col]` for `col in 0..d`
                let xv = Mono32W::var(v, weights[v]);
                let mut mul_cols: Vec<Vec<(usize, u32)>> = Vec::with_capacity(d);
                for &sm in &stair {
                    mul_cols.push(normal_form_on_staircase(
                        sm.mul(xv, aw),
                        gb,
                        &stair_map,
                        aw,
                        fp,
                        ops,
                    ));
                }

                // Compute Krylov vectors `k_0 = e_0 (monomial 1), k_{t+1} = M_v * k_t` until linearly dependent (`t <= d`)
                let mut cur_vec = vec![0u64; d];
                cur_vec[0] = 1; // `stair[0] == 1`
                                // Gaussian basis over `d` coordinates storing `(pivot_row_vec, combo_poly_in_X)`
                let mut piv_row: Vec<Option<(Vec<u64>, Vec<u64>)>> = vec![None; d];
                let mut min_poly: Option<Vec<u64>> = None;

                for deg_t in 0..=d {
                    let mut r_vec = cur_vec.clone();
                    let mut c_poly = vec![0u64; deg_t + 1];
                    c_poly[deg_t] = 1;

                    let mut placed = false;
                    for coord in 0..d {
                        let val = r_vec[coord];
                        if val == 0 {
                            continue;
                        }
                        if let Some((ref prow, ref ppoly)) = piv_row[coord] {
                            for j in coord..d {
                                if prow[j] != 0 {
                                    *ops += 1;
                                    r_vec[j] = subm(r_vec[j], fp.mul(val, prow[j]), p);
                                }
                            }
                            for (j, &pc) in ppoly.iter().enumerate() {
                                if pc != 0 {
                                    *ops += 1;
                                    c_poly[j] = subm(c_poly[j], fp.mul(val, pc), p);
                                }
                            }
                        } else {
                            *ops += 30;
                            let inv = fp.inv(val);
                            for slot in &mut r_vec[coord..d] {
                                if *slot != 0 {
                                    *ops += 1;
                                    *slot = fp.mul(*slot, inv);
                                }
                            }
                            for slot in &mut c_poly {
                                if *slot != 0 {
                                    *ops += 1;
                                    *slot = fp.mul(*slot, inv);
                                }
                            }
                            piv_row[coord] = Some((r_vec, std::mem::take(&mut c_poly)));
                            placed = true;
                            break;
                        }
                    }

                    if !placed {
                        min_poly = Some(c_poly);
                        break;
                    }
                    if deg_t < d {
                        let mut nxt = vec![0u64; d];
                        for (col, &kv) in cur_vec.iter().enumerate() {
                            if kv == 0 {
                                continue;
                            }
                            for &(row_i, m_val) in &mul_cols[col] {
                                *ops += 1;
                                nxt[row_i] = addm(nxt[row_i], fp.mul(kv, m_val as u64), p);
                            }
                        }
                        cur_vec = nxt;
                    }
                }

                let mp =
                    min_poly.expect("Krylov of length d+1 in dim d must find minimal polynomial");
                let up = UPolyFp { p, c: mp };
                let roots = up.roots_fp_counted(ops);
                if roots.is_empty() {
                    return (d, Vec::new());
                }
                cand_roots_per_var[v] = roots;
            }

            // Backtrack from `v = n_vars - 1` down to `0`, evaluating any `g in gb` whose support lies in `[v .. n_vars)`
            let mut g_min_var: Vec<usize> = Vec::with_capacity(gb.len());
            for g in gb {
                let mut mask = 0u32;
                for &(m, _) in g {
                    mask |= m.supp;
                }
                let min_v = if mask == 0 {
                    n_vars
                } else {
                    mask.trailing_zeros() as usize
                };
                g_min_var.push(min_v);
            }

            let mut partial = vec![0u64; n_vars];
            let mut solutions: Vec<Vec<u64>> = Vec::new();

            #[allow(clippy::too_many_arguments)]
            fn dfs_solve(
                v_rev: usize,
                n_vars: usize,
                gb: &[GPoly],
                g_min_var: &[usize],
                linear_elim: &[Option<usize>],
                cand_roots: &[Vec<u64>],
                fp: Barrett,
                ops: &mut u64,
                partial: &mut [u64],
                solutions: &mut Vec<Vec<u64>>,
            ) {
                let p = fp.p;
                if v_rev == n_vars {
                    solutions.push(partial.to_vec());
                    return;
                }
                let v = n_vars - 1 - v_rev;

                let eval_gpoly = |g: &GPoly, vals: &[u64], ops_cnt: &mut u64| -> u64 {
                    let mut acc = 0u64;
                    for &(m, c) in g {
                        let mut t = c as u64;
                        let mut rem = m.supp;
                        while rem != 0 {
                            let idx = rem.trailing_zeros() as usize;
                            rem &= rem - 1;
                            let e = m.exp(idx);
                            *ops_cnt += 1;
                            let pw = if e == 1 {
                                vals[idx]
                            } else {
                                powm(vals[idx], e as u64, p)
                            };
                            t = fp.mul(t, pw);
                        }
                        acc = addm(acc, t, p);
                    }
                    acc
                };

                if let Some(g_idx) = linear_elim[v] {
                    // `x_v + tail(v+1..n_vars) == 0 => x_v = -tail`
                    let mut tail_sum = 0u64;
                    for &(m, c) in &gb[g_idx][1..] {
                        let mut t = c as u64;
                        let mut rem = m.supp;
                        while rem != 0 {
                            let idx = rem.trailing_zeros() as usize;
                            rem &= rem - 1;
                            let e = m.exp(idx);
                            *ops += 1;
                            let pw = if e == 1 {
                                partial[idx]
                            } else {
                                powm(partial[idx], e as u64, p)
                            };
                            t = fp.mul(t, pw);
                        }
                        tail_sum = addm(tail_sum, t, p);
                    }
                    partial[v] = if tail_sum == 0 { 0 } else { p - tail_sum };
                    let ok = gb
                        .iter()
                        .enumerate()
                        .filter(|&(gi, _)| g_min_var[gi] == v)
                        .all(|(_, g)| eval_gpoly(g, partial, ops) == 0);
                    if ok {
                        dfs_solve(
                            v_rev + 1,
                            n_vars,
                            gb,
                            g_min_var,
                            linear_elim,
                            cand_roots,
                            fp,
                            ops,
                            partial,
                            solutions,
                        );
                    }
                } else {
                    for &cand in &cand_roots[v] {
                        partial[v] = cand;
                        let ok = gb
                            .iter()
                            .enumerate()
                            .filter(|&(gi, _)| g_min_var[gi] == v)
                            .all(|(_, g)| eval_gpoly(g, partial, ops) == 0);
                        if ok {
                            dfs_solve(
                                v_rev + 1,
                                n_vars,
                                gb,
                                g_min_var,
                                linear_elim,
                                cand_roots,
                                fp,
                                ops,
                                partial,
                                solutions,
                            );
                        }
                    }
                }
            }

            dfs_solve(
                0,
                n_vars,
                gb,
                &g_min_var,
                &linear_elim,
                &cand_roots_per_var,
                fp,
                ops,
                &mut partial,
                &mut solutions,
            );
            solutions.sort();
            solutions.dedup();
            (d, solutions)
        }

        // ── Generic `ConeField` Weighted F4 + Variety Extractor (Supports Real 256-Bit NIST P-256!) ──

        pub type GenericGPoly<E> = Vec<(Mono32W, E)>;

        pub fn normalise_generic_gpoly<F: ConeField>(
            out: &mut GenericGPoly<F::Elem>,
            fld: &F,
            aw: usize,
            ops: &mut FieldOpCounts,
        ) {
            out.retain(|(_, c)| !fld.is_zero(*c));
            out.sort_unstable_by(|(a, _), (b, _)| b.cmp_wgrevlex(a, aw));
            out.dedup_by(|later, kept| {
                if later.0.eq_active(&kept.0, aw) {
                    ops.adds += 1;
                    kept.1 = fld.add(kept.1, later.1);
                    true
                } else {
                    false
                }
            });
            out.retain(|(_, c)| !fld.is_zero(*c));
            if !out.is_empty() && !fld.is_one(out[0].1) {
                ops.invs += 1;
                let inv = fld.inv(out[0].1);
                out[0].1 = fld.one();
                for (_, c) in &mut out[1..] {
                    ops.muls += 1;
                    *c = fld.mul(*c, inv);
                }
            }
        }

        /// Generic weighted F4 over any `F: ConeField` (`Fp64Field` or 256-bit `Fp256Field`) for cold SAT fallback!
        pub fn wf4_solve_cone_field<F: ConeField>(
            raw_eqs: &[Vec<(Vec<u16>, F::Elem)>],
            weights: &[u32],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> (Vec<GenericGPoly<F::Elem>>, u32, usize) {
            let n_vars = weights.len();
            let aw = Mono32W::active_words_for(n_vars);
            let mut weights_padded = [0u32; MAX_VARS];
            for (i, &w) in weights.iter().enumerate() {
                weights_padded[i] = w;
            }

            let mut input: Vec<GenericGPoly<F::Elem>> = Vec::new();
            for terms in raw_eqs {
                let mut gp: GenericGPoly<F::Elem> = terms
                    .iter()
                    .filter(|(_, c)| !fld.is_zero(*c))
                    .map(|(e, c)| (Mono32W::from_exps(e, weights), *c))
                    .collect();
                normalise_generic_gpoly(&mut gp, fld, aw, ops);
                if !gp.is_empty() {
                    input.push(gp);
                }
            }
            input.sort_by(|a, b| a[0].0.cmp_wgrevlex(&b[0].0, aw));

            let mut basis: Vec<GenericGPoly<F::Elem>> = Vec::new();
            let mut lms: Vec<Mono32W> = Vec::new();
            let mut alive: Vec<bool> = Vec::new();
            let mut pair_refcnt: Vec<u32> = Vec::new();
            let mut pairs: Vec<CritPair> = Vec::new();
            let mut next_seq = 0u64;
            let mut pairs_dirty = false;
            let mut div_buckets: Vec<Vec<(usize, u32, u32, u32)>> = vec![Vec::new(); MAX_VARS];

            let mut add_gen = |f: GenericGPoly<F::Elem>,
                               basis: &mut Vec<GenericGPoly<F::Elem>>,
                               lms: &mut Vec<Mono32W>,
                               alive: &mut Vec<bool>,
                               pair_refcnt: &mut Vec<u32>,
                               pairs: &mut Vec<CritPair>,
                               div_buckets: &mut [Vec<(usize, u32, u32, u32)>],
                               pairs_dirty: &mut bool| {
                let k = basis.len();
                let h = f[0].0;
                let new_p = gm_update(
                    h,
                    lms,
                    pairs,
                    pair_refcnt,
                    alive,
                    k,
                    &weights_padded,
                    aw,
                    div_buckets,
                );
                pair_refcnt.push(0);
                for (i, l) in new_p {
                    pair_refcnt[i] += 1;
                    pair_refcnt[k] += 1;
                    let seq = next_seq;
                    next_seq += 1;
                    pairs.push(CritPair {
                        seq,
                        i,
                        j: k,
                        lcm: l,
                    });
                    *pairs_dirty = true;
                }
                lms.push(h);
                basis.push(f);
                alive.push(true);
            };

            for f in input {
                if f[0].0.udeg == 0 {
                    return (vec![vec![(Mono32W::one(), fld.one())]], 0, 1);
                }
                add_gen(
                    f,
                    &mut basis,
                    &mut lms,
                    &mut alive,
                    &mut pair_refcnt,
                    &mut pairs,
                    &mut div_buckets,
                    &mut pairs_dirty,
                );
            }

            let mut max_wdeg = 0u32;
            let mut max_cols = 0usize;
            let mut interner = MonoInterner::with_capacity(1024);
            let mut monos: Vec<Mono32W> = Vec::new();
            let mut done: Vec<bool> = Vec::new();
            let mut queue: Vec<u32> = Vec::new();

            const NONE: u32 = u32::MAX;
            const IS_FREE_BIT: u32 = 0x8000_0000;

            while !pairs.is_empty() {
                if pairs_dirty {
                    pairs.sort_by(|a, b| {
                        b.lcm.wdeg.cmp(&a.lcm.wdeg).then_with(|| b.seq.cmp(&a.seq))
                    });
                    pairs_dirty = false;
                }
                let d = pairs.last().unwrap().lcm.wdeg;
                max_wdeg = max_wdeg.max(d);
                let mut selected = Vec::new();
                while pairs.last().is_some_and(|pr| pr.lcm.wdeg == d) {
                    selected.push(pairs.pop().unwrap());
                }

                let mut lcm_groups: FastMap<Mono32W, Vec<(usize, Mono32W)>> = FastMap::default();
                for pr in &selected {
                    let entry = lcm_groups.entry(pr.lcm).or_default();
                    for &idx in &[pr.i, pr.j] {
                        if !entry.iter().any(|&(b, _)| b == idx) {
                            entry.push((idx, pr.lcm.div_exact(lms[idx], aw)));
                        }
                    }
                    pair_refcnt[pr.i] -= 1;
                    pair_refcnt[pr.j] -= 1;
                }
                let mut red_seeds = Vec::new();
                let mut pair_seeds = Vec::new();
                for (_, grp) in lcm_groups.drain() {
                    let mut best_k = 0;
                    let mut best_key = (basis[grp[0].0].len(), grp[0].0);
                    for (k, &(idx, _)) in grp.iter().enumerate().skip(1) {
                        let key = (basis[idx].len(), idx);
                        if key < best_key {
                            best_key = key;
                            best_k = k;
                        }
                    }
                    red_seeds.push(grp[best_k]);
                    for (k, &it) in grp.iter().enumerate() {
                        if k != best_k {
                            pair_seeds.push(it);
                        }
                    }
                }
                red_seeds.sort_unstable_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
                pair_seeds.sort_unstable_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

                interner.begin_round();
                monos.clear();
                done.clear();
                queue.clear();
                let mut red_rows: Vec<(usize, usize, usize)> = Vec::new();
                let mut pair_rows: Vec<(usize, usize, usize)> = Vec::new();
                let mut raw_ids: Vec<u32> = Vec::new();

                let push_mult = |b_idx: usize,
                                 mult: Mono32W,
                                 interner: &mut MonoInterner,
                                 monos: &mut Vec<Mono32W>,
                                 done: &mut Vec<bool>,
                                 queue: &mut Vec<u32>,
                                 raw_ids: &mut Vec<u32>|
                 -> (usize, usize) {
                    let st = raw_ids.len();
                    for &(tm, _) in &basis[b_idx] {
                        let prod = tm.mul(mult, aw);
                        let h = finalize_mono_hash(
                            prod.word_hash_sum(aw),
                            prod.wdeg,
                            prod.udeg,
                            prod.supp,
                        );
                        let id = interner.intern_with_hash(&prod, h, aw, monos, done, queue);
                        raw_ids.push(id);
                    }
                    (st, basis[b_idx].len())
                };

                for &(idx, mult) in &red_seeds {
                    let (st, ln) = push_mult(
                        idx,
                        mult,
                        &mut interner,
                        &mut monos,
                        &mut done,
                        &mut queue,
                        &mut raw_ids,
                    );
                    done[raw_ids[st] as usize] = true;
                    red_rows.push((idx, st, ln));
                }
                for &(idx, mult) in &pair_seeds {
                    let (st, ln) = push_mult(
                        idx,
                        mult,
                        &mut interner,
                        &mut monos,
                        &mut done,
                        &mut queue,
                        &mut raw_ids,
                    );
                    pair_rows.push((idx, st, ln));
                }

                let mut qh = 0usize;
                while qh < queue.len() {
                    let id = queue[qh];
                    qh += 1;
                    if done[id as usize] {
                        continue;
                    }
                    done[id as usize] = true;
                    let mono = monos[id as usize];
                    let mut best_b = None;
                    let mut best_len = usize::MAX;
                    for (i, lm) in lms.iter().enumerate() {
                        if alive[i] && basis[i].len() < best_len && lm.divides(&mono, aw) {
                            best_b = Some(i);
                            best_len = basis[i].len();
                        }
                    }
                    if let Some(b_idx) = best_b {
                        let mult = mono.div_exact(lms[b_idx], aw);
                        let (st, ln) = push_mult(
                            b_idx,
                            mult,
                            &mut interner,
                            &mut monos,
                            &mut done,
                            &mut queue,
                            &mut raw_ids,
                        );
                        red_rows.push((b_idx, st, ln));
                    }
                }

                let n_cols = monos.len();
                max_cols = max_cols.max(n_cols);
                let mut col_order: Vec<(u32, u32)> = monos
                    .iter()
                    .enumerate()
                    .map(|(id, m)| (u32::MAX - m.wdeg, id as u32))
                    .collect();
                col_order.sort_unstable_by(|a, b| match a.0.cmp(&b.0) {
                    Ordering::Equal => monos[b.1 as usize].cmp_wgrevlex(&monos[a.1 as usize], aw),
                    ord => ord,
                });
                let mut col_of_id = vec![0u32; n_cols];
                for (c, &(_, id)) in col_order.iter().enumerate() {
                    col_of_id[id as usize] = c as u32;
                }
                for id in &mut raw_ids {
                    *id = col_of_id[*id as usize];
                }

                let mut col_dispatch = vec![NONE; n_cols];
                for (k, &(_, st, _)) in red_rows.iter().enumerate() {
                    col_dispatch[raw_ids[st] as usize] = k as u32;
                }
                let mut free_cols = Vec::new();
                for (c, slot) in col_dispatch.iter_mut().enumerate() {
                    if *slot == NONE {
                        let fc = free_cols.len() as u32;
                        *slot = IS_FREE_BIT | fc;
                        free_cols.push(c as u32);
                    }
                }
                let n_free = free_cols.len();
                let mut pivot_at_free = vec![NONE; n_free];
                let mut piv_rows: Vec<Vec<(usize, F::Elem)>> = Vec::new();
                let mut col_buf = vec![fld.zero(); n_cols];
                let mut free_buf = vec![fld.zero(); n_free];

                for &(b_idx, st, ln) in &pair_rows {
                    let mut min_c = n_cols;
                    let mut max_c = 0usize;
                    for (&c_u32, &(_, val)) in raw_ids[st..(st + ln)].iter().zip(&basis[b_idx]) {
                        let c = c_u32 as usize;
                        col_buf[c] = fld.add(col_buf[c], val);
                        min_c = min_c.min(c);
                        max_c = max_c.max(c + 1);
                    }
                    let mut min_fc = n_free;
                    let mut max_fc = 0usize;
                    let mut c = min_c;
                    while c < max_c {
                        let f = col_buf[c];
                        if !fld.is_zero(f) {
                            col_buf[c] = fld.zero();
                            let tag = col_dispatch[c];
                            if (tag & IS_FREE_BIT) != 0 {
                                let fc = (tag & !IS_FREE_BIT) as usize;
                                free_buf[fc] = fld.add(free_buf[fc], f);
                                min_fc = min_fc.min(fc);
                                max_fc = max_fc.max(fc + 1);
                            } else {
                                let (rb, rst, rln) = red_rows[tag as usize];
                                let neg_f = fld.neg(f);
                                for (&rc_u32, &(_, rv)) in
                                    raw_ids[(rst + 1)..(rst + rln)].iter().zip(&basis[rb][1..])
                                {
                                    let rc = rc_u32 as usize;
                                    ops.muls += 1;
                                    ops.adds += 1;
                                    col_buf[rc] = fld.add(col_buf[rc], fld.mul(neg_f, rv));
                                    max_c = max_c.max(rc + 1);
                                }
                            }
                        }
                        c += 1;
                    }

                    let mut row_out: Vec<(usize, F::Elem)> = Vec::new();
                    let mut fc = min_fc;
                    while fc < max_fc {
                        let f = free_buf[fc];
                        if !fld.is_zero(f) {
                            free_buf[fc] = fld.zero();
                            let pidx = pivot_at_free[fc];
                            if pidx != NONE {
                                let neg_f = fld.neg(f);
                                for &(pfc, pv) in &piv_rows[pidx as usize][1..] {
                                    ops.muls += 1;
                                    ops.adds += 1;
                                    free_buf[pfc] = fld.add(free_buf[pfc], fld.mul(neg_f, pv));
                                    max_fc = max_fc.max(pfc + 1);
                                }
                            } else {
                                row_out.push((fc, f));
                            }
                        }
                        fc += 1;
                    }
                    if row_out.is_empty() {
                        continue;
                    }
                    let lead_fc = row_out[0].0;
                    let lv = row_out[0].1;
                    if !fld.is_one(lv) {
                        ops.invs += 1;
                        let inv = fld.inv(lv);
                        row_out[0].1 = fld.one();
                        for (_, cv) in &mut row_out[1..] {
                            ops.muls += 1;
                            *cv = fld.mul(*cv, inv);
                        }
                    }
                    let orig_col = free_cols[lead_fc] as usize;
                    if monos[col_order[orig_col].1 as usize].udeg == 0 {
                        return (vec![vec![(Mono32W::one(), fld.one())]], max_wdeg, max_cols);
                    }
                    let np = piv_rows.len() as u32;
                    pivot_at_free[lead_fc] = np;
                    piv_rows.push(row_out);
                }

                let n_piv = piv_rows.len();
                if n_piv > 0 {
                    let mut order: Vec<usize> = (0..n_piv).collect();
                    order.sort_unstable_by_key(|&i| piv_rows[i][0].0);
                    let mut rref: Vec<Vec<(usize, F::Elem)>> = vec![Vec::new(); n_piv];
                    for &pidx in order.iter().rev() {
                        let lead_fc = piv_rows[pidx][0].0;
                        let mut min_fc = n_free;
                        let mut max_fc = 0usize;
                        for &(fc, v) in &piv_rows[pidx][1..] {
                            let p2 = pivot_at_free[fc];
                            if p2 == NONE {
                                free_buf[fc] = fld.add(free_buf[fc], v);
                                min_fc = min_fc.min(fc);
                                max_fc = max_fc.max(fc + 1);
                            } else {
                                let neg_v = fld.neg(v);
                                for &(rfc, rv) in &rref[p2 as usize][1..] {
                                    ops.muls += 1;
                                    ops.adds += 1;
                                    free_buf[rfc] = fld.add(free_buf[rfc], fld.mul(neg_v, rv));
                                    min_fc = min_fc.min(rfc);
                                    max_fc = max_fc.max(rfc + 1);
                                }
                            }
                        }
                        let mut out = vec![(lead_fc, fld.one())];
                        for (fc, slot) in free_buf
                            .iter_mut()
                            .enumerate()
                            .take(max_fc)
                            .skip(min_fc.min(max_fc))
                        {
                            let f = *slot;
                            if !fld.is_zero(f) {
                                *slot = fld.zero();
                                out.push((fc, f));
                            }
                        }
                        rref[pidx] = out;
                    }
                    for &pidx in order.iter().rev() {
                        let gp: GenericGPoly<F::Elem> = rref[pidx]
                            .iter()
                            .map(|&(fc, v)| {
                                let oc = free_cols[fc] as usize;
                                (monos[col_order[oc].1 as usize], v)
                            })
                            .collect();
                        add_gen(
                            gp,
                            &mut basis,
                            &mut lms,
                            &mut alive,
                            &mut pair_refcnt,
                            &mut pairs,
                            &mut div_buckets,
                            &mut pairs_dirty,
                        );
                    }
                }
            }

            let mut min_gb: Vec<GenericGPoly<F::Elem>> = (0..basis.len())
                .filter(|&i| alive[i])
                .map(|i| basis[i].clone())
                .collect();
            min_gb.sort_by(|a, b| a[0].0.cmp_wgrevlex(&b[0].0, aw));
            let mut keep = vec![true; min_gb.len()];
            for i in 0..min_gb.len() {
                for j in 0..min_gb.len() {
                    if i != j
                        && keep[j]
                        && min_gb[j][0].0.divides(&min_gb[i][0].0, aw)
                        && (!min_gb[i][0].0.eq_active(&min_gb[j][0].0, aw) || j < i)
                    {
                        keep[i] = false;
                        break;
                    }
                }
            }
            let mut red_gb: Vec<GenericGPoly<F::Elem>> = min_gb
                .into_iter()
                .zip(keep)
                .filter_map(|(g, k)| k.then_some(g))
                .collect();
            red_gb.sort_by(|a, b| a[0].0.cmp_wgrevlex(&b[0].0, aw));

            for idx in 0..red_gb.len() {
                if red_gb[idx].len() <= 1 {
                    continue;
                }
                let lead = red_gb[idx][0];
                let mut work: BTreeMap<Mono32W, F::Elem> = BTreeMap::new();
                for &(m, c) in &red_gb[idx][1..] {
                    work.insert(m, c);
                }
                let mut out_tail = Vec::new();
                while let Some((&m, &c)) = work.iter().next_back() {
                    work.remove(&m);
                    if fld.is_zero(c) {
                        continue;
                    }
                    let mut div_j = None;
                    for j in 0..idx {
                        if red_gb[j][0].0.divides(&m, aw) {
                            div_j = Some(j);
                            break;
                        }
                    }
                    if let Some(j) = div_j {
                        let mult = m.div_exact(red_gb[j][0].0, aw);
                        let neg_c = fld.neg(c);
                        for &(rm, rc) in &red_gb[j][1..] {
                            ops.muls += 1;
                            let add_v = fld.mul(neg_c, rc);
                            if !fld.is_zero(add_v) {
                                let nm = rm.mul(mult, aw);
                                let slot = work.entry(nm).or_insert_with(|| fld.zero());
                                ops.adds += 1;
                                *slot = fld.add(*slot, add_v);
                                if fld.is_zero(*slot) {
                                    work.remove(&nm);
                                }
                            }
                        }
                    } else {
                        out_tail.push((m, c));
                    }
                }
                let mut full = vec![lead];
                full.extend(out_tail);
                red_gb[idx] = full;
            }

            (red_gb, max_wdeg, max_cols)
        }

        /// Extract solutions in `F^{n_vars}` from a 0-dimensional reduced generic Gröbner basis `gb` over `ConeField`
        /// (used on real 256-bit NIST P-256 planted SAT fallbacks!).
        pub fn extract_cone_field_solutions<F: ConeField>(
            gb: &[GenericGPoly<F::Elem>],
            n_vars: usize,
            weights: &[u32],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<Vec<F::Elem>> {
            if gb.is_empty() || (gb.len() == 1 && gb[0][0].0.udeg == 0) {
                return Vec::new();
            }
            let aw = Mono32W::active_words_for(n_vars);
            let lms: Vec<Mono32W> = gb.iter().map(|g| g[0].0).collect();
            for v in 0..n_vars {
                let mask = 1u32 << v;
                if !lms.iter().any(|m| m.supp == mask) {
                    return Vec::new();
                }
            }

            let mut seen: FastSet<Mono32W> = FastSet::default();
            let mut stair: Vec<Mono32W> = vec![Mono32W::one()];
            seen.insert(Mono32W::one());
            let mut qi = 0usize;
            while qi < stair.len() {
                let cur = stair[qi];
                qi += 1;
                for v in 0..n_vars {
                    let nxt = cur.mul(Mono32W::var(v, weights[v]), aw);
                    if !seen.contains(&nxt) && !lms.iter().any(|lm| lm.divides(&nxt, aw)) {
                        if stair.len() >= 1024 {
                            return Vec::new();
                        }
                        seen.insert(nxt);
                        stair.push(nxt);
                    }
                }
            }
            stair.sort_unstable_by(|a, b| a.cmp_wgrevlex(b, aw));
            let d = stair.len();
            let mut stair_map: FastMap<Mono32W, usize> = FastMap::default();
            for (idx, &m) in stair.iter().enumerate() {
                stair_map.insert(m, idx);
            }

            let mut linear_elim: Vec<Option<usize>> = vec![None; n_vars];
            for (g_idx, g) in gb.iter().enumerate() {
                let lm = g[0].0;
                if lm.udeg == 1 {
                    let v = lm.supp.trailing_zeros() as usize;
                    if g[1..]
                        .iter()
                        .all(|(tm, _)| (tm.supp & ((1u32 << (v + 1)) - 1)) == 0)
                    {
                        linear_elim[v] = Some(g_idx);
                    }
                }
            }

            let nf_generic =
                |mono: Mono32W, ops_cnt: &mut FieldOpCounts| -> Vec<(usize, F::Elem)> {
                    if let Some(&idx) = stair_map.get(&mono) {
                        return vec![(idx, fld.one())];
                    }
                    let mut work: BTreeMap<Mono32W, F::Elem> = BTreeMap::new();
                    work.insert(mono, fld.one());
                    let mut out = Vec::new();
                    while let Some((&m, &c)) = work.iter().next_back() {
                        work.remove(&m);
                        if fld.is_zero(c) {
                            continue;
                        }
                        if let Some(&si) = stair_map.get(&m) {
                            out.push((si, c));
                            continue;
                        }
                        let j = gb
                            .iter()
                            .position(|g| g[0].0.divides(&m, aw))
                            .expect("0-dim generic NF");
                        let mult = m.div_exact(gb[j][0].0, aw);
                        let neg_c = fld.neg(c);
                        for &(rm, rc) in &gb[j][1..] {
                            ops_cnt.muls += 1;
                            let av = fld.mul(neg_c, rc);
                            if !fld.is_zero(av) {
                                let nm = rm.mul(mult, aw);
                                let slot = work.entry(nm).or_insert_with(|| fld.zero());
                                ops_cnt.adds += 1;
                                *slot = fld.add(*slot, av);
                                if fld.is_zero(*slot) {
                                    work.remove(&nm);
                                }
                            }
                        }
                    }
                    out
                };

            let mut cand_roots: Vec<Vec<F::Elem>> = vec![Vec::new(); n_vars];
            for v in (0..n_vars).rev() {
                if linear_elim[v].is_some() {
                    continue;
                }
                let xv = Mono32W::var(v, weights[v]);
                let mul_cols: Vec<Vec<(usize, F::Elem)>> = stair
                    .iter()
                    .map(|&sm| nf_generic(sm.mul(xv, aw), ops))
                    .collect();

                let mut cur_vec = vec![fld.zero(); d];
                cur_vec[0] = fld.one();
                let mut piv_row: Vec<Option<(Vec<F::Elem>, Vec<F::Elem>)>> = vec![None; d];
                let mut min_poly = None;

                for deg_t in 0..=d {
                    let mut r_vec = cur_vec.clone();
                    let mut c_poly = vec![fld.zero(); deg_t + 1];
                    c_poly[deg_t] = fld.one();
                    let mut placed = false;
                    for coord in 0..d {
                        let val = r_vec[coord];
                        if fld.is_zero(val) {
                            continue;
                        }
                        if let Some((ref prow, ref ppoly)) = piv_row[coord] {
                            for j in coord..d {
                                if !fld.is_zero(prow[j]) {
                                    ops.muls += 1;
                                    ops.adds += 1;
                                    r_vec[j] = fld.sub(r_vec[j], fld.mul(val, prow[j]));
                                }
                            }
                            for (j, &pc) in ppoly.iter().enumerate() {
                                if !fld.is_zero(pc) {
                                    ops.muls += 1;
                                    ops.adds += 1;
                                    c_poly[j] = fld.sub(c_poly[j], fld.mul(val, pc));
                                }
                            }
                        } else {
                            ops.invs += 1;
                            let inv = fld.inv(val);
                            for slot in &mut r_vec[coord..d] {
                                if !fld.is_zero(*slot) {
                                    ops.muls += 1;
                                    *slot = fld.mul(*slot, inv);
                                }
                            }
                            for slot in &mut c_poly {
                                if !fld.is_zero(*slot) {
                                    ops.muls += 1;
                                    *slot = fld.mul(*slot, inv);
                                }
                            }
                            piv_row[coord] = Some((r_vec, std::mem::take(&mut c_poly)));
                            placed = true;
                            break;
                        }
                    }
                    if !placed {
                        min_poly = Some(c_poly);
                        break;
                    }
                    if deg_t < d {
                        let mut nxt = vec![fld.zero(); d];
                        for (col, &kv) in cur_vec.iter().enumerate() {
                            if fld.is_zero(kv) {
                                continue;
                            }
                            for &(ri, mv) in &mul_cols[col] {
                                ops.muls += 1;
                                ops.adds += 1;
                                nxt[ri] = fld.add(nxt[ri], fld.mul(kv, mv));
                            }
                        }
                        cur_vec = nxt;
                    }
                }
                let mp = min_poly.expect("generic min_poly");
                let roots = fld.poly_roots_counted(&mp, 0x2560_2026 ^ (v as u64), ops);
                if roots.is_empty() {
                    return Vec::new();
                }
                cand_roots[v] = roots;
            }

            let g_min_var: Vec<usize> = gb
                .iter()
                .map(|g| {
                    let mask = g.iter().fold(0u32, |acc, &(m, _)| acc | m.supp);
                    if mask == 0 {
                        n_vars
                    } else {
                        mask.trailing_zeros() as usize
                    }
                })
                .collect();

            let mut partial = vec![fld.zero(); n_vars];
            let mut sols = Vec::new();

            #[allow(clippy::too_many_arguments)]
            fn dfs_gen<F: ConeField>(
                v_rev: usize,
                n_vars: usize,
                gb: &[GenericGPoly<F::Elem>],
                g_min_var: &[usize],
                linear_elim: &[Option<usize>],
                cand_roots: &[Vec<F::Elem>],
                fld: &F,
                ops: &mut FieldOpCounts,
                partial: &mut [F::Elem],
                sols: &mut Vec<Vec<F::Elem>>,
            ) {
                if v_rev == n_vars {
                    sols.push(partial.to_vec());
                    return;
                }
                let v = n_vars - 1 - v_rev;
                let eval_poly = |g: &GenericGPoly<F::Elem>,
                                 vals: &[F::Elem],
                                 oc: &mut FieldOpCounts|
                 -> F::Elem {
                    let mut acc = fld.zero();
                    for &(m, c) in g {
                        let mut t = c;
                        let mut rem = m.supp;
                        while rem != 0 {
                            let idx = rem.trailing_zeros() as usize;
                            rem &= rem - 1;
                            let e = m.exp(idx);
                            for _ in 0..e {
                                oc.muls += 1;
                                t = fld.mul(t, vals[idx]);
                            }
                        }
                        oc.adds += 1;
                        acc = fld.add(acc, t);
                    }
                    acc
                };
                if let Some(g_idx) = linear_elim[v] {
                    let mut tail_sum = fld.zero();
                    for &(m, c) in &gb[g_idx][1..] {
                        let mut t = c;
                        let mut rem = m.supp;
                        while rem != 0 {
                            let idx = rem.trailing_zeros() as usize;
                            rem &= rem - 1;
                            let e = m.exp(idx);
                            for _ in 0..e {
                                ops.muls += 1;
                                t = fld.mul(t, partial[idx]);
                            }
                        }
                        ops.adds += 1;
                        tail_sum = fld.add(tail_sum, t);
                    }
                    partial[v] = fld.neg(tail_sum);
                    let ok = gb
                        .iter()
                        .enumerate()
                        .filter(|&(gi, _)| g_min_var[gi] == v)
                        .all(|(_, g)| fld.is_zero(eval_poly(g, partial, ops)));
                    if ok {
                        dfs_gen(
                            v_rev + 1,
                            n_vars,
                            gb,
                            g_min_var,
                            linear_elim,
                            cand_roots,
                            fld,
                            ops,
                            partial,
                            sols,
                        );
                    }
                } else {
                    for &cand in &cand_roots[v] {
                        partial[v] = cand;
                        let ok = gb
                            .iter()
                            .enumerate()
                            .filter(|&(gi, _)| g_min_var[gi] == v)
                            .all(|(_, g)| fld.is_zero(eval_poly(g, partial, ops)));
                        if ok {
                            dfs_gen(
                                v_rev + 1,
                                n_vars,
                                gb,
                                g_min_var,
                                linear_elim,
                                cand_roots,
                                fld,
                                ops,
                                partial,
                                sols,
                            );
                        }
                    }
                }
            }

            dfs_gen(
                0,
                n_vars,
                gb,
                &g_min_var,
                &linear_elim,
                &cand_roots,
                fld,
                ops,
                &mut partial,
                &mut sols,
            );
            sols
        }
    }

    pub mod fp {
        //! Core 64-Bit Prime-Field Arithmetic (`Barrett`), `FieldOpCounts`, `SplitMix64`,
        //! Miller-Rabin Primality, Norm-One Torus `T_2(F_p)` & Multiplicative `G_m(F_p)` Primitive Roots,
        //! Counted Cantor-Zassenhaus Univariate Root Extraction (`UPolyFp`), Generic `ConeField`,
        //! Montgomery Simultaneous Batch Inversion, `ParamPoly<E>`, `ParamMPoly<E>`, and `MPoly`.

        use std::collections::BTreeMap;

        use super::json_sha::JsonObj;

        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub struct FieldOpCounts {
            pub adds: u64,
            pub muls: u64,
            pub invs: u64,
        }

        impl FieldOpCounts {
            #[inline]
            pub fn add_assign(&mut self, rhs: Self) {
                self.adds += rhs.adds;
                self.muls += rhs.muls;
                self.invs += rhs.invs;
            }

            #[inline]
            pub fn equiv_muls_i30(self) -> u64 {
                self.muls + 30 * self.invs
            }

            #[inline]
            pub fn equiv_ops_i30(self) -> u64 {
                self.adds + self.muls + 30 * self.invs
            }

            #[inline]
            pub fn equiv_muls_p256(self) -> u64 {
                self.muls + 383 * self.invs
            }

            pub fn to_json_obj(self) -> JsonObj {
                let mut o = JsonObj::new();
                o.u64("adds", self.adds)
                    .u64("muls", self.muls)
                    .u64("invs", self.invs)
                    .u64("eq_muls_i30", self.equiv_muls_i30())
                    .u64("eq_ops_i30", self.equiv_ops_i30());
                o
            }
        }

        #[inline(always)]
        pub fn addm(a: u64, b: u64, p: u64) -> u64 {
            let a = a % p;
            let b = b % p;
            let s = a + b;
            if s >= p {
                s - p
            } else {
                s
            }
        }

        #[inline(always)]
        pub fn subm(a: u64, b: u64, p: u64) -> u64 {
            let a = a % p;
            let b = b % p;
            if a >= b {
                a - b
            } else {
                a + p - b
            }
        }

        #[inline(always)]
        pub fn negm(a: u64, p: u64) -> u64 {
            let a = a % p;
            if a == 0 {
                0
            } else {
                p - a
            }
        }

        #[inline(always)]
        pub fn mulm(a: u64, b: u64, p: u64) -> u64 {
            ((a as u128 * b as u128) % (p as u128)) as u64
        }

        pub fn powm(mut a: u64, mut e: u64, p: u64) -> u64 {
            let mut r = 1u64 % p;
            a %= p;
            while e > 0 {
                if (e & 1) == 1 {
                    r = mulm(r, a, p);
                }
                a = mulm(a, a, p);
                e >>= 1;
            }
            r
        }

        pub fn invm(a: u64, p: u64) -> u64 {
            let a = a % p;
            assert!(a != 0, "invm(0, p={p})");
            powm(a, p - 2, p)
        }

        pub fn mod_i128(x: i128, p: u64) -> u64 {
            let pm = p as i128;
            let r = x % pm;
            if r < 0 {
                (r + pm) as u64
            } else {
                r as u64
            }
        }

        pub fn is_perfect_square_u128(n: u128) -> bool {
            if n <= 1 {
                return true;
            }
            let mut x = (n as f64).sqrt() as u128;
            while x * x > n {
                x -= 1;
            }
            while (x + 1) * (x + 1) <= n {
                x += 1;
            }
            x * x == n
        }

        pub fn is_prime_u64(n: u64) -> bool {
            if n < 2 {
                return false;
            }
            for &sm in &[2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
                if n == sm {
                    return true;
                }
                if n.is_multiple_of(sm) {
                    return false;
                }
            }
            let mut d = n - 1;
            let s = d.trailing_zeros();
            d >>= s;
            let bases: [u64; 7] = [2, 325, 9375, 28178, 450775, 9780504, 1795265022];
            'witness: for &a_raw in &bases {
                let a = a_raw % n;
                if a == 0 {
                    continue;
                }
                let mut x = powm(a, d, n);
                if x == 1 || x == n - 1 {
                    continue;
                }
                for _ in 1..s {
                    x = mulm(x, x, n);
                    if x == n - 1 {
                        continue 'witness;
                    }
                }
                return false;
            }
            true
        }

        pub fn legendre(a: u64, p: u64) -> i32 {
            let a = a % p;
            if a == 0 {
                return 0;
            }
            if powm(a, (p - 1) / 2, p) == 1 {
                1
            } else {
                -1
            }
        }

        pub fn sqrtm(a: u64, p: u64) -> Option<u64> {
            let a = a % p;
            if a == 0 {
                return Some(0);
            }
            if legendre(a, p) != 1 {
                return None;
            }
            if p % 4 == 3 {
                let r = powm(a, (p + 1) / 4, p);
                return Some(r.min(p - r));
            }
            let mut q = p - 1;
            let s = q.trailing_zeros();
            q >>= s;
            let mut z = 2u64;
            while legendre(z, p) != -1 {
                z += 1;
            }
            let mut m = s;
            let mut c = powm(z, q, p);
            let mut t = powm(a, q, p);
            let mut r = powm(a, q.div_ceil(2), p);
            while t != 1 {
                let mut i = 0u32;
                let mut tt = t;
                while tt != 1 {
                    tt = mulm(tt, tt, p);
                    i += 1;
                }
                let b = powm(c, 1u64 << (m - i - 1), p);
                m = i;
                c = mulm(b, b, p);
                t = mulm(t, c, p);
                r = mulm(r, b, p);
            }
            Some(r.min(p - r))
        }

        #[derive(Clone, Copy, Debug)]
        pub struct Barrett {
            pub p: u64,
            pub m: u64,
        }

        impl Barrett {
            pub fn new(p: u64) -> Self {
                assert!(
                    (3..(1u64 << 32)).contains(&p),
                    "Barrett requires 3 <= p < 2^32, got {p}"
                );
                Self {
                    p,
                    m: ((1u128 << 64) / (p as u128)) as u64,
                }
            }

            #[inline(always)]
            pub fn reduce(self, x: u64) -> u64 {
                let q = (((x as u128) * (self.m as u128)) >> 64) as u64;
                let r = x.wrapping_sub(q.wrapping_mul(self.p));
                if r >= self.p {
                    r - self.p
                } else {
                    r
                }
            }

            #[inline(always)]
            pub fn reduce_u128(self, x: u128) -> u32 {
                if x <= (u64::MAX as u128) {
                    self.reduce(x as u64) as u32
                } else {
                    (x % (self.p as u128)) as u32
                }
            }

            #[inline(always)]
            pub fn mul(self, a: u64, b: u64) -> u64 {
                self.reduce(a * b)
            }

            pub fn inv(self, a: u64) -> u64 {
                invm(a, self.p)
            }
        }

        #[derive(Clone, Debug)]
        pub struct SplitMix64 {
            state: u64,
        }

        impl SplitMix64 {
            pub fn new(seed: u64) -> Self {
                Self { state: seed }
            }

            #[inline]
            pub fn next_u64(&mut self) -> u64 {
                self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
                let mut z = self.state;
                z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                z ^ (z >> 31)
            }

            pub fn range(&mut self, lo: u64, hi: u64) -> u64 {
                assert!(lo < hi);
                lo + (self.next_u64() % (hi - lo))
            }
        }

        pub fn distinct_prime_factors(mut d: u64) -> Vec<u64> {
            let mut out = Vec::new();
            let mut q = 2u64;
            while q * q <= d {
                if d.is_multiple_of(q) {
                    out.push(q);
                    while d.is_multiple_of(q) {
                        d /= q;
                    }
                }
                q += 1;
            }
            if d > 1 {
                out.push(d);
            }
            out
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct Fp2 {
            pub u: u64,
            pub v: u64,
        }

        impl Fp2 {
            pub const ONE: Fp2 = Fp2 { u: 1, v: 0 };

            pub fn new(u: u64, v: u64, p: u64) -> Self {
                Self { u: u % p, v: v % p }
            }

            pub fn mul(self, rhs: Self, p: u64) -> Self {
                Self {
                    u: subm(mulm(self.u, rhs.u, p), mulm(self.v, rhs.v, p), p),
                    v: addm(mulm(self.u, rhs.v, p), mulm(self.v, rhs.u, p), p),
                }
            }

            pub fn sqr(self, p: u64) -> Self {
                self.mul(self, p)
            }

            pub fn norm(self, p: u64) -> u64 {
                addm(mulm(self.u, self.u, p), mulm(self.v, self.v, p), p)
            }

            pub fn trace_t2(self, p: u64) -> u64 {
                addm(self.u, self.u, p)
            }

            pub fn pow(mut self, mut e: u64, p: u64) -> Self {
                let mut r = Self::ONE;
                while e > 0 {
                    if (e & 1) == 1 {
                        r = r.mul(self, p);
                    }
                    self = self.sqr(p);
                    e >>= 1;
                }
                r
            }
        }

        pub fn hilbert90_t2(g: u64, p: u64) -> Option<Fp2> {
            assert_eq!(p % 4, 3, "hilbert90_t2 requires p == 3 (mod 4)");
            let g = g % p;
            let g2 = mulm(g, g, p);
            let den = addm(1, g2, p);
            if den == 0 {
                return None;
            }
            let inv_d = invm(den, p);
            let z = Fp2 {
                u: mulm(subm(1, g2, p), inv_d, p),
                v: mulm(addm(g, g, p), inv_d, p),
            };
            assert_eq!(z.norm(p), 1);
            Some(z)
        }

        pub fn t2_primitive_d_root(p: u64, d: u64) -> Result<Fp2, String> {
            if d < 2 || p % 4 != 3 || !(p + 1).is_multiple_of(d) {
                return Err(format!(
                    "d={d} does not divide p+1 for p={p} (p%4={})",
                    p % 4
                ));
            }
            let primes = distinct_prime_factors(d);
            let exp = (p + 1) / d;
            for g in 1..p {
                let Some(tau) = hilbert90_t2(g, p) else {
                    continue;
                };
                let z = tau.pow(exp, p);
                assert_eq!(z.pow(d, p), Fp2::ONE);
                if primes.iter().all(|&q| z.pow(d / q, p) != Fp2::ONE) {
                    return Ok(z);
                }
            }
            Err(format!(
                "failed to find primitive order-{d} root in T_2(F_{p})"
            ))
        }

        pub fn gm_primitive_d_root(p: u64, d: u64) -> Result<u64, String> {
            if d < 2 || !(p - 1).is_multiple_of(d) {
                return Err(format!("d={d} does not divide p-1 for p={p}"));
            }
            let primes = distinct_prime_factors(d);
            let exp = (p - 1) / d;
            for h in 2..p {
                let z = powm(h, exp, p);
                assert_eq!(powm(z, d, p), 1);
                if primes.iter().all(|&q| powm(z, d / q, p) != 1) {
                    return Ok(z);
                }
            }
            Err(format!(
                "failed to find primitive order-{d} root in F_{p}^*"
            ))
        }

        // ── Counted Univariate Polynomials & Cantor-Zassenhaus Root Finder ──

        #[derive(Clone, Debug)]
        pub struct UPolyFp {
            pub p: u64,
            pub c: Vec<u64>,
        }

        impl UPolyFp {
            pub fn zero(p: u64) -> Self {
                Self { p, c: Vec::new() }
            }
            pub fn constant(p: u64, v: u64) -> Self {
                let mut f = Self { p, c: vec![v % p] };
                f.trim();
                f
            }
            pub fn x(p: u64) -> Self {
                Self { p, c: vec![0, 1] }
            }
            pub fn trim(&mut self) {
                while self.c.last() == Some(&0) {
                    self.c.pop();
                }
            }
            pub fn deg(&self) -> isize {
                self.c.len() as isize - 1
            }
            pub fn sub(&self, o: &Self, ops: &mut u64) -> Self {
                let n = self.c.len().max(o.c.len());
                let mut c = vec![0u64; n];
                for (i, slot) in c.iter_mut().enumerate() {
                    let a = self.c.get(i).copied().unwrap_or(0);
                    let b = o.c.get(i).copied().unwrap_or(0);
                    *ops += 1;
                    *slot = subm(a, b, self.p);
                }
                let mut f = Self { p: self.p, c };
                f.trim();
                f
            }
            pub fn monic(&self, ops: &mut u64) -> Self {
                if self.c.is_empty() {
                    return self.clone();
                }
                let lc = *self.c.last().unwrap();
                if lc == 1 {
                    return self.clone();
                }
                *ops += 30;
                let inv = invm(lc, self.p);
                let c: Vec<u64> = self
                    .c
                    .iter()
                    .map(|&v| {
                        *ops += 1;
                        mulm(v, inv, self.p)
                    })
                    .collect();
                let mut f = Self { p: self.p, c };
                f.trim();
                f
            }
            pub fn mul(&self, o: &Self, ops: &mut u64) -> Self {
                if self.c.is_empty() || o.c.is_empty() {
                    return Self::zero(self.p);
                }
                let mut c = vec![0u64; self.c.len() + o.c.len() - 1];
                for (i, &a) in self.c.iter().enumerate() {
                    if a == 0 {
                        continue;
                    }
                    for (j, &b) in o.c.iter().enumerate() {
                        if b != 0 {
                            *ops += 1;
                            c[i + j] = addm(c[i + j], mulm(a, b, self.p), self.p);
                        }
                    }
                }
                let mut f = Self { p: self.p, c };
                f.trim();
                f
            }
            pub fn div_rem(&self, d: &Self, ops: &mut u64) -> (Self, Self) {
                assert!(!d.c.is_empty(), "UPolyFp div by zero");
                let mut r = self.clone();
                r.trim();
                if r.c.len() < d.c.len() {
                    return (Self::zero(self.p), r);
                }
                *ops += 30;
                let inv_lc = invm(*d.c.last().unwrap(), self.p);
                let d_deg = d.c.len() - 1;
                let mut q = vec![0u64; r.c.len() - d_deg];
                while r.c.len() >= d.c.len() && !r.c.is_empty() {
                    let shift = r.c.len() - d.c.len();
                    *ops += 1;
                    let coef = mulm(*r.c.last().unwrap(), inv_lc, self.p);
                    q[shift] = coef;
                    for (i, &dc) in d.c.iter().enumerate() {
                        if dc != 0 {
                            *ops += 1;
                            r.c[shift + i] = subm(r.c[shift + i], mulm(coef, dc, self.p), self.p);
                        }
                    }
                    r.trim();
                }
                let mut qf = Self { p: self.p, c: q };
                qf.trim();
                (qf, r)
            }
            pub fn gcd(mut a: Self, mut b: Self, ops: &mut u64) -> Self {
                a.trim();
                b.trim();
                while !b.c.is_empty() {
                    let (_, r) = a.div_rem(&b, ops);
                    a = b;
                    b = r;
                }
                a.monic(ops)
            }
            pub fn pow_mod(&self, mut e: u64, m: &Self, ops: &mut u64) -> Self {
                let mut res = Self::constant(self.p, 1);
                let (_, mut base) = self.div_rem(m, ops);
                while e > 0 {
                    if (e & 1) == 1 {
                        let prod = res.mul(&base, ops);
                        let (_, r) = prod.div_rem(m, ops);
                        res = r;
                    }
                    e >>= 1;
                    if e > 0 {
                        let b2 = base.mul(&base, ops);
                        let (_, r2) = b2.div_rem(m, ops);
                        base = r2;
                    }
                }
                res
            }

            pub fn roots_fp_counted_seeded(&self, seed: u64, ops: &mut u64) -> Vec<u64> {
                let p = self.p;
                let mut raw_c = self.c.clone();
                let mut out = Vec::new();
                if raw_c.first() == Some(&0) {
                    out.push(0);
                    while raw_c.first() == Some(&0) {
                        raw_c.remove(0);
                    }
                }
                let f = (Self { p, c: raw_c }).monic(ops);
                if f.deg() <= 0 {
                    return out;
                }
                if f.deg() == 1 {
                    out.push(negm(f.c[0], p));
                    out.sort_unstable();
                    out.dedup();
                    return out;
                }
                let xp = Self::x(p).pow_mod(p, &f, ops);
                let xp_minus_x = xp.sub(&Self::x(p), ops);
                let g = Self::gcd(f, xp_minus_x, ops);
                if g.deg() <= 0 {
                    return out;
                }
                let mut rng = SplitMix64::new(seed ^ 0xC0FF_EE42_2026_1213 ^ p ^ (g.deg() as u64));
                let mut stack = vec![g];
                while let Some(cur) = stack.pop() {
                    let d = cur.deg();
                    if d <= 0 {
                        continue;
                    }
                    if d == 1 {
                        out.push(negm(cur.c[0], p));
                        continue;
                    }
                    if d == 2 {
                        let b = cur.c[1];
                        let c0 = cur.c[0];
                        *ops += 8;
                        let disc = subm(mulm(b, b, p), mulm(4 % p, c0, p), p);
                        if let Some(s) = sqrtm(disc, p) {
                            let inv2 = invm(2, p);
                            out.push(mulm(subm(s, b, p), inv2, p));
                            let r2 = mulm(subm(negm(s, p), b, p), inv2, p);
                            out.push(r2);
                        }
                        continue;
                    }
                    let delta = rng.range(0, p);
                    let lin = Self {
                        p,
                        c: vec![delta, 1],
                    };
                    let h = lin.pow_mod((p - 1) / 2, &cur, ops);
                    let h_m1 = h.sub(&Self::constant(p, 1), ops);
                    let factor = Self::gcd(cur.clone(), h_m1, ops);
                    if factor.deg() > 0 && factor.deg() < d {
                        let (other, _) = cur.div_rem(&factor, ops);
                        stack.push(factor);
                        stack.push(other.monic(ops));
                    } else {
                        stack.push(cur);
                    }
                }
                out.sort_unstable();
                out.dedup();
                out
            }

            pub fn roots_fp_counted(&self, ops: &mut u64) -> Vec<u64> {
                self.roots_fp_counted_seeded(0xD1C5_2026, ops)
            }
        }

        pub fn upoly_eval(poly: &[u64], x: u64, p: u64) -> u64 {
            let mut acc = 0u64;
            for &c in poly.iter().rev() {
                acc = addm(mulm(acc, x, p), c % p, p);
            }
            acc
        }

        pub fn upoly_sub(a: &[u64], b: &[u64], p: u64) -> Vec<u64> {
            let len = a.len().max(b.len());
            let mut out = vec![0u64; len];
            for (i, slot) in out.iter_mut().enumerate() {
                let va = a.get(i).copied().unwrap_or(0);
                let vb = b.get(i).copied().unwrap_or(0);
                *slot = subm(va, vb, p);
            }
            while out.last() == Some(&0) {
                out.pop();
            }
            out
        }

        pub fn upoly_mul_counted(a: &[u64], b: &[u64], p: u64, muls: &mut u64) -> Vec<u64> {
            if a.is_empty() || b.is_empty() {
                return Vec::new();
            }
            let mut out = vec![0u64; a.len() + b.len() - 1];
            for (i, &va) in a.iter().enumerate() {
                if va == 0 {
                    continue;
                }
                for (j, &vb) in b.iter().enumerate() {
                    if vb != 0 {
                        *muls += 1;
                        out[i + j] = addm(out[i + j], mulm(va, vb, p), p);
                    }
                }
            }
            while out.last() == Some(&0) {
                out.pop();
            }
            out
        }

        pub fn upoly_divrem_counted(
            a: &[u64],
            d: &[u64],
            p: u64,
            ops: &mut u64,
        ) -> (Vec<u64>, Vec<u64>) {
            let fa = UPolyFp { p, c: a.to_vec() };
            let fd = UPolyFp { p, c: d.to_vec() };
            let (q, r) = fa.div_rem(&fd, ops);
            (q.c, r.c)
        }

        // ── Generic ConeField, Montgomery Batch Inversion, ParamPoly, ParamMPoly, and MPoly ──

        pub trait ConeField: Clone + Copy + Send + Sync + 'static {
            type Elem: Clone
                + Copy
                + PartialEq
                + Eq
                + std::fmt::Debug
                + Default
                + Send
                + Sync
                + 'static;

            fn zero(&self) -> Self::Elem;
            fn one(&self) -> Self::Elem;
            #[allow(clippy::wrong_self_convention)]
            fn from_u64(&self, v: u64) -> Self::Elem;
            fn is_zero(&self, a: Self::Elem) -> bool;
            fn is_one(&self, a: Self::Elem) -> bool;
            fn add(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem;
            fn sub(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem;
            fn neg(&self, a: Self::Elem) -> Self::Elem;
            fn mul(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem;
            fn inv(&self, a: Self::Elem) -> Self::Elem;

            #[inline(always)]
            fn is_invertible(&self, a: Self::Elem) -> bool {
                !self.is_zero(a)
            }

            #[inline(always)]
            fn inv_mul_equiv(&self) -> usize {
                30
            }

            fn poly_roots_counted(
                &self,
                poly: &[Self::Elem],
                seed: u64,
                ops: &mut FieldOpCounts,
            ) -> Vec<Self::Elem>;
        }

        #[derive(Clone, Copy, Debug)]
        pub struct Fp64Field {
            pub p: u64,
            pub barrett: Barrett,
        }

        impl Fp64Field {
            pub fn new(p: u64) -> Self {
                Self {
                    p,
                    barrett: Barrett::new(p),
                }
            }
        }

        impl ConeField for Fp64Field {
            type Elem = u64;

            #[inline(always)]
            fn zero(&self) -> u64 {
                0
            }
            #[inline(always)]
            fn one(&self) -> u64 {
                1
            }
            #[inline(always)]
            fn from_u64(&self, v: u64) -> u64 {
                v % self.p
            }
            #[inline(always)]
            fn is_zero(&self, a: u64) -> bool {
                a == 0
            }
            #[inline(always)]
            fn is_one(&self, a: u64) -> bool {
                a == 1
            }
            #[inline(always)]
            fn add(&self, a: u64, b: u64) -> u64 {
                let s = a + b;
                if s >= self.p {
                    s - self.p
                } else {
                    s
                }
            }
            #[inline(always)]
            fn sub(&self, a: u64, b: u64) -> u64 {
                if a >= b {
                    a - b
                } else {
                    a + self.p - b
                }
            }
            #[inline(always)]
            fn neg(&self, a: u64) -> u64 {
                if a == 0 {
                    0
                } else {
                    self.p - a
                }
            }
            #[inline(always)]
            fn mul(&self, a: u64, b: u64) -> u64 {
                self.barrett.mul(a, b)
            }
            #[inline(always)]
            fn inv(&self, a: u64) -> u64 {
                self.barrett.inv(a)
            }
            fn poly_roots_counted(
                &self,
                poly: &[u64],
                seed: u64,
                ops: &mut FieldOpCounts,
            ) -> Vec<u64> {
                let mut raw_ops = 0u64;
                let up = UPolyFp {
                    p: self.p,
                    c: poly.iter().map(|&c| c % self.p).collect(),
                };
                let r = up.roots_fp_counted_seeded(seed, &mut raw_ops);
                ops.muls += raw_ops;
                ops.adds += raw_ops / 2;
                r
            }
        }

        #[inline]
        pub fn montgomery_batch_inv_counted<F: ConeField>(
            vals: &[F::Elem],
            out: &mut [F::Elem],
            prefix: &mut Vec<F::Elem>,
            nonunit_idxs: &mut Vec<usize>,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> bool {
            assert_eq!(vals.len(), out.len());
            if vals.is_empty() {
                return true;
            }
            let neg_one = fld.neg(fld.one());
            nonunit_idxs.clear();
            for (i, &v) in vals.iter().enumerate() {
                if !fld.is_invertible(v) {
                    return false;
                }
                if fld.is_one(v) {
                    out[i] = fld.one();
                } else if v == neg_one {
                    out[i] = neg_one;
                } else {
                    nonunit_idxs.push(i);
                }
            }
            let m = nonunit_idxs.len();
            if m == 0 {
                return true;
            }
            if m == 1 {
                let idx = nonunit_idxs[0];
                ops.invs += 1;
                out[idx] = fld.inv(vals[idx]);
                return true;
            }
            prefix.clear();
            prefix.reserve(m);
            let mut acc = vals[nonunit_idxs[0]];
            prefix.push(acc);
            for &idx in &nonunit_idxs[1..] {
                ops.muls += 1;
                acc = fld.mul(acc, vals[idx]);
                prefix.push(acc);
            }
            ops.invs += 1;
            let mut inv_acc = fld.inv(acc);
            for pos in (1..m).rev() {
                let idx = nonunit_idxs[pos];
                ops.muls += 2;
                out[idx] = fld.mul(inv_acc, prefix[pos - 1]);
                inv_acc = fld.mul(inv_acc, vals[idx]);
            }
            out[nonunit_idxs[0]] = inv_acc;
            true
        }

        // ── Generic Univariate Polynomial Helpers over `ConeField` ──

        pub fn up_trim<F: ConeField>(a: &mut Vec<F::Elem>, fld: &F) {
            while a.last().is_some_and(|&c| fld.is_zero(c)) {
                a.pop();
            }
        }

        pub fn up_eval<F: ConeField>(a: &[F::Elem], x: F::Elem, fld: &F) -> F::Elem {
            let mut acc = fld.zero();
            for &c in a.iter().rev() {
                acc = fld.add(fld.mul(acc, x), c);
            }
            acc
        }

        pub fn up_sub<F: ConeField>(
            a: &[F::Elem],
            b: &[F::Elem],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            let len = a.len().max(b.len());
            let mut out = vec![fld.zero(); len];
            for (i, slot) in out.iter_mut().enumerate() {
                let va = a.get(i).copied().unwrap_or_else(|| fld.zero());
                let vb = b.get(i).copied().unwrap_or_else(|| fld.zero());
                ops.adds += 1;
                *slot = fld.sub(va, vb);
            }
            up_trim(&mut out, fld);
            out
        }

        pub fn up_mul<F: ConeField>(
            a: &[F::Elem],
            b: &[F::Elem],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            if a.is_empty() || b.is_empty() {
                return Vec::new();
            }
            let mut out = vec![fld.zero(); a.len() + b.len() - 1];
            for (i, &va) in a.iter().enumerate() {
                if fld.is_zero(va) {
                    continue;
                }
                for (j, &vb) in b.iter().enumerate() {
                    if !fld.is_zero(vb) {
                        ops.muls += 1;
                        ops.adds += 1;
                        out[i + j] = fld.add(out[i + j], fld.mul(va, vb));
                    }
                }
            }
            up_trim(&mut out, fld);
            out
        }

        pub fn up_make_monic<F: ConeField>(a: &mut Vec<F::Elem>, fld: &F, ops: &mut FieldOpCounts) {
            up_trim(a, fld);
            if a.is_empty() {
                return;
            }
            let lc = *a.last().unwrap();
            if fld.is_one(lc) {
                return;
            }
            ops.invs += 1;
            let inv = fld.inv(lc);
            let n = a.len();
            for c in &mut a[..(n - 1)] {
                if !fld.is_zero(*c) {
                    ops.muls += 1;
                    *c = fld.mul(*c, inv);
                }
            }
            a[n - 1] = fld.one();
        }

        pub fn up_divrem<F: ConeField>(
            a: &[F::Elem],
            d: &[F::Elem],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> (Vec<F::Elem>, Vec<F::Elem>) {
            let mut r = a.to_vec();
            up_trim(&mut r, fld);
            let mut dv = d.to_vec();
            up_trim(&mut dv, fld);
            assert!(!dv.is_empty(), "up_divrem by zero");
            if r.len() < dv.len() {
                return (Vec::new(), r);
            }
            let lc = *dv.last().unwrap();
            let inv_lc = if fld.is_one(lc) {
                fld.one()
            } else {
                ops.invs += 1;
                fld.inv(lc)
            };
            let d_deg = dv.len() - 1;
            let mut q = vec![fld.zero(); r.len() - d_deg];
            while r.len() >= dv.len() && !r.is_empty() {
                let shift = r.len() - dv.len();
                let top = *r.last().unwrap();
                let coef = if fld.is_one(inv_lc) {
                    top
                } else {
                    ops.muls += 1;
                    fld.mul(top, inv_lc)
                };
                q[shift] = coef;
                for (i, &dc) in dv.iter().enumerate() {
                    if !fld.is_zero(dc) {
                        ops.muls += 1;
                        ops.adds += 1;
                        r[shift + i] = fld.sub(r[shift + i], fld.mul(coef, dc));
                    }
                }
                up_trim(&mut r, fld);
            }
            up_trim(&mut q, fld);
            (q, r)
        }

        pub fn up_mod_mul<F: ConeField>(
            a: &[F::Elem],
            b: &[F::Elem],
            m: &[F::Elem],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            let prod = up_mul(a, b, fld, ops);
            up_divrem(&prod, m, fld, ops).1
        }

        pub fn up_gcd<F: ConeField>(
            a: &[F::Elem],
            b: &[F::Elem],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Vec<F::Elem> {
            let mut u = a.to_vec();
            let mut v = b.to_vec();
            up_trim(&mut u, fld);
            up_trim(&mut v, fld);
            while !v.is_empty() {
                let (_, r) = up_divrem(&u, &v, fld, ops);
                u = v;
                v = r;
            }
            up_make_monic(&mut u, fld, ops);
            u
        }

        // ── ParamPoly & ParamMPoly ──

        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct ParamPoly<E: Copy + PartialEq> {
            pub p0: Vec<E>,
            pub p1: Vec<E>,
        }

        impl<E: Copy + PartialEq + std::fmt::Debug + Default + Send + Sync + 'static> ParamPoly<E> {
            pub fn zero() -> Self {
                Self {
                    p0: Vec::new(),
                    p1: Vec::new(),
                }
            }

            pub fn trim<F: ConeField<Elem = E>>(&mut self, fld: &F) {
                while self.p0.last().is_some_and(|&c| fld.is_zero(c)) {
                    self.p0.pop();
                }
                while self.p1.last().is_some_and(|&c| fld.is_zero(c)) {
                    self.p1.pop();
                }
            }

            pub fn is_zero(&self) -> bool {
                self.p0.is_empty() && self.p1.is_empty()
            }

            pub fn as_const<F: ConeField<Elem = E>>(&self, fld: &F) -> Option<E> {
                if !self.p1.is_empty() || self.p0.len() > 1 {
                    None
                } else if self.p0.is_empty() {
                    Some(fld.zero())
                } else {
                    Some(self.p0[0])
                }
            }

            pub fn max_z_deg(&self) -> usize {
                self.p0
                    .len()
                    .saturating_sub(1)
                    .max(self.p1.len().saturating_sub(1))
            }

            pub fn constant<F: ConeField<Elem = E>>(c: E, fld: &F) -> Self {
                if fld.is_zero(c) {
                    Self::zero()
                } else {
                    Self {
                        p0: vec![c],
                        p1: Vec::new(),
                    }
                }
            }

            pub fn zr<F: ConeField<Elem = E>>(fld: &F) -> Self {
                Self {
                    p0: vec![fld.zero(), fld.one()],
                    p1: Vec::new(),
                }
            }

            pub fn yr<F: ConeField<Elem = E>>(fld: &F) -> Self {
                Self {
                    p0: Vec::new(),
                    p1: vec![fld.one()],
                }
            }

            pub fn add<F: ConeField<Elem = E>>(&self, rhs: &Self, fld: &F) -> Self {
                let l0 = self.p0.len().max(rhs.p0.len());
                let l1 = self.p1.len().max(rhs.p1.len());
                let mut p0 = vec![fld.zero(); l0];
                let mut p1 = vec![fld.zero(); l1];
                for (i, &v) in self.p0.iter().enumerate() {
                    p0[i] = fld.add(p0[i], v);
                }
                for (i, &v) in rhs.p0.iter().enumerate() {
                    p0[i] = fld.add(p0[i], v);
                }
                for (i, &v) in self.p1.iter().enumerate() {
                    p1[i] = fld.add(p1[i], v);
                }
                for (i, &v) in rhs.p1.iter().enumerate() {
                    p1[i] = fld.add(p1[i], v);
                }
                let mut out = Self { p0, p1 };
                out.trim(fld);
                out
            }

            pub fn sub<F: ConeField<Elem = E>>(&self, rhs: &Self, fld: &F) -> Self {
                let l0 = self.p0.len().max(rhs.p0.len());
                let l1 = self.p1.len().max(rhs.p1.len());
                let mut p0 = vec![fld.zero(); l0];
                let mut p1 = vec![fld.zero(); l1];
                for (i, &v) in self.p0.iter().enumerate() {
                    p0[i] = fld.add(p0[i], v);
                }
                for (i, &v) in rhs.p0.iter().enumerate() {
                    p0[i] = fld.sub(p0[i], v);
                }
                for (i, &v) in self.p1.iter().enumerate() {
                    p1[i] = fld.add(p1[i], v);
                }
                for (i, &v) in rhs.p1.iter().enumerate() {
                    p1[i] = fld.sub(p1[i], v);
                }
                let mut out = Self { p0, p1 };
                out.trim(fld);
                out
            }

            pub fn scale<F: ConeField<Elem = E>>(&self, k: E, fld: &F) -> Self {
                if fld.is_zero(k) {
                    return Self::zero();
                }
                let mut out = Self {
                    p0: self.p0.iter().map(|&c| fld.mul(c, k)).collect(),
                    p1: self.p1.iter().map(|&c| fld.mul(c, k)).collect(),
                };
                out.trim(fld);
                out
            }

            fn poly_mul_1d<F: ConeField<Elem = E>>(a: &[E], b: &[E], fld: &F) -> Vec<E> {
                if a.is_empty() || b.is_empty() {
                    return Vec::new();
                }
                let mut out = vec![fld.zero(); a.len() + b.len() - 1];
                for (i, &va) in a.iter().enumerate() {
                    if fld.is_zero(va) {
                        continue;
                    }
                    for (j, &vb) in b.iter().enumerate() {
                        if !fld.is_zero(vb) {
                            out[i + j] = fld.add(out[i + j], fld.mul(va, vb));
                        }
                    }
                }
                out
            }

            pub fn mul<F: ConeField<Elem = E>>(
                &self,
                rhs: &Self,
                w_cubic: &[E; 4],
                fld: &F,
            ) -> Self {
                let a0b0 = Self::poly_mul_1d(&self.p0, &rhs.p0, fld);
                let a1b1 = Self::poly_mul_1d(&self.p1, &rhs.p1, fld);
                let w_a1b1 = Self::poly_mul_1d(w_cubic, &a1b1, fld);
                let a0b1 = Self::poly_mul_1d(&self.p0, &rhs.p1, fld);
                let a1b0 = Self::poly_mul_1d(&self.p1, &rhs.p0, fld);

                let l0 = a0b0.len().max(w_a1b1.len());
                let mut p0 = vec![fld.zero(); l0];
                for (i, &v) in a0b0.iter().enumerate() {
                    p0[i] = fld.add(p0[i], v);
                }
                for (i, &v) in w_a1b1.iter().enumerate() {
                    p0[i] = fld.add(p0[i], v);
                }

                let l1 = a0b1.len().max(a1b0.len());
                let mut p1 = vec![fld.zero(); l1];
                for (i, &v) in a0b1.iter().enumerate() {
                    p1[i] = fld.add(p1[i], v);
                }
                for (i, &v) in a1b0.iter().enumerate() {
                    p1[i] = fld.add(p1[i], v);
                }

                let mut out = Self { p0, p1 };
                out.trim(fld);
                out
            }

            #[inline]
            pub fn eval_with_zpows_counted<F: ConeField<Elem = E>>(
                &self,
                z_pows: &[E],
                yr: E,
                fld: &F,
                ops: &mut FieldOpCounts,
            ) -> E {
                let mut v0 = fld.zero();
                let mut has_v0 = false;
                for (i, &c) in self.p0.iter().enumerate() {
                    if !fld.is_zero(c) {
                        let term = if i == 0 {
                            c
                        } else if fld.is_one(c) {
                            z_pows[i]
                        } else {
                            ops.muls += 1;
                            fld.mul(c, z_pows[i])
                        };
                        if has_v0 {
                            ops.adds += 1;
                            v0 = fld.add(v0, term);
                        } else {
                            v0 = term;
                            has_v0 = true;
                        }
                    }
                }
                if self.p1.is_empty() {
                    return v0;
                }
                let mut v1 = fld.zero();
                let mut has_v1 = false;
                for (i, &c) in self.p1.iter().enumerate() {
                    if !fld.is_zero(c) {
                        let term = if i == 0 {
                            c
                        } else if fld.is_one(c) {
                            z_pows[i]
                        } else {
                            ops.muls += 1;
                            fld.mul(c, z_pows[i])
                        };
                        if has_v1 {
                            ops.adds += 1;
                            v1 = fld.add(v1, term);
                        } else {
                            v1 = term;
                            has_v1 = true;
                        }
                    }
                }
                if !fld.is_zero(v1) {
                    let y_term = if fld.is_one(v1) {
                        yr
                    } else {
                        ops.muls += 1;
                        fld.mul(yr, v1)
                    };
                    if has_v0 {
                        ops.adds += 1;
                        v0 = fld.add(v0, y_term);
                    } else {
                        v0 = y_term;
                    }
                }
                v0
            }

            pub fn map_coeffs<E2: Copy + PartialEq, G: Fn(E) -> E2>(&self, f: G) -> ParamPoly<E2> {
                ParamPoly {
                    p0: self.p0.iter().map(|&c| f(c)).collect(),
                    p1: self.p1.iter().map(|&c| f(c)).collect(),
                }
            }
        }

        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct ParamMPoly<E: Copy + PartialEq> {
            pub n: usize,
            pub terms: BTreeMap<Vec<u16>, ParamPoly<E>>,
        }

        impl<E: Copy + PartialEq + std::fmt::Debug + Default + Send + Sync + 'static> ParamMPoly<E> {
            pub fn zero(n: usize) -> Self {
                Self {
                    n,
                    terms: BTreeMap::new(),
                }
            }

            pub fn is_zero(&self) -> bool {
                self.terms.is_empty()
            }

            pub fn map_coeffs<E2: Copy + PartialEq, G: Fn(E) -> E2 + Copy>(
                &self,
                f: G,
            ) -> ParamMPoly<E2> {
                ParamMPoly {
                    n: self.n,
                    terms: self
                        .terms
                        .iter()
                        .map(|(k, pp)| (k.clone(), pp.map_coeffs(f)))
                        .collect(),
                }
            }

            pub fn from_param(n: usize, c: ParamPoly<E>) -> Self {
                let mut f = Self::zero(n);
                if !c.is_zero() {
                    f.terms.insert(vec![0u16; n], c);
                }
                f
            }

            pub fn constant<F: ConeField<Elem = E>>(n: usize, c: E, fld: &F) -> Self {
                Self::from_param(n, ParamPoly::constant(c, fld))
            }

            pub fn var<F: ConeField<Elem = E>>(n: usize, idx: usize, fld: &F) -> Self {
                let mut f = Self::zero(n);
                let mut e = vec![0u16; n];
                e[idx] = 1;
                f.terms.insert(e, ParamPoly::constant(fld.one(), fld));
                f
            }

            pub fn add<F: ConeField<Elem = E>>(&self, rhs: &Self, fld: &F) -> Self {
                assert_eq!(self.n, rhs.n);
                let mut f = self.clone();
                for (e, c) in &rhs.terms {
                    let nv = match f.terms.get(e) {
                        Some(cur) => cur.add(c, fld),
                        None => c.clone(),
                    };
                    if nv.is_zero() {
                        f.terms.remove(e);
                    } else {
                        f.terms.insert(e.clone(), nv);
                    }
                }
                f
            }

            pub fn sub<F: ConeField<Elem = E>>(&self, rhs: &Self, fld: &F) -> Self {
                assert_eq!(self.n, rhs.n);
                let mut f = self.clone();
                for (e, c) in &rhs.terms {
                    let nv = match f.terms.get(e) {
                        Some(cur) => cur.sub(c, fld),
                        None => ParamPoly::zero().sub(c, fld),
                    };
                    if nv.is_zero() {
                        f.terms.remove(e);
                    } else {
                        f.terms.insert(e.clone(), nv);
                    }
                }
                f
            }

            pub fn scale_const<F: ConeField<Elem = E>>(&self, k: E, fld: &F) -> Self {
                if fld.is_zero(k) {
                    return Self::zero(self.n);
                }
                let mut f = Self::zero(self.n);
                for (e, pp) in &self.terms {
                    let s = pp.scale(k, fld);
                    if !s.is_zero() {
                        f.terms.insert(e.clone(), s);
                    }
                }
                f
            }

            pub fn scale_param<F: ConeField<Elem = E>>(
                &self,
                pp_k: &ParamPoly<E>,
                w_cubic: &[E; 4],
                fld: &F,
            ) -> Self {
                if pp_k.is_zero() {
                    return Self::zero(self.n);
                }
                let mut f = Self::zero(self.n);
                for (e, pp) in &self.terms {
                    let s = pp.mul(pp_k, w_cubic, fld);
                    if !s.is_zero() {
                        f.terms.insert(e.clone(), s);
                    }
                }
                f
            }

            pub fn mul<F: ConeField<Elem = E>>(
                &self,
                rhs: &Self,
                w_cubic: &[E; 4],
                fld: &F,
            ) -> Self {
                assert_eq!(self.n, rhs.n);
                if self.is_zero() || rhs.is_zero() {
                    return Self::zero(self.n);
                }
                let mut out = Self::zero(self.n);
                for (e1, p1) in &self.terms {
                    for (e2, p2) in &rhs.terms {
                        let prod = p1.mul(p2, w_cubic, fld);
                        if prod.is_zero() {
                            continue;
                        }
                        let e: Vec<u16> = e1.iter().zip(e2).map(|(&a, &b)| a + b).collect();
                        let nv = match out.terms.get(&e) {
                            Some(cur) => cur.add(&prod, fld),
                            None => prod,
                        };
                        if nv.is_zero() {
                            out.terms.remove(&e);
                        } else {
                            out.terms.insert(e, nv);
                        }
                    }
                }
                out
            }

            pub fn remap(&self, new_n: usize, map: &[usize]) -> Self {
                let mut out = Self::zero(new_n);
                for (e, pp) in &self.terms {
                    let mut ne = vec![0u16; new_n];
                    for (old_i, &exp) in e.iter().enumerate() {
                        if exp != 0 {
                            ne[map[old_i]] += exp;
                        }
                    }
                    out.terms.insert(ne, pp.clone());
                }
                out
            }
        }

        // ── Concrete Multivariate Polynomial `MPoly` over `F_p` ──

        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct MPoly {
            pub n_vars: usize,
            pub terms: BTreeMap<Vec<u16>, u64>,
        }

        impl MPoly {
            pub fn zero(n_vars: usize) -> Self {
                Self {
                    n_vars,
                    terms: BTreeMap::new(),
                }
            }

            pub fn is_zero(&self) -> bool {
                self.terms.is_empty()
            }

            pub fn constant(n_vars: usize, c: u64, p: u64) -> Self {
                let mut f = Self::zero(n_vars);
                if !c.is_multiple_of(p) {
                    f.terms.insert(vec![0u16; n_vars], c % p);
                }
                f
            }

            pub fn var(n_vars: usize, idx: usize) -> Self {
                let mut f = Self::zero(n_vars);
                let mut e = vec![0u16; n_vars];
                e[idx] = 1;
                f.terms.insert(e, 1);
                f
            }

            pub fn add(&self, o: &Self, p: u64) -> Self {
                assert_eq!(self.n_vars, o.n_vars);
                let mut f = self.clone();
                for (e, &c) in &o.terms {
                    let slot = f.terms.entry(e.clone()).or_insert(0);
                    *slot = addm(*slot, c, p);
                }
                f.terms.retain(|_, &mut v| v % p != 0);
                f
            }

            pub fn sub(&self, o: &Self, p: u64) -> Self {
                assert_eq!(self.n_vars, o.n_vars);
                let mut f = self.clone();
                for (e, &c) in &o.terms {
                    let slot = f.terms.entry(e.clone()).or_insert(0);
                    *slot = subm(*slot, c, p);
                }
                f.terms.retain(|_, &mut v| v % p != 0);
                f
            }

            pub fn scale(&self, k: u64, p: u64) -> Self {
                let k = k % p;
                if k == 0 {
                    return Self::zero(self.n_vars);
                }
                let mut f = Self::zero(self.n_vars);
                for (e, &c) in &self.terms {
                    let v = mulm(c, k, p);
                    if v != 0 {
                        f.terms.insert(e.clone(), v);
                    }
                }
                f
            }

            pub fn mul(&self, o: &Self, p: u64) -> Self {
                assert_eq!(self.n_vars, o.n_vars);
                if self.is_zero() || o.is_zero() {
                    return Self::zero(self.n_vars);
                }
                let mut f = Self::zero(self.n_vars);
                for (e1, &c1) in &self.terms {
                    for (e2, &c2) in &o.terms {
                        let prod = mulm(c1, c2, p);
                        if prod == 0 {
                            continue;
                        }
                        let e: Vec<u16> = e1.iter().zip(e2).map(|(&a, &b)| a + b).collect();
                        let slot = f.terms.entry(e).or_insert(0);
                        *slot = addm(*slot, prod, p);
                    }
                }
                f.terms.retain(|_, &mut v| v % p != 0);
                f
            }

            pub fn pow_u32(&self, mut exp: u32, p: u64) -> Self {
                let mut acc = Self::constant(self.n_vars, 1, p);
                let mut base = self.clone();
                while exp > 0 {
                    if (exp & 1) == 1 {
                        acc = acc.mul(&base, p);
                    }
                    exp >>= 1;
                    if exp > 0 {
                        base = base.mul(&base, p);
                    }
                }
                acc
            }

            pub fn eval(&self, vals: &[u64], p: u64) -> u64 {
                let mut acc = 0u64;
                for (e, &c) in &self.terms {
                    let mut t = c % p;
                    for (i, &ei) in e.iter().enumerate() {
                        if ei == 1 {
                            t = mulm(t, vals[i], p);
                        } else if ei > 1 {
                            t = mulm(t, powm(vals[i], ei as u64, p), p);
                        }
                    }
                    acc = addm(acc, t, p);
                }
                acc
            }

            pub fn remap(&self, new_n: usize, map: &[usize], p: u64) -> Self {
                let mut out = Self::zero(new_n);
                for (e, &c) in &self.terms {
                    let mut ne = vec![0u16; new_n];
                    for (old_i, &exp) in e.iter().enumerate() {
                        if exp != 0 {
                            ne[map[old_i]] += exp;
                        }
                    }
                    let slot = out.terms.entry(ne).or_insert(0);
                    *slot = addm(*slot, c, p);
                }
                out.terms.retain(|_, &mut v| v % p != 0);
                out
            }
        }
    }

    pub mod fp256 {
        //! Direct Real 256-Bit NIST P-256 (`secp256r1`) Pure-Rust Arithmetic (`[u64; 4]`, `0` `unsafe`),
        //! `Fp256Field: ConeField` (with counted 256-bit Cantor-Zassenhaus root extraction),
        //! Programmatic Non-Special & Non-2/3/Tate-Isogeny Verification (`CurveP256::nist_p256_checked`),
        //! and General-Order-`D` `T_2(F_{p_256})` Multi-Radix Dickson Fibers (`D in {7, 8, 14, 16, 28}`).

        use std::cmp::Ordering;

        use super::fp::{
            distinct_prime_factors, up_divrem, up_gcd, up_make_monic, up_mod_mul, up_sub,
            ConeField, FieldOpCounts, SplitMix64,
        };

        pub const P256_LIMBS: [u64; 4] = [
            0xFFFF_FFFF_FFFF_FFFF,
            0x0000_0000_FFFF_FFFF,
            0x0000_0000_0000_0000,
            0xFFFF_FFFF_0000_0001,
        ];

        pub const B256_LIMBS: [u64; 4] = [
            0x3BCE_3C3E_27D2_604B,
            0x651D_06B0_CC53_B0F6,
            0xB3EB_BD55_7698_86BC,
            0x5AC6_35D8_AA3A_93E7,
        ];

        pub const R256_LIMBS: [u64; 4] = [
            0xF3B9_CAC2_FC63_2551,
            0xBCE6_FAAD_A717_9E84,
            0xFFFF_FFFF_FFFF_FFFF,
            0xFFFF_FFFF_0000_0000,
        ];

        pub const GX256_LIMBS: [u64; 4] = [
            0xF4A1_3945_D898_C296,
            0x7703_7D81_2DEB_33A0,
            0xF8BC_E6E5_63A4_40F2,
            0x6B17_D1F2_E12C_4247,
        ];

        pub const GY256_LIMBS: [u64; 4] = [
            0xCBB6_4068_37BF_51F5,
            0x2BCE_3357_6B31_5ECE,
            0x8EE7_EB4A_7C0F_9E16,
            0x4FE3_42E2_FE1A_7F9B,
        ];

        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub struct U256(pub [u64; 4]);

        impl PartialOrd for U256 {
            #[inline]
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }

        impl Ord for U256 {
            #[inline]
            fn cmp(&self, other: &Self) -> Ordering {
                for i in (0..4).rev() {
                    match self.0[i].cmp(&other.0[i]) {
                        Ordering::Equal => {}
                        ord => return ord,
                    }
                }
                Ordering::Equal
            }
        }

        impl U256 {
            pub const ZERO: U256 = U256([0, 0, 0, 0]);
            pub const ONE: U256 = U256([1, 0, 0, 0]);
            pub const P: U256 = U256(P256_LIMBS);
            pub const R: U256 = U256(R256_LIMBS);

            #[inline]
            pub fn from_u64(v: u64) -> Self {
                Self([v, 0, 0, 0])
            }

            #[inline]
            pub fn is_zero(self) -> bool {
                (self.0[0] | self.0[1] | self.0[2] | self.0[3]) == 0
            }

            #[inline]
            pub fn bit(self, idx: usize) -> bool {
                if idx >= 256 {
                    false
                } else {
                    ((self.0[idx >> 6] >> (idx & 63)) & 1) == 1
                }
            }

            pub fn shr1(self) -> Self {
                Self([
                    (self.0[0] >> 1) | (self.0[1] << 63),
                    (self.0[1] >> 1) | (self.0[2] << 63),
                    (self.0[2] >> 1) | (self.0[3] << 63),
                    self.0[3] >> 1,
                ])
            }

            pub fn add_raw(self, rhs: Self) -> (Self, u64) {
                let mut out = [0u64; 4];
                let mut carry = 0u128;
                for i in 0..4 {
                    let s = (self.0[i] as u128) + (rhs.0[i] as u128) + carry;
                    out[i] = s as u64;
                    carry = s >> 64;
                }
                (Self(out), carry as u64)
            }

            pub fn sub_raw(self, rhs: Self) -> (Self, u64) {
                let mut out = [0u64; 4];
                let mut borrow = 0i128;
                for i in 0..4 {
                    let d = (self.0[i] as i128) - (rhs.0[i] as i128) - borrow;
                    if d < 0 {
                        out[i] = (d + (1i128 << 64)) as u64;
                        borrow = 1;
                    } else {
                        out[i] = d as u64;
                        borrow = 0;
                    }
                }
                (Self(out), borrow as u64)
            }

            pub fn div_rem_u64_with_top(self, carry_top: u64, d: u64) -> (Self, u64) {
                assert!(d > 0);
                let mut rem = carry_top as u128;
                let mut q = [0u64; 4];
                for i in (0..4).rev() {
                    let cur = (rem << 64) | (self.0[i] as u128);
                    q[i] = (cur / (d as u128)) as u64;
                    rem = cur % (d as u128);
                }
                (Self(q), rem as u64)
            }

            pub fn to_hex(self) -> String {
                format!(
                    "0x{:016x}{:016x}{:016x}{:016x}",
                    self.0[3], self.0[2], self.0[1], self.0[0]
                )
            }
        }

        fn mulmod_u256_generic(a: U256, b: U256, m: U256) -> U256 {
            let mut acc = U256::ZERO;
            let mut cur = a;
            for i in 0..256 {
                if b.bit(i) {
                    let (s, c) = acc.add_raw(cur);
                    acc = if c != 0 || s >= m { s.sub_raw(m).0 } else { s };
                }
                let (d, c2) = cur.add_raw(cur);
                cur = if c2 != 0 || d >= m { d.sub_raw(m).0 } else { d };
            }
            acc
        }

        fn powmod_u256_generic(mut base: U256, mut exp: U256, m: U256) -> U256 {
            let mut res = U256::ONE;
            while !exp.is_zero() {
                if (exp.0[0] & 1) == 1 {
                    res = mulmod_u256_generic(res, base, m);
                }
                exp = exp.shr1();
                if !exp.is_zero() {
                    base = mulmod_u256_generic(base, base, m);
                }
            }
            res
        }

        pub fn is_probable_prime_u256(n: U256) -> bool {
            if (n.0[0] & 1) == 0 {
                return n == U256::from_u64(2);
            }
            let n_minus_1 = n.sub_raw(U256::ONE).0;
            let mut d = n_minus_1;
            let mut s = 0usize;
            while (d.0[0] & 1) == 0 {
                d = d.shr1();
                s += 1;
            }
            for &b in &[2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
                let a = U256::from_u64(b);
                let mut x = powmod_u256_generic(a, d, n);
                if x == U256::ONE || x == n_minus_1 {
                    continue;
                }
                let mut composite = true;
                for _ in 1..s {
                    x = mulmod_u256_generic(x, x, n);
                    if x == n_minus_1 {
                        composite = false;
                        break;
                    }
                }
                if composite {
                    return false;
                }
            }
            true
        }

        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct Fp256(pub U256);

        #[allow(clippy::should_implement_trait)]
        impl Fp256 {
            pub const ZERO: Fp256 = Fp256(U256::ZERO);
            pub const ONE: Fp256 = Fp256(U256::ONE);

            #[inline]
            pub fn from_u64(v: u64) -> Self {
                Self(U256::from_u64(v))
            }

            #[inline]
            pub fn is_zero(self) -> bool {
                self.0.is_zero()
            }

            #[inline]
            pub fn add(self, rhs: Self) -> Self {
                let (s, c) = self.0.add_raw(rhs.0);
                if c != 0 || s >= U256::P {
                    Self(s.sub_raw(U256::P).0)
                } else {
                    Self(s)
                }
            }

            #[inline]
            pub fn sub(self, rhs: Self) -> Self {
                if self.0 >= rhs.0 {
                    Self(self.0.sub_raw(rhs.0).0)
                } else {
                    let (d, _) = self.0.add_raw(U256::P);
                    Self(d.sub_raw(rhs.0).0)
                }
            }

            #[inline]
            pub fn neg(self) -> Self {
                if self.is_zero() {
                    Self::ZERO
                } else {
                    Self(U256::P.sub_raw(self.0).0)
                }
            }

            #[inline]
            pub fn mul(self, rhs: Self) -> Self {
                let mut prod = [0u64; 8];
                for i in 0..4 {
                    let mut carry = 0u128;
                    let xi = self.0 .0[i] as u128;
                    for j in 0..4 {
                        let t = (prod[i + j] as u128) + xi * (rhs.0 .0[j] as u128) + carry;
                        prod[i + j] = t as u64;
                        carry = t >> 64;
                    }
                    prod[i + 4] = carry as u64;
                }
                reduce_512_p256(&prod)
            }

            #[inline]
            pub fn sqr(self) -> Self {
                self.mul(self)
            }

            pub fn pow_u256(mut self, exp: U256) -> Self {
                let mut r = Self::ONE;
                for b in 0..256 {
                    if exp.bit(b) {
                        r = r.mul(self);
                    }
                    if b < 255 {
                        self = self.sqr();
                    }
                }
                r
            }

            pub fn pow_u64(mut self, mut e: u64) -> Self {
                let mut r = Self::ONE;
                while e > 0 {
                    if (e & 1) == 1 {
                        r = r.mul(self);
                    }
                    self = self.sqr();
                    e >>= 1;
                }
                r
            }

            pub fn inv(self) -> Self {
                assert!(!self.is_zero(), "Fp256::inv(0)");
                let p_minus_2 = U256::P.sub_raw(U256::from_u64(2)).0;
                self.pow_u256(p_minus_2)
            }

            pub fn sqrt(self) -> Option<Self> {
                if self.is_zero() {
                    return Some(Self::ZERO);
                }
                let exp = U256([
                    0x0000_0000_0000_0000,
                    0x0000_0000_4000_0000,
                    0x4000_0000_0000_0000,
                    0x3FFF_FFFF_C000_0000,
                ]);
                let r = self.pow_u256(exp);
                if r.sqr() == self {
                    let rn = r.neg();
                    Some(if r.0 <= rn.0 { r } else { rn })
                } else {
                    None
                }
            }
        }

        pub fn reduce_512_p256(prod: &[u64; 8]) -> Fp256 {
            let mut c = [0i128; 16];
            for i in 0..8 {
                c[2 * i] = (prod[i] as u32) as i128;
                c[2 * i + 1] = (prod[i] >> 32) as i128;
            }
            let mut w = [0i128; 8];
            w[0] = c[0] + c[8] + c[9] - c[11] - c[12] - c[13] - c[14];
            w[1] = c[1] + c[9] + c[10] - c[12] - c[13] - c[14] - c[15];
            w[2] = c[2] + c[10] + c[11] - c[13] - c[14] - c[15];
            w[3] = c[3] + 2 * c[11] + 2 * c[12] + c[13] - c[15] - c[8] - c[9];
            w[4] = c[4] + 2 * c[12] + 2 * c[13] + c[14] - c[9] - c[10];
            w[5] = c[5] + 2 * c[13] + 2 * c[14] + c[15] - c[10] - c[11];
            w[6] = c[6] + 3 * c[14] + 2 * c[15] + c[13] - c[8] - c[9];
            w[7] = c[7] + 3 * c[15] + c[8] - c[10] - c[11] - c[12] - c[13];

            let mut carry: i128 = 0;
            for slot in &mut w {
                let v = *slot + carry;
                *slot = v & 0xFFFF_FFFF;
                carry = v >> 32;
            }
            while carry != 0 {
                w[0] += carry;
                w[3] -= carry;
                w[6] -= carry;
                w[7] += carry;
                carry = 0;
                for slot in &mut w {
                    let v = *slot + carry;
                    *slot = v & 0xFFFF_FFFF;
                    carry = v >> 32;
                }
            }
            let mut u = U256([
                (w[0] as u64) | ((w[1] as u64) << 32),
                (w[2] as u64) | ((w[3] as u64) << 32),
                (w[4] as u64) | ((w[5] as u64) << 32),
                (w[6] as u64) | ((w[7] as u64) << 32),
            ]);
            while u >= U256::P {
                u = u.sub_raw(U256::P).0;
            }
            Fp256(u)
        }

        #[derive(Clone, Copy, Debug)]
        pub struct Fp256Field;

        fn up_powmod_u256(
            mut base: Vec<Fp256>,
            exp: U256,
            modulus: &[Fp256],
            ops: &mut FieldOpCounts,
        ) -> Vec<Fp256> {
            let fld = Fp256Field;
            base = up_divrem(&base, modulus, &fld, ops).1;
            let mut acc = vec![Fp256::ONE];
            for b in 0..256 {
                if exp.bit(b) {
                    acc = up_mod_mul(&acc, &base, modulus, &fld, ops);
                }
                if b < 255 {
                    base = up_mod_mul(&base, &base, modulus, &fld, ops);
                }
            }
            acc
        }

        pub fn poly_roots_fp256_counted(
            poly: &[Fp256],
            seed: u64,
            ops: &mut FieldOpCounts,
        ) -> Vec<Fp256> {
            let fld = Fp256Field;
            let mut f = poly.to_vec();
            up_make_monic(&mut f, &fld, ops);
            if f.len() <= 1 {
                return Vec::new();
            }
            let mut roots = Vec::new();
            if f[0].is_zero() {
                roots.push(Fp256::ZERO);
                while !f.is_empty() && f[0].is_zero() {
                    f.remove(0);
                }
            }
            if f.len() <= 1 {
                return roots;
            }
            if f.len() == 2 {
                roots.push(f[0].neg());
                roots.sort();
                roots.dedup();
                return roots;
            }
            let x_poly = vec![Fp256::ZERO, Fp256::ONE];
            let xp = up_powmod_u256(x_poly.clone(), U256::P, &f, ops);
            let diff = up_sub(&xp, &x_poly, &fld, ops);
            let g = up_gcd(&f, &diff, &fld, ops);
            let half_p = U256::P.sub_raw(U256::ONE).0.shr1();
            let mut rng = SplitMix64::new(seed ^ 0x5032_3536_CAFE_F00D);

            fn split_rec(
                h: Vec<Fp256>,
                half_p: U256,
                rng: &mut SplitMix64,
                ops: &mut FieldOpCounts,
                out: &mut Vec<Fp256>,
            ) {
                let fld = Fp256Field;
                if h.len() <= 1 {
                    return;
                }
                if h.len() == 2 {
                    out.push(h[0].neg());
                    return;
                }
                loop {
                    let shift = Fp256(U256([
                        rng.next_u64(),
                        rng.next_u64(),
                        rng.next_u64(),
                        rng.next_u64() >> 2,
                    ]));
                    let lin = vec![shift, Fp256::ONE];
                    let pw = up_powmod_u256(lin, half_p, &h, ops);
                    let pw_m1 = up_sub(&pw, &[Fp256::ONE], &fld, ops);
                    let d = up_gcd(&h, &pw_m1, &fld, ops);
                    if d.len() > 1 && d.len() < h.len() {
                        let (q, _) = up_divrem(&h, &d, &fld, ops);
                        split_rec(d, half_p, rng, ops, out);
                        split_rec(q, half_p, rng, ops, out);
                        return;
                    }
                }
            }
            split_rec(g, half_p, &mut rng, ops, &mut roots);
            roots.sort();
            roots.dedup();
            roots
        }

        impl ConeField for Fp256Field {
            type Elem = Fp256;

            #[inline(always)]
            fn zero(&self) -> Fp256 {
                Fp256::ZERO
            }
            #[inline(always)]
            fn one(&self) -> Fp256 {
                Fp256::ONE
            }
            #[inline(always)]
            fn from_u64(&self, v: u64) -> Fp256 {
                Fp256::from_u64(v)
            }
            #[inline(always)]
            fn is_zero(&self, a: Fp256) -> bool {
                a.is_zero()
            }
            #[inline(always)]
            fn is_one(&self, a: Fp256) -> bool {
                a == Fp256::ONE
            }
            #[inline(always)]
            fn add(&self, a: Fp256, b: Fp256) -> Fp256 {
                a.add(b)
            }
            #[inline(always)]
            fn sub(&self, a: Fp256, b: Fp256) -> Fp256 {
                a.sub(b)
            }
            #[inline(always)]
            fn neg(&self, a: Fp256) -> Fp256 {
                a.neg()
            }
            #[inline(always)]
            fn mul(&self, a: Fp256, b: Fp256) -> Fp256 {
                a.mul(b)
            }
            #[inline(always)]
            fn inv(&self, a: Fp256) -> Fp256 {
                a.inv()
            }
            #[inline(always)]
            fn inv_mul_equiv(&self) -> usize {
                383
            }
            fn poly_roots_counted(
                &self,
                poly: &[Fp256],
                seed: u64,
                ops: &mut FieldOpCounts,
            ) -> Vec<Fp256> {
                poly_roots_fp256_counted(poly, seed, ops)
            }
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct Fp256_2 {
            pub u: Fp256,
            pub v: Fp256,
        }

        #[allow(clippy::should_implement_trait)]
        impl Fp256_2 {
            pub const ONE: Fp256_2 = Fp256_2 {
                u: Fp256::ONE,
                v: Fp256::ZERO,
            };
            pub fn mul(self, rhs: Self) -> Self {
                Self {
                    u: self.u.mul(rhs.u).sub(self.v.mul(rhs.v)),
                    v: self.u.mul(rhs.v).add(self.v.mul(rhs.u)),
                }
            }
            pub fn sqr(self) -> Self {
                self.mul(self)
            }
            pub fn norm(self) -> Fp256 {
                self.u.sqr().add(self.v.sqr())
            }
            pub fn trace_t2(self) -> Fp256 {
                self.u.add(self.u)
            }
            pub fn pow_u256(mut self, exp: U256) -> Self {
                let mut r = Self::ONE;
                for b in 0..256 {
                    if exp.bit(b) {
                        r = r.mul(self);
                    }
                    if b < 255 {
                        self = self.sqr();
                    }
                }
                r
            }
            pub fn pow_u64(mut self, mut e: u64) -> Self {
                let mut r = Self::ONE;
                while e > 0 {
                    if (e & 1) == 1 {
                        r = r.mul(self);
                    }
                    self = self.sqr();
                    e >>= 1;
                }
                r
            }
        }

        pub fn hilbert90_t2_p256(g: u64) -> Fp256_2 {
            let gf = Fp256::from_u64(g);
            let g2 = gf.sqr();
            let inv_d = Fp256::ONE.add(g2).inv();
            let z = Fp256_2 {
                u: Fp256::ONE.sub(g2).mul(inv_d),
                v: gf.add(gf).mul(inv_d),
            };
            assert_eq!(z.norm(), Fp256::ONE);
            z
        }

        pub fn t2_primitive_d_root_p256(d: u64) -> Fp256_2 {
            assert!(d >= 2);
            let (p_plus_1, carry_top) = U256::P.add_raw(U256::ONE);
            let (quot, rem) = p_plus_1.div_rem_u64_with_top(carry_top, d);
            assert_eq!(rem, 0, "d={d} does not divide p_256 + 1");
            let primes = distinct_prime_factors(d);
            for g in 1..512u64 {
                let tau = hilbert90_t2_p256(g);
                let z = tau.pow_u256(quot);
                assert_eq!(z.pow_u64(d), Fp256_2::ONE);
                if primes.iter().all(|&q| z.pow_u64(d / q) != Fp256_2::ONE) {
                    return z;
                }
            }
            panic!("failed to construct primitive order-{d} root in T_2(F_{{p_256}})");
        }

        pub fn eval_dickson_d_p256(z: Fp256, d: usize) -> Fp256 {
            if d == 0 {
                return Fp256::from_u64(2);
            }
            if d == 1 {
                return z;
            }
            let mut d0 = Fp256::from_u64(2);
            let mut d1 = z;
            for _ in 2..=d {
                let d2 = z.mul(d1).sub(d0);
                d0 = d1;
                d1 = d2;
            }
            d1
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
        pub struct AffinePt256 {
            pub infinity: bool,
            pub x: Fp256,
            pub y: Fp256,
        }

        impl AffinePt256 {
            pub const INFINITY: AffinePt256 = AffinePt256 {
                infinity: true,
                x: Fp256::ZERO,
                y: Fp256::ZERO,
            };
            pub fn new(x: Fp256, y: Fp256) -> Self {
                Self {
                    infinity: false,
                    x,
                    y,
                }
            }
        }

        pub struct CurveP256 {
            pub a: Fp256,
            pub b: Fp256,
            pub j_invariant: Fp256,
            pub gen_g: AffinePt256,
        }

        impl CurveP256 {
            pub fn nist_p256_checked() -> Self {
                assert!(is_probable_prime_u256(U256::P), "p_256 failed Miller-Rabin");
                assert!(is_probable_prime_u256(U256::R), "n_256 failed Miller-Rabin");
                assert_eq!(P256_LIMBS[0] & 3, 3, "v_2(p_256 - 1) == 1");
                assert_eq!(P256_LIMBS[0], u64::MAX);
                assert_eq!(P256_LIMBS[1] as u32, u32::MAX, "v_2(p_256 + 1) >= 96");

                let (p_plus_1, c_top_1) = U256::P.add_raw(U256::ONE);
                assert_eq!(
                    p_plus_1.div_rem_u64_with_top(c_top_1, 7).1,
                    0,
                    "7 | (p_256 + 1)"
                );
                assert_eq!(
                    p_plus_1.div_rem_u64_with_top(c_top_1, 14).1,
                    0,
                    "14 | (p_256 + 1)"
                );
                let (p_minus_1, _) = U256::P.sub_raw(U256::ONE);
                assert_eq!(p_minus_1.div_rem_u64_with_top(0, 3).1, 0, "3 | (p_256 - 1)");

                let a = Fp256::from_u64(3).neg();
                let b = Fp256(U256(B256_LIMBS));
                let four_a3 = Fp256::from_u64(4).mul(a.sqr().mul(a));
                let twentyseven_b2 = Fp256::from_u64(27).mul(b.sqr());
                let denom = four_a3.add(twentyseven_b2);
                let disc = Fp256::from_u64(16).mul(denom).neg();
                assert!(!disc.is_zero() && !denom.is_zero(), "NIST P-256 Delta == 0");

                let j = Fp256::from_u64(1728).mul(four_a3).mul(denom.inv());
                assert!(
                    j != Fp256::ZERO && j != Fp256::from_u64(1728),
                    "NIST P-256 j in {{0, 1728}}"
                );
                assert!(j != Fp256::from_u64(54_000), "Phi_2(j, 0) == 0");
                assert!(j != Fp256::from_u64(287_496), "Phi_2(j, 1728) == 0");
                assert!(
                    j.add(Fp256::from_u64(12_288_000)) != Fp256::ZERO,
                    "Phi_3(j, 0) == 0"
                );
                let phi3_1728 = j
                    .sqr()
                    .sub(Fp256::from_u64(153_542_016).mul(j))
                    .sub(Fp256::from_u64(1_790_957_481_984));
                assert!(!phi3_1728.is_zero(), "Phi_3(j, 1728) == 0");

                assert!(U256::P != U256::R, "NIST P-256 anomalous");
                assert!(p_plus_1 != U256::R, "NIST P-256 supersingular t == 0");
                let t_abs_u256 = if p_plus_1 >= U256::R {
                    p_plus_1.sub_raw(U256::R).0
                } else {
                    U256::R.sub_raw(p_plus_1).0
                };
                assert!(!t_abs_u256.is_zero());
                assert_eq!(t_abs_u256.0[2] | t_abs_u256.0[3], 0);
                let t_abs: u128 = (t_abs_u256.0[0] as u128) | ((t_abs_u256.0[1] as u128) << 64);
                assert_eq!(t_abs & 1, 1);

                let mut can_be_3_sq = true;
                for &q in &[5u64, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43] {
                    let mut p_mod = 0u64;
                    for i in (0..4).rev() {
                        p_mod = (((p_mod as u128) << 64 | (P256_LIMBS[i] as u128)) % (q as u128))
                            as u64;
                    }
                    let t_mod = (t_abs % (q as u128)) as u64;
                    let d_mod = ((4 * p_mod) + q * q - (t_mod * t_mod) % q) % q;
                    let has_root = (0..q).any(|f| (3 * f * f) % q == d_mod);
                    if !has_root {
                        can_be_3_sq = false;
                        break;
                    }
                }
                assert!(!can_be_3_sq, "NIST P-256 D_pos == 3*f^2 check failed");

                let p_mod_r = U256::P.sub_raw(U256::R).0;
                let mut pk = U256::ONE;
                for k in 1..=64 {
                    pk = mulmod_u256_generic(pk, p_mod_r, U256::R);
                    assert!(pk != U256::ONE, "NIST P-256 low embedding degree k={k}");
                }

                let g = AffinePt256::new(Fp256(U256(GX256_LIMBS)), Fp256(U256(GY256_LIMBS)));
                let c = Self {
                    a,
                    b,
                    j_invariant: j,
                    gen_g: g,
                };
                assert!(c.is_on_curve(g), "G_256 off curve");
                assert!(c.mul(g, U256::R).infinity, "[n_256]G_256 != O");
                c
            }

            pub fn rhs(&self, x: Fp256) -> Fp256 {
                x.sqr().mul(x).add(self.a.mul(x)).add(self.b)
            }

            pub fn is_on_curve(&self, pt: AffinePt256) -> bool {
                pt.infinity || pt.y.sqr() == self.rhs(pt.x)
            }

            pub fn lift_x(&self, x: Fp256) -> Option<AffinePt256> {
                let y = self.rhs(x).sqrt()?;
                Some(AffinePt256::new(x, y))
            }

            pub fn neg(&self, pt: AffinePt256) -> AffinePt256 {
                if pt.infinity {
                    pt
                } else {
                    AffinePt256::new(pt.x, pt.y.neg())
                }
            }

            pub fn double(&self, pt: AffinePt256) -> AffinePt256 {
                if pt.infinity || pt.y.is_zero() {
                    return AffinePt256::INFINITY;
                }
                let num = Fp256::from_u64(3).mul(pt.x.sqr()).add(self.a);
                let den = pt.y.add(pt.y).inv();
                let lam = num.mul(den);
                let x3 = lam.sqr().sub(pt.x.add(pt.x));
                let y3 = lam.mul(pt.x.sub(x3)).sub(pt.y);
                AffinePt256::new(x3, y3)
            }

            pub fn add(&self, p1: AffinePt256, p2: AffinePt256) -> AffinePt256 {
                if p1.infinity {
                    return p2;
                }
                if p2.infinity {
                    return p1;
                }
                if p1.x == p2.x {
                    if p1.y == p2.y {
                        return self.double(p1);
                    } else {
                        return AffinePt256::INFINITY;
                    }
                }
                let lam = p2.y.sub(p1.y).mul(p2.x.sub(p1.x).inv());
                let x3 = lam.sqr().sub(p1.x).sub(p2.x);
                let y3 = lam.mul(p1.x.sub(x3)).sub(p1.y);
                AffinePt256::new(x3, y3)
            }

            pub fn mul(&self, mut base: AffinePt256, exp: U256) -> AffinePt256 {
                let mut acc = AffinePt256::INFINITY;
                for b in 0..256 {
                    if exp.bit(b) {
                        acc = self.add(acc, base);
                    }
                    if b < 255 {
                        base = self.double(base);
                    }
                }
                acc
            }

            pub fn mul_u64(&self, mut base: AffinePt256, mut k: u64) -> AffinePt256 {
                let mut acc = AffinePt256::INFINITY;
                while k > 0 {
                    if (k & 1) == 1 {
                        acc = self.add(acc, base);
                    }
                    base = self.double(base);
                    k >>= 1;
                }
                acc
            }
        }

        #[derive(Clone, Debug)]
        pub struct MultiRadixTowerP256 {
            pub radices: Vec<usize>,
            pub alpha: Fp256,
            pub beta: Fp256,
            pub c_top: Fp256,
            pub v_abscissae: Vec<Fp256>,
            pub lifts: Vec<AffinePt256>,
        }

        impl MultiRadixTowerP256 {
            pub fn total_v(&self) -> usize {
                self.radices.iter().copied().product()
            }

            /// Find an unramified `T_2(F_{p_256})` coset of size `D = prod radices` (`D | p_256 + 1`, e.g., `7, 8, 14, 16`)
            /// with at least `min_lifts` rational curve lifts on NIST P-256 (`secp256r1`).
            pub fn find_good_dickson_t2(
                curve: &CurveP256,
                radices: Vec<usize>,
                min_lifts: usize,
            ) -> Self {
                let total_d: usize = radices.iter().copied().product();
                let omega = t2_primitive_d_root_p256(total_d as u64);
                let neg_one = Fp256::ONE.neg();
                let mut best: Option<Self> = None;

                for g_seed in 2..220u64 {
                    let gamma0 = hilbert90_t2_p256(g_seed);
                    let top = gamma0.pow_u64(total_d as u64);
                    if top.u == Fp256::ONE || top.u == neg_one || top.v.is_zero() {
                        continue;
                    }
                    let c_top = top.trace_t2();
                    let mut z_roots = Vec::with_capacity(total_d);
                    let mut cur = gamma0;
                    for _ in 0..total_d {
                        let z0 = cur.trace_t2();
                        assert_eq!(eval_dickson_d_p256(z0, total_d), c_top);
                        z_roots.push(z0);
                        cur = cur.mul(omega);
                    }
                    z_roots.sort();
                    z_roots.dedup();
                    if z_roots.len() != total_d {
                        continue;
                    }

                    for alpha_u in [1u64, 3, 5, 7] {
                        let alpha = Fp256::from_u64(alpha_u);
                        for beta_u in 1..96u64 {
                            let beta = Fp256::from_u64(beta_u);
                            let mut v_abs = Vec::with_capacity(total_d);
                            let mut lifts = Vec::new();
                            for &z0 in &z_roots {
                                let x = alpha.mul(z0).add(beta);
                                v_abs.push(x);
                                if let Some(pt) = curve.lift_x(x) {
                                    if !pt.y.is_zero() {
                                        lifts.push(pt);
                                    }
                                }
                            }
                            v_abs.sort();
                            lifts.sort();
                            if lifts.len() >= min_lifts {
                                return Self {
                                    radices,
                                    alpha,
                                    beta,
                                    c_top,
                                    v_abscissae: v_abs,
                                    lifts,
                                };
                            }
                            if best.as_ref().is_none_or(|b| lifts.len() > b.lifts.len()) {
                                best = Some(Self {
                                    radices: radices.clone(),
                                    alpha,
                                    beta,
                                    c_top,
                                    v_abscissae: v_abs,
                                    lifts,
                                });
                            }
                        }
                    }
                }
                best.expect("failed to construct P-256 DicksonT2 tower")
            }

            pub fn sample_planted_distinct_tuple(
                &self,
                curve: &CurveP256,
                m: usize,
                seed: u64,
            ) -> (AffinePt256, Vec<AffinePt256>) {
                assert!(
                    self.lifts.len() >= m,
                    "need lifts.len()={} >= m={m}",
                    self.lifts.len()
                );
                let mut rng = SplitMix64::new(seed ^ ((m as u64) << 32) ^ (self.total_v() as u64));
                for _ in 0..4096 {
                    let mut idxs: Vec<usize> = (0..self.lifts.len()).collect();
                    for i in (1..idxs.len()).rev() {
                        let j = rng.range(0, (i + 1) as u64) as usize;
                        idxs.swap(i, j);
                    }
                    let mut pts = Vec::with_capacity(m);
                    let mut acc = AffinePt256::INFINITY;
                    let mut ok = true;
                    for &id in &idxs[..m] {
                        let mut pt = self.lifts[id];
                        if (rng.next_u64() & 1) == 1 {
                            pt = curve.neg(pt);
                        }
                        if !acc.infinity && acc.x == pt.x {
                            ok = false;
                            break;
                        }
                        acc = curve.add(acc, pt);
                        if acc.infinity {
                            ok = false;
                            break;
                        }
                        pts.push(pt);
                    }
                    if !ok || acc.infinity || acc.y.is_zero() {
                        continue;
                    }
                    if pts.iter().any(|p| p.x == acc.x) {
                        continue;
                    }
                    pts.sort();
                    return (acc, pts);
                }
                panic!("failed to sample planted P-256 m={m} tuple");
            }
        }
    }

    pub mod json_sha {
        //! Zero-Dependency (`std` only, `0` `unsafe`) RFC 8259 JSONL Serializer,
        //! FIPS 180-4 Pure-Rust SHA-256 Digest, and Safe macOS Process RSS Monitor.

        use std::fmt::Write as FmtWrite;
        use std::process::Command;
        use std::sync::atomic::{AtomicU64, Ordering};
        use std::time::{Duration, Instant};

        #[derive(Clone, Debug)]
        pub enum JsonVal {
            Null,
            Bool(bool),
            U64(u64),
            I64(i64),
            Usize(usize),
            F64(f64),
            Str(String),
            Arr(Vec<JsonVal>),
            Obj(Vec<(String, JsonVal)>),
        }

        impl JsonVal {
            pub fn write_to(&self, out: &mut String) {
                match self {
                    JsonVal::Null => out.push_str("null"),
                    JsonVal::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
                    JsonVal::U64(v) => {
                        let _ = write!(out, "{v}");
                    }
                    JsonVal::I64(v) => {
                        let _ = write!(out, "{v}");
                    }
                    JsonVal::Usize(v) => {
                        let _ = write!(out, "{v}");
                    }
                    JsonVal::F64(v) => {
                        if v.is_finite() {
                            let rounded = (*v * 10_000.0).round() / 10_000.0;
                            if (rounded - rounded.round()).abs() < 1e-12 {
                                let _ = write!(out, "{:.1}", rounded);
                            } else {
                                let _ = write!(out, "{rounded}");
                            }
                        } else {
                            out.push_str("null");
                        }
                    }
                    JsonVal::Str(s) => write_escaped_json_str(out, s),
                    JsonVal::Arr(items) => {
                        out.push('[');
                        for (i, it) in items.iter().enumerate() {
                            if i > 0 {
                                out.push(',');
                            }
                            it.write_to(out);
                        }
                        out.push(']');
                    }
                    JsonVal::Obj(fields) => {
                        out.push('{');
                        for (i, (k, v)) in fields.iter().enumerate() {
                            if i > 0 {
                                out.push(',');
                            }
                            write_escaped_json_str(out, k);
                            out.push(':');
                            v.write_to(out);
                        }
                        out.push('}');
                    }
                }
            }

            pub fn to_json_line(&self) -> String {
                let mut s = String::with_capacity(512);
                self.write_to(&mut s);
                s
            }
        }

        pub fn write_escaped_json_str(out: &mut String, s: &str) {
            out.push('"');
            for ch in s.chars() {
                match ch {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    c if (c as u32) < 0x20 => {
                        let _ = write!(out, "\\u{:04x}", c as u32);
                    }
                    c => out.push(c),
                }
            }
            out.push('"');
        }

        #[derive(Clone, Debug, Default)]
        pub struct JsonObj {
            pub fields: Vec<(String, JsonVal)>,
        }

        impl JsonObj {
            pub fn new() -> Self {
                Self { fields: Vec::new() }
            }

            pub fn str(&mut self, k: &str, v: &str) -> &mut Self {
                self.fields
                    .push((k.to_string(), JsonVal::Str(v.to_string())));
                self
            }

            pub fn string(&mut self, k: &str, v: String) -> &mut Self {
                self.fields.push((k.to_string(), JsonVal::Str(v)));
                self
            }

            pub fn bool(&mut self, k: &str, v: bool) -> &mut Self {
                self.fields.push((k.to_string(), JsonVal::Bool(v)));
                self
            }

            pub fn u64(&mut self, k: &str, v: u64) -> &mut Self {
                self.fields.push((k.to_string(), JsonVal::U64(v)));
                self
            }

            pub fn u32(&mut self, k: &str, v: u32) -> &mut Self {
                self.fields.push((k.to_string(), JsonVal::U64(v as u64)));
                self
            }

            pub fn i64(&mut self, k: &str, v: i64) -> &mut Self {
                self.fields.push((k.to_string(), JsonVal::I64(v)));
                self
            }

            pub fn usize(&mut self, k: &str, v: usize) -> &mut Self {
                self.fields.push((k.to_string(), JsonVal::Usize(v)));
                self
            }

            pub fn opt_u32(&mut self, k: &str, v: Option<u32>) -> &mut Self {
                match v {
                    Some(x) => self.u32(k, x),
                    None => {
                        self.fields.push((k.to_string(), JsonVal::Null));
                        self
                    }
                }
            }

            pub fn f64(&mut self, k: &str, v: f64) -> &mut Self {
                self.fields.push((k.to_string(), JsonVal::F64(v)));
                self
            }

            pub fn usize_slice(&mut self, k: &str, vals: &[usize]) -> &mut Self {
                let arr = vals.iter().map(|&x| JsonVal::Usize(x)).collect();
                self.fields.push((k.to_string(), JsonVal::Arr(arr)));
                self
            }

            pub fn u32_slice(&mut self, k: &str, vals: &[u32]) -> &mut Self {
                let arr = vals.iter().map(|&x| JsonVal::U64(x as u64)).collect();
                self.fields.push((k.to_string(), JsonVal::Arr(arr)));
                self
            }

            pub fn obj(&mut self, k: &str, sub: JsonObj) -> &mut Self {
                self.fields.push((k.to_string(), JsonVal::Obj(sub.fields)));
                self
            }

            pub fn finish_line(self) -> String {
                JsonVal::Obj(self.fields).to_json_line()
            }
        }

        // ── FIPS 180-4 Pure-Rust SHA-256 ──

        const SHA256_K: [u32; 64] = [
            0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
            0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
            0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
            0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
            0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
            0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
            0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
            0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
            0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
            0xc67178f2,
        ];

        pub fn sha256_hex(data: &[u8]) -> String {
            let mut h: [u32; 8] = [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ];
            let bit_len = (data.len() as u64).wrapping_mul(8);
            let mut padded = Vec::with_capacity(data.len() + 72);
            padded.extend_from_slice(data);
            padded.push(0x80);
            while (padded.len() % 64) != 56 {
                padded.push(0);
            }
            padded.extend_from_slice(&bit_len.to_be_bytes());

            for chunk in padded.chunks_exact(64) {
                let mut w = [0u32; 64];
                for i in 0..16 {
                    w[i] = u32::from_be_bytes([
                        chunk[4 * i],
                        chunk[4 * i + 1],
                        chunk[4 * i + 2],
                        chunk[4 * i + 3],
                    ]);
                }
                for i in 16..64 {
                    let s0 =
                        w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
                    let s1 =
                        w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
                    w[i] = w[i - 16]
                        .wrapping_add(s0)
                        .wrapping_add(w[i - 7])
                        .wrapping_add(s1);
                }
                let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
                for i in 0..64 {
                    let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
                    let ch = (e & f) ^ ((!e) & g);
                    let temp1 = hh
                        .wrapping_add(s1)
                        .wrapping_add(ch)
                        .wrapping_add(SHA256_K[i])
                        .wrapping_add(w[i]);
                    let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
                    let maj = (a & b) ^ (a & c) ^ (b & c);
                    let temp2 = s0.wrapping_add(maj);
                    hh = g;
                    g = f;
                    f = e;
                    e = d.wrapping_add(temp1);
                    d = c;
                    c = b;
                    b = a;
                    a = temp1.wrapping_add(temp2);
                }
                h[0] = h[0].wrapping_add(a);
                h[1] = h[1].wrapping_add(b);
                h[2] = h[2].wrapping_add(c);
                h[3] = h[3].wrapping_add(d);
                h[4] = h[4].wrapping_add(e);
                h[5] = h[5].wrapping_add(f);
                h[6] = h[6].wrapping_add(g);
                h[7] = h[7].wrapping_add(hh);
            }

            let mut out = String::with_capacity(64);
            for word in h {
                let _ = write!(&mut out, "{word:08x}");
            }
            out
        }

        // ── Safe Zero-Unsafe RSS Monitor & Host Thread-Cap Discipline ──

        static GLOBAL_PEAK_RSS_BYTES: AtomicU64 = AtomicU64::new(0);

        /// Query current process resident set size in bytes via `/bin/ps` (zero `unsafe`).
        pub fn query_os_rss_bytes() -> u64 {
            let pid_str = std::process::id().to_string();
            let Ok(out) = Command::new("/bin/ps")
                .args(["-o", "rss=", "-p", &pid_str])
                .output()
            else {
                return 0;
            };
            if !out.status.success() {
                return 0;
            }
            let s = String::from_utf8_lossy(&out.stdout);
            let kib: u64 = s.trim().parse().unwrap_or(0);
            let bytes = kib.saturating_mul(1024);
            GLOBAL_PEAK_RSS_BYTES.fetch_max(bytes, Ordering::Relaxed);
            bytes
        }

        pub fn global_peak_rss_mib() -> f64 {
            let cur = query_os_rss_bytes();
            let pk = GLOBAL_PEAK_RSS_BYTES.load(Ordering::Relaxed).max(cur);
            (pk as f64) / (1024.0 * 1024.0)
        }

        pub struct ThrottledRssMonitor {
            last_check: Instant,
            cached_bytes: u64,
            peak_bytes: u64,
            interval: Duration,
        }

        impl ThrottledRssMonitor {
            pub fn new(interval_ms: u64) -> Self {
                let init = query_os_rss_bytes();
                Self {
                    last_check: Instant::now(),
                    cached_bytes: init,
                    peak_bytes: init,
                    interval: Duration::from_millis(interval_ms.max(250)),
                }
            }

            #[inline]
            pub fn sample_bytes(&mut self) -> u64 {
                if self.last_check.elapsed() >= self.interval {
                    let b = query_os_rss_bytes();
                    self.last_check = Instant::now();
                    if b > 0 {
                        self.cached_bytes = b;
                        self.peak_bytes = self.peak_bytes.max(b);
                    }
                }
                self.cached_bytes
            }

            pub fn peak_bytes_final(&mut self) -> u64 {
                let b = query_os_rss_bytes();
                if b > 0 {
                    self.cached_bytes = b;
                    self.peak_bytes = self.peak_bytes.max(b);
                }
                self.peak_bytes
            }

            pub fn peak_mib_final(&mut self) -> f64 {
                (self.peak_bytes_final() as f64) / (1024.0 * 1024.0)
            }
        }

        /// Strictly cap internal worker threads at 2 (`RAYON_NUM_THREADS=2`).
        pub fn max_worker_threads() -> usize {
            std::env::var("RAYON_NUM_THREADS")
                .ok()
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(2)
                .clamp(1, 2)
        }
    }

    pub mod multiradix_systems {
        //! Unified Multi-Radix Dickson (`D_d(z, 1)`) & `G_m`-Kummer Tower Definitions (`multiradix_systems`),
        //! Matched-Coset Family Builders (bit-for-bit identical `V` and factor base `B^+` across radix splits!),
        //! Unweighted `grevlex` vs Quasihomogeneous Pole-Weighted `wdegrevlex` (`AuxFirst`, `BottomFirst`,
        //! and `CurvePoleAuxFirst`) Explicit-Leaf `RAW_Chain_S3` & `BAL_RootSlopeQuad` (`m = 2..8`) Builders,
        //! `Tower` vs `Null` Controls, Planted Witness Sampler, and Curve-Point Solution Lifter.

        use std::collections::BTreeMap;

        use super::curve_safety::{AffinePt, CurveFp};
        use super::fp::{
            addm, gm_primitive_d_root, hilbert90_t2, invm, mulm, powm, subm, t2_primitive_d_root,
            Fp2, MPoly, SplitMix64,
        };

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum TowerFamily {
            KummerGm,
            DicksonT2,
            DicksonGm,
        }

        impl TowerFamily {
            pub fn name(self) -> &'static str {
                match self {
                    Self::KummerGm => "kummer_gm",
                    Self::DicksonT2 => "dickson_t2",
                    Self::DicksonGm => "dickson_gm",
                }
            }
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum PresentationKind {
            RawChain,
            BalRootSlopeQuad,
        }

        impl PresentationKind {
            pub fn name(self) -> &'static str {
                match self {
                    Self::RawChain => "RAW_Chain_S3",
                    Self::BalRootSlopeQuad => "BAL_RootSlopeQuad",
                }
            }
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum GradingKind {
            /// Standard unweighted `grevlex`: `w = [1, ..., 1]`, bottom-first leaf layout `[z_{i,0..L-1}, u_k, lambda]`.
            UnweightedGrevlex,
            /// Quasihomogeneous pole-weighted `w(z_{i,l}) = prod_{j<l} d_j`, `w(u_k) = w(lambda) = 1`,
            /// with auxiliary tower variables `z_{i,l}` (`l >= 1`) placed BEFORE `[z_{0,0}..z_{m-1,0}, u_k, lambda]`
            /// so `LM(z_{i,l} - D_{d_{l-1}}(z_{i,l-1})) = z_{i,l}` eliminates `z_{i,l}` linearly at birth!
            PoleWeightedAuxFirst,
            /// Same pole weights `w(z_{i,l}) = prod_{j<l} d_j`, `w(u_k) = w(lambda) = 1`, keeping bottom-first
            /// leaf layout `[z_{i,0..L-1}, u_k, lambda]` (`LM = z_{i,l}^{d_l}`, mixed-radix staircase).
            PoleWeightedBottomFirst,
            /// Full elliptic + tower pole weights: `w(z_{i,l}) = 2 * prod_{j<l} d_j`, `w(u_k) = 2`, `w(lambda) = 1`
            /// with `[z_aux..., tilde_u_L, z_{0,0}..z_{m-1,0}, other_u..., lambda]`, so BOTH auxiliary `z_{i,l}` (`l >= 1`)
            /// AND root-child `tilde_u_L = lambda^2 - tilde_u_R - 3*x_R` eliminate linearly at birth!
            CurvePoleAuxFirst,
        }

        impl GradingKind {
            pub fn name(self) -> &'static str {
                match self {
                    Self::UnweightedGrevlex => "Unweighted_Grevlex",
                    Self::PoleWeightedAuxFirst => "PoleWeighted_AuxFirst",
                    Self::PoleWeightedBottomFirst => "PoleWeighted_BottomFirst",
                    Self::CurvePoleAuxFirst => "CurvePoleWeighted_AuxFirst",
                }
            }
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum ControlKind {
            Tower,
            Null,
        }

        impl ControlKind {
            pub fn name(self) -> &'static str {
                match self {
                    Self::Tower => "tower",
                    Self::Null => "null",
                }
            }
        }

        pub fn dickson_first_kind_coeffs(d: usize, p: u64) -> Vec<u64> {
            if d == 0 {
                return vec![2 % p];
            }
            if d == 1 {
                return vec![0, 1];
            }
            let mut prev2 = vec![2 % p];
            let mut prev1 = vec![0u64, 1u64];
            for deg in 2..=d {
                let mut cur = vec![0u64; deg + 1];
                for (i, &c) in prev1.iter().enumerate() {
                    cur[i + 1] = c;
                }
                for (i, &c) in prev2.iter().enumerate() {
                    cur[i] = subm(cur[i], c, p);
                }
                prev2 = prev1;
                prev1 = cur;
            }
            prev1
        }

        pub fn eval_dickson_d(z: u64, d: usize, p: u64) -> u64 {
            let z = z % p;
            if d == 0 {
                return 2 % p;
            }
            if d == 1 {
                return z;
            }
            let mut d0 = 2 % p;
            let mut d1 = z;
            for _ in 2..=d {
                let d2 = subm(mulm(z, d1, p), d0, p);
                d0 = d1;
                d1 = d2;
            }
            d1
        }

        pub fn dickson_mpoly(var_idx: usize, n_vars: usize, d: usize, p: u64) -> MPoly {
            let coeffs = dickson_first_kind_coeffs(d, p);
            let mut out = MPoly::zero(n_vars);
            for (deg, &c) in coeffs.iter().enumerate() {
                if !c.is_multiple_of(p) {
                    let mut e = vec![0u16; n_vars];
                    e[var_idx] = deg as u16;
                    out.terms.insert(e, c % p);
                }
            }
            out
        }

        pub fn format_radix_label(radices: &[usize]) -> String {
            let inner: Vec<String> = radices.iter().map(|d| d.to_string()).collect();
            format!("Radix_({})", inner.join(","))
        }

        pub fn tower_level_pole_weights(radices: &[usize]) -> Vec<u32> {
            let mut out = Vec::with_capacity(radices.len());
            let mut prod = 1u32;
            for (idx, &d) in radices.iter().enumerate() {
                out.push(prod);
                if idx + 1 < radices.len() {
                    prod = prod.checked_mul(d as u32).expect("pole weight overflow");
                }
            }
            out
        }

        #[derive(Clone, Debug)]
        pub struct MultiRadixTower {
            pub family: TowerFamily,
            pub radices: Vec<usize>,
            pub p: u64,
            pub alpha: u64,
            pub beta: u64,
            pub c_top: u64,
            pub v_abscissae: Vec<u64>,
        }

        impl MultiRadixTower {
            pub fn levels(&self) -> usize {
                self.radices.len()
            }

            pub fn total_v(&self) -> usize {
                self.radices.iter().copied().product()
            }

            pub fn shape_label(&self) -> String {
                format_radix_label(&self.radices)
            }

            pub fn build_kummer_gm(p: u64, radices: Vec<usize>, g: u64) -> Result<Self, String> {
                assert!(!radices.is_empty() && radices.iter().all(|&d| d >= 2));
                let g = g % p;
                if g == 0 {
                    return Err("Kummer coset g cannot be 0".into());
                }
                let total_d: usize = radices.iter().copied().product();
                let zeta = gm_primitive_d_root(p, total_d as u64)?;
                let mut v = Vec::with_capacity(total_d);
                let mut cur = 1u64;
                for _ in 0..total_d {
                    v.push(mulm(g, cur, p));
                    cur = mulm(cur, zeta, p);
                }
                v.sort_unstable();
                v.dedup();
                if v.len() != total_d {
                    return Err(format!("Kummer V collapsed: len={} != {total_d}", v.len()));
                }
                let tw = Self {
                    family: TowerFamily::KummerGm,
                    radices,
                    p,
                    alpha: g,
                    beta: 0,
                    c_top: 1,
                    v_abscissae: v,
                };
                tw.verify_equations();
                Ok(tw)
            }

            pub fn find_good_kummer_gm(
                curve: &CurveFp,
                radices: Vec<usize>,
                seed: u64,
            ) -> Result<Self, String> {
                curve.assert_rules();
                let p = curve.p;
                let total_d: usize = radices.iter().copied().product();
                let mut rng = SplitMix64::new(seed ^ ((total_d as u64) << 24) ^ p);
                let mut best: Option<(usize, Self)> = None;
                for attempt in 0..512u64 {
                    let g = if attempt < 64 {
                        (attempt + 2) % p
                    } else {
                        rng.range(2, p)
                    };
                    if g == 0 {
                        continue;
                    }
                    let tw = Self::build_kummer_gm(p, radices.clone(), g)?;
                    let lifts = tw.factor_base_lifts(curve).len();
                    if lifts >= total_d.min(10) || lifts == total_d {
                        return Ok(tw);
                    }
                    if best.as_ref().is_none_or(|(bl, _)| lifts > *bl) {
                        best = Some((lifts, tw));
                    }
                }
                best.map(|(_, tw)| tw)
                    .ok_or_else(|| format!("failed to build Kummer tower on F_{p}"))
            }

            pub fn build_dickson_t2(
                p: u64,
                radices: Vec<usize>,
                gamma0: Fp2,
                alpha: u64,
                beta: u64,
            ) -> Result<Self, String> {
                if radices.is_empty() || radices.iter().any(|&d| d < 2) {
                    return Err("radices must be non-empty with d_l >= 2".into());
                }
                let total_d: usize = radices.iter().copied().product();
                if p % 4 != 3 || !(p + 1).is_multiple_of(total_d as u64) {
                    return Err(format!("D={total_d} must divide p+1={} (p%4=3)", p + 1));
                }
                let alpha = alpha % p;
                let beta = beta % p;
                if alpha == 0 || gamma0.norm(p) != 1 {
                    return Err("invalid alpha or gamma0 norm".into());
                }
                let omega = t2_primitive_d_root(p, total_d as u64)?;
                let top = gamma0.pow(total_d as u64, p);
                if top == Fp2::ONE || top == Fp2::new(p - 1, 0, p) || top.v == 0 {
                    return Err("ramified DicksonT2 fiber c_top == +-2".into());
                }
                let c_top = top.trace_t2(p);
                let mut v = Vec::with_capacity(total_d);
                let mut cur = gamma0;
                for _ in 0..total_d {
                    let z0 = cur.trace_t2(p);
                    v.push(addm(mulm(alpha, z0, p), beta, p));
                    cur = cur.mul(omega, p);
                }
                v.sort_unstable();
                v.dedup();
                if v.len() != total_d {
                    return Err(format!(
                        "DicksonT2 V collapsed: len={} != {total_d}",
                        v.len()
                    ));
                }
                let tw = Self {
                    family: TowerFamily::DicksonT2,
                    radices,
                    p,
                    alpha,
                    beta,
                    c_top,
                    v_abscissae: v,
                };
                tw.verify_equations();
                Ok(tw)
            }

            pub fn build_dickson_gm(
                p: u64,
                radices: Vec<usize>,
                gamma0: u64,
                alpha: u64,
                beta: u64,
            ) -> Result<Self, String> {
                if radices.is_empty() || radices.iter().any(|&d| d < 2) {
                    return Err("radices must be non-empty with d_l >= 2".into());
                }
                let total_d: usize = radices.iter().copied().product();
                if !(p - 1).is_multiple_of(total_d as u64) {
                    return Err(format!("D={total_d} must divide p-1={}", p - 1));
                }
                let gamma0 = gamma0 % p;
                let alpha = alpha % p;
                let beta = beta % p;
                if gamma0 == 0 || alpha == 0 {
                    return Err("gamma0 and alpha must be nonzero".into());
                }
                let top_g = powm(gamma0, total_d as u64, p);
                if top_g == 1 || top_g == p - 1 {
                    return Err("ramified DicksonGm fiber c_top == +-2".into());
                }
                let c_top = addm(top_g, invm(top_g, p), p);
                let omega = gm_primitive_d_root(p, total_d as u64)?;
                let mut v = Vec::with_capacity(total_d);
                let mut cur = gamma0;
                for _ in 0..total_d {
                    let z0 = addm(cur, invm(cur, p), p);
                    v.push(addm(mulm(alpha, z0, p), beta, p));
                    cur = mulm(cur, omega, p);
                }
                v.sort_unstable();
                v.dedup();
                if v.len() != total_d {
                    return Err(format!(
                        "DicksonGm V collapsed: len={} != {total_d}",
                        v.len()
                    ));
                }
                let tw = Self {
                    family: TowerFamily::DicksonGm,
                    radices,
                    p,
                    alpha,
                    beta,
                    c_top,
                    v_abscissae: v,
                };
                tw.verify_equations();
                Ok(tw)
            }

            pub fn build_matched_dickson_t2_family(
                curve: &CurveFp,
                shapes: &[Vec<usize>],
            ) -> Result<Vec<Self>, String> {
                Self::build_matched_dickson_t2_family_capped(curve, shapes, usize::MAX)
            }

            /// Build a matched-coset family of `T_2`-Dickson towers across `shapes` whose canonical
            /// lift count `|B^+|` is maximized subject to `|B^+| <= max_lifts` (while `>= min(total_d, 6)`).
            pub fn build_matched_dickson_t2_family_capped(
                curve: &CurveFp,
                shapes: &[Vec<usize>],
                max_lifts: usize,
            ) -> Result<Vec<Self>, String> {
                curve.assert_rules();
                assert!(!shapes.is_empty());
                let total_d: usize = shapes[0].iter().copied().product();
                for sh in shapes {
                    assert_eq!(sh.iter().copied().product::<usize>(), total_d);
                }
                let target_lifts = total_d.min(max_lifts);
                let p = curve.p;
                let mut best_params: Option<(Fp2, u64, u64)> = None;
                let mut best_lifts = 0usize;

                'search: for g_seed in 1..180u64 {
                    let Some(gamma0) = hilbert90_t2(g_seed, p) else {
                        continue;
                    };
                    let top = gamma0.pow(total_d as u64, p);
                    if top == Fp2::ONE || top == Fp2::new(p - 1, 0, p) || top.v == 0 {
                        continue;
                    }
                    for alpha in [1u64, 2, 3, 5, 7] {
                        if alpha >= p {
                            continue;
                        }
                        for beta in 0..p.min(200) {
                            let Ok(tw0) =
                                Self::build_dickson_t2(p, shapes[0].clone(), gamma0, alpha, beta)
                            else {
                                continue;
                            };
                            let lifts = tw0.factor_base_lifts(curve).len();
                            if lifts > max_lifts {
                                continue;
                            }
                            if lifts > best_lifts {
                                best_lifts = lifts;
                                best_params = Some((gamma0, alpha, beta));
                            }
                            if lifts == target_lifts {
                                break 'search;
                            }
                        }
                    }
                }

                let (gamma0, alpha, beta) = best_params
                    .ok_or_else(|| format!("no valid T_2-Dickson D={total_d} tower over F_{p}"))?;
                let mut out = Vec::with_capacity(shapes.len());
                for sh in shapes {
                    out.push(Self::build_dickson_t2(p, sh.clone(), gamma0, alpha, beta)?);
                }
                let ref_v = &out[0].v_abscissae;
                let ref_fb = out[0].factor_base_lifts(curve);
                for tw in &out[1..] {
                    assert_eq!(&tw.v_abscissae, ref_v, "matched DicksonT2 V mismatch");
                    assert_eq!(
                        tw.factor_base_lifts(curve),
                        ref_fb,
                        "matched DicksonT2 FB mismatch"
                    );
                }
                Ok(out)
            }

            /// Deterministic natural-coset builder (`0` cherry-picking toward `100%` lifts): picks the FIRST
            /// valid `(gamma0, alpha, beta)` in canonical order whose lift count lies in `[min_lifts, max_lifts]`.
            pub fn build_natural_coset_dickson_t2(
                curve: &CurveFp,
                radices: Vec<usize>,
                min_lifts: usize,
                max_lifts: usize,
                seed_offset: u64,
            ) -> Result<Self, String> {
                curve.assert_rules();
                let total_d: usize = radices.iter().copied().product();
                let p = curve.p;
                for step in 0..240u64 {
                    let g_seed = 1 + ((seed_offset + step * 7) % 240);
                    let Some(gamma0) = hilbert90_t2(g_seed, p) else {
                        continue;
                    };
                    let top = gamma0.pow(total_d as u64, p);
                    if top == Fp2::ONE || top == Fp2::new(p - 1, 0, p) || top.v == 0 {
                        continue;
                    }
                    for alpha in [1u64, 2, 3, 5] {
                        if alpha >= p {
                            continue;
                        }
                        for b_step in 0..p.min(180) {
                            let beta = (seed_offset + b_step * 13) % p;
                            let Ok(tw) =
                                Self::build_dickson_t2(p, radices.clone(), gamma0, alpha, beta)
                            else {
                                continue;
                            };
                            let lifts = tw.factor_base_lifts(curve).len();
                            if lifts >= min_lifts && lifts <= max_lifts {
                                return Ok(tw);
                            }
                        }
                    }
                }
                Err(format!(
            "no natural T_2-Dickson D={total_d} coset with lifts in [{min_lifts}, {max_lifts}] over F_{p}"
        ))
            }

            pub fn build_matched_dickson_gm_family(
                curve: &CurveFp,
                shapes: &[Vec<usize>],
            ) -> Result<Vec<Self>, String> {
                curve.assert_rules();
                assert!(!shapes.is_empty());
                let total_d: usize = shapes[0].iter().copied().product();
                for sh in shapes {
                    assert_eq!(sh.iter().copied().product::<usize>(), total_d);
                }
                let p = curve.p;
                let mut best_params: Option<(u64, u64, u64)> = None;
                let mut best_lifts = 0usize;

                'search: for gamma0 in 2..p.min(256) {
                    let top_g = powm(gamma0, total_d as u64, p);
                    if top_g == 1 || top_g == p - 1 {
                        continue;
                    }
                    for alpha in [1u64, 2, 3, 5] {
                        if alpha >= p {
                            continue;
                        }
                        for beta in 0..p.min(128) {
                            let Ok(tw0) =
                                Self::build_dickson_gm(p, shapes[0].clone(), gamma0, alpha, beta)
                            else {
                                continue;
                            };
                            let lifts = tw0.factor_base_lifts(curve).len();
                            if lifts > best_lifts {
                                best_lifts = lifts;
                                best_params = Some((gamma0, alpha, beta));
                            }
                            if lifts == total_d {
                                break 'search;
                            }
                        }
                    }
                }

                let (gamma0, alpha, beta) = best_params
                    .ok_or_else(|| format!("no valid G_m-Dickson D={total_d} tower over F_{p}"))?;
                let mut out = Vec::with_capacity(shapes.len());
                for sh in shapes {
                    out.push(Self::build_dickson_gm(p, sh.clone(), gamma0, alpha, beta)?);
                }
                let ref_v = &out[0].v_abscissae;
                let ref_fb = out[0].factor_base_lifts(curve);
                for tw in &out[1..] {
                    assert_eq!(&tw.v_abscissae, ref_v, "matched DicksonGm V mismatch");
                    assert_eq!(
                        tw.factor_base_lifts(curve),
                        ref_fb,
                        "matched DicksonGm FB mismatch"
                    );
                }
                Ok(out)
            }

            pub fn build_nested_binary_dickson_t2(
                curve: &CurveFp,
                t_max: usize,
            ) -> Result<BTreeMap<usize, Self>, String> {
                curve.assert_rules();
                let p = curve.p;
                let mut best_params: Option<(Fp2, u64, u64)> = None;
                let mut best_l3 = 0usize;

                'search: for g_seed in 1..160u64 {
                    let Some(gamma0) = hilbert90_t2(g_seed, p) else {
                        continue;
                    };
                    let top = gamma0.pow(1u64 << t_max, p);
                    if top == Fp2::ONE || top == Fp2::new(p - 1, 0, p) || top.u == 0 || top.v == 0 {
                        continue;
                    }
                    for alpha in [1u64, 2, 3, 5] {
                        if alpha >= p {
                            continue;
                        }
                        for beta in 0..p.min(256) {
                            let Ok(tw2) =
                                Self::build_dickson_t2(p, vec![2, 2], gamma0, alpha, beta)
                            else {
                                continue;
                            };
                            if tw2.factor_base_lifts(curve).len() < 4 {
                                continue;
                            }
                            let t3 = 3.min(t_max);
                            let Ok(tw3) =
                                Self::build_dickson_t2(p, vec![2; t3], gamma0, alpha, beta)
                            else {
                                continue;
                            };
                            let l3 = tw3.factor_base_lifts(curve).len();
                            if l3 > best_l3 {
                                best_l3 = l3;
                                best_params = Some((gamma0, alpha, beta));
                            }
                            if (t_max >= 3 && l3 == 8) || (t_max == 2) {
                                break 'search;
                            }
                        }
                    }
                }

                let (gamma0, alpha, beta) = best_params
                    .ok_or_else(|| format!("no valid binary T_2-Dickson tower over F_{p}"))?;
                let mut map = BTreeMap::new();
                for t in 2..=t_max {
                    let tw = Self::build_dickson_t2(p, vec![2; t], gamma0, alpha, beta)?;
                    map.insert(t, tw);
                }
                Ok(map)
            }

            pub fn tower_values(&self, x: u64) -> Vec<u64> {
                let p = self.p;
                let l_len = self.radices.len();
                let mut z = vec![0u64; l_len];
                z[0] = mulm(subm(x, self.beta, p), invm(self.alpha, p), p);
                for j in 0..(l_len - 1) {
                    let d = self.radices[j];
                    z[j + 1] = match self.family {
                        TowerFamily::KummerGm => powm(z[j], d as u64, p),
                        TowerFamily::DicksonT2 | TowerFamily::DicksonGm => {
                            eval_dickson_d(z[j], d, p)
                        }
                    };
                }
                z
            }

            #[inline]
            pub fn x_from_z0(&self, z0: u64) -> u64 {
                addm(mulm(self.alpha, z0, self.p), self.beta, self.p)
            }

            pub fn block_equations(&self, n_vars: usize, base_var: usize) -> Vec<MPoly> {
                let p = self.p;
                let l_len = self.radices.len();
                (0..l_len)
                    .map(|j| {
                        let d = self.radices[j];
                        let step_poly = match self.family {
                            TowerFamily::KummerGm => {
                                MPoly::var(n_vars, base_var + j).pow_u32(d as u32, p)
                            }
                            TowerFamily::DicksonT2 | TowerFamily::DicksonGm => {
                                dickson_mpoly(base_var + j, n_vars, d, p)
                            }
                        };
                        if j + 1 < l_len {
                            MPoly::var(n_vars, base_var + j + 1).sub(&step_poly, p)
                        } else {
                            step_poly.sub(&MPoly::constant(n_vars, self.c_top, p), p)
                        }
                    })
                    .collect()
            }

            pub fn verify_equations(&self) {
                let total_d = self.total_v();
                assert_eq!(self.v_abscissae.len(), total_d);
                let l_len = self.levels();
                let eqs = self.block_equations(l_len, 0);
                for &x in &self.v_abscissae {
                    let z = self.tower_values(x);
                    for (j, eq) in eqs.iter().enumerate() {
                        assert_eq!(
                            eq.eval(&z, self.p),
                            0,
                            "{:?} {} eq {j} failed at x={x}",
                            self.family,
                            self.shape_label()
                        );
                    }
                    match self.family {
                        TowerFamily::DicksonT2 | TowerFamily::DicksonGm => {
                            assert_eq!(eval_dickson_d(z[0], total_d, self.p), self.c_top);
                        }
                        TowerFamily::KummerGm => {
                            assert_eq!(powm(z[0], total_d as u64, self.p), self.c_top);
                        }
                    }
                }
            }

            pub fn factor_base_lifts(&self, curve: &CurveFp) -> Vec<AffinePt> {
                curve.assert_rules();
                assert_eq!(curve.p, self.p);
                let mut pts: Vec<AffinePt> = self
                    .v_abscissae
                    .iter()
                    .filter_map(|&x| curve.lift_x(x))
                    .filter(|pt| !pt.infinity && pt.y != 0)
                    .collect();
                pts.sort();
                pts
            }
        }

        pub fn semaev_s3(x1: &MPoly, x2: &MPoly, x3: &MPoly, a: u64, b: u64, p: u64) -> MPoly {
            let n = x1.n_vars;
            let d = x1.sub(x2, p);
            let t1 = d.mul(&d, p).mul(x3, p).mul(x3, p);
            let s = x1.add(x2, p);
            let pr = x1.mul(x2, p);
            let inner = s
                .mul(&pr.add(&MPoly::constant(n, a, p), p), p)
                .add(&MPoly::constant(n, mulm(2, b, p), p), p);
            let t2 = inner.mul(x3, p).scale(p - (2 % p), p);
            let q = pr.sub(&MPoly::constant(n, a, p), p);
            let t3 = q.mul(&q, p).sub(&s.scale(mulm(4 % p, b, p), p), p);
            t1.add(&t2, p).add(&t3, p)
        }

        pub fn root_slope_quads(
            ul_t: &MPoly,
            ur_t: &MPoly,
            lam: &MPoly,
            x_r: u64,
            y_r: u64,
            a: u64,
            p: u64,
        ) -> [MPoly; 2] {
            assert!(!y_r.is_multiple_of(p), "root_slope_quads requires y_R != 0");
            let n = ul_t.n_vars;
            let a2 = mulm(3 % p, x_r, p);
            let a4 = addm(mulm(3 % p, mulm(x_r, x_r, p), p), a, p);
            let q1 = ul_t
                .add(ur_t, p)
                .sub(&lam.mul(lam, p), p)
                .add(&MPoly::constant(n, a2, p), p);
            let q2 = ul_t
                .mul(ur_t, p)
                .sub(&lam.scale(mulm(2 % p, y_r, p), p), p)
                .sub(&MPoly::constant(n, a4, p), p);
            [q1, q2]
        }

        pub fn root_slope_lambda_val(
            u_l: u64,
            u_r: u64,
            x_r: u64,
            y_r: u64,
            a: u64,
            p: u64,
        ) -> u64 {
            let ul_t = subm(u_l, x_r, p);
            let ur_t = subm(u_r, x_r, p);
            let a4 = addm(mulm(3 % p, mulm(x_r, x_r, p), p), a, p);
            mulm(
                subm(mulm(ul_t, ur_t, p), a4, p),
                invm(mulm(2 % p, y_r, p), p),
                p,
            )
        }

        #[derive(Clone, Debug)]
        pub struct BuiltPkmSystem {
            pub family: TowerFamily,
            pub radices: Vec<usize>,
            pub presentation: PresentationKind,
            pub grading: GradingKind,
            pub control: ControlKind,
            pub m: usize,
            pub n_vars: usize,
            pub weights: Vec<u32>,
            pub z0_var_indices: Vec<usize>,
            pub p: u64,
            pub target: AffinePt,
            pub planted: bool,
            pub eqs: Vec<MPoly>,
            pub planted_pts: Option<Vec<AffinePt>>,
            pub planted_sol: Option<Vec<u64>>,
        }

        pub fn sample_planted_tuple(
            curve: &CurveFp,
            tower: &MultiRadixTower,
            m: usize,
            seed: u64,
        ) -> Result<(AffinePt, Vec<AffinePt>), String> {
            curve.assert_rules();
            let lifts = tower.factor_base_lifts(curve);
            if lifts.is_empty() {
                return Err("empty factor base lifts".into());
            }
            let mut rng = SplitMix64::new(
                seed ^ ((m as u64) << 36) ^ ((tower.total_v() as u64) << 16) ^ curve.p,
            );

            for _attempt in 0..4096 {
                let mut pts = Vec::with_capacity(m);
                if lifts.len() >= m {
                    let mut idxs: Vec<usize> = (0..lifts.len()).collect();
                    for i in (1..idxs.len()).rev() {
                        let j = rng.range(0, (i + 1) as u64) as usize;
                        idxs.swap(i, j);
                    }
                    for &id in &idxs[..m] {
                        let mut pt = lifts[id];
                        if (rng.next_u64() & 1) == 1 {
                            pt = curve.neg(pt);
                        }
                        pts.push(pt);
                    }
                } else {
                    for k in 0..m {
                        let base_idx = (k + (rng.next_u64() as usize % lifts.len())) % lifts.len();
                        let mut pt = lifts[base_idx];
                        if (rng.next_u64() & 1) == 1 {
                            pt = curve.neg(pt);
                        }
                        pts.push(pt);
                    }
                }

                let mut chain_ok = true;
                let mut acc = pts[0];
                for pt in &pts[1..] {
                    if acc.x == pt.x && acc.y != pt.y {
                        chain_ok = false;
                        break;
                    }
                    acc = curve.add(acc, *pt);
                    if acc.infinity {
                        chain_ok = false;
                        break;
                    }
                }
                if !chain_ok || acc.infinity || acc.y == 0 {
                    continue;
                }
                let r = acc;
                if pts.iter().any(|pt| pt.x == r.x) {
                    continue;
                }
                if m >= 3 && balanced_free_witness(curve, &pts, r).is_none() {
                    continue;
                }
                return Ok((r, pts));
            }
            Err(format!(
                "failed to sample non-degenerate planted m={m}, {} tuple over F_{}",
                tower.shape_label(),
                curve.p
            ))
        }

        pub fn balanced_free_witness(
            curve: &CurveFp,
            pts: &[AffinePt],
            r: AffinePt,
        ) -> Option<Vec<u64>> {
            let p = curve.p;
            let a = curve.a;
            let m = pts.len();
            if r.infinity || r.y == 0 {
                return None;
            }
            let add_checked = |p1: AffinePt, p2: AffinePt| -> Option<AffinePt> {
                if p1.infinity || p2.infinity || (p1.x == p2.x && p1.y != p2.y) {
                    return None;
                }
                let s = curve.add(p1, p2);
                (!s.infinity).then_some(s)
            };

            match m {
                3 => {
                    let q_l = add_checked(pts[0], pts[1])?;
                    let q_r = pts[2];
                    let tot = add_checked(q_l, q_r)?;
                    if tot != r || q_l.x == r.x || q_r.x == r.x {
                        return None;
                    }
                    let u0_t = subm(q_l.x, r.x, p);
                    let lam = root_slope_lambda_val(q_l.x, q_r.x, r.x, r.y, a, p);
                    Some(vec![u0_t, lam])
                }
                4 => {
                    let q_l = add_checked(pts[0], pts[1])?;
                    let q_r = add_checked(pts[2], pts[3])?;
                    let tot = add_checked(q_l, q_r)?;
                    if tot != r || q_l.x == r.x || q_r.x == r.x {
                        return None;
                    }
                    let ul_t = subm(q_l.x, r.x, p);
                    let ur_t = subm(q_r.x, r.x, p);
                    let lam = root_slope_lambda_val(q_l.x, q_r.x, r.x, r.y, a, p);
                    Some(vec![ul_t, ur_t, lam])
                }
                5 => {
                    let q0 = add_checked(pts[0], pts[1])?;
                    let q_l = add_checked(q0, pts[2])?;
                    let q_r = add_checked(pts[3], pts[4])?;
                    let tot = add_checked(q_l, q_r)?;
                    if tot != r || q_l.x == r.x || q_r.x == r.x {
                        return None;
                    }
                    let ul_t = subm(q_l.x, r.x, p);
                    let ur_t = subm(q_r.x, r.x, p);
                    let lam = root_slope_lambda_val(q_l.x, q_r.x, r.x, r.y, a, p);
                    Some(vec![q0.x, ul_t, ur_t, lam])
                }
                6 => {
                    let q0 = add_checked(pts[0], pts[1])?;
                    let q1 = add_checked(pts[2], pts[3])?;
                    let q_l = add_checked(q0, q1)?;
                    let q_r = add_checked(pts[4], pts[5])?;
                    let tot = add_checked(q_l, q_r)?;
                    if tot != r || q_l.x == r.x || q_r.x == r.x {
                        return None;
                    }
                    let ul_t = subm(q_l.x, r.x, p);
                    let ur_t = subm(q_r.x, r.x, p);
                    let lam = root_slope_lambda_val(q_l.x, q_r.x, r.x, r.y, a, p);
                    Some(vec![q0.x, q1.x, ul_t, ur_t, lam])
                }
                7 => {
                    let q0 = add_checked(pts[0], pts[1])?;
                    let q1 = add_checked(pts[2], pts[3])?;
                    let q_l = add_checked(q0, q1)?;
                    let q2 = add_checked(pts[4], pts[5])?;
                    let q_r = add_checked(q2, pts[6])?;
                    let tot = add_checked(q_l, q_r)?;
                    if tot != r || q_l.x == r.x || q_r.x == r.x {
                        return None;
                    }
                    let ul_t = subm(q_l.x, r.x, p);
                    let ur_t = subm(q_r.x, r.x, p);
                    let lam = root_slope_lambda_val(q_l.x, q_r.x, r.x, r.y, a, p);
                    Some(vec![q0.x, q1.x, q2.x, ul_t, ur_t, lam])
                }
                8 => {
                    let q0 = add_checked(pts[0], pts[1])?;
                    let q1 = add_checked(pts[2], pts[3])?;
                    let q_l = add_checked(q0, q1)?;
                    let q3 = add_checked(pts[4], pts[5])?;
                    let q4 = add_checked(pts[6], pts[7])?;
                    let q_r = add_checked(q3, q4)?;
                    let tot = add_checked(q_l, q_r)?;
                    if tot != r || q_l.x == r.x || q_r.x == r.x {
                        return None;
                    }
                    let ul_t = subm(q_l.x, r.x, p);
                    let ur_t = subm(q_r.x, r.x, p);
                    let lam = root_slope_lambda_val(q_l.x, q_r.x, r.x, r.y, a, p);
                    Some(vec![q0.x, q1.x, ul_t, q3.x, q4.x, ur_t, lam])
                }
                _ => None,
            }
        }

        #[allow(clippy::too_many_arguments)]
        pub fn build_multiradix_pkm_system(
            curve: &CurveFp,
            tower: &MultiRadixTower,
            presentation: PresentationKind,
            grading: GradingKind,
            control: ControlKind,
            m: usize,
            target: AffinePt,
            planted_pts: Option<&[AffinePt]>,
            null_seed: u64,
        ) -> Result<BuiltPkmSystem, String> {
            curve.assert_rules();
            assert_eq!(curve.p, tower.p);
            assert!(m >= 2);
            if target.infinity || target.y == 0 {
                return Err("target must be affine with y_R != 0".into());
            }
            if presentation == PresentationKind::BalRootSlopeQuad && m < 3 {
                return Err("BalRootSlopeQuad requires m >= 3".into());
            }

            let p = curve.p;
            let (a, b) = (curve.a, curve.b);
            let l_len = tower.levels();
            let n_tower = m * l_len;
            let n_free = match presentation {
                PresentationKind::RawChain => m - 2,
                PresentationKind::BalRootSlopeQuad => m - 1,
            };
            let n_vars = n_tower + n_free;

            // 1. Build canonical bottom-first layout `[z_{0,0..L-1}, ..., z_{m-1,0..L-1}, u_0.., (lambda)]`
            let leaf_x = |i: usize| -> MPoly {
                let z0 = MPoly::var(n_vars, i * l_len);
                let scaled = z0.scale(tower.alpha, p);
                if tower.beta == 0 {
                    scaled
                } else {
                    scaled.add(&MPoly::constant(n_vars, tower.beta, p), p)
                }
            };
            let free_u = |k: usize| -> MPoly { MPoly::var(n_vars, n_tower + k) };
            let xr_c = MPoly::constant(n_vars, target.x, p);

            // Also identify which `free_u(k)` is `ul_t` in `BalRootSlopeQuad` (for `CurvePoleAuxFirst`)
            let ul_t_old_idx: Option<usize> = match presentation {
                PresentationKind::RawChain => None,
                PresentationKind::BalRootSlopeQuad => Some(
                    n_tower
                        + match m {
                            3 | 4 => 0,
                            5 => 1,
                            6 | 8 => 2,
                            7 => 3,
                            _ => return Err(format!("BalRootSlopeQuad unsupported for m={m}")),
                        },
                ),
            };

            let mut sum_eqs: Vec<MPoly> = match presentation {
                PresentationKind::RawChain => {
                    if m == 2 {
                        vec![semaev_s3(&leaf_x(0), &leaf_x(1), &xr_c, a, b, p)]
                    } else {
                        let mut v = vec![semaev_s3(&leaf_x(0), &leaf_x(1), &free_u(0), a, b, p)];
                        for k in 1..(m - 2) {
                            v.push(semaev_s3(
                                &free_u(k - 1),
                                &leaf_x(k + 1),
                                &free_u(k),
                                a,
                                b,
                                p,
                            ));
                        }
                        v.push(semaev_s3(&free_u(m - 3), &leaf_x(m - 1), &xr_c, a, b, p));
                        v
                    }
                }
                PresentationKind::BalRootSlopeQuad => match m {
                    3 => {
                        let (u0_t, lam) = (free_u(0), free_u(1));
                        let x2_t = leaf_x(2).sub(&xr_c, p);
                        let [q1, q2] =
                            root_slope_quads(&u0_t, &x2_t, &lam, target.x, target.y, a, p);
                        vec![
                            semaev_s3(&leaf_x(0), &leaf_x(1), &u0_t.add(&xr_c, p), a, b, p),
                            q1,
                            q2,
                        ]
                    }
                    4 => {
                        let (ul_t, ur_t, lam) = (free_u(0), free_u(1), free_u(2));
                        let [q1, q2] =
                            root_slope_quads(&ul_t, &ur_t, &lam, target.x, target.y, a, p);
                        vec![
                            semaev_s3(&leaf_x(0), &leaf_x(1), &ul_t.add(&xr_c, p), a, b, p),
                            semaev_s3(&leaf_x(2), &leaf_x(3), &ur_t.add(&xr_c, p), a, b, p),
                            q1,
                            q2,
                        ]
                    }
                    5 => {
                        let (u0, ul_t, ur_t, lam) = (free_u(0), free_u(1), free_u(2), free_u(3));
                        let [q1, q2] =
                            root_slope_quads(&ul_t, &ur_t, &lam, target.x, target.y, a, p);
                        vec![
                            semaev_s3(&leaf_x(0), &leaf_x(1), &u0, a, b, p),
                            semaev_s3(&u0, &leaf_x(2), &ul_t.add(&xr_c, p), a, b, p),
                            semaev_s3(&leaf_x(3), &leaf_x(4), &ur_t.add(&xr_c, p), a, b, p),
                            q1,
                            q2,
                        ]
                    }
                    6 => {
                        let (u0, u1, ul_t, ur_t, lam) =
                            (free_u(0), free_u(1), free_u(2), free_u(3), free_u(4));
                        let [q1, q2] =
                            root_slope_quads(&ul_t, &ur_t, &lam, target.x, target.y, a, p);
                        vec![
                            semaev_s3(&leaf_x(0), &leaf_x(1), &u0, a, b, p),
                            semaev_s3(&leaf_x(2), &leaf_x(3), &u1, a, b, p),
                            semaev_s3(&u0, &u1, &ul_t.add(&xr_c, p), a, b, p),
                            semaev_s3(&leaf_x(4), &leaf_x(5), &ur_t.add(&xr_c, p), a, b, p),
                            q1,
                            q2,
                        ]
                    }
                    7 => {
                        let (u0, u1, u2, ul_t, ur_t, lam) = (
                            free_u(0),
                            free_u(1),
                            free_u(2),
                            free_u(3),
                            free_u(4),
                            free_u(5),
                        );
                        let [q1, q2] =
                            root_slope_quads(&ul_t, &ur_t, &lam, target.x, target.y, a, p);
                        vec![
                            semaev_s3(&leaf_x(0), &leaf_x(1), &u0, a, b, p),
                            semaev_s3(&leaf_x(2), &leaf_x(3), &u1, a, b, p),
                            semaev_s3(&u0, &u1, &ul_t.add(&xr_c, p), a, b, p),
                            semaev_s3(&leaf_x(4), &leaf_x(5), &u2, a, b, p),
                            semaev_s3(&u2, &leaf_x(6), &ur_t.add(&xr_c, p), a, b, p),
                            q1,
                            q2,
                        ]
                    }
                    8 => {
                        let (u0, u1, ul_t, u3, u4, ur_t, lam) = (
                            free_u(0),
                            free_u(1),
                            free_u(2),
                            free_u(3),
                            free_u(4),
                            free_u(5),
                            free_u(6),
                        );
                        let [q1, q2] =
                            root_slope_quads(&ul_t, &ur_t, &lam, target.x, target.y, a, p);
                        vec![
                            semaev_s3(&leaf_x(0), &leaf_x(1), &u0, a, b, p),
                            semaev_s3(&leaf_x(2), &leaf_x(3), &u1, a, b, p),
                            semaev_s3(&u0, &u1, &ul_t.add(&xr_c, p), a, b, p),
                            semaev_s3(&leaf_x(4), &leaf_x(5), &u3, a, b, p),
                            semaev_s3(&leaf_x(6), &leaf_x(7), &u4, a, b, p),
                            semaev_s3(&u3, &u4, &ur_t.add(&xr_c, p), a, b, p),
                            q1,
                            q2,
                        ]
                    }
                    _ => return Err(format!("BalRootSlopeQuad unsupported for m={m}")),
                },
            };

            let planted_sol_old = if let Some(pts) = planted_pts {
                assert_eq!(pts.len(), m);
                let mut sol = vec![0u64; n_vars];
                for (i, pt) in pts.iter().enumerate() {
                    let tv = tower.tower_values(pt.x);
                    sol[(i * l_len)..((i + 1) * l_len)].copy_from_slice(&tv);
                }
                match presentation {
                    PresentationKind::RawChain => {
                        let mut acc = pts[0];
                        for k in 0..(m - 2) {
                            acc = curve.add(acc, pts[k + 1]);
                            assert!(!acc.infinity);
                            sol[n_tower + k] = acc.x;
                        }
                    }
                    PresentationKind::BalRootSlopeQuad => {
                        let fw = balanced_free_witness(curve, pts, target).ok_or_else(|| {
                            "planted tuple failed balanced_free_witness".to_string()
                        })?;
                        sol[n_tower..(n_tower + n_free)].copy_from_slice(&fw);
                    }
                }
                Some(sol)
            } else {
                None
            };

            if control == ControlKind::Null {
                let mut rng = SplitMix64::new(
                    null_seed
                        ^ 0x4E55_4C4C_2026_1213
                        ^ ((m as u64) << 32)
                        ^ ((tower.total_v() as u64) << 12)
                        ^ p,
                );
                for eq in &mut sum_eqs {
                    let zero_exp = vec![0u16; n_vars];
                    for (e, c) in eq.terms.iter_mut() {
                        if *e != zero_exp {
                            *c = rng.range(1, p);
                        }
                    }
                    if let Some(ref sol) = planted_sol_old {
                        eq.terms.remove(&zero_exp);
                        let val = eq.eval(sol, p);
                        if val != 0 {
                            eq.terms.insert(zero_exp, p - val);
                        }
                    } else {
                        eq.terms.insert(zero_exp, rng.range(1, p));
                    }
                }
            }

            let mut raw_eqs = sum_eqs;
            for i in 0..m {
                raw_eqs.extend(tower.block_equations(n_vars, i * l_len));
            }

            // 2. Permute variables & assign weights according to `grading`
            let lvl_w = tower_level_pole_weights(&tower.radices);
            let mut old_weights = vec![1u32; n_vars];
            match grading {
                GradingKind::UnweightedGrevlex => {}
                GradingKind::PoleWeightedAuxFirst | GradingKind::PoleWeightedBottomFirst => {
                    for i in 0..m {
                        for l in 0..l_len {
                            old_weights[i * l_len + l] = lvl_w[l];
                        }
                    }
                }
                GradingKind::CurvePoleAuxFirst => {
                    for i in 0..m {
                        for l in 0..l_len {
                            old_weights[i * l_len + l] = 2 * lvl_w[l];
                        }
                    }
                    for k in 0..n_free {
                        let is_lam =
                            presentation == PresentationKind::BalRootSlopeQuad && k == n_free - 1;
                        old_weights[n_tower + k] = if is_lam { 1 } else { 2 };
                    }
                }
            }

            // Ordered list of `old_var` indices placed at `new_var = 0 .. n_vars`
            let ordered_old: Vec<usize> = match grading {
                GradingKind::UnweightedGrevlex | GradingKind::PoleWeightedBottomFirst => {
                    (0..n_vars).collect()
                }
                GradingKind::PoleWeightedAuxFirst => {
                    // Place auxiliary tower vars `l = L-1 .. 1` first so `z_{i,l} > z_{i,l-1}`,
                    // then base leaf vars `z_{0,0}, ..., z_{m-1,0}` + `u_0..` + `lambda` in canonical order!
                    let mut ord = Vec::with_capacity(n_vars);
                    for i in 0..m {
                        for l in (1..l_len).rev() {
                            ord.push(i * l_len + l);
                        }
                    }
                    for i in 0..m {
                        ord.push(i * l_len);
                    }
                    for k in 0..n_free {
                        ord.push(n_tower + k);
                    }
                    ord
                }
                GradingKind::CurvePoleAuxFirst => {
                    // Auxiliary tower vars `l = L-1 .. 1` first, then `ul_t` (so `LM(q1) = ul_t` is linear!),
                    // then `z_{0,0}..z_{m-1,0}`, remaining `u_k`, and `lambda` last.
                    let mut ord = Vec::with_capacity(n_vars);
                    for i in 0..m {
                        for l in (1..l_len).rev() {
                            ord.push(i * l_len + l);
                        }
                    }
                    if let Some(ult) = ul_t_old_idx {
                        ord.push(ult);
                    }
                    for i in 0..m {
                        ord.push(i * l_len);
                    }
                    for k in 0..n_free {
                        let old_u = n_tower + k;
                        if Some(old_u) != ul_t_old_idx {
                            ord.push(old_u);
                        }
                    }
                    ord
                }
            };
            assert_eq!(ordered_old.len(), n_vars);

            let mut remap = vec![0usize; n_vars];
            let mut weights = vec![1u32; n_vars];
            for (new_idx, &old_idx) in ordered_old.iter().enumerate() {
                remap[old_idx] = new_idx;
                weights[new_idx] = old_weights[old_idx];
            }
            let z0_var_indices: Vec<usize> = (0..m).map(|i| remap[i * l_len]).collect();
            let eqs: Vec<MPoly> = raw_eqs
                .into_iter()
                .map(|f| f.remap(n_vars, &remap, p))
                .collect();

            let planted_sol = planted_sol_old.map(|old_s| {
                let mut new_s = vec![0u64; n_vars];
                for (old_i, &val) in old_s.iter().enumerate() {
                    new_s[remap[old_i]] = val;
                }
                for (eq_idx, eq) in eqs.iter().enumerate() {
                    assert_eq!(
                        eq.eval(&new_s, p),
                        0,
                        "planted witness violated {:?} {:?} eq #{eq_idx}",
                        grading,
                        presentation
                    );
                }
                new_s
            });

            Ok(BuiltPkmSystem {
                family: tower.family,
                radices: tower.radices.clone(),
                presentation,
                grading,
                control,
                m,
                n_vars,
                weights,
                z0_var_indices,
                p,
                target,
                planted: planted_pts.is_some(),
                eqs,
                planted_pts: planted_pts.map(|s| s.to_vec()),
                planted_sol,
            })
        }

        /// Lift an `F_p^{n_vars}` variety root `sol` back to signed factor-base curve points `(P_i, sign_i)`
        /// verifying `sum_{i=0}^{m-1} sign_i * P_i == target` on `E(F_p)`.
        pub fn verify_and_lift_solution_on_curve(
            curve: &CurveFp,
            tower: &MultiRadixTower,
            sys: &BuiltPkmSystem,
            sol: &[u64],
        ) -> Option<Vec<(AffinePt, i32)>> {
            if sol.len() != sys.n_vars {
                return None;
            }
            if sys.eqs.iter().any(|eq| eq.eval(sol, sys.p) != 0) {
                return None;
            }
            let mut base_pts = Vec::with_capacity(sys.m);
            for &z0_var in &sys.z0_var_indices {
                let z0 = sol[z0_var];
                let x = tower.x_from_z0(z0);
                if tower.v_abscissae.binary_search(&x).is_err() {
                    return None;
                }
                let pt = curve.lift_x(x)?;
                if pt.infinity || pt.y == 0 {
                    return None;
                }
                base_pts.push(pt);
            }

            let n_masks = 1usize << sys.m;
            for mask in 0..n_masks {
                let mut acc = AffinePt::INFINITY;
                let mut signed = Vec::with_capacity(sys.m);
                for (i, &bp) in base_pts.iter().enumerate() {
                    let neg = ((mask >> i) & 1) == 1;
                    let pt = if neg { curve.neg(bp) } else { bp };
                    acc = curve.add(acc, pt);
                    signed.push((bp, if neg { -1 } else { 1 }));
                }
                if acc == sys.target {
                    return Some(signed);
                }
            }
            None
        }
    }

    pub mod pure_ic {
        //! Study 3 — Cold End-to-End Pure Index Calculus ECDLP Solver (`[x]G = Q` mod prime `n`, `0` `unsafe`):
        //! - Enforces mandatory curve safety (`j != 0, 1728`, non-2/3/Tate-isogenous, prime `n`)
        //!   AND sub-sqrt factor-base gate (`|B| < 0.45 * sqrt(n)`);
        //! - Supports three Pure-IC algebraic decomposition engines:
        //!   1. `Sym_RR_MultiRadix_CSE_Cone_PureIC`: Stage-0 2-point learn-once F4 trace + `MinimalConeSLP`
        //!      + `CSE_CompressedConeSLP` (100% of Stage-0 compilation charged in cold ops & cold wall time!)
        //!      + cold weighted-F4 SAT fallback + `FirstCriterionOnly` Buchberger spot-certificates;
        //!   2. `PoleWeighted_BAL_MultiRadix_PureIC`: Cold explicit-leaf pole-weighted `BAL_RootSlopeQuad` F4
        //!      (`w(z_{i,l}) = prod_{j<l} d_j`, `AuxFirst` eliminating `z_{i,l}` at birth) + `FirstCriterionOnly` spot-certs;
        //!   3. `Unweighted_BAL_MultiRadix_PureIC`: Cold explicit-leaf unweighted `grevlex` `BAL_RootSlopeQuad` baseline;
        //! - Preconditioned Black-Box Sparse Scalar Wiedemann + Berlekamp-Massey over `Z/nZ`;
        //! - Cold Algebraic Target Descent (`Q + [w]G = sum s_i B_i`) + `[x]G == Q` Verification!
        //!
        //! ZERO BSGS, ZERO Pollard rho, ZERO Kangaroo, ZERO MitM / birthday tables, ZERO Pohlig-Hellman!

        use std::collections::HashMap;
        use std::time::{Duration, Instant};

        use super::buchberger_cert::{certify_groebner_basis, CertPruneMode};
        use super::curve_safety::{AffinePt, CurveFp};
        use super::f4_engine::{extract_fp_solutions_from_gb, f4_solve_wgrevlex, F4Config};
        use super::fp::{addm, invm, mulm, negm, subm, FieldOpCounts, SplitMix64};
        use super::json_sha::JsonObj;
        use super::multiradix_systems::{
            build_multiradix_pkm_system, verify_and_lift_solution_on_curve, ControlKind,
            GradingKind, MultiRadixTower, PresentationKind,
        };
        use super::sym_rr_cone::{
            build_sym_rr_for_fp64_tower, compile_cse_compressed_cone,
            compile_minimal_refutation_cone, extract_curve_points_sym_rr_fp64,
            instantiate_sym_rr_mpolys_fp64, learn_raw_f4_trace_2pt_with_ops,
            learn_raw_f4_trace_with_ops, replay_cse_cone, ConeLearnConfig, CseReplayWorkspace,
            ReplayVerdict,
        };

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum PureIcSolverMode {
            SymRrMultiRadixCseCone,
            PoleWeightedBalMultiRadix,
            UnweightedBalMultiRadix,
        }

        impl PureIcSolverMode {
            pub fn name(self) -> &'static str {
                match self {
                    Self::SymRrMultiRadixCseCone => "Sym_RR_MultiRadix_CSE_Cone_PureIC",
                    Self::PoleWeightedBalMultiRadix => "PoleWeighted_BAL_MultiRadix_PureIC",
                    Self::UnweightedBalMultiRadix => "Unweighted_BAL_MultiRadix_PureIC",
                }
            }
        }

        #[derive(Clone, Debug)]
        pub struct PureIcSolveReceipt {
            pub experiment: String,
            pub group_id: String,
            pub solve_id: String,
            pub solver_mode: String,
            pub tower_family: String,
            pub radix_shape: String,
            pub radices: Vec<usize>,
            pub p: u64,
            pub curve_a: u64,
            pub curve_b: u64,
            pub j_invariant: u64,
            pub order_n: u64,
            pub m: usize,
            pub v_size: usize,
            pub fb_size: usize,
            pub fb_sqrt_limit: f64,
            pub fb_gate_passed: bool,
            pub secret_x: u64,
            pub recovered_x: u64,
            pub verified_xg_eq_q: bool,
            pub stage0_ops: FieldOpCounts,
            pub stage0_ms: f64,
            pub total_cone_rows: usize,
            pub active_cone_rows: usize,
            pub cone_prune_pct: f64,
            pub rel_queries_total: usize,
            pub rel_hits: usize,
            pub rel_screened_unsat: usize,
            pub rel_fallbacks: usize,
            pub rel_solving_wdeg_max: u32,
            pub rel_max_cols: usize,
            pub rel_ops: FieldOpCounts,
            pub buchberger_spot_certs_verified: usize,
            pub wiedemann_krylov_iters: usize,
            pub wiedemann_restarts: usize,
            pub wiedemann_ops: FieldOpCounts,
            pub descent_queries_total: usize,
            pub descent_ops: FieldOpCounts,
            pub total_cold_ops: FieldOpCounts,
            pub rel_ms: f64,
            pub wiedemann_ms: f64,
            pub descent_ms: f64,
            pub total_cold_ms: f64,
        }

        impl PureIcSolveReceipt {
            pub fn to_json_obj(&self) -> JsonObj {
                let mut o = JsonObj::new();
                o.str("record_type", "study3_pure_ic_solve")
                    .str("experiment", &self.experiment)
                    .str("group_id", &self.group_id)
                    .str("solve_id", &self.solve_id)
                    .str("solver_mode", &self.solver_mode)
                    .str("tower_family", &self.tower_family)
                    .str("radix_shape", &self.radix_shape)
                    .usize_slice("radices", &self.radices)
                    .u64("p", self.p)
                    .u64("curve_a", self.curve_a)
                    .u64("curve_b", self.curve_b)
                    .u64("j_invariant", self.j_invariant)
                    .u64("order_n", self.order_n)
                    .usize("m", self.m)
                    .usize("v_size", self.v_size)
                    .usize("fb_size", self.fb_size)
                    .f64("fb_sqrt_limit", self.fb_sqrt_limit)
                    .bool("fb_gate_passed", self.fb_gate_passed)
                    .u64("secret_x", self.secret_x)
                    .u64("recovered_x", self.recovered_x)
                    .bool("verified_xg_eq_q", self.verified_xg_eq_q)
                    .obj("stage0_ops", self.stage0_ops.to_json_obj())
                    .f64("stage0_ms", self.stage0_ms)
                    .usize("total_cone_rows", self.total_cone_rows)
                    .usize("active_cone_rows", self.active_cone_rows)
                    .f64("cone_prune_pct", self.cone_prune_pct)
                    .usize("rel_queries_total", self.rel_queries_total)
                    .usize("rel_hits", self.rel_hits)
                    .usize("rel_screened_unsat", self.rel_screened_unsat)
                    .usize("rel_fallbacks", self.rel_fallbacks)
                    .u32("rel_solving_wdeg_max", self.rel_solving_wdeg_max)
                    .usize("rel_max_cols", self.rel_max_cols)
                    .obj("rel_ops", self.rel_ops.to_json_obj())
                    .usize(
                        "buchberger_spot_certs_verified",
                        self.buchberger_spot_certs_verified,
                    )
                    .usize("wiedemann_krylov_iters", self.wiedemann_krylov_iters)
                    .usize("wiedemann_restarts", self.wiedemann_restarts)
                    .obj("wiedemann_ops", self.wiedemann_ops.to_json_obj())
                    .usize("descent_queries_total", self.descent_queries_total)
                    .obj("descent_ops", self.descent_ops.to_json_obj())
                    .obj("total_cold_ops", self.total_cold_ops.to_json_obj())
                    .u64(
                        "total_cold_eq_muls_i30",
                        self.total_cold_ops.equiv_muls_i30(),
                    )
                    .u64("total_cold_eq_ops_i30", self.total_cold_ops.equiv_ops_i30())
                    .f64("rel_ms", self.rel_ms)
                    .f64("wiedemann_ms", self.wiedemann_ms)
                    .f64("descent_ms", self.descent_ms)
                    .f64("total_cold_ms", self.total_cold_ms);
                o
            }
        }

        struct RankTrackerModN {
            n_cols: usize,
            n_mod: u64,
            pivots: Vec<Option<Vec<u64>>>,
            rank: usize,
        }

        impl RankTrackerModN {
            fn new(n_cols: usize, n_mod: u64) -> Self {
                Self {
                    n_cols,
                    n_mod,
                    pivots: vec![None; n_cols],
                    rank: 0,
                }
            }

            fn insert_sparse(&mut self, sparse_row: &[(usize, u64)]) -> bool {
                let mut v = vec![0u64; self.n_cols];
                for &(c, val) in sparse_row {
                    v[c] = addm(v[c], val % self.n_mod, self.n_mod);
                }
                for c in 0..self.n_cols {
                    if v[c] == 0 {
                        continue;
                    }
                    if let Some(ref prow) = self.pivots[c] {
                        let factor = v[c];
                        for k in c..self.n_cols {
                            if prow[k] != 0 {
                                v[k] = subm(v[k], mulm(factor, prow[k], self.n_mod), self.n_mod);
                            }
                        }
                    } else {
                        let inv = invm(v[c], self.n_mod);
                        for slot in &mut v[c..self.n_cols] {
                            if *slot != 0 {
                                *slot = mulm(*slot, inv, self.n_mod);
                            }
                        }
                        self.pivots[c] = Some(v);
                        self.rank += 1;
                        return true;
                    }
                }
                false
            }
        }

        pub fn berlekamp_massey_mod_n(seq: &[u64], n: u64, ops: &mut FieldOpCounts) -> Vec<u64> {
            let mut c = vec![1u64];
            let mut b = vec![1u64];
            let mut l = 0usize;
            let mut m_step = 1usize;
            let mut b_disc = 1u64;

            for idx in 0..seq.len() {
                let mut d = seq[idx] % n;
                for i in 1..=l {
                    if c[i] != 0 && seq[idx - i] != 0 {
                        ops.muls += 1;
                        ops.adds += 1;
                        d = addm(d, mulm(c[i], seq[idx - i], n), n);
                    }
                }
                if d == 0 {
                    m_step += 1;
                } else if 2 * l <= idx {
                    let t_prev = c.clone();
                    let need_len = c.len().max(b.len() + m_step);
                    c.resize(need_len, 0);
                    ops.invs += 1;
                    ops.muls += 1;
                    let coef = mulm(d, invm(b_disc, n), n);
                    for (bi_idx, &bv) in b.iter().enumerate() {
                        if bv != 0 {
                            ops.muls += 1;
                            ops.adds += 1;
                            c[bi_idx + m_step] = subm(c[bi_idx + m_step], mulm(coef, bv, n), n);
                        }
                    }
                    l = idx + 1 - l;
                    b = t_prev;
                    b_disc = d;
                    m_step = 1;
                } else {
                    let need_len = c.len().max(b.len() + m_step);
                    c.resize(need_len, 0);
                    ops.invs += 1;
                    ops.muls += 1;
                    let coef = mulm(d, invm(b_disc, n), n);
                    for (bi_idx, &bv) in b.iter().enumerate() {
                        if bv != 0 {
                            ops.muls += 1;
                            ops.adds += 1;
                            c[bi_idx + m_step] = subm(c[bi_idx + m_step], mulm(coef, bv, n), n);
                        }
                    }
                    m_step += 1;
                }
            }
            while c.len() > 1 && *c.last().unwrap() == 0 {
                c.pop();
            }
            c
        }

        pub fn sparse_wiedemann_solve_mod_n(
            rows: &[Vec<(usize, u64)>],
            rhs: &[u64],
            b_cols: usize,
            n: u64,
            seed: u64,
        ) -> Result<(Vec<u64>, usize, usize, FieldOpCounts), String> {
            assert_eq!(rows.len(), rhs.len());
            assert!(b_cols >= 1 && rows.len() >= b_cols);

            let mut rng = SplitMix64::new(seed ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let mut ops = FieldOpCounts::default();
            let mut total_krylov = 0usize;

            let apply_w =
                |v: &[u64], d1: &[u64], d2: &[u64], ops_cnt: &mut FieldOpCounts| -> Vec<u64> {
                    let mut out = vec![0u64; b_cols];
                    for (r_idx, r_entries) in rows.iter().enumerate() {
                        let mut dot = 0u64;
                        for &(col, val) in r_entries {
                            if v[col] != 0 && val != 0 {
                                ops_cnt.muls += 1;
                                ops_cnt.adds += 1;
                                dot = addm(dot, mulm(val, v[col], n), n);
                            }
                        }
                        if dot != 0 {
                            ops_cnt.muls += 1;
                            let scaled = mulm(d1[r_idx], dot, n);
                            for &(col, val) in r_entries {
                                if val != 0 {
                                    ops_cnt.muls += 1;
                                    ops_cnt.adds += 1;
                                    out[col] = addm(out[col], mulm(val, scaled, n), n);
                                }
                            }
                        }
                    }
                    for c in 0..b_cols {
                        if out[c] != 0 {
                            ops_cnt.muls += 1;
                            out[c] = mulm(d2[c], out[c], n);
                        }
                    }
                    out
                };

            for restart in 0..32usize {
                let d1: Vec<u64> = (0..rows.len()).map(|_| rng.range(1, n)).collect();
                let d2: Vec<u64> = (0..b_cols).map(|_| rng.range(1, n)).collect();
                let u_proj: Vec<u64> = (0..b_cols).map(|_| rng.range(1, n)).collect();

                let mut b_vec = vec![0u64; b_cols];
                for (r_idx, r_entries) in rows.iter().enumerate() {
                    if rhs[r_idx] == 0 {
                        continue;
                    }
                    ops.muls += 1;
                    let dr = mulm(d1[r_idx], rhs[r_idx] % n, n);
                    for &(col, val) in r_entries {
                        ops.muls += 1;
                        ops.adds += 1;
                        b_vec[col] = addm(b_vec[col], mulm(val, dr, n), n);
                    }
                }
                for c in 0..b_cols {
                    ops.muls += 1;
                    b_vec[c] = mulm(d2[c], b_vec[c], n);
                }

                let k_len = 2 * b_cols + 4;
                let mut seq = Vec::with_capacity(k_len);
                let mut cur = b_vec.clone();
                for step in 0..k_len {
                    let mut proj = 0u64;
                    for c in 0..b_cols {
                        ops.muls += 1;
                        ops.adds += 1;
                        proj = addm(proj, mulm(u_proj[c], cur[c], n), n);
                    }
                    seq.push(proj);
                    if step + 1 < k_len {
                        cur = apply_w(&cur, &d1, &d2, &mut ops);
                        total_krylov += 1;
                    }
                }

                let c_poly = berlekamp_massey_mod_n(&seq, n, &mut ops);
                let deg_l = c_poly.len() - 1;
                if deg_l == 0 {
                    continue;
                }
                let c_last = c_poly[deg_l] % n;
                if c_last == 0 {
                    continue;
                }

                let mut y_acc = vec![0u64; b_cols];
                let mut w_pow_b = b_vec;
                for j in 0..deg_l {
                    let coef = c_poly[deg_l - 1 - j] % n;
                    if coef != 0 {
                        for idx in 0..b_cols {
                            if w_pow_b[idx] != 0 {
                                ops.muls += 1;
                                ops.adds += 1;
                                y_acc[idx] = addm(y_acc[idx], mulm(coef, w_pow_b[idx], n), n);
                            }
                        }
                    }
                    if j + 1 < deg_l {
                        w_pow_b = apply_w(&w_pow_b, &d1, &d2, &mut ops);
                        total_krylov += 1;
                    }
                }
                ops.invs += 1;
                let scale = negm(invm(c_last, n), n);
                let x_cand: Vec<u64> = y_acc
                    .into_iter()
                    .map(|v| {
                        ops.muls += 1;
                        mulm(v, scale, n)
                    })
                    .collect();

                let all_ok = rows.iter().enumerate().all(|(ri, r_entries)| {
                    let mut dot = 0u64;
                    for &(col, val) in r_entries {
                        ops.muls += 1;
                        ops.adds += 1;
                        dot = addm(dot, mulm(val, x_cand[col], n), n);
                    }
                    dot == (rhs[ri] % n)
                });
                if all_ok {
                    return Ok((x_cand, total_krylov, restart, ops));
                }
            }
            Err(format!(
                "Sparse Wiedemann failed to converge after 32 restarts (cols={b_cols}, rows={})",
                rows.len()
            ))
        }

        #[allow(clippy::too_many_arguments)]
        pub fn run_cold_pure_ic_solve(
            experiment: &str,
            group_id: &str,
            solve_id: &str,
            curve: &CurveFp,
            gen_g: AffinePt,
            tower: &MultiRadixTower,
            solver_mode: PureIcSolverMode,
            m: usize,
            secret_x: u64,
            seed: u64,
        ) -> Result<PureIcSolveReceipt, String> {
            let t_total = Instant::now();
            curve.assert_rules();
            assert_eq!(curve.p, tower.p);
            assert!(m >= 2);
            let n = curve.order_n;
            assert!(secret_x > 0 && secret_x < n);

            // Stage 0: Factor base construction & strict sub-sqrt gate + Cone compilation (if Cone mode)
            let t_s0 = Instant::now();
            let fb_pts = tower.factor_base_lifts(curve);
            let b_cols = fb_pts.len();
            let fb_sqrt_limit = 0.45 * (n as f64).sqrt();
            if b_cols == 0 || (b_cols as f64) >= fb_sqrt_limit {
                return Err(format!(
                    "Factor-base sub-sqrt gate failed: |B|={b_cols} not in (0, {fb_sqrt_limit:.2})"
                ));
            }
            if b_cols < m {
                return Err(format!("need |B|={b_cols} >= m={m}"));
            }

            let mut fb_index: HashMap<u64, (usize, u64)> = HashMap::with_capacity(b_cols);
            for (idx, &pt) in fb_pts.iter().enumerate() {
                fb_index.insert(pt.x, (idx, pt.y));
            }

            let mut stage0_ops = FieldOpCounts::default();
            let mut total_cone_rows = 0usize;
            let mut active_cone_rows = 0usize;
            let mut cone_prune_pct = 0.0f64;

            let sym_bundle = if solver_mode == PureIcSolverMode::SymRrMultiRadixCseCone {
                let param = build_sym_rr_for_fp64_tower(curve, tower, m)?;
                let learn_cfg = ConeLearnConfig {
                    budget: Some(Duration::from_secs(60)),
                    ..Default::default()
                };
                let mut train_rng = SplitMix64::new(seed ^ 0x5452_4149_4E30 ^ curve.p ^ (m as u64));
                let mut learned = None;
                let use_1pt = tower.total_v() >= 12 && m >= 4;
                for _ in 0..128 {
                    let k0 = train_rng.range(2, n);
                    let r0 = curve.mul(gen_g, k0);
                    if r0.infinity || tower.v_abscissae.binary_search(&r0.x).is_ok() {
                        continue;
                    }
                    if use_1pt {
                        match learn_raw_f4_trace_with_ops(&param, r0.x, r0.y, &learn_cfg) {
                            Ok(raw) => {
                                stage0_ops.add_assign(raw.learn_ops);
                                learned = Some(raw);
                                break;
                            }
                            Err((_, failed_ops)) => {
                                stage0_ops.add_assign(failed_ops);
                            }
                        }
                    } else {
                        let k1 = train_rng.range(2, n);
                        let r1 = curve.mul(gen_g, k1);
                        if r1.infinity || r0 == r1 || tower.v_abscissae.binary_search(&r1.x).is_ok()
                        {
                            continue;
                        }
                        match learn_raw_f4_trace_2pt_with_ops(
                            &param, r0.x, r0.y, r1.x, r1.y, &learn_cfg,
                        ) {
                            Ok(raw) => {
                                stage0_ops.add_assign(raw.learn_ops);
                                learned = Some(raw);
                                break;
                            }
                            Err((_, failed_ops)) => {
                                stage0_ops.add_assign(failed_ops);
                            }
                        }
                    }
                }
                let raw_trace = learned
                    .ok_or_else(|| "failed to learn generic 2-point Sym_RR F4 trace".to_string())?;
                let min_cone = compile_minimal_refutation_cone(&raw_trace);
                drop(raw_trace);
                total_cone_rows = min_cone.stats.total_macaulay_rows;
                active_cone_rows = min_cone.stats.active_cone_rows;
                cone_prune_pct = min_cone.stats.cone_row_prune_pct;
                let cse_slp = compile_cse_compressed_cone(&min_cone);
                drop(min_cone);
                let ws = CseReplayWorkspace::for_cse_slp(&cse_slp);
                Some((param, cse_slp, ws))
            } else {
                None
            };
            let stage0_ms = t_s0.elapsed().as_secs_f64() * 1e3;

            // Stage 1: Cold Algebraic Relation Collection
            // Keyed strictly on `(seed, curve.p, m)` so ALL `|V|` values and ALL radix splits on `(E/F_p, m)`
            // walk the BIT-FOR-BIT IDENTICAL sequence of candidate curve points `[a_k]G`!
            let t_rel = Instant::now();
            let mut rng =
                SplitMix64::new(seed ^ (curve.p << 16) ^ ((m as u64) << 40) ^ 0xA16E_B4A1);
            let target_rows = b_cols + 6;
            let mut tracker = RankTrackerModN::new(b_cols, n);
            let mut rows: Vec<Vec<(usize, u64)>> = Vec::with_capacity(target_rows);
            let mut rhs: Vec<u64> = Vec::with_capacity(target_rows);

            let mut rel_queries_total = 0usize;
            let mut rel_hits = 0usize;
            let mut rel_screened_unsat = 0usize;
            let mut rel_fallbacks = 0usize;
            let mut rel_solving_wdeg_max = 0u32;
            let mut rel_max_cols = 0usize;
            let mut rel_ops = FieldOpCounts::default();
            let mut spot_certs = 0usize;

            let f4_cfg_plain = F4Config {
                budget: Some(Duration::from_secs(30)),
                parallel_la: false,
                record_unsat_cert: false,
                ..Default::default()
            };
            let f4_cfg_cert = F4Config {
                budget: Some(Duration::from_secs(30)),
                parallel_la: false,
                record_unsat_cert: true,
                ..Default::default()
            };

            let max_attempts = (n as usize).saturating_mul(16).clamp(2_000, 350_000);
            let mut sym_bundle = sym_bundle;

            for _attempt in 0..max_attempts {
                if rows.len() >= target_rows && tracker.rank == b_cols {
                    break;
                }
                let a_scalar = rng.range(1, n);
                let cand_pt = curve.mul(gen_g, a_scalar);
                if cand_pt.infinity
                    || cand_pt.y == 0
                    || tower.v_abscissae.binary_search(&cand_pt.x).is_ok()
                {
                    continue;
                }
                rel_queries_total += 1;

                let lifted_opt: Option<Vec<(AffinePt, i32)>> = match solver_mode {
                    PureIcSolverMode::SymRrMultiRadixCseCone => {
                        let (ref param, ref cse_slp, ref mut ws) = sym_bundle.as_mut().unwrap();
                        let (verdict, c_ops) = replay_cse_cone(cse_slp, ws, cand_pt.x, cand_pt.y);
                        rel_ops.add_assign(c_ops);
                        rel_solving_wdeg_max =
                            rel_solving_wdeg_max.max(cse_slp.cone_stats.refutation_w_deg);
                        rel_max_cols = rel_max_cols.max(cse_slp.max_step_cols);

                        match verdict {
                            ReplayVerdict::CertifiedUnsat { .. } => {
                                rel_screened_unsat += 1;
                                None
                            }
                            ReplayVerdict::NeedsFallback(_) => {
                                rel_fallbacks += 1;
                                let eqs =
                                    instantiate_sym_rr_mpolys_fp64(param, cand_pt, &mut rel_ops);
                                let want_cert = spot_certs < 4;
                                let cfg = if want_cert {
                                    &f4_cfg_cert
                                } else {
                                    &f4_cfg_plain
                                };
                                let res = f4_solve_wgrevlex(&eqs, &param.weights, curve.p, cfg);
                                rel_ops.muls += res.metrics.f4_field_ops;
                                rel_ops.adds += res.metrics.f4_field_ops;
                                rel_ops.invs += res.metrics.inv_count;
                                rel_solving_wdeg_max =
                                    rel_solving_wdeg_max.max(res.metrics.wdegree_reached);
                                rel_max_cols = rel_max_cols.max(res.metrics.max_cols);

                                if res.metrics.timed_out || res.metrics.capped {
                                    return Err(format!(
                                        "Sym_RR fallback F4 timed out={} capped={} reason={}",
                                        res.metrics.timed_out,
                                        res.metrics.capped,
                                        res.metrics.cap_reason
                                    ));
                                }
                                if want_cert {
                                    let rep = certify_groebner_basis(
                                        &eqs,
                                        &res.basis,
                                        res.unsat_cert.as_ref(),
                                        &param.weights,
                                        curve.p,
                                        CertPruneMode::FirstCriterionOnly,
                                    );
                                    assert!(
                                        rep.buchberger_certified && rep.pairs_chain_skipped == 0,
                                        "Sym_RR Pure-IC spot Buchberger cert failed"
                                    );
                                    rel_ops.muls += rep.cert_field_ops;
                                    spot_certs += 1;
                                }
                                if res.metrics.inconsistent {
                                    None
                                } else {
                                    let mut vops = 0u64;
                                    let (_qd, sols) = extract_fp_solutions_from_gb(
                                        &res.basis,
                                        param.n_vars,
                                        &param.weights,
                                        curve.p,
                                        &mut vops,
                                    );
                                    rel_ops.muls += vops;
                                    rel_ops.adds += vops / 2;
                                    let mut found = None;
                                    for sol in &sols {
                                        if let Ok(pts) = extract_curve_points_sym_rr_fp64(
                                            param,
                                            curve,
                                            tower,
                                            cand_pt,
                                            sol,
                                            &mut rel_ops,
                                        ) {
                                            let signed: Vec<(AffinePt, i32)> = pts
                                                .into_iter()
                                                .map(|pt| {
                                                    let &(_, y_can) = fb_index.get(&pt.x).unwrap();
                                                    if pt.y == y_can {
                                                        (AffinePt::new(pt.x, y_can), 1)
                                                    } else {
                                                        (AffinePt::new(pt.x, y_can), -1)
                                                    }
                                                })
                                                .collect();
                                            found = Some(signed);
                                            break;
                                        }
                                    }
                                    found
                                }
                            }
                        }
                    }
                    PureIcSolverMode::PoleWeightedBalMultiRadix
                    | PureIcSolverMode::UnweightedBalMultiRadix => {
                        let grading = if solver_mode == PureIcSolverMode::PoleWeightedBalMultiRadix
                        {
                            GradingKind::PoleWeightedAuxFirst
                        } else {
                            GradingKind::UnweightedGrevlex
                        };
                        let pres = if m >= 3 {
                            PresentationKind::BalRootSlopeQuad
                        } else {
                            PresentationKind::RawChain
                        };
                        let sys = build_multiradix_pkm_system(
                            curve,
                            tower,
                            pres,
                            grading,
                            ControlKind::Tower,
                            m,
                            cand_pt,
                            None,
                            0,
                        )?;
                        let want_cert = spot_certs < 4;
                        let cfg = if want_cert {
                            &f4_cfg_cert
                        } else {
                            &f4_cfg_plain
                        };
                        let res = f4_solve_wgrevlex(&sys.eqs, &sys.weights, curve.p, cfg);
                        rel_ops.muls += res.metrics.f4_field_ops;
                        rel_ops.adds += res.metrics.f4_field_ops;
                        rel_ops.invs += res.metrics.inv_count;
                        rel_solving_wdeg_max =
                            rel_solving_wdeg_max.max(res.metrics.wdegree_reached);
                        rel_max_cols = rel_max_cols.max(res.metrics.max_cols);

                        if res.metrics.timed_out || res.metrics.capped {
                            return Err(format!("Explicit-leaf F4 timed out/capped in {solve_id}"));
                        }
                        if want_cert {
                            let rep = certify_groebner_basis(
                                &sys.eqs,
                                &res.basis,
                                res.unsat_cert.as_ref(),
                                &sys.weights,
                                curve.p,
                                CertPruneMode::FirstCriterionOnly,
                            );
                            assert!(
                                rep.buchberger_certified && rep.pairs_chain_skipped == 0,
                                "Explicit-leaf Pure-IC spot Buchberger cert failed"
                            );
                            rel_ops.muls += rep.cert_field_ops;
                            spot_certs += 1;
                        }
                        if res.metrics.inconsistent {
                            rel_screened_unsat += 1;
                            None
                        } else {
                            let mut vops = 0u64;
                            let (_qd, sols) = extract_fp_solutions_from_gb(
                                &res.basis,
                                sys.n_vars,
                                &sys.weights,
                                curve.p,
                                &mut vops,
                            );
                            rel_ops.muls += vops;
                            rel_ops.adds += vops / 2;
                            let mut found = None;
                            for sol in &sols {
                                if let Some(lifted) =
                                    verify_and_lift_solution_on_curve(curve, tower, &sys, sol)
                                {
                                    found = Some(lifted);
                                    break;
                                }
                            }
                            found
                        }
                    }
                };

                let Some(signed_pts) = lifted_opt else {
                    continue;
                };

                let mut col_acc: HashMap<usize, u64> = HashMap::new();
                let mut valid = true;
                for (pt, sgn) in signed_pts {
                    let Some(&(col_idx, y_can)) = fb_index.get(&pt.x) else {
                        valid = false;
                        break;
                    };
                    let eff_sign = if pt.y == y_can {
                        sgn
                    } else if pt.y == negm(y_can, curve.p) {
                        -sgn
                    } else {
                        valid = false;
                        break;
                    };
                    let delta = if eff_sign > 0 { 1u64 } else { n - 1 };
                    let entry = col_acc.entry(col_idx).or_insert(0);
                    *entry = addm(*entry, delta, n);
                }
                if !valid {
                    continue;
                }
                let mut sparse_row: Vec<(usize, u64)> =
                    col_acc.into_iter().filter(|&(_, v)| v != 0).collect();
                if sparse_row.is_empty() {
                    continue;
                }
                sparse_row.sort_unstable_by_key(|&(c, _)| c);

                rel_hits += 1;
                if rows.len() < target_rows || tracker.rank < b_cols {
                    let indep = tracker.insert_sparse(&sparse_row);
                    if indep || rows.len() < target_rows {
                        rows.push(sparse_row);
                        rhs.push(a_scalar % n);
                    }
                }
            }

            if tracker.rank < b_cols {
                return Err(format!(
            "relation matrix rank {} < |B|={b_cols} after {rel_queries_total} queries ({solve_id})",
            tracker.rank
        ));
            }
            let rel_ms = t_rel.elapsed().as_secs_f64() * 1e3;

            // Stage 2: Preconditioned Black-Box Sparse Scalar Wiedemann + Berlekamp-Massey mod `n`
            let t_la = Instant::now();
            let (fb_logs, krylov_iters, restarts, wiedemann_ops) =
                sparse_wiedemann_solve_mod_n(&rows, &rhs, b_cols, n, seed ^ 0x5749_4544)?;
            let wiedemann_ms = t_la.elapsed().as_secs_f64() * 1e3;

            for (idx, &fb_pt) in fb_pts.iter().enumerate() {
                assert_eq!(
                    curve.mul(gen_g, fb_logs[idx]),
                    fb_pt,
                    "Wiedemann factor-base log mismatch at col {idx}"
                );
            }

            // Stage 3: Cold Algebraic Target Descent (`Q + [w]G = sum s_i B_i`) + `[x]G == Q` Verification
            let t_desc = Instant::now();
            let target_q = curve.mul(gen_g, secret_x);
            let mut desc_rng =
                SplitMix64::new(seed ^ (curve.p << 20) ^ ((m as u64) << 44) ^ 0xD35C_E470);
            let mut descent_queries_total = 0usize;
            let mut descent_ops = FieldOpCounts::default();
            let mut recovered_x: Option<u64> = None;

            for _ in 0..max_attempts {
                let w_blind = desc_rng.range(1, n);
                let blinded = curve.add(target_q, curve.mul(gen_g, w_blind));
                if blinded.infinity || blinded.y == 0 {
                    continue;
                }
                if let Some(&(col_idx, y_can)) = fb_index.get(&blinded.x) {
                    let log_b = if blinded.y == y_can {
                        fb_logs[col_idx]
                    } else {
                        negm(fb_logs[col_idx], n)
                    };
                    recovered_x = Some(subm(log_b, w_blind, n));
                    break;
                }
                descent_queries_total += 1;

                let lifted_opt: Option<Vec<(AffinePt, i32)>> = match solver_mode {
                    PureIcSolverMode::SymRrMultiRadixCseCone => {
                        let (ref param, ref cse_slp, ref mut ws) = sym_bundle.as_mut().unwrap();
                        let (verdict, c_ops) = replay_cse_cone(cse_slp, ws, blinded.x, blinded.y);
                        descent_ops.add_assign(c_ops);
                        match verdict {
                            ReplayVerdict::CertifiedUnsat { .. } => None,
                            ReplayVerdict::NeedsFallback(_) => {
                                let eqs = instantiate_sym_rr_mpolys_fp64(
                                    param,
                                    blinded,
                                    &mut descent_ops,
                                );
                                let res =
                                    f4_solve_wgrevlex(&eqs, &param.weights, curve.p, &f4_cfg_plain);
                                descent_ops.muls += res.metrics.f4_field_ops;
                                descent_ops.adds += res.metrics.f4_field_ops;
                                descent_ops.invs += res.metrics.inv_count;
                                if res.metrics.inconsistent
                                    || res.metrics.timed_out
                                    || res.metrics.capped
                                {
                                    None
                                } else {
                                    let mut vops = 0u64;
                                    let (_qd, sols) = extract_fp_solutions_from_gb(
                                        &res.basis,
                                        param.n_vars,
                                        &param.weights,
                                        curve.p,
                                        &mut vops,
                                    );
                                    descent_ops.muls += vops;
                                    descent_ops.adds += vops / 2;
                                    let mut found = None;
                                    for sol in &sols {
                                        if let Ok(pts) = extract_curve_points_sym_rr_fp64(
                                            param,
                                            curve,
                                            tower,
                                            blinded,
                                            sol,
                                            &mut descent_ops,
                                        ) {
                                            let signed: Vec<(AffinePt, i32)> = pts
                                                .into_iter()
                                                .map(|pt| {
                                                    let &(_, y_can) = fb_index.get(&pt.x).unwrap();
                                                    if pt.y == y_can {
                                                        (AffinePt::new(pt.x, y_can), 1)
                                                    } else {
                                                        (AffinePt::new(pt.x, y_can), -1)
                                                    }
                                                })
                                                .collect();
                                            found = Some(signed);
                                            break;
                                        }
                                    }
                                    found
                                }
                            }
                        }
                    }
                    PureIcSolverMode::PoleWeightedBalMultiRadix
                    | PureIcSolverMode::UnweightedBalMultiRadix => {
                        let grading = if solver_mode == PureIcSolverMode::PoleWeightedBalMultiRadix
                        {
                            GradingKind::PoleWeightedAuxFirst
                        } else {
                            GradingKind::UnweightedGrevlex
                        };
                        let pres = if m >= 3 {
                            PresentationKind::BalRootSlopeQuad
                        } else {
                            PresentationKind::RawChain
                        };
                        let sys = build_multiradix_pkm_system(
                            curve,
                            tower,
                            pres,
                            grading,
                            ControlKind::Tower,
                            m,
                            blinded,
                            None,
                            0,
                        )?;
                        let res = f4_solve_wgrevlex(&sys.eqs, &sys.weights, curve.p, &f4_cfg_plain);
                        descent_ops.muls += res.metrics.f4_field_ops;
                        descent_ops.adds += res.metrics.f4_field_ops;
                        descent_ops.invs += res.metrics.inv_count;
                        if res.metrics.inconsistent || res.metrics.timed_out || res.metrics.capped {
                            None
                        } else {
                            let mut vops = 0u64;
                            let (_qd, sols) = extract_fp_solutions_from_gb(
                                &res.basis,
                                sys.n_vars,
                                &sys.weights,
                                curve.p,
                                &mut vops,
                            );
                            descent_ops.muls += vops;
                            descent_ops.adds += vops / 2;
                            let mut found = None;
                            for sol in &sols {
                                if let Some(lifted) =
                                    verify_and_lift_solution_on_curve(curve, tower, &sys, sol)
                                {
                                    found = Some(lifted);
                                    break;
                                }
                            }
                            found
                        }
                    }
                };

                if let Some(signed_pts) = lifted_opt {
                    let mut sum_log = 0u64;
                    let mut ok = true;
                    for (pt, sgn) in signed_pts {
                        let Some(&(col_idx, y_can)) = fb_index.get(&pt.x) else {
                            ok = false;
                            break;
                        };
                        let eff_sign = if pt.y == y_can { sgn } else { -sgn };
                        let term = if eff_sign > 0 {
                            fb_logs[col_idx]
                        } else {
                            negm(fb_logs[col_idx], n)
                        };
                        sum_log = addm(sum_log, term, n);
                    }
                    if ok {
                        recovered_x = Some(subm(sum_log, w_blind, n));
                        break;
                    }
                }
            }

            let x_rec = recovered_x
                .ok_or_else(|| format!("target descent failed in Pure-IC solve {solve_id}"))?;
            let descent_ms = t_desc.elapsed().as_secs_f64() * 1e3;
            let verified = curve.mul(gen_g, x_rec) == target_q && x_rec == secret_x;
            assert!(
                verified,
                "Pure-IC verification failed: [{x_rec}]G != Q (secret_x={secret_x})"
            );

            let mut total_cold_ops = FieldOpCounts::default();
            total_cold_ops.add_assign(stage0_ops);
            total_cold_ops.add_assign(rel_ops);
            total_cold_ops.add_assign(wiedemann_ops);
            total_cold_ops.add_assign(descent_ops);
            let total_cold_ms = t_total.elapsed().as_secs_f64() * 1e3;

            Ok(PureIcSolveReceipt {
                experiment: experiment.to_string(),
                group_id: group_id.to_string(),
                solve_id: solve_id.to_string(),
                solver_mode: solver_mode.name().to_string(),
                tower_family: tower.family.name().to_string(),
                radix_shape: tower.shape_label(),
                radices: tower.radices.clone(),
                p: curve.p,
                curve_a: curve.a,
                curve_b: curve.b,
                j_invariant: curve.j_invariant,
                order_n: n,
                m,
                v_size: tower.total_v(),
                fb_size: b_cols,
                fb_sqrt_limit,
                fb_gate_passed: true,
                secret_x,
                recovered_x: x_rec,
                verified_xg_eq_q: verified,
                stage0_ops,
                stage0_ms,
                total_cone_rows,
                active_cone_rows,
                cone_prune_pct,
                rel_queries_total,
                rel_hits,
                rel_screened_unsat,
                rel_fallbacks,
                rel_solving_wdeg_max,
                rel_max_cols,
                rel_ops,
                buchberger_spot_certs_verified: spot_certs,
                wiedemann_krylov_iters: krylov_iters,
                wiedemann_restarts: restarts,
                wiedemann_ops,
                descent_queries_total,
                descent_ops,
                total_cold_ops,
                rel_ms,
                wiedemann_ms,
                descent_ms,
                total_cold_ms,
            })
        }
    }

    pub mod sym_rr_cone {
        //! Generalized Multi-Radix Symmetric Riemann-Roch Pole-Weighted Quotient (`Sym_RR_MultiRadix`)
        //! + Stage-0 Learn-Once F4 Trace (`RawF4Trace`) + Backward-Reachability Minimal Active Cone (`MinimalConeSLP`)
        //! + Cost-Guided Wavefront-Batched CSE Active-Cone Compiler & Guarded Replay (`CseCompressedConeSLP`)
        //!   over Generic `ConeField` (`Fp64Field` for 32-Bit Primes AND `Fp256Field` for Real 256-Bit NIST P-256!).

        use std::cmp::Ordering;
        use std::time::{Duration, Instant};

        use super::curve_safety::{AffinePt, CurveFp};
        use super::f4_engine::{
            extract_cone_field_solutions, finalize_mono_hash, gm_update, wf4_solve_cone_field,
            CritPair, FastMap, Mono32W, MonoInterner, MAX_VARS,
        };
        use super::fp::{
            addm, invm, montgomery_batch_inv_counted, mulm, negm, subm, up_divrem, up_eval,
            upoly_divrem_counted, upoly_eval, upoly_mul_counted, upoly_sub, ConeField,
            FieldOpCounts, Fp64Field, MPoly, ParamMPoly, ParamPoly, UPolyFp,
        };
        use super::fp256::{
            eval_dickson_d_p256, AffinePt256, CurveP256, Fp256, Fp256Field, MultiRadixTowerP256,
        };
        use super::json_sha::ThrottledRssMonitor;
        use super::multiradix_systems::{eval_dickson_d, format_radix_label, MultiRadixTower};

        pub const NONE_U32: u32 = u32::MAX;
        pub const TAG_FREE_BIT: u32 = 0x8000_0000;
        pub const TAG_GUARD_ZERO: u32 = 0x4000_0000;

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum SymVarRole {
            ElemSymE(usize), // e_k (1 <= k <= m), leaf weight k, RR pole weight 2*k
            CoreA(usize),
            CoreB(usize),
        }

        pub fn rr_pole_weights_for_roles(m: usize, roles: &[SymVarRole]) -> Vec<u32> {
            roles
                .iter()
                .map(|role| match *role {
                    SymVarRole::ElemSymE(k) => (2 * k) as u32,
                    SymVarRole::CoreA(i) => {
                        if m % 2 == 1 {
                            let d = m.div_ceil(2);
                            (2 * (d - i)) as u32
                        } else {
                            let d = m / 2;
                            (2 * (d - i) + 1) as u32
                        }
                    }
                    SymVarRole::CoreB(j) => {
                        if m % 2 == 1 {
                            let d = m.div_ceil(2);
                            (2 * (d - 1 - j) - 1) as u32
                        } else {
                            let d = m / 2;
                            (2 * (d - 1 - j)) as u32
                        }
                    }
                })
                .collect()
        }

        pub fn elem_sym_pole_weights(m: usize) -> Vec<u32> {
            let roles: Vec<SymVarRole> = (1..=m).map(SymVarRole::ElemSymE).collect();
            rr_pole_weights_for_roles(m, &roles)
        }

        fn transformed_cubic_generic<F: ConeField>(
            fld: &F,
            curve_a: F::Elem,
            curve_b: F::Elem,
            alpha: F::Elem,
            beta: F::Elem,
        ) -> [F::Elem; 4] {
            let three = fld.from_u64(3);
            let a2 = fld.mul(alpha, alpha);
            let a3 = fld.mul(a2, alpha);
            let b2 = fld.mul(beta, beta);
            let b3 = fld.mul(b2, beta);
            let c3 = a3;
            let c2 = fld.mul(three, fld.mul(a2, beta));
            let c1 = fld.add(fld.mul(three, fld.mul(alpha, b2)), fld.mul(curve_a, alpha));
            let c0 = fld.add(fld.add(b3, fld.mul(curve_a, beta)), curve_b);
            [c0, c1, c2, c3]
        }

        fn p_spx_trim<E: Copy + PartialEq + std::fmt::Debug + Default + Send + Sync + 'static>(
            a: &mut Vec<ParamMPoly<E>>,
        ) {
            while a.last().is_some_and(ParamMPoly::is_zero) {
                a.pop();
            }
        }

        fn p_spx_coeff<E: Copy + PartialEq + std::fmt::Debug + Default + Send + Sync + 'static>(
            a: &[ParamMPoly<E>],
            idx: usize,
            n_vars: usize,
        ) -> ParamMPoly<E> {
            a.get(idx)
                .cloned()
                .unwrap_or_else(|| ParamMPoly::zero(n_vars))
        }

        fn p_spx_sub<F: ConeField>(
            a: &[ParamMPoly<F::Elem>],
            b: &[ParamMPoly<F::Elem>],
            n_vars: usize,
            fld: &F,
        ) -> Vec<ParamMPoly<F::Elem>> {
            let len = a.len().max(b.len());
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                out.push(p_spx_coeff(a, i, n_vars).sub(&p_spx_coeff(b, i, n_vars), fld));
            }
            p_spx_trim(&mut out);
            out
        }

        fn p_spx_mul<F: ConeField>(
            a: &[ParamMPoly<F::Elem>],
            b: &[ParamMPoly<F::Elem>],
            n_vars: usize,
            w_cubic: &[F::Elem; 4],
            fld: &F,
        ) -> Vec<ParamMPoly<F::Elem>> {
            if a.is_empty() || b.is_empty() {
                return Vec::new();
            }
            let mut out = vec![ParamMPoly::zero(n_vars); a.len() + b.len() - 1];
            for (i, ca) in a.iter().enumerate() {
                if ca.is_zero() {
                    continue;
                }
                for (j, cb) in b.iter().enumerate() {
                    if !cb.is_zero() {
                        let prod = ca.mul(cb, w_cubic, fld);
                        out[i + j] = out[i + j].add(&prod, fld);
                    }
                }
            }
            p_spx_trim(&mut out);
            out
        }

        /// Reduce a polynomial `poly(Z)` in `F[e_1..e_m][Z]` modulo `M(Z) = Z^m - e_1 Z^{m-1} + ... + (-1)^m e_m`
        /// where variables `0..m` are `(e_1, ..., e_m)`!
        fn p_spx_rem_mod_elem_sym<F: ConeField>(
            mut poly: Vec<ParamMPoly<F::Elem>>,
            e_vars: &[ParamMPoly<F::Elem>], // e_vars[0] = e_1, ..., e_vars[m-1] = e_m
            m: usize,
            _n_vars: usize,
            w_cubic: &[F::Elem; 4],
            fld: &F,
        ) -> Vec<ParamMPoly<F::Elem>> {
            p_spx_trim(&mut poly);
            while poly.len() > m {
                let deg_d = poly.len() - 1;
                let top = poly.pop().unwrap();
                if !top.is_zero() {
                    let shift = deg_d - m;
                    // Z^m == e_1 Z^{m-1} - e_2 Z^{m-2} + ... - (-1)^m e_m
                    // i.e. coeff of Z^{m - k} in (Z^m - M(Z)) is `(-1)^{k-1} e_k`!
                    for k in 1..=m {
                        let prod = top.mul(&e_vars[k - 1], w_cubic, fld);
                        let idx = shift + (m - k);
                        if k % 2 == 1 {
                            poly[idx] = poly[idx].add(&prod, fld);
                        } else {
                            poly[idx] = poly[idx].sub(&prod, fld);
                        }
                    }
                }
                p_spx_trim(&mut poly);
            }
            poly
        }

        /// Compose a multi-radix Dickson tower `radices = [d_0, d_1, ..., d_{L-1}]` (`|V| = prod d_l`)
        /// modulo `M(Z) = Z^m - e_1 Z^{m-1} + ... + (-1)^m e_m` given explicit `e_polys = [e_1, ..., e_m]`.
        pub fn dickson_multiradix_mod_epolys<F: ConeField>(
            fld: &F,
            radices: &[usize],
            c_top: F::Elem,
            e_polys: &[ParamMPoly<F::Elem>],
            n_vars: usize,
            w_cubic: &[F::Elem; 4],
        ) -> Vec<ParamMPoly<F::Elem>> {
            let m = e_polys.len();
            assert!(m >= 2 && !radices.is_empty());
            let two_const = vec![ParamMPoly::constant(n_vars, fld.from_u64(2), fld)];

            let mut cur_p = vec![
                ParamMPoly::zero(n_vars),
                ParamMPoly::constant(n_vars, fld.one(), fld),
            ];

            for &d in radices {
                assert!(d >= 2);
                let mut t_prev2 = two_const.clone();
                let mut t_prev1 = cur_p.clone();
                for _ in 2..=d {
                    let prod = p_spx_mul(&cur_p, &t_prev1, n_vars, w_cubic, fld);
                    let red = p_spx_rem_mod_elem_sym(prod, e_polys, m, n_vars, w_cubic, fld);
                    let nxt = p_spx_sub(&red, &t_prev2, n_vars, fld);
                    t_prev2 = t_prev1;
                    t_prev1 = nxt;
                }
                cur_p = t_prev1;
            }

            let mut out = Vec::with_capacity(m);
            for i in 0..m {
                let mut cf = p_spx_coeff(&cur_p, i, n_vars);
                if i == 0 {
                    cf = cf.sub(&ParamMPoly::constant(n_vars, c_top, fld), fld);
                }
                out.push(cf);
            }
            out
        }

        /// Compose a multi-radix Dickson tower `radices = [d_0, d_1, ..., d_{L-1}]` (`|V| = prod d_l`)
        /// directly inside the symmetric quotient ring `F[e_1, ..., e_m][Z] / (M(Z))`!
        /// Returns the `m` target-independent symmetric quotient equations `[G_0(e), ..., G_{m-1}(e)]`
        /// of `D_{|V|}(Z, 1) - c_top mod M(Z) == 0`.
        pub fn dickson_multiradix_mod_elem_sym<F: ConeField>(
            fld: &F,
            radices: &[usize],
            c_top: F::Elem,
            m: usize,
            n_vars: usize,
            w_cubic: &[F::Elem; 4],
        ) -> Vec<ParamMPoly<F::Elem>> {
            assert!(m >= 2 && !radices.is_empty());
            let e_vars: Vec<ParamMPoly<F::Elem>> =
                (0..m).map(|k| ParamMPoly::var(n_vars, k, fld)).collect();
            dickson_multiradix_mod_epolys(fld, radices, c_top, &e_vars, n_vars, w_cubic)
        }

        fn build_parametric_rr_mc<F: ConeField>(
            fld: &F,
            w_cubic: &[F::Elem; 4],
            m: usize,
            c_base: usize,
            n_vars: usize,
        ) -> Vec<ParamMPoly<F::Elem>> {
            let zr_pp = ParamPoly::zr(fld);
            let yr_pp = ParamPoly::yr(fld);

            let (mut a_sym, b_sym) = if m % 2 == 1 {
                let d = m.div_ceil(2);
                let mut a = vec![ParamMPoly::zero(n_vars); d + 1];
                a[d] = ParamMPoly::constant(n_vars, fld.one(), fld);
                for i in 1..d {
                    a[i] = ParamMPoly::var(n_vars, c_base + (i - 1), fld);
                }
                let mut b = Vec::new();
                if d >= 2 {
                    b.resize(d - 1, ParamMPoly::zero(n_vars));
                    for j in 0..(d - 1) {
                        b[j] = ParamMPoly::var(n_vars, c_base + (d - 1) + j, fld);
                    }
                }
                (a, b)
            } else {
                let d = m / 2;
                let mut a = vec![ParamMPoly::zero(n_vars); d + 1];
                for i in 1..=d {
                    a[i] = ParamMPoly::var(n_vars, c_base + (i - 1), fld);
                }
                let mut b = vec![ParamMPoly::zero(n_vars); d];
                b[d - 1] = ParamMPoly::constant(n_vars, fld.one(), fld);
                for j in 0..(d - 1) {
                    b[j] = ParamMPoly::var(n_vars, c_base + d + j, fld);
                }
                (a, b)
            };

            let eval_at_zr = |poly: &[ParamMPoly<F::Elem>]| -> ParamMPoly<F::Elem> {
                let mut acc = ParamMPoly::zero(n_vars);
                for c in poly.iter().rev() {
                    acc = acc.scale_param(&zr_pp, w_cubic, fld).add(c, fld);
                }
                acc
            };

            let a_tilde = eval_at_zr(&a_sym);
            let b_at_r = eval_at_zr(&b_sym);
            a_sym[0] = b_at_r.scale_param(&yr_pp, w_cubic, fld).sub(&a_tilde, fld);

            let w_sym = vec![
                ParamMPoly::constant(n_vars, w_cubic[0], fld),
                ParamMPoly::constant(n_vars, w_cubic[1], fld),
                ParamMPoly::constant(n_vars, w_cubic[2], fld),
                ParamMPoly::constant(n_vars, w_cubic[3], fld),
            ];

            let a2 = p_spx_mul(&a_sym, &a_sym, n_vars, w_cubic, fld);
            let b2 = p_spx_mul(&b_sym, &b_sym, n_vars, w_cubic, fld);
            let wb2 = p_spx_mul(&w_sym, &b2, n_vars, w_cubic, fld);

            let numer = if m % 2 == 1 {
                p_spx_sub(&a2, &wb2, n_vars, fld)
            } else {
                let raw = p_spx_sub(&wb2, &a2, n_vars, fld);
                let inv_w3 = fld.inv(w_cubic[3]);
                raw.into_iter()
                    .map(|f| f.scale_const(inv_w3, fld))
                    .collect()
            };

            let deg = numer.len() - 1;
            let mut quot = vec![ParamMPoly::zero(n_vars); deg];
            let mut carry = numer[deg].clone();
            for i in (0..deg).rev() {
                quot[i] = carry.clone();
                carry = numer[i].add(&carry.scale_param(&zr_pp, w_cubic, fld), fld);
            }
            assert!(
                carry.is_zero(),
                "parametric RR division by (Z - z_R) mod (y_R^2 - W(z_R)) had non-zero remainder!"
            );
            assert_eq!(quot.len(), m + 1);
            quot
        }

        fn make_c_names_and_roles(m: usize) -> (Vec<String>, Vec<SymVarRole>) {
            let mut names = Vec::with_capacity(m - 1);
            let mut roles = Vec::with_capacity(m - 1);
            if m % 2 == 1 {
                let d = m.div_ceil(2);
                for i in 1..d {
                    names.push(format!("a{i}"));
                    roles.push(SymVarRole::CoreA(i));
                }
                for j in 0..(d.saturating_sub(1)) {
                    names.push(format!("b{j}"));
                    roles.push(SymVarRole::CoreB(j));
                }
            } else {
                let d = m / 2;
                for i in 1..=d {
                    names.push(format!("a{i}"));
                    roles.push(SymVarRole::CoreA(i));
                }
                for j in 0..(d - 1) {
                    names.push(format!("b{j}"));
                    roles.push(SymVarRole::CoreB(j));
                }
            }
            (names, roles)
        }

        #[derive(Clone, Debug)]
        pub struct SymRRParametricSystem<F: ConeField> {
            pub fld: F,
            pub curve_a: F::Elem,
            pub curve_b: F::Elem,
            pub alpha: F::Elem,
            pub alpha_inv: F::Elem,
            pub beta: F::Elem,
            pub c_top: F::Elem,
            pub w_cubic: [F::Elem; 4],
            pub radices: Vec<usize>,
            pub m: usize,
            pub n_vars: usize,
            pub var_names: Vec<String>,
            pub var_roles: Vec<SymVarRole>,
            pub weights: Vec<u32>,
            pub c_var_indices: Vec<usize>,
            pub eqs: Vec<ParamMPoly<F::Elem>>,
            pub max_z_deg: usize,
        }

        impl<F: ConeField> SymRRParametricSystem<F> {
            pub fn total_v(&self) -> usize {
                self.radices.iter().copied().product()
            }

            pub fn shape_label(&self) -> String {
                format_radix_label(&self.radices)
            }

            pub fn build(
                fld: F,
                curve_a: F::Elem,
                curve_b: F::Elem,
                alpha: F::Elem,
                beta: F::Elem,
                c_top: F::Elem,
                radices: Vec<usize>,
                m: usize,
            ) -> Result<Self, String> {
                if m < 2 {
                    return Err("m must be >= 2".into());
                }
                let total_v: usize = radices.iter().copied().product();
                if total_v < m {
                    return Err(format!("Sym_RR_MultiRadix requires |V|={total_v} >= m={m}"));
                }
                let alpha_inv = fld.inv(alpha);
                let w_cubic = transformed_cubic_generic(&fld, curve_a, curve_b, alpha, beta);

                // Substitute elementary symmetric coordinates `e_k = (-1)^k q_div[m - k](c; z_R, y_R)` (`k = 1..=m`)
                // directly into the multi-radix Dickson quotient `D_{d_{L-1}}(...D_{d_0}(Z)...) - c_top mod M(Z)`,
                // yielding `m` quasihomogeneous equations in ONLY `n_vars = m - 1` Riemann-Roch `CoreC` variables!
                let (var_names, var_roles) = make_c_names_and_roles(m);
                let n_vars = var_names.len();
                let c_var_indices: Vec<usize> = (0..n_vars).collect();
                let weights = rr_pole_weights_for_roles(m, &var_roles);

                let q_div = build_parametric_rr_mc(&fld, &w_cubic, m, 0, n_vars);
                let zero_mp = ParamMPoly::zero(n_vars);
                let e_polys: Vec<ParamMPoly<F::Elem>> = (1..=m)
                    .map(|k| {
                        let q_coeff = &q_div[m - k];
                        if k % 2 == 0 {
                            q_coeff.clone()
                        } else {
                            zero_mp.sub(q_coeff, &fld)
                        }
                    })
                    .collect();

                let sym_fiber_eqs = dickson_multiradix_mod_epolys(
                    &fld, &radices, c_top, &e_polys, n_vars, &w_cubic,
                );
                let mut eqs = Vec::with_capacity(m);
                for g in sym_fiber_eqs {
                    if !g.is_zero() {
                        eqs.push(g);
                    }
                }

                let max_z_deg = eqs
                    .iter()
                    .flat_map(|f| f.terms.values().map(ParamPoly::max_z_deg))
                    .max()
                    .unwrap_or(0);

                Ok(Self {
                    fld,
                    curve_a,
                    curve_b,
                    alpha,
                    alpha_inv,
                    beta,
                    c_top,
                    w_cubic,
                    radices,
                    m,
                    n_vars,
                    var_names,
                    var_roles,
                    weights,
                    c_var_indices,
                    eqs,
                    max_z_deg,
                })
            }

            pub fn instantiate_at_target(
                &self,
                x_r: F::Elem,
                y_r: F::Elem,
                ops: &mut FieldOpCounts,
            ) -> Vec<Vec<(Vec<u16>, F::Elem)>> {
                let fld = &self.fld;
                ops.adds += 1;
                let diff = fld.sub(x_r, self.beta);
                let zr = if fld.is_one(self.alpha_inv) {
                    diff
                } else {
                    ops.muls += 1;
                    fld.mul(diff, self.alpha_inv)
                };
                let mut z_pows = Vec::with_capacity(self.max_z_deg + 1);
                z_pows.push(fld.one());
                for d in 1..=self.max_z_deg {
                    ops.muls += 1;
                    z_pows.push(fld.mul(z_pows[d - 1], zr));
                }

                let mut out = Vec::with_capacity(self.eqs.len());
                for f in &self.eqs {
                    let mut terms = Vec::with_capacity(f.terms.len());
                    for (e, pp) in &f.terms {
                        let val = pp.eval_with_zpows_counted(&z_pows, y_r, fld, ops);
                        if !fld.is_zero(val) {
                            terms.push((e.clone(), val));
                        }
                    }
                    if !terms.is_empty() {
                        out.push(terms);
                    }
                }
                out
            }

            pub fn is_generic_training_target(&self, x_r: F::Elem, y_r: F::Elem) -> bool {
                let fld = &self.fld;
                if fld.is_zero(y_r) {
                    return false;
                }
                let zr = fld.mul(fld.sub(x_r, self.beta), self.alpha_inv);
                let mut z_pows = Vec::with_capacity(self.max_z_deg + 1);
                z_pows.push(fld.one());
                for d in 1..=self.max_z_deg {
                    z_pows.push(fld.mul(z_pows[d - 1], zr));
                }
                let mut dummy = FieldOpCounts::default();
                for f in &self.eqs {
                    for pp in f.terms.values() {
                        if !pp.is_zero() {
                            let val = pp.eval_with_zpows_counted(&z_pows, y_r, fld, &mut dummy);
                            if !fld.is_invertible(val) {
                                return false;
                            }
                        }
                    }
                }
                true
            }
        }

        pub fn build_sym_rr_for_fp64_tower(
            curve: &CurveFp,
            tower: &MultiRadixTower,
            m: usize,
        ) -> Result<SymRRParametricSystem<Fp64Field>, String> {
            curve.assert_rules();
            assert_eq!(curve.p, tower.p);
            let fld = Fp64Field::new(curve.p);
            SymRRParametricSystem::build(
                fld,
                curve.a,
                curve.b,
                tower.alpha,
                tower.beta,
                tower.c_top,
                tower.radices.clone(),
                m,
            )
        }

        pub fn build_sym_rr_for_p256_tower(
            curve: &CurveP256,
            tower: &MultiRadixTowerP256,
            m: usize,
        ) -> Result<SymRRParametricSystem<Fp256Field>, String> {
            SymRRParametricSystem::build(
                Fp256Field,
                curve.a,
                curve.b,
                tower.alpha,
                tower.beta,
                tower.c_top,
                tower.radices.clone(),
                m,
            )
        }

        pub fn instantiate_sym_rr_mpolys_fp64(
            param: &SymRRParametricSystem<Fp64Field>,
            target: AffinePt,
            ops: &mut FieldOpCounts,
        ) -> Vec<MPoly> {
            let raw =
                param.instantiate_at_target(target.x % param.fld.p, target.y % param.fld.p, ops);
            let mut out = Vec::with_capacity(raw.len());
            for terms in raw {
                let mut mp = MPoly::zero(param.n_vars);
                for (e, v) in terms {
                    mp.terms.insert(e, v);
                }
                if !mp.is_zero() {
                    out.push(mp);
                }
            }
            out
        }

        /// Reconstruct `(A(Z), B(Z), M_c(Z))` and extract verified signed curve points summing to `target` on `CurveFp`.
        pub fn extract_curve_points_sym_rr_fp64(
            param: &SymRRParametricSystem<Fp64Field>,
            curve: &CurveFp,
            tower: &MultiRadixTower,
            target: AffinePt,
            sol: &[u64],
            ops: &mut FieldOpCounts,
        ) -> Result<Vec<AffinePt>, String> {
            let p = curve.p;
            let zr = mulm(subm(target.x % p, tower.beta % p, p), param.alpha_inv, p);
            let yr = target.y % p;
            let m = param.m;
            let c_vals: Vec<u64> = param.c_var_indices.iter().map(|&i| sol[i] % p).collect();

            let (mut a_poly, b_poly) = if m % 2 == 1 {
                let d = m.div_ceil(2);
                let mut a = vec![0u64; d + 1];
                a[d] = 1;
                a[1..d].copy_from_slice(&c_vals[..(d - 1)]);
                let b_len = d.saturating_sub(1);
                let mut b = vec![0u64; b_len];
                b.copy_from_slice(&c_vals[(d - 1)..((d - 1) + b_len)]);
                (a, b)
            } else {
                let d = m / 2;
                let mut a = vec![0u64; d + 1];
                a[1..=d].copy_from_slice(&c_vals[..d]);
                let mut b = vec![0u64; d];
                b[d - 1] = 1;
                b[..(d - 1)].copy_from_slice(&c_vals[d..(2 * d - 1)]);
                (a, b)
            };

            let a_tilde = upoly_eval(&a_poly, zr, p);
            let b_at_r = upoly_eval(&b_poly, zr, p);
            a_poly[0] = subm(mulm(yr, b_at_r, p), a_tilde, p);

            let w_poly = param.w_cubic.to_vec();
            let mut muls = 0u64;
            let a2 = upoly_mul_counted(&a_poly, &a_poly, p, &mut muls);
            let b2 = upoly_mul_counted(&b_poly, &b_poly, p, &mut muls);
            let wb2 = upoly_mul_counted(&w_poly, &b2, p, &mut muls);
            ops.muls += muls;
            ops.adds += muls;

            let numer = if m % 2 == 1 {
                upoly_sub(&a2, &wb2, p)
            } else {
                let raw = upoly_sub(&wb2, &a2, p);
                ops.invs += 1;
                let inv_w3 = invm(param.w_cubic[3], p);
                raw.into_iter()
                    .map(|v| {
                        ops.muls += 1;
                        mulm(v, inv_w3, p)
                    })
                    .collect()
            };

            let lin_div = vec![negm(zr, p), 1];
            let mut dops = 0u64;
            let (m_poly, rem) = upoly_divrem_counted(&numer, &lin_div, p, &mut dops);
            ops.muls += dops;
            if !rem.is_empty() || m_poly.len() != m + 1 {
                return Err("RR division by (Z - z_R) failed".into());
            }

            let mut rops = 0u64;
            let up = UPolyFp {
                p,
                c: m_poly.clone(),
            };
            let distinct_z = up.roots_fp_counted(&mut rops);
            ops.muls += rops;
            ops.adds += rops / 2;

            if distinct_z.len() != m {
                return Err(format!(
                    "expected {m} distinct roots, got {}",
                    distinct_z.len()
                ));
            }

            let total_v = param.total_v();
            let mut pts = Vec::with_capacity(m);
            for &zi in &distinct_z {
                if eval_dickson_d(zi, total_v, p) != tower.c_top {
                    return Err("root failed D_{|V|}(z_i) == c_top".into());
                }
                let xi = addm(mulm(tower.alpha, zi, p), tower.beta, p);
                if tower.v_abscissae.binary_search(&xi).is_err() {
                    return Err("x_i not in V".into());
                }
                let av = upoly_eval(&a_poly, zi, p);
                let bv = upoly_eval(&b_poly, zi, p);
                let yi = if bv != 0 {
                    ops.invs += 1;
                    ops.muls += 1;
                    mulm(negm(av, p), invm(bv, p), p)
                } else if xi == target.x % p {
                    target.y % p
                } else {
                    return Err("B(z_i) == 0 away from x_R".into());
                };
                let pt = AffinePt::new(xi, yi);
                if !curve.is_on_curve(pt) {
                    return Err("reconstructed point off curve".into());
                }
                pts.push(pt);
            }

            let mut acc = AffinePt::INFINITY;
            for &pt in &pts {
                acc = curve.add(acc, pt);
            }
            if acc != target {
                return Err("reconstructed curve sum != target".into());
            }
            pts.sort();
            Ok(pts)
        }

        /// Reconstruct `(A(Z), B(Z), M_c(Z))` and extract verified 256-bit NIST P-256 curve points summing to `target`!
        pub fn extract_curve_points_sym_rr_p256(
            param: &SymRRParametricSystem<Fp256Field>,
            curve: &CurveP256,
            tower: &MultiRadixTowerP256,
            target: AffinePt256,
            sol: &[Fp256],
            ops: &mut FieldOpCounts,
        ) -> Result<Vec<AffinePt256>, String> {
            let fld = &param.fld;
            let zr = target.x.sub(tower.beta).mul(param.alpha_inv);
            let yr = target.y;
            let m = param.m;
            let c_vals: Vec<Fp256> = param.c_var_indices.iter().map(|&i| sol[i]).collect();

            let (mut a_poly, b_poly) = if m % 2 == 1 {
                let d = m.div_ceil(2);
                let mut a = vec![Fp256::ZERO; d + 1];
                a[d] = Fp256::ONE;
                a[1..d].copy_from_slice(&c_vals[..(d - 1)]);
                let b_len = d.saturating_sub(1);
                let mut b = vec![Fp256::ZERO; b_len];
                b.copy_from_slice(&c_vals[(d - 1)..((d - 1) + b_len)]);
                (a, b)
            } else {
                let d = m / 2;
                let mut a = vec![Fp256::ZERO; d + 1];
                a[1..=d].copy_from_slice(&c_vals[..d]);
                let mut b = vec![Fp256::ZERO; d];
                b[d - 1] = Fp256::ONE;
                b[..(d - 1)].copy_from_slice(&c_vals[d..(2 * d - 1)]);
                (a, b)
            };

            let a_tilde = up_eval(&a_poly, zr, fld);
            let b_at_r = up_eval(&b_poly, zr, fld);
            a_poly[0] = yr.mul(b_at_r).sub(a_tilde);

            let a2 = super::fp::up_mul(&a_poly, &a_poly, fld, ops);
            let b2 = super::fp::up_mul(&b_poly, &b_poly, fld, ops);
            let wb2 = super::fp::up_mul(&param.w_cubic, &b2, fld, ops);

            let numer = if m % 2 == 1 {
                super::fp::up_sub(&a2, &wb2, fld, ops)
            } else {
                let raw = super::fp::up_sub(&wb2, &a2, fld, ops);
                ops.invs += 1;
                let inv_w3 = param.w_cubic[3].inv();
                raw.into_iter()
                    .map(|v| {
                        ops.muls += 1;
                        v.mul(inv_w3)
                    })
                    .collect()
            };

            let lin_div = vec![zr.neg(), Fp256::ONE];
            let (m_poly, rem) = up_divrem(&numer, &lin_div, fld, ops);
            if !rem.is_empty() || m_poly.len() != m + 1 {
                return Err("P-256 RR division by (Z - z_R) failed".into());
            }

            let distinct_z = fld.poly_roots_counted(&m_poly, 0x5032_3536, ops);
            if distinct_z.len() != m {
                return Err(format!(
                    "P-256 expected {m} distinct roots, got {}",
                    distinct_z.len()
                ));
            }

            let total_v = param.total_v();
            let mut pts = Vec::with_capacity(m);
            for &zi in &distinct_z {
                if eval_dickson_d_p256(zi, total_v) != tower.c_top {
                    return Err("P-256 root failed D_{|V|}(z_i) == c_top".into());
                }
                let xi = tower.alpha.mul(zi).add(tower.beta);
                if tower.v_abscissae.binary_search(&xi).is_err() {
                    return Err("P-256 x_i not in V".into());
                }
                let av = up_eval(&a_poly, zi, fld);
                let bv = up_eval(&b_poly, zi, fld);
                let yi = if !bv.is_zero() {
                    ops.invs += 1;
                    ops.muls += 1;
                    av.neg().mul(bv.inv())
                } else if xi == target.x {
                    target.y
                } else {
                    return Err("P-256 B(z_i)==0 away from x_R".into());
                };
                let pt = AffinePt256::new(xi, yi);
                if !curve.is_on_curve(pt) {
                    return Err("P-256 reconstructed point off curve".into());
                }
                pts.push(pt);
            }

            let mut acc = AffinePt256::INFINITY;
            for &pt in &pts {
                acc = curve.add(acc, pt);
            }
            if acc != target {
                return Err("P-256 reconstructed sum != target".into());
            }
            pts.sort();
            Ok(pts)
        }

        // ══════════════════════════════════════════════════════════════════════════════
        // Two-Level Hierarchical 64-Bit Sparse Accumulator (`SparseFieldAcc<F>`)
        // ══════════════════════════════════════════════════════════════════════════════

        pub struct SparseFieldAcc<F: ConeField> {
            vals: Vec<F::Elem>,
            l2: Vec<u64>,
            l1: Vec<u64>,
            active_l1_len: usize,
        }

        impl<F: ConeField> SparseFieldAcc<F> {
            pub fn new() -> Self {
                Self {
                    vals: Vec::new(),
                    l2: Vec::new(),
                    l1: Vec::new(),
                    active_l1_len: 0,
                }
            }

            #[inline]
            pub fn clear_all(&mut self, fld: &F) {
                let z = fld.zero();
                for i1 in 0..self.active_l1_len {
                    let mut w1 = self.l1[i1];
                    if w1 != 0 {
                        self.l1[i1] = 0;
                        while w1 != 0 {
                            let b1 = w1.trailing_zeros() as usize;
                            w1 &= w1 - 1;
                            let i2 = (i1 << 6) | b1;
                            let mut w2 = self.l2[i2];
                            self.l2[i2] = 0;
                            while w2 != 0 {
                                let b2 = w2.trailing_zeros() as usize;
                                w2 &= w2 - 1;
                                self.vals[(i2 << 6) | b2] = z;
                            }
                        }
                    }
                }
            }

            #[inline]
            pub fn prepare(&mut self, n_cols: usize, fld: &F) {
                self.clear_all(fld);
                let n_cols = n_cols.max(1);
                let l2_len = n_cols.div_ceil(64);
                let l1_len = l2_len.div_ceil(64);
                if self.vals.len() < n_cols {
                    self.vals
                        .resize(n_cols.next_power_of_two().max(64), fld.zero());
                }
                if self.l2.len() < l2_len {
                    self.l2.resize(l2_len.next_power_of_two().max(4), 0);
                }
                if self.l1.len() < l1_len {
                    self.l1.resize(l1_len.next_power_of_two().max(4), 0);
                }
                self.active_l1_len = l1_len;
            }

            #[inline(always)]
            pub fn set_nonzero(&mut self, col: usize, val: F::Elem, fld: &F) {
                if fld.is_zero(val) {
                    return;
                }
                self.vals[col] = val;
                let i2 = col >> 6;
                let prev2 = self.l2[i2];
                self.l2[i2] = prev2 | (1u64 << (col & 63));
                if prev2 == 0 {
                    self.l1[i2 >> 6] |= 1u64 << (i2 & 63);
                }
            }

            #[inline(always)]
            pub fn add_single(&mut self, col: usize, val: F::Elem, fld: &F) -> u64 {
                if fld.is_zero(val) {
                    return 0;
                }
                let cur = self.vals[col];
                if fld.is_zero(cur) {
                    let i2 = col >> 6;
                    let prev2 = self.l2[i2];
                    self.l2[i2] = prev2 | (1u64 << (col & 63));
                    if prev2 == 0 {
                        self.l1[i2 >> 6] |= 1u64 << (i2 & 63);
                    }
                    self.vals[col] = val;
                    0
                } else {
                    self.vals[col] = fld.add(cur, val);
                    1
                }
            }

            #[inline(always)]
            pub fn add_mul_zip(
                &mut self,
                neg_f: F::Elem,
                cols: &[u32],
                coeffs: &[F::Elem],
                fld: &F,
            ) -> (u64, u64) {
                if cols.is_empty() {
                    return (0, 0);
                }
                let vals = self.vals.as_mut_slice();
                let l2 = self.l2.as_mut_slice();
                let l1 = self.l1.as_mut_slice();
                let mut cur_i2 = (cols[0] as usize) >> 6;
                let mut acc_w2 = 0u64;
                let mut muls = 0u64;
                let mut adds = 0u64;
                for (&cc_u32, &rv) in cols.iter().zip(coeffs) {
                    if fld.is_zero(rv) {
                        continue;
                    }
                    let cc = cc_u32 as usize;
                    let i2 = cc >> 6;
                    if i2 != cur_i2 {
                        if acc_w2 != 0 {
                            let prev2 = l2[cur_i2];
                            l2[cur_i2] = prev2 | acc_w2;
                            if prev2 == 0 {
                                l1[cur_i2 >> 6] |= 1u64 << (cur_i2 & 63);
                            }
                            acc_w2 = 0;
                        }
                        cur_i2 = i2;
                    }
                    muls += 1;
                    let prod = fld.mul(neg_f, rv);
                    let cur = vals[cc];
                    if fld.is_zero(cur) {
                        acc_w2 |= 1u64 << (cc & 63);
                        vals[cc] = prod;
                    } else {
                        adds += 1;
                        vals[cc] = fld.add(cur, prod);
                    }
                }
                if acc_w2 != 0 {
                    let prev2 = l2[cur_i2];
                    l2[cur_i2] = prev2 | acc_w2;
                    if prev2 == 0 {
                        l1[cur_i2 >> 6] |= 1u64 << (cur_i2 & 63);
                    }
                }
                (muls, adds)
            }

            #[inline(always)]
            pub fn add_mul_slice(
                &mut self,
                neg_f: F::Elem,
                tail: &[(u32, F::Elem)],
                fld: &F,
            ) -> (u64, u64) {
                if tail.is_empty() {
                    return (0, 0);
                }
                let vals = self.vals.as_mut_slice();
                let l2 = self.l2.as_mut_slice();
                let l1 = self.l1.as_mut_slice();
                let mut cur_i2 = (tail[0].0 as usize) >> 6;
                let mut acc_w2 = 0u64;
                let mut muls = 0u64;
                let mut adds = 0u64;
                for &(cc_u32, rv) in tail {
                    let cc = cc_u32 as usize;
                    let i2 = cc >> 6;
                    if i2 != cur_i2 {
                        if acc_w2 != 0 {
                            let prev2 = l2[cur_i2];
                            l2[cur_i2] = prev2 | acc_w2;
                            if prev2 == 0 {
                                l1[cur_i2 >> 6] |= 1u64 << (cur_i2 & 63);
                            }
                            acc_w2 = 0;
                        }
                        cur_i2 = i2;
                    }
                    muls += 1;
                    let prod = fld.mul(neg_f, rv);
                    let cur = vals[cc];
                    if fld.is_zero(cur) {
                        acc_w2 |= 1u64 << (cc & 63);
                        vals[cc] = prod;
                    } else {
                        adds += 1;
                        vals[cc] = fld.add(cur, prod);
                    }
                }
                if acc_w2 != 0 {
                    let prev2 = l2[cur_i2];
                    l2[cur_i2] = prev2 | acc_w2;
                    if prev2 == 0 {
                        l1[cur_i2 >> 6] |= 1u64 << (cur_i2 & 63);
                    }
                }
                (muls, adds)
            }

            #[inline(always)]
            pub fn next_and_clear(
                &mut self,
                cur_idx1: &mut usize,
                fld: &F,
            ) -> Option<(usize, F::Elem)> {
                let l1_len = self.active_l1_len;
                let z = fld.zero();
                let mut i1 = *cur_idx1;
                while i1 < l1_len {
                    let w1 = self.l1[i1];
                    if w1 != 0 {
                        *cur_idx1 = i1;
                        let b1 = w1.trailing_zeros() as usize;
                        let i2 = (i1 << 6) | b1;
                        let w2 = self.l2[i2];
                        let b2 = w2.trailing_zeros() as usize;
                        let col = (i2 << 6) | b2;
                        let val = self.vals[col];
                        self.vals[col] = z;
                        let nw2 = w2 & (w2 - 1);
                        self.l2[i2] = nw2;
                        if nw2 == 0 {
                            self.l1[i1] = w1 & (w1 - 1);
                        }
                        return Some((col, val));
                    }
                    i1 += 1;
                }
                *cur_idx1 = l1_len;
                None
            }

            #[inline]
            pub fn neg_remaining(&mut self, start_idx1: usize, fld: &F) {
                for i1 in start_idx1..self.active_l1_len {
                    let mut w1 = self.l1[i1];
                    while w1 != 0 {
                        let b1 = w1.trailing_zeros() as usize;
                        w1 &= w1 - 1;
                        let i2 = (i1 << 6) | b1;
                        let mut w2 = self.l2[i2];
                        while w2 != 0 {
                            let b2 = w2.trailing_zeros() as usize;
                            w2 &= w2 - 1;
                            let col = (i2 << 6) | b2;
                            let cur = self.vals[col];
                            if !fld.is_zero(cur) {
                                self.vals[col] = fld.neg(cur);
                            }
                        }
                    }
                }
            }

            #[inline]
            pub fn scale_remaining(
                &mut self,
                start_idx1: usize,
                k: F::Elem,
                neg_one: F::Elem,
                fld: &F,
            ) -> u64 {
                let mut muls = 0u64;
                let neg_k = fld.neg(k);
                for i1 in start_idx1..self.active_l1_len {
                    let mut w1 = self.l1[i1];
                    while w1 != 0 {
                        let b1 = w1.trailing_zeros() as usize;
                        w1 &= w1 - 1;
                        let i2 = (i1 << 6) | b1;
                        let mut w2 = self.l2[i2];
                        while w2 != 0 {
                            let b2 = w2.trailing_zeros() as usize;
                            w2 &= w2 - 1;
                            let col = (i2 << 6) | b2;
                            let cur = self.vals[col];
                            if !fld.is_zero(cur) {
                                if fld.is_one(cur) {
                                    self.vals[col] = k;
                                } else if cur == neg_one {
                                    self.vals[col] = neg_k;
                                } else {
                                    muls += 1;
                                    self.vals[col] = fld.mul(cur, k);
                                }
                            }
                        }
                    }
                }
                muls
            }
        }

        impl<F: ConeField> Default for SparseFieldAcc<F> {
            fn default() -> Self {
                Self::new()
            }
        }

        // ══════════════════════════════════════════════════════════════════════════════
        // Stage-0 Learn-Once RawF4Trace & MinimalConeSLP Compiler (with Faugère Split)
        // ══════════════════════════════════════════════════════════════════════════════

        struct RawInitGen<E: Copy + PartialEq> {
            basis_id: usize,
            lead_is_const_one: bool,
            lead_param: ParamPoly<E>,
            tail_params: Vec<ParamPoly<E>>,
        }

        struct RawReducerRow {
            b_idx: usize,
            cols: Vec<u32>,
        }

        struct RawPairRow {
            b_idx: usize,
            cols: Vec<u32>,
            triggered_reducers: Vec<u32>,
            triggered_fwd_pivots: Vec<u32>,
            produced_piv: Option<u32>,
        }

        struct RawFwdPivot {
            pair_row_idx: usize,
            lead_fc: u32,
            rref_children: Vec<u32>,
            produced_basis_id: Option<usize>,
            produced_basis_fcs: Vec<u32>,
        }

        struct RawStepTrace {
            w_deg: u32,
            u_deg: u32,
            n_cols: usize,
            n_free: usize,
            free_idx_of_col: Vec<u32>,
            orig_col_of_free: Vec<u32>,
            red_at_col: Vec<u32>,
            reducers: Vec<RawReducerRow>,
            pair_rows: Vec<RawPairRow>,
            fwd_pivots: Vec<RawFwdPivot>,
            unit_pidx: Option<u32>,
        }

        pub struct RawF4Trace<F: ConeField> {
            pub fld: F,
            pub alpha_inv: F::Elem,
            pub beta: F::Elem,
            pub max_z_deg: usize,
            init_gens: Vec<RawInitGen<F::Elem>>,
            basis_lens: Vec<usize>,
            steps: Vec<RawStepTrace>,
            pub refutation_w_deg: u32,
            pub refutation_u_deg: u32,
            pub max_rows_single_step: usize,
            pub max_cols_single_step: usize,
            pub max_free_single_step: usize,
            pub total_macaulay_rows: usize,
            pub total_pair_rows: usize,
            pub total_syzygy_rows: usize,
            pub total_red_rows: usize,
            pub learn_ops: FieldOpCounts,
            pub learn_ms: f64,
        }

        #[derive(Clone, Debug)]
        pub enum LearnFailure {
            TargetWasSatOrNoUnit,
            NonGenericTrainingTarget,
            TimedOut,
            Capped(String),
        }

        #[derive(Clone, Debug)]
        pub struct ConeLearnConfig {
            pub max_wdegree: u32,
            pub max_cols_cap: usize,
            pub max_nnz_cap: usize,
            pub max_total_rows_cap: usize,
            pub max_rss_bytes: u64,
            pub budget: Option<Duration>,
        }

        impl Default for ConeLearnConfig {
            fn default() -> Self {
                Self {
                    max_wdegree: 100_000_000,
                    max_cols_cap: 1_500_000,
                    max_nnz_cap: 500_000_000,
                    max_total_rows_cap: 280_000,
                    max_rss_bytes: 4_400 * 1024 * 1024,
                    budget: Some(Duration::from_secs(45)),
                }
            }
        }

        pub fn learn_raw_f4_trace_with_ops<F: ConeField>(
            param: &SymRRParametricSystem<F>,
            r0_x: F::Elem,
            r0_y: F::Elem,
            cfg: &ConeLearnConfig,
        ) -> Result<RawF4Trace<F>, (LearnFailure, FieldOpCounts)> {
            let t0 = Instant::now();
            let deadline = cfg.budget.map(|b| t0 + b);
            let mut rss_mon = ThrottledRssMonitor::new(1500);
            let fld = &param.fld;

            if !param.is_generic_training_target(r0_x, r0_y) {
                return Err((
                    LearnFailure::NonGenericTrainingTarget,
                    FieldOpCounts {
                        adds: 1,
                        muls: (param.max_z_deg as u64) + 1,
                        invs: 0,
                    },
                ));
            }

            let n_vars = param.n_vars;
            let aw = Mono32W::active_words_for(n_vars);
            let mut weights_padded = [0u32; MAX_VARS];
            for (i, &w) in param.weights.iter().enumerate() {
                weights_padded[i] = w;
            }

            let mut ops = FieldOpCounts::default();
            ops.adds += 1;
            let diff = fld.sub(r0_x, param.beta);
            let zr = if fld.is_one(param.alpha_inv) {
                diff
            } else {
                ops.muls += 1;
                fld.mul(diff, param.alpha_inv)
            };
            let mut z_pows = Vec::with_capacity(param.max_z_deg + 1);
            z_pows.push(fld.one());
            for d in 1..=param.max_z_deg {
                ops.muls += 1;
                z_pows.push(fld.mul(z_pows[d - 1], zr));
            }

            let mut sorted_param_eqs: Vec<Vec<(Mono32W, ParamPoly<F::Elem>)>> = param
                .eqs
                .iter()
                .filter_map(|f| {
                    let mut terms: Vec<(Mono32W, ParamPoly<F::Elem>)> = f
                        .terms
                        .iter()
                        .filter(|(_, pp)| !pp.is_zero())
                        .map(|(e, pp)| (Mono32W::from_exps(e, &param.weights), pp.clone()))
                        .collect();
                    if terms.is_empty() {
                        None
                    } else {
                        terms.sort_by(|a, b| b.0.cmp_wgrevlex(&a.0, aw));
                        Some(terms)
                    }
                })
                .collect();
            sorted_param_eqs.sort_by(|a, b| a[0].0.cmp_wgrevlex(&b[0].0, aw));

            let mut basis_monos: Vec<Vec<Mono32W>> = Vec::new();
            let mut basis_coeffs: Vec<Vec<F::Elem>> = Vec::new();
            let mut basis_lens: Vec<usize> = Vec::new();
            let mut lms: Vec<Mono32W> = Vec::new();
            let mut alive: Vec<bool> = Vec::new();
            let mut pair_refcnt: Vec<u32> = Vec::new();
            let mut pairs: Vec<CritPair> = Vec::new();
            let mut next_seq = 0u64;
            let mut pairs_dirty = false;
            let mut gm_div_buckets: Vec<Vec<(usize, u32, u32, u32)>> = vec![Vec::new(); MAX_VARS];

            let mut init_gens: Vec<RawInitGen<F::Elem>> =
                Vec::with_capacity(sorted_param_eqs.len());

            let insert_basis = |monos_vec: Vec<Mono32W>,
                                coeffs: Vec<F::Elem>,
                                basis_monos: &mut Vec<Vec<Mono32W>>,
                                basis_coeffs: &mut Vec<Vec<F::Elem>>,
                                basis_lens: &mut Vec<usize>,
                                lms: &mut Vec<Mono32W>,
                                alive: &mut Vec<bool>,
                                pair_refcnt: &mut Vec<u32>,
                                pairs: &mut Vec<CritPair>,
                                next_seq: &mut u64,
                                pairs_dirty: &mut bool,
                                div_buckets: &mut [Vec<(usize, u32, u32, u32)>]|
             -> Result<usize, LearnFailure> {
                let k = basis_monos.len();
                let h = monos_vec[0];
                let new_p = gm_update(
                    h,
                    lms,
                    pairs,
                    pair_refcnt,
                    alive,
                    k,
                    &weights_padded,
                    aw,
                    div_buckets,
                );
                pair_refcnt.push(0);
                for (i, l) in new_p {
                    if l.wdeg > cfg.max_wdegree {
                        return Err(LearnFailure::Capped(format!(
                            "pair wdeg {} > max_wdegree {}",
                            l.wdeg, cfg.max_wdegree
                        )));
                    }
                    pair_refcnt[i] += 1;
                    pair_refcnt[k] += 1;
                    let seq = *next_seq;
                    *next_seq += 1;
                    pairs.push(CritPair {
                        seq,
                        i,
                        j: k,
                        lcm: l,
                    });
                    *pairs_dirty = true;
                }
                lms.push(h);
                basis_lens.push(monos_vec.len());
                basis_monos.push(monos_vec);
                basis_coeffs.push(coeffs);
                alive.push(true);
                Ok(k)
            };

            for terms in sorted_param_eqs {
                if terms[0].0.udeg == 0 {
                    return Err((LearnFailure::NonGenericTrainingTarget, ops));
                }
                let mvec: Vec<Mono32W> = terms.iter().map(|(m, _)| *m).collect();
                let lead_pp = terms[0].1.clone();
                let lead_is_const_one = lead_pp.as_const(fld).is_some_and(|c| fld.is_one(c));
                let lead_val = lead_pp.eval_with_zpows_counted(&z_pows, r0_y, fld, &mut ops);
                if !fld.is_invertible(lead_val) {
                    return Err((LearnFailure::NonGenericTrainingTarget, ops));
                }
                let inv_lead = if fld.is_one(lead_val) {
                    fld.one()
                } else {
                    ops.invs += 1;
                    fld.inv(lead_val)
                };
                let mut coeffs = Vec::with_capacity(terms.len());
                coeffs.push(fld.one());
                let mut tail_params = Vec::with_capacity(terms.len() - 1);
                for (_, pp) in terms.into_iter().skip(1) {
                    let mut tv = pp.eval_with_zpows_counted(&z_pows, r0_y, fld, &mut ops);
                    if !fld.is_one(inv_lead) && !fld.is_zero(tv) {
                        ops.muls += 1;
                        tv = fld.mul(tv, inv_lead);
                    }
                    coeffs.push(tv);
                    tail_params.push(pp);
                }
                let b_id = insert_basis(
                    mvec,
                    coeffs,
                    &mut basis_monos,
                    &mut basis_coeffs,
                    &mut basis_lens,
                    &mut lms,
                    &mut alive,
                    &mut pair_refcnt,
                    &mut pairs,
                    &mut next_seq,
                    &mut pairs_dirty,
                    &mut gm_div_buckets,
                )
                .map_err(|e| (e, ops))?;
                init_gens.push(RawInitGen {
                    basis_id: b_id,
                    lead_is_const_one,
                    lead_param: lead_pp,
                    tail_params,
                });
            }

            let mut interner = MonoInterner::with_capacity(4096);
            let mut monos: Vec<Mono32W> = Vec::with_capacity(4096);
            let mut done: Vec<bool> = Vec::with_capacity(4096);
            let mut queue: Vec<u32> = Vec::with_capacity(4096);
            let mut selected: Vec<CritPair> = Vec::new();
            let mut lcm_groups: FastMap<Mono32W, Vec<(usize, Mono32W)>> = FastMap::default();
            let mut init_red_seeds: Vec<(usize, Mono32W)> = Vec::new();
            let mut pair_seeds: Vec<(usize, Mono32W)> = Vec::new();
            let mut col_acc: SparseFieldAcc<F> = SparseFieldAcc::new();
            let mut free_acc: SparseFieldAcc<F> = SparseFieldAcc::new();
            let mut rref_acc: SparseFieldAcc<F> = SparseFieldAcc::new();

            let mut raw_steps: Vec<RawStepTrace> = Vec::new();
            let mut max_w_deg_reached = 0u32;
            let mut max_u_deg_reached = 0u32;
            let mut max_rows_single_step = 0usize;
            let mut max_cols_single_step = 0usize;
            let mut max_free_single_step = 0usize;
            let mut total_macaulay_rows = 0usize;
            let mut total_pair_rows = 0usize;
            let mut total_syzygy_rows = 0usize;
            let mut total_red_rows = 0usize;

            while !pairs.is_empty() {
                if deadline.is_some_and(|dl| Instant::now() >= dl) {
                    return Err((LearnFailure::TimedOut, ops));
                }
                if rss_mon.sample_bytes() > cfg.max_rss_bytes {
                    return Err((
                        LearnFailure::Capped("RSS guard exceeded during trace learn".into()),
                        ops,
                    ));
                }

                if pairs_dirty {
                    pairs.sort_by(|a, b| {
                        b.lcm.wdeg.cmp(&a.lcm.wdeg).then_with(|| b.seq.cmp(&a.seq))
                    });
                    pairs_dirty = false;
                }
                let d = pairs.last().unwrap().lcm.wdeg;
                max_w_deg_reached = max_w_deg_reached.max(d);
                selected.clear();
                while pairs.last().is_some_and(|pr| pr.lcm.wdeg == d) {
                    selected.push(pairs.pop().unwrap());
                }

                // Faugère exact pivot-reducer split
                lcm_groups.clear();
                for pr in &selected {
                    let entry = lcm_groups.entry(pr.lcm).or_default();
                    for &idx in &[pr.i, pr.j] {
                        if !entry.iter().any(|&(b, _)| b == idx) {
                            let m = pr.lcm.div_exact(lms[idx], aw);
                            entry.push((idx, m));
                        }
                    }
                }
                init_red_seeds.clear();
                pair_seeds.clear();
                for (_, grp) in lcm_groups.drain() {
                    let mut best_k = 0usize;
                    let mut best_key = (basis_lens[grp[0].0], grp[0].0);
                    for (k, &(idx, _)) in grp.iter().enumerate().skip(1) {
                        let key = (basis_lens[idx], idx);
                        if key < best_key {
                            best_key = key;
                            best_k = k;
                        }
                    }
                    init_red_seeds.push(grp[best_k]);
                    for (k, &it) in grp.iter().enumerate() {
                        if k != best_k {
                            pair_seeds.push(it);
                        }
                    }
                }
                init_red_seeds.sort_unstable_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
                pair_seeds.sort_unstable_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

                let alive_lms: Vec<(usize, u32, u32, u32)> = (0..basis_monos.len())
                    .filter(|&i| alive[i])
                    .map(|i| (i, lms[i].supp, lms[i].wdeg, lms[i].udeg))
                    .collect();

                interner.begin_round();
                monos.clear();
                done.clear();
                queue.clear();

                let mut red_meta: Vec<(usize, usize, usize)> = Vec::new();
                let mut pair_meta: Vec<(usize, usize, usize)> = Vec::new();
                let mut raw_col_ids: Vec<u32> = Vec::new();

                let push_poly_mult = |b_idx: usize,
                                      mult: Mono32W,
                                      basis_monos: &[Vec<Mono32W>],
                                      interner: &mut MonoInterner,
                                      monos: &mut Vec<Mono32W>,
                                      done: &mut Vec<bool>,
                                      queue: &mut Vec<u32>,
                                      raw_col_ids: &mut Vec<u32>|
                 -> (usize, usize) {
                    let st = raw_col_ids.len();
                    let bm = &basis_monos[b_idx];
                    for &tm in bm {
                        let prod = tm.mul(mult, aw);
                        let h = finalize_mono_hash(
                            prod.word_hash_sum(aw),
                            prod.wdeg,
                            prod.udeg,
                            prod.supp,
                        );
                        let id = interner.intern_with_hash(&prod, h, aw, monos, done, queue);
                        raw_col_ids.push(id);
                    }
                    (st, bm.len())
                };

                for &(idx, mult) in &init_red_seeds {
                    let (st, ln) = push_poly_mult(
                        idx,
                        mult,
                        &basis_monos,
                        &mut interner,
                        &mut monos,
                        &mut done,
                        &mut queue,
                        &mut raw_col_ids,
                    );
                    done[raw_col_ids[st] as usize] = true;
                    red_meta.push((idx, st, ln));
                }
                for &(idx, mult) in &pair_seeds {
                    let (st, ln) = push_poly_mult(
                        idx,
                        mult,
                        &basis_monos,
                        &mut interner,
                        &mut monos,
                        &mut done,
                        &mut queue,
                        &mut raw_col_ids,
                    );
                    pair_meta.push((idx, st, ln));
                }

                let mut q_head = 0usize;
                while q_head < queue.len() {
                    if (q_head & 1023) == 0 {
                        if deadline.is_some_and(|dl| Instant::now() >= dl) {
                            return Err((LearnFailure::TimedOut, ops));
                        }
                        if monos.len() > cfg.max_cols_cap || raw_col_ids.len() > cfg.max_nnz_cap {
                            return Err((
                                LearnFailure::Capped(format!(
                                    "trace symbolic cap (cols={}, nnz={})",
                                    monos.len(),
                                    raw_col_ids.len()
                                )),
                                ops,
                            ));
                        }
                    }
                    let id = queue[q_head];
                    q_head += 1;
                    if done[id as usize] {
                        continue;
                    }
                    done[id as usize] = true;
                    let mono = monos[id as usize];
                    let m_supp = mono.supp;
                    let mut best_b = None;
                    let mut best_len = usize::MAX;
                    for &(i, s, wd, ud) in &alive_lms {
                        if (s & !m_supp) == 0
                            && wd <= mono.wdeg
                            && ud <= mono.udeg
                            && basis_lens[i] < best_len
                            && lms[i].divides(&mono, aw)
                        {
                            best_b = Some(i);
                            best_len = basis_lens[i];
                        }
                    }
                    if let Some(b_idx) = best_b {
                        let mult = mono.div_exact(lms[b_idx], aw);
                        let (st, ln) = push_poly_mult(
                            b_idx,
                            mult,
                            &basis_monos,
                            &mut interner,
                            &mut monos,
                            &mut done,
                            &mut queue,
                            &mut raw_col_ids,
                        );
                        red_meta.push((b_idx, st, ln));
                    }
                }

                let n_cols = monos.len();
                let n_pair_rows = pair_meta.len();
                let n_red_rows = red_meta.len();
                let n_rows = n_pair_rows + n_red_rows;

                let mut step_max_udeg = 0u32;
                let mut col_order: Vec<(u32, u32)> = Vec::with_capacity(n_cols);
                for (id, m) in monos.iter().enumerate() {
                    step_max_udeg = step_max_udeg.max(m.udeg);
                    col_order.push((u32::MAX - m.wdeg, id as u32));
                }
                max_u_deg_reached = max_u_deg_reached.max(step_max_udeg);
                col_order.sort_unstable_by(|a, b| match a.0.cmp(&b.0) {
                    Ordering::Equal => monos[b.1 as usize].cmp_wgrevlex(&monos[a.1 as usize], aw),
                    ord => ord,
                });

                let mut col_of_id = vec![0u32; n_cols];
                for (col, &(_, id)) in col_order.iter().enumerate() {
                    col_of_id[id as usize] = col as u32;
                }
                for id in &mut raw_col_ids {
                    *id = col_of_id[*id as usize];
                }

                let mut red_at_col = vec![NONE_U32; n_cols];
                let mut reducers = Vec::with_capacity(n_red_rows);
                for (r_idx, &(b_idx, start, len)) in red_meta.iter().enumerate() {
                    let cols = raw_col_ids[start..(start + len)].to_vec();
                    red_at_col[cols[0] as usize] = r_idx as u32;
                    reducers.push(RawReducerRow { b_idx, cols });
                }

                let mut orig_col_of_free = Vec::new();
                let mut free_idx_of_col = vec![NONE_U32; n_cols];
                for c in 0..n_cols {
                    if red_at_col[c] == NONE_U32 {
                        let fc = orig_col_of_free.len() as u32;
                        free_idx_of_col[c] = fc;
                        orig_col_of_free.push(c as u32);
                    }
                }
                let n_free = orig_col_of_free.len();

                max_rows_single_step = max_rows_single_step.max(n_rows);
                max_cols_single_step = max_cols_single_step.max(n_cols);
                max_free_single_step = max_free_single_step.max(n_free);
                total_macaulay_rows += n_rows;
                total_pair_rows += n_pair_rows;
                total_red_rows += n_red_rows;

                if total_macaulay_rows > cfg.max_total_rows_cap {
                    return Err((
                        LearnFailure::Capped(format!(
                            "total_rows={} > cap={} (@Dw={}, max_cols={})",
                            total_macaulay_rows,
                            cfg.max_total_rows_cap,
                            max_w_deg_reached,
                            max_cols_single_step
                        )),
                        ops,
                    ));
                }

                let mut pivot_at_free = vec![NONE_U32; n_free];
                let mut piv_rows_sparse: Vec<Vec<(u32, F::Elem)>> = Vec::new();
                let mut raw_pair_rows: Vec<RawPairRow> = Vec::with_capacity(n_pair_rows);
                let mut fwd_pivots: Vec<RawFwdPivot> = Vec::new();
                let mut unit_pidx: Option<u32> = None;

                for (p_row_idx, &(b_idx, start, len)) in pair_meta.iter().enumerate() {
                    if deadline.is_some_and(|dl| Instant::now() >= dl) {
                        return Err((LearnFailure::TimedOut, ops));
                    }
                    let r_cols = raw_col_ids[start..(start + len)].to_vec();
                    let r_coeffs = &basis_coeffs[b_idx];

                    col_acc.prepare(n_cols, fld);
                    free_acc.prepare(n_free, fld);
                    for (&c, &v) in r_cols.iter().zip(r_coeffs) {
                        col_acc.set_nonzero(c as usize, v, fld);
                    }

                    let mut triggered_reducers = Vec::new();
                    let mut cur_idx1 = (r_cols[0] as usize) >> 12;
                    while let Some((c, f)) = col_acc.next_and_clear(&mut cur_idx1, fld) {
                        if fld.is_zero(f) {
                            continue;
                        }
                        let r_idx = red_at_col[c];
                        if r_idx == NONE_U32 {
                            free_acc.set_nonzero(free_idx_of_col[c] as usize, f, fld);
                        } else {
                            triggered_reducers.push(r_idx);
                            let red = &reducers[r_idx as usize];
                            let red_tail_cols = &red.cols[1..];
                            let red_tail_coeffs = &basis_coeffs[red.b_idx][1..];
                            let (m_cnt, a_cnt) = col_acc.add_mul_zip(
                                fld.neg(f),
                                red_tail_cols,
                                red_tail_coeffs,
                                fld,
                            );
                            ops.muls += m_cnt;
                            ops.adds += a_cnt;
                        }
                    }

                    let mut triggered_fwd_pivots = Vec::new();
                    let mut out_row: Vec<(u32, F::Elem)> = Vec::new();
                    let mut f_idx1 = 0usize;
                    while let Some((fc, f)) = free_acc.next_and_clear(&mut f_idx1, fld) {
                        if fld.is_zero(f) {
                            continue;
                        }
                        let pidx = pivot_at_free[fc];
                        if pidx != NONE_U32 {
                            triggered_fwd_pivots.push(pidx);
                            let piv_tail = &piv_rows_sparse[pidx as usize][1..];
                            let (m_cnt, a_cnt) = free_acc.add_mul_slice(fld.neg(f), piv_tail, fld);
                            ops.muls += m_cnt;
                            ops.adds += a_cnt;
                        } else {
                            out_row.push((fc as u32, f));
                        }
                    }

                    if out_row.is_empty() {
                        total_syzygy_rows += 1;
                        raw_pair_rows.push(RawPairRow {
                            b_idx,
                            cols: r_cols,
                            triggered_reducers,
                            triggered_fwd_pivots,
                            produced_piv: None,
                        });
                        continue;
                    }

                    let lead_fc = out_row[0].0;
                    let lead_val = out_row[0].1;
                    if !fld.is_invertible(lead_val) {
                        return Err((LearnFailure::NonGenericTrainingTarget, ops));
                    }
                    if !fld.is_one(lead_val) {
                        ops.invs += 1;
                        let inv = fld.inv(lead_val);
                        out_row[0].1 = fld.one();
                        for (_, coeff) in &mut out_row[1..] {
                            *coeff = fld.mul(*coeff, inv);
                        }
                        ops.muls += (out_row.len() - 1) as u64;
                    }

                    let new_pidx = fwd_pivots.len() as u32;
                    pivot_at_free[lead_fc as usize] = new_pidx;
                    piv_rows_sparse.push(out_row);

                    let orig_col = orig_col_of_free[lead_fc as usize] as usize;
                    let mono_id = col_order[orig_col].1 as usize;
                    let is_unit = monos[mono_id].udeg == 0;
                    if is_unit && unit_pidx.is_none() {
                        unit_pidx = Some(new_pidx);
                    }

                    fwd_pivots.push(RawFwdPivot {
                        pair_row_idx: p_row_idx,
                        lead_fc,
                        rref_children: Vec::new(),
                        produced_basis_id: None,
                        produced_basis_fcs: Vec::new(),
                    });
                    raw_pair_rows.push(RawPairRow {
                        b_idx,
                        cols: r_cols,
                        triggered_reducers,
                        triggered_fwd_pivots,
                        produced_piv: Some(new_pidx),
                    });

                    if fwd_pivots.len() == n_free || unit_pidx.is_some() {
                        break;
                    }
                }

                for pr in &selected {
                    pair_refcnt[pr.i] -= 1;
                    pair_refcnt[pr.j] -= 1;
                }

                if unit_pidx.is_some() {
                    raw_steps.push(RawStepTrace {
                        w_deg: d,
                        u_deg: step_max_udeg,
                        n_cols,
                        n_free,
                        free_idx_of_col,
                        orig_col_of_free,
                        red_at_col,
                        reducers,
                        pair_rows: raw_pair_rows,
                        fwd_pivots,
                        unit_pidx,
                    });
                    return Ok(RawF4Trace {
                        fld: param.fld,
                        alpha_inv: param.alpha_inv,
                        beta: param.beta,
                        max_z_deg: param.max_z_deg,
                        init_gens,
                        basis_lens,
                        steps: raw_steps,
                        refutation_w_deg: max_w_deg_reached,
                        refutation_u_deg: max_u_deg_reached,
                        max_rows_single_step,
                        max_cols_single_step,
                        max_free_single_step,
                        total_macaulay_rows,
                        total_pair_rows,
                        total_syzygy_rows,
                        total_red_rows,
                        learn_ops: ops,
                        learn_ms: t0.elapsed().as_secs_f64() * 1e3,
                    });
                }

                // Under Faugère split, 100% of pivots in `free_cols` are productive!
                let n_piv = fwd_pivots.len();
                if n_piv > 0 {
                    let mut order: Vec<u32> = (0..n_piv as u32).collect();
                    order.sort_unstable_by_key(|&pidx| fwd_pivots[pidx as usize].lead_fc);

                    let mut rref_rows: Vec<Vec<(u32, F::Elem)>> = vec![Vec::new(); n_piv];
                    for &pidx_u32 in order.iter().rev() {
                        let pidx = pidx_u32 as usize;
                        rref_acc.prepare(n_free, fld);
                        let mut rref_children = Vec::new();
                        for &(fc, v) in &piv_rows_sparse[pidx][1..] {
                            let p2 = pivot_at_free[fc as usize];
                            if p2 == NONE_U32 {
                                ops.adds += rref_acc.add_single(fc as usize, v, fld);
                            } else {
                                rref_children.push(p2);
                                let r2_tail = &rref_rows[p2 as usize][1..];
                                let (m_cnt, a_cnt) =
                                    rref_acc.add_mul_slice(fld.neg(v), r2_tail, fld);
                                ops.muls += m_cnt;
                                ops.adds += a_cnt;
                            }
                        }
                        let lead_fc = fwd_pivots[pidx].lead_fc;
                        let mut out = vec![(lead_fc, fld.one())];
                        let mut idx1 = ((lead_fc as usize) + 1) >> 12;
                        while let Some((fc, f)) = rref_acc.next_and_clear(&mut idx1, fld) {
                            if !fld.is_zero(f) {
                                out.push((fc as u32, f));
                            }
                        }
                        fwd_pivots[pidx].rref_children = rref_children;
                        rref_rows[pidx] = out;
                    }

                    // Insert smallest LM first (`order.rev()`) to match standard Faugère insertion
                    for &pidx_u32 in order.iter().rev() {
                        let pidx = pidx_u32 as usize;
                        let rrow = &rref_rows[pidx];
                        let poly_monos: Vec<Mono32W> = rrow
                            .iter()
                            .map(|&(fc, _)| {
                                let oc = orig_col_of_free[fc as usize] as usize;
                                monos[col_order[oc].1 as usize]
                            })
                            .collect();
                        let poly_coeffs: Vec<F::Elem> = rrow.iter().map(|&(_, v)| v).collect();
                        let fcs: Vec<u32> = rrow.iter().map(|&(fc, _)| fc).collect();
                        let b_new = insert_basis(
                            poly_monos,
                            poly_coeffs,
                            &mut basis_monos,
                            &mut basis_coeffs,
                            &mut basis_lens,
                            &mut lms,
                            &mut alive,
                            &mut pair_refcnt,
                            &mut pairs,
                            &mut next_seq,
                            &mut pairs_dirty,
                            &mut gm_div_buckets,
                        )
                        .map_err(|e| (e, ops))?;
                        fwd_pivots[pidx].produced_basis_id = Some(b_new);
                        fwd_pivots[pidx].produced_basis_fcs = fcs;
                    }
                }

                raw_steps.push(RawStepTrace {
                    w_deg: d,
                    u_deg: step_max_udeg,
                    n_cols,
                    n_free,
                    free_idx_of_col,
                    orig_col_of_free,
                    red_at_col,
                    reducers,
                    pair_rows: raw_pair_rows,
                    fwd_pivots,
                    unit_pidx: None,
                });
            }

            Err((LearnFailure::TargetWasSatOrNoUnit, ops))
        }

        #[derive(Clone, Copy)]
        struct DualConeField<F: ConeField> {
            inner: F,
        }

        impl<F: ConeField> ConeField for DualConeField<F> {
            type Elem = (F::Elem, F::Elem);

            #[inline(always)]
            fn zero(&self) -> Self::Elem {
                (self.inner.zero(), self.inner.zero())
            }
            #[inline(always)]
            fn one(&self) -> Self::Elem {
                (self.inner.one(), self.inner.one())
            }
            #[inline(always)]
            fn from_u64(&self, v: u64) -> Self::Elem {
                let e = self.inner.from_u64(v);
                (e, e)
            }
            #[inline(always)]
            fn is_zero(&self, a: Self::Elem) -> bool {
                self.inner.is_zero(a.0) && self.inner.is_zero(a.1)
            }
            #[inline(always)]
            fn is_one(&self, a: Self::Elem) -> bool {
                self.inner.is_one(a.0) && self.inner.is_one(a.1)
            }
            #[inline(always)]
            fn is_invertible(&self, a: Self::Elem) -> bool {
                self.inner.is_invertible(a.0) && self.inner.is_invertible(a.1)
            }
            #[inline(always)]
            fn add(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem {
                (self.inner.add(a.0, b.0), self.inner.add(a.1, b.1))
            }
            #[inline(always)]
            fn sub(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem {
                (self.inner.sub(a.0, b.0), self.inner.sub(a.1, b.1))
            }
            #[inline(always)]
            fn neg(&self, a: Self::Elem) -> Self::Elem {
                (self.inner.neg(a.0), self.inner.neg(a.1))
            }
            #[inline(always)]
            fn mul(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem {
                (self.inner.mul(a.0, b.0), self.inner.mul(a.1, b.1))
            }
            #[inline(always)]
            fn inv(&self, a: Self::Elem) -> Self::Elem {
                (self.inner.inv(a.0), self.inner.inv(a.1))
            }
            fn poly_roots_counted(
                &self,
                _poly: &[Self::Elem],
                _seed: u64,
                _ops: &mut FieldOpCounts,
            ) -> Vec<Self::Elem> {
                Vec::new()
            }
        }

        pub fn learn_raw_f4_trace_2pt_with_ops<F: ConeField>(
            param: &SymRRParametricSystem<F>,
            r0_x: F::Elem,
            r0_y: F::Elem,
            r1_x: F::Elem,
            r1_y: F::Elem,
            cfg: &ConeLearnConfig,
        ) -> Result<RawF4Trace<F>, (LearnFailure, FieldOpCounts)> {
            let diag = |c: F::Elem| -> (F::Elem, F::Elem) { (c, c) };
            let dual_param: SymRRParametricSystem<DualConeField<F>> = SymRRParametricSystem {
                fld: DualConeField { inner: param.fld },
                curve_a: diag(param.curve_a),
                curve_b: diag(param.curve_b),
                alpha: diag(param.alpha),
                alpha_inv: diag(param.alpha_inv),
                beta: diag(param.beta),
                c_top: diag(param.c_top),
                w_cubic: [
                    diag(param.w_cubic[0]),
                    diag(param.w_cubic[1]),
                    diag(param.w_cubic[2]),
                    diag(param.w_cubic[3]),
                ],
                radices: param.radices.clone(),
                m: param.m,
                n_vars: param.n_vars,
                var_names: param.var_names.clone(),
                var_roles: param.var_roles.clone(),
                weights: param.weights.clone(),
                c_var_indices: param.c_var_indices.clone(),
                eqs: param.eqs.iter().map(|f| f.map_coeffs(diag)).collect(),
                max_z_deg: param.max_z_deg,
            };
            let scale2 = |c: FieldOpCounts| FieldOpCounts {
                adds: 2 * c.adds,
                muls: 2 * c.muls,
                invs: 2 * c.invs,
            };
            let raw_dual =
                learn_raw_f4_trace_with_ops(&dual_param, (r0_x, r1_x), (r0_y, r1_y), cfg)
                    .map_err(|(e, ops)| (e, scale2(ops)))?;
            let proj0 = |c: (F::Elem, F::Elem)| -> F::Elem { c.0 };
            let init_gens = raw_dual
                .init_gens
                .into_iter()
                .map(|ig| RawInitGen {
                    basis_id: ig.basis_id,
                    lead_is_const_one: ig.lead_is_const_one,
                    lead_param: ig.lead_param.map_coeffs(proj0),
                    tail_params: ig
                        .tail_params
                        .into_iter()
                        .map(|pp| pp.map_coeffs(proj0))
                        .collect(),
                })
                .collect();
            Ok(RawF4Trace {
                fld: param.fld,
                alpha_inv: param.alpha_inv,
                beta: param.beta,
                max_z_deg: param.max_z_deg,
                init_gens,
                basis_lens: raw_dual.basis_lens,
                steps: raw_dual.steps,
                refutation_w_deg: raw_dual.refutation_w_deg,
                refutation_u_deg: raw_dual.refutation_u_deg,
                max_rows_single_step: raw_dual.max_rows_single_step,
                max_cols_single_step: raw_dual.max_cols_single_step,
                max_free_single_step: raw_dual.max_free_single_step,
                total_macaulay_rows: raw_dual.total_macaulay_rows,
                total_pair_rows: raw_dual.total_pair_rows,
                total_syzygy_rows: raw_dual.total_syzygy_rows,
                total_red_rows: raw_dual.total_red_rows,
                learn_ops: scale2(raw_dual.learn_ops),
                learn_ms: raw_dual.learn_ms,
            })
        }

        // ── Compiled Minimal Active Refutation Cone (`CompiledRefutationSLP`) ──

        #[derive(Clone, Debug)]
        pub enum ParamEvalKind<E: Copy + PartialEq> {
            Const(E),
            Dynamic(ParamPoly<E>),
        }

        #[derive(Clone, Debug)]
        pub struct CompiledInitGen<E: Copy + PartialEq> {
            pub compiled_basis_id: u32,
            pub val_offset: u32,
            pub lead_eval: Option<ParamPoly<E>>,
            pub tail_evals: Vec<ParamEvalKind<E>>,
        }

        #[derive(Clone, Debug)]
        pub struct CompiledPairOp {
            pub compiled_basis_id: u32,
            pub col_start: u32,
            pub col_len: u32,
            pub expected_lead_fc: u32,
            pub produced_piv_id: u32,
            pub is_terminal_unit: bool,
        }

        #[derive(Clone, Debug)]
        pub struct CompiledBasisExtract {
            pub piv_id: u32,
            pub compiled_basis_id: u32,
            pub val_offset: u32,
            pub len: u32,
            pub fc_to_slot: Vec<(u32, u32)>,
        }

        #[derive(Clone, Debug)]
        pub struct CompiledStep {
            pub w_deg: u32,
            pub u_deg: u32,
            pub n_cols: usize,
            pub n_free: usize,
            pub col_dispatch: Vec<u32>,
            pub reducers: Vec<(u32, u32, u32)>,
            pub red_tail_cols: Vec<u32>,
            pub pairs: Vec<CompiledPairOp>,
            pub pair_cols: Vec<u32>,
            pub n_active_pivots: usize,
            pub rref_schedule: Vec<u32>,
            pub basis_extracts: Vec<CompiledBasisExtract>,
        }

        #[derive(Clone, Debug)]
        pub struct ConeCompileStats {
            pub refutation_w_deg: u32,
            pub refutation_u_deg: u32,
            pub total_steps: usize,
            pub active_steps: usize,
            pub total_basis_polys: usize,
            pub active_basis_polys: usize,
            pub total_macaulay_rows: usize,
            pub active_cone_rows: usize,
            pub cone_row_prune_pct: f64,
            pub max_step_cols_full: usize,
            pub max_step_cols_active: usize,
            pub learn_ops: FieldOpCounts,
            pub learn_ms: f64,
            pub compile_prune_ms: f64,
        }

        #[derive(Clone, Debug)]
        pub struct CompiledRefutationSLP<F: ConeField> {
            pub fld: F,
            pub alpha_inv: F::Elem,
            pub beta: F::Elem,
            pub max_z_deg: usize,
            pub total_basis_val_slots: usize,
            pub basis_offsets: Vec<(u32, u32)>,
            pub init_gens: Vec<CompiledInitGen<F::Elem>>,
            pub steps: Vec<CompiledStep>,
            pub max_step_cols: usize,
            pub max_step_free: usize,
            pub max_step_pivots: usize,
            pub stats: ConeCompileStats,
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum FallbackReason {
            ZeroInitLead,
            PrunedReducerNonzero,
            UnexpectedLeftNonzero,
            ZeroPivot,
            SyzygyRowNonzero,
            TrailingNonzeroAfterUnit,
            UnexpectedRrefSupport,
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum ReplayVerdict<E: Copy + PartialEq> {
            CertifiedUnsat { unit_val: E },
            NeedsFallback(FallbackReason),
        }

        pub fn compile_minimal_refutation_cone<F: ConeField>(
            raw: &RawF4Trace<F>,
        ) -> CompiledRefutationSLP<F> {
            let t_prune0 = Instant::now();
            let n_steps = raw.steps.len();
            assert!(n_steps >= 1);
            let n_total_basis = raw.basis_lens.len();

            let mut active_basis = vec![false; n_total_basis];
            let mut step_active = vec![false; n_steps];
            let mut step_active_pairs: Vec<Vec<bool>> = raw
                .steps
                .iter()
                .map(|st| vec![false; st.pair_rows.len()])
                .collect();
            let mut step_active_pivs: Vec<Vec<bool>> = raw
                .steps
                .iter()
                .map(|st| vec![false; st.fwd_pivots.len()])
                .collect();
            let mut step_rref_pivs: Vec<Vec<bool>> = raw
                .steps
                .iter()
                .map(|st| vec![false; st.fwd_pivots.len()])
                .collect();
            let mut step_active_reds: Vec<Vec<bool>> = raw
                .steps
                .iter()
                .map(|st| vec![false; st.reducers.len()])
                .collect();

            for s in (0..n_steps).rev() {
                let st = &raw.steps[s];
                let n_piv = st.fwd_pivots.len();

                if s == n_steps - 1 {
                    let u_piv = st.unit_pidx.expect("terminal step must have unit_pidx") as usize;
                    step_active_pivs[s][u_piv] = true;
                    step_active[s] = true;
                } else {
                    let mut any_needed_basis = false;
                    for (pidx, fpiv) in st.fwd_pivots.iter().enumerate() {
                        if let Some(b_id) = fpiv.produced_basis_id {
                            if active_basis[b_id] {
                                step_rref_pivs[s][pidx] = true;
                                any_needed_basis = true;
                            }
                        }
                    }
                    if !any_needed_basis {
                        continue;
                    }
                    step_active[s] = true;
                    let mut order: Vec<usize> = (0..n_piv).collect();
                    order.sort_unstable_by_key(|&pidx| st.fwd_pivots[pidx].lead_fc);
                    for &pidx in &order {
                        if step_rref_pivs[s][pidx] {
                            for &child in &st.fwd_pivots[pidx].rref_children {
                                step_rref_pivs[s][child as usize] = true;
                            }
                        }
                    }
                    for pidx in 0..n_piv {
                        if step_rref_pivs[s][pidx] {
                            step_active_pivs[s][pidx] = true;
                        }
                    }
                }

                for pidx in (0..n_piv).rev() {
                    if step_active_pivs[s][pidx] {
                        let pr_idx = st.fwd_pivots[pidx].pair_row_idx;
                        step_active_pairs[s][pr_idx] = true;
                        for &dep_piv in &st.pair_rows[pr_idx].triggered_fwd_pivots {
                            step_active_pivs[s][dep_piv as usize] = true;
                        }
                    }
                }

                for (pr_idx, pr) in st.pair_rows.iter().enumerate() {
                    if step_active_pairs[s][pr_idx] {
                        active_basis[pr.b_idx] = true;
                        for &r_idx in &pr.triggered_reducers {
                            step_active_reds[s][r_idx as usize] = true;
                        }
                    }
                }
                for (r_idx, red) in st.reducers.iter().enumerate() {
                    if step_active_reds[s][r_idx] {
                        active_basis[red.b_idx] = true;
                    }
                }
            }

            let mut compiled_basis_of_raw = vec![NONE_U32; n_total_basis];
            let mut basis_offsets: Vec<(u32, u32)> = Vec::new();
            let mut total_basis_val_slots = 0usize;
            for (b_id, &is_act) in active_basis.iter().enumerate() {
                if is_act {
                    let cb = basis_offsets.len() as u32;
                    compiled_basis_of_raw[b_id] = cb;
                    let len = raw.basis_lens[b_id];
                    basis_offsets.push((total_basis_val_slots as u32, len as u32));
                    total_basis_val_slots += len;
                }
            }

            let mut compiled_init_gens = Vec::new();
            for ig in &raw.init_gens {
                let cb = compiled_basis_of_raw[ig.basis_id];
                if cb == NONE_U32 {
                    continue;
                }
                let (val_offset, _) = basis_offsets[cb as usize];
                let lead_eval = if ig.lead_is_const_one {
                    None
                } else {
                    Some(ig.lead_param.clone())
                };
                let tail_evals: Vec<ParamEvalKind<F::Elem>> = ig
                    .tail_params
                    .iter()
                    .map(|pp| match pp.as_const(&raw.fld) {
                        Some(c) => ParamEvalKind::Const(c),
                        None => ParamEvalKind::Dynamic(pp.clone()),
                    })
                    .collect();
                compiled_init_gens.push(CompiledInitGen {
                    compiled_basis_id: cb,
                    val_offset,
                    lead_eval,
                    tail_evals,
                });
            }

            let mut compiled_steps = Vec::new();
            let mut active_pair_rows_total = 0usize;
            let mut active_red_rows_total = 0usize;
            let mut max_step_cols_active = 0usize;
            let mut max_step_free = 0usize;
            let mut max_step_pivots = 0usize;

            for s in 0..n_steps {
                if !step_active[s] {
                    continue;
                }
                let st = &raw.steps[s];
                let mut col_touched = vec![false; st.n_cols];
                for (pr_idx, pr) in st.pair_rows.iter().enumerate() {
                    if step_active_pairs[s][pr_idx] {
                        for &c in &pr.cols {
                            col_touched[c as usize] = true;
                        }
                    }
                }
                for (r_idx, red) in st.reducers.iter().enumerate() {
                    if step_active_reds[s][r_idx] {
                        for &c in &red.cols {
                            col_touched[c as usize] = true;
                        }
                    }
                }
                for (pidx, fpiv) in st.fwd_pivots.iter().enumerate() {
                    if step_active_pivs[s][pidx] {
                        col_touched[st.orig_col_of_free[fpiv.lead_fc as usize] as usize] = true;
                        if let Some(b_id) = fpiv.produced_basis_id {
                            if active_basis[b_id] {
                                for &fc in &fpiv.produced_basis_fcs {
                                    col_touched[st.orig_col_of_free[fc as usize] as usize] = true;
                                }
                            }
                        }
                    }
                }
                if s == n_steps - 1 {
                    let u_piv = st.unit_pidx.unwrap() as usize;
                    let u_fc = st.fwd_pivots[u_piv].lead_fc as usize;
                    col_touched[st.orig_col_of_free[u_fc] as usize] = true;
                }

                let mut new_col_of_orig = vec![NONE_U32; st.n_cols];
                let mut active_orig_cols = Vec::new();
                for (orig_c, &touched) in col_touched.iter().enumerate() {
                    if touched {
                        new_col_of_orig[orig_c] = active_orig_cols.len() as u32;
                        active_orig_cols.push(orig_c as u32);
                    }
                }
                let new_n_cols = active_orig_cols.len();

                let mut new_red_of_orig = vec![NONE_U32; st.reducers.len()];
                let mut compiled_reducers = Vec::new();
                let mut red_tail_cols = Vec::new();
                for (r_idx, red) in st.reducers.iter().enumerate() {
                    if step_active_reds[s][r_idx] {
                        let nr = compiled_reducers.len() as u32;
                        new_red_of_orig[r_idx] = nr;
                        let cb = compiled_basis_of_raw[red.b_idx];
                        assert_ne!(cb, NONE_U32);
                        let t_start = red_tail_cols.len() as u32;
                        for &oc in &red.cols[1..] {
                            let nc = new_col_of_orig[oc as usize];
                            assert_ne!(nc, NONE_U32);
                            red_tail_cols.push(nc);
                        }
                        let t_len = (red.cols.len() - 1) as u32;
                        compiled_reducers.push((cb, t_start, t_len));
                    }
                }

                let mut col_dispatch = vec![0u32; new_n_cols];
                let mut new_fc_of_orig_fc = vec![NONE_U32; st.n_free];
                let mut new_n_free = 0usize;
                for (new_c, &orig_c_u32) in active_orig_cols.iter().enumerate() {
                    let orig_c = orig_c_u32 as usize;
                    let orig_r = st.red_at_col[orig_c];
                    if orig_r == NONE_U32 {
                        let orig_fc = st.free_idx_of_col[orig_c] as usize;
                        let nfc = new_n_free as u32;
                        new_n_free += 1;
                        new_fc_of_orig_fc[orig_fc] = nfc;
                        col_dispatch[new_c] = TAG_FREE_BIT | nfc;
                    } else {
                        let nr = new_red_of_orig[orig_r as usize];
                        if nr != NONE_U32 {
                            col_dispatch[new_c] = nr;
                        } else {
                            col_dispatch[new_c] = TAG_GUARD_ZERO;
                        }
                    }
                }

                let mut new_piv_of_orig = vec![NONE_U32; st.fwd_pivots.len()];
                let mut n_active_pivots = 0usize;
                for (pidx, _) in st.fwd_pivots.iter().enumerate() {
                    if step_active_pivs[s][pidx] {
                        new_piv_of_orig[pidx] = n_active_pivots as u32;
                        n_active_pivots += 1;
                    }
                }

                let mut compiled_pairs = Vec::new();
                let mut pair_cols = Vec::new();
                for (pr_idx, pr) in st.pair_rows.iter().enumerate() {
                    if !step_active_pairs[s][pr_idx] {
                        continue;
                    }
                    let cb = compiled_basis_of_raw[pr.b_idx];
                    assert_ne!(cb, NONE_U32);
                    let c_start = pair_cols.len() as u32;
                    for &oc in &pr.cols {
                        let nc = new_col_of_orig[oc as usize];
                        assert_ne!(nc, NONE_U32);
                        pair_cols.push(nc);
                    }
                    let c_len = pr.cols.len() as u32;
                    let (expected_lead_fc, produced_piv_id, is_terminal_unit) =
                        if let Some(orig_piv_u32) = pr.produced_piv {
                            let orig_piv = orig_piv_u32 as usize;
                            let npiv = new_piv_of_orig[orig_piv];
                            assert_ne!(npiv, NONE_U32);
                            let fpiv = &st.fwd_pivots[orig_piv];
                            let nfc = new_fc_of_orig_fc[fpiv.lead_fc as usize];
                            assert_ne!(nfc, NONE_U32);
                            let is_term = s == n_steps - 1 && st.unit_pidx == Some(orig_piv_u32);
                            (nfc, npiv, is_term)
                        } else {
                            (NONE_U32, NONE_U32, false)
                        };

                    compiled_pairs.push(CompiledPairOp {
                        compiled_basis_id: cb,
                        col_start: c_start,
                        col_len: c_len,
                        expected_lead_fc,
                        produced_piv_id,
                        is_terminal_unit,
                    });
                    if is_terminal_unit {
                        break;
                    }
                }

                let mut rref_list: Vec<(u32, u32)> = Vec::new();
                for (pidx, fpiv) in st.fwd_pivots.iter().enumerate() {
                    if step_rref_pivs[s][pidx] {
                        let npiv = new_piv_of_orig[pidx];
                        assert_ne!(npiv, NONE_U32);
                        let nfc = new_fc_of_orig_fc[fpiv.lead_fc as usize];
                        assert_ne!(nfc, NONE_U32);
                        rref_list.push((nfc, npiv));
                    }
                }
                rref_list.sort_unstable_by_key(|a| std::cmp::Reverse(a.0));
                let rref_schedule: Vec<u32> = rref_list.into_iter().map(|(_, npiv)| npiv).collect();

                let mut basis_extracts = Vec::new();
                for (pidx, fpiv) in st.fwd_pivots.iter().enumerate() {
                    if let Some(b_id) = fpiv.produced_basis_id {
                        let cb = compiled_basis_of_raw[b_id];
                        if cb != NONE_U32 {
                            let npiv = new_piv_of_orig[pidx];
                            assert_ne!(npiv, NONE_U32);
                            let (val_offset, len) = basis_offsets[cb as usize];
                            assert_eq!(len as usize, fpiv.produced_basis_fcs.len());
                            let mut fc_to_slot =
                                Vec::with_capacity(fpiv.produced_basis_fcs.len() - 1);
                            for (slot_idx, &orig_fc) in
                                fpiv.produced_basis_fcs.iter().enumerate().skip(1)
                            {
                                let nfc = new_fc_of_orig_fc[orig_fc as usize];
                                assert_ne!(nfc, NONE_U32);
                                fc_to_slot.push((nfc, slot_idx as u32));
                            }
                            basis_extracts.push(CompiledBasisExtract {
                                piv_id: npiv,
                                compiled_basis_id: cb,
                                val_offset,
                                len,
                                fc_to_slot,
                            });
                        }
                    }
                }

                active_pair_rows_total += compiled_pairs.len();
                active_red_rows_total += compiled_reducers.len();
                max_step_cols_active = max_step_cols_active.max(new_n_cols);
                max_step_free = max_step_free.max(new_n_free);
                max_step_pivots = max_step_pivots.max(n_active_pivots);

                compiled_steps.push(CompiledStep {
                    w_deg: st.w_deg,
                    u_deg: st.u_deg,
                    n_cols: new_n_cols,
                    n_free: new_n_free,
                    col_dispatch,
                    reducers: compiled_reducers,
                    red_tail_cols,
                    pairs: compiled_pairs,
                    pair_cols,
                    n_active_pivots,
                    rref_schedule,
                    basis_extracts,
                });
            }

            let active_cone_rows = active_pair_rows_total + active_red_rows_total;
            let cone_row_prune_pct = if raw.total_macaulay_rows > 0 {
                ((1.0 - (active_cone_rows as f64) / (raw.total_macaulay_rows as f64)) * 10_000.0)
                    .round()
                    / 100.0
            } else {
                0.0
            };
            let compile_prune_ms = t_prune0.elapsed().as_secs_f64() * 1e3;

            let stats = ConeCompileStats {
                refutation_w_deg: raw.refutation_w_deg,
                refutation_u_deg: raw.refutation_u_deg,
                total_steps: n_steps,
                active_steps: compiled_steps.len(),
                total_basis_polys: n_total_basis,
                active_basis_polys: basis_offsets.len(),
                total_macaulay_rows: raw.total_macaulay_rows,
                active_cone_rows,
                cone_row_prune_pct,
                max_step_cols_full: raw.max_cols_single_step,
                max_step_cols_active,
                learn_ops: raw.learn_ops,
                learn_ms: raw.learn_ms,
                compile_prune_ms,
            };

            CompiledRefutationSLP {
                fld: raw.fld,
                alpha_inv: raw.alpha_inv,
                beta: raw.beta,
                max_z_deg: raw.max_z_deg,
                total_basis_val_slots,
                basis_offsets,
                init_gens: compiled_init_gens,
                steps: compiled_steps,
                max_step_cols: max_step_cols_active,
                max_step_free,
                max_step_pivots,
                stats,
            }
        }

        // ══════════════════════════════════════════════════════════════════════════════
        // Cost-Guided Wavefront-Batched CSE Active-Cone Compiler & Guarded Replay
        // (`CseCompressedConeSLP`)
        // ══════════════════════════════════════════════════════════════════════════════

        #[derive(Clone, Debug)]
        pub enum CseTailTerm<E: Copy + PartialEq> {
            ConstVal(E),
            ParamId(u32),
        }

        #[derive(Clone, Debug)]
        pub struct CseDynamicInitGen<E: Copy + PartialEq> {
            pub val_offset: u32,
            pub lead_param_id: Option<u32>,
            pub tail_terms: Vec<CseTailTerm<E>>,
        }

        #[derive(Clone, Debug)]
        pub struct ConstReducerCSE<E: Copy + PartialEq> {
            pub pos_one_cols: Vec<u32>,
            pub neg_one_cols: Vec<u32>,
            pub grouped_consts: Vec<(E, Vec<u32>)>,
        }

        #[derive(Clone, Debug)]
        pub enum CseReducerKind<E: Copy + PartialEq> {
            ConstFactored(ConstReducerCSE<E>),
            Dynamic {
                rb_cb: u32,
                t_start: u32,
                t_len: u32,
            },
        }

        #[derive(Clone, Debug)]
        pub enum CseStepMode {
            ProjectiveSingleBatch,
            MonicWavefronts {
                waves: Vec<Vec<u32>>,
                terminal_pair_idx: Option<u32>,
            },
        }

        #[derive(Clone, Debug)]
        pub struct CseStep<E: Copy + PartialEq> {
            pub w_deg: u32,
            pub u_deg: u32,
            pub n_cols: usize,
            pub n_free: usize,
            pub col_dispatch: Vec<u32>,
            pub reducers: Vec<CseReducerKind<E>>,
            pub red_tail_cols: Vec<u32>,
            pub pairs: Vec<CompiledPairOp>,
            pub pair_cols: Vec<u32>,
            pub mode: CseStepMode,
            pub n_active_pivots: usize,
            pub rref_schedule: Vec<u32>,
            pub basis_extracts: Vec<CompiledBasisExtract>,
        }

        #[derive(Clone, Debug, Default)]
        pub struct CseCompileStats {
            pub total_param_exprs_raw: usize,
            pub unique_param_exprs_cse: usize,
            pub const_folded_init_gens: usize,
            pub dynamic_init_gens: usize,
            pub total_active_reducers: usize,
            pub const_factored_reducers: usize,
            pub dag_levels: usize,
            pub total_waves: usize,
            pub cse_compile_ms: f64,
        }

        #[derive(Clone, Debug)]
        pub struct CseCompressedConeSLP<F: ConeField> {
            pub fld: F,
            pub alpha_inv: F::Elem,
            pub beta: F::Elem,
            pub max_z_deg: usize,
            pub basis_offsets: Vec<(u32, u32)>,
            pub const_basis_template: Vec<F::Elem>,
            pub unique_params: Vec<ParamPoly<F::Elem>>,
            pub dynamic_init_gens: Vec<CseDynamicInitGen<F::Elem>>,
            pub steps: Vec<CseStep<F::Elem>>,
            pub dag_levels: Vec<Vec<u32>>,
            pub max_step_cols: usize,
            pub max_step_free: usize,
            pub max_step_pivots: usize,
            pub max_level_pivots: usize,
            pub max_level_steps: usize,
            pub cone_stats: ConeCompileStats,
            pub cse_stats: CseCompileStats,
        }

        pub struct CseReplayWorkspace<F: ConeField> {
            z_pows: Vec<F::Elem>,
            param_vals: Vec<F::Elem>,
            basis_vals: Vec<F::Elem>,
            col_acc: SparseFieldAcc<F>,
            free_acc: SparseFieldAcc<F>,
            rref_acc: SparseFieldAcc<F>,
            pivot_at_free: Vec<u32>,
            piv_leads: Vec<F::Elem>,
            level_piv_ranges: Vec<(u32, u32)>,
            step_piv_bases: Vec<usize>,
            piv_entries: Vec<(u32, F::Elem)>,
            level_pending: Vec<(u32, u32)>,
            wave_pending: Vec<(u32, u32, u32, u32)>,
            batch_vals: Vec<F::Elem>,
            batch_invs: Vec<F::Elem>,
            batch_map: Vec<usize>,
            batch_prefix: Vec<F::Elem>,
            batch_nonunit: Vec<usize>,
            rref_rows: Vec<Vec<(u32, F::Elem)>>,
            rref_done: Vec<bool>,
            rref_stack: Vec<usize>,
            fc_slot_lookup: Vec<u32>,
        }

        impl<F: ConeField> CseReplayWorkspace<F> {
            pub fn for_cse_slp(slp: &CseCompressedConeSLP<F>) -> Self {
                let z = slp.fld.zero();
                let one = slp.fld.one();
                let mut col_acc = SparseFieldAcc::new();
                let mut free_acc = SparseFieldAcc::new();
                let mut rref_acc = SparseFieldAcc::new();
                col_acc.prepare(slp.max_step_cols.max(16), &slp.fld);
                free_acc.prepare(slp.max_step_free.max(16), &slp.fld);
                rref_acc.prepare(slp.max_step_free.max(16), &slp.fld);
                let max_batch = slp.max_level_pivots.max(slp.dynamic_init_gens.len()).max(8);
                Self {
                    z_pows: vec![z; slp.max_z_deg + 1],
                    param_vals: vec![z; slp.unique_params.len().max(1)],
                    basis_vals: slp.const_basis_template.clone(),
                    col_acc,
                    free_acc,
                    rref_acc,
                    pivot_at_free: vec![NONE_U32; slp.max_step_free.max(1)],
                    piv_leads: vec![one; slp.max_step_pivots.max(1)],
                    level_piv_ranges: Vec::with_capacity(slp.max_level_pivots.max(16)),
                    step_piv_bases: Vec::with_capacity(slp.max_level_steps.max(8)),
                    piv_entries: Vec::with_capacity(slp.max_level_pivots * 8 + 128),
                    level_pending: Vec::with_capacity(max_batch),
                    wave_pending: Vec::with_capacity(slp.max_step_pivots.max(8)),
                    batch_vals: Vec::with_capacity(max_batch),
                    batch_invs: Vec::with_capacity(max_batch),
                    batch_map: Vec::with_capacity(max_batch),
                    batch_prefix: Vec::with_capacity(max_batch),
                    batch_nonunit: Vec::with_capacity(max_batch),
                    rref_rows: (0..slp.max_step_pivots.max(1))
                        .map(|_| Vec::new())
                        .collect(),
                    rref_done: vec![false; slp.max_step_pivots.max(1)],
                    rref_stack: Vec::with_capacity(64),
                    fc_slot_lookup: vec![NONE_U32; slp.max_step_free.max(1)],
                }
            }
        }

        pub fn compile_cse_compressed_cone<F: ConeField>(
            raw: &CompiledRefutationSLP<F>,
        ) -> CseCompressedConeSLP<F> {
            let t0 = Instant::now();
            let fld = &raw.fld;
            let neg_one = fld.neg(fld.one());
            let inv_equiv = fld.inv_mul_equiv();

            let n_basis = raw.basis_offsets.len();
            let mut is_const_basis = vec![false; n_basis];
            let mut const_basis_template = vec![fld.zero(); raw.total_basis_val_slots.max(1)];

            let mut unique_params: Vec<ParamPoly<F::Elem>> = Vec::new();
            let mut total_param_exprs_raw = 0usize;
            let mut intern_param =
                |pp: &ParamPoly<F::Elem>, uniq: &mut Vec<ParamPoly<F::Elem>>| -> u32 {
                    total_param_exprs_raw += 1;
                    if let Some(pos) = uniq.iter().position(|x| x == pp) {
                        pos as u32
                    } else {
                        let id = uniq.len() as u32;
                        uniq.push(pp.clone());
                        id
                    }
                };

            let mut dynamic_init_gens = Vec::new();
            let mut const_folded_init_gens = 0usize;

            for ig in &raw.init_gens {
                let cb = ig.compiled_basis_id as usize;
                let base = ig.val_offset as usize;
                let all_const = ig.lead_eval.is_none()
                    && ig
                        .tail_evals
                        .iter()
                        .all(|te| matches!(te, ParamEvalKind::Const(_)));
                if all_const {
                    is_const_basis[cb] = true;
                    const_folded_init_gens += 1;
                    const_basis_template[base] = fld.one();
                    for (i, te) in ig.tail_evals.iter().enumerate() {
                        if let ParamEvalKind::Const(c) = *te {
                            const_basis_template[base + 1 + i] = c;
                        }
                    }
                } else {
                    let lead_param_id = ig
                        .lead_eval
                        .as_ref()
                        .map(|lpp| intern_param(lpp, &mut unique_params));
                    let tail_terms = ig
                        .tail_evals
                        .iter()
                        .map(|te| match te {
                            ParamEvalKind::Const(c) => CseTailTerm::ConstVal(*c),
                            ParamEvalKind::Dynamic(pp) => {
                                CseTailTerm::ParamId(intern_param(pp, &mut unique_params))
                            }
                        })
                        .collect();
                    dynamic_init_gens.push(CseDynamicInitGen {
                        val_offset: ig.val_offset,
                        lead_param_id,
                        tail_terms,
                    });
                }
            }

            let mut total_active_reducers = 0usize;
            let mut const_factored_reducers = 0usize;
            let mut total_waves = 0usize;

            let mut basis_avail_level = vec![0usize; n_basis];
            let mut step_levels = Vec::with_capacity(raw.steps.len());
            let mut max_step_level = 0usize;
            let mut cse_steps = Vec::with_capacity(raw.steps.len());

            for st in &raw.steps {
                total_active_reducers += st.reducers.len();
                let mut lvl = 0usize;
                for &(rb_cb, _, _) in &st.reducers {
                    lvl = lvl.max(basis_avail_level[rb_cb as usize]);
                }
                for p_op in &st.pairs {
                    lvl = lvl.max(basis_avail_level[p_op.compiled_basis_id as usize]);
                }
                step_levels.push(lvl);
                max_step_level = max_step_level.max(lvl);
                for ext in &st.basis_extracts {
                    basis_avail_level[ext.compiled_basis_id as usize] = lvl + 1;
                }

                let mut cse_reducers = Vec::with_capacity(st.reducers.len());
                for &(rb_cb, t_start, t_len) in &st.reducers {
                    if is_const_basis[rb_cb as usize] {
                        const_factored_reducers += 1;
                        let (rb_off, _) = raw.basis_offsets[rb_cb as usize];
                        let cols = &st.red_tail_cols
                            [(t_start as usize)..(t_start as usize + t_len as usize)];
                        let coeffs = &const_basis_template
                            [(rb_off as usize + 1)..(rb_off as usize + 1 + t_len as usize)];
                        let mut pos_one_cols = Vec::new();
                        let mut neg_one_cols = Vec::new();
                        let mut grouped_consts: Vec<(F::Elem, Vec<u32>)> = Vec::new();
                        for (&c_col, &cv) in cols.iter().zip(coeffs) {
                            if fld.is_zero(cv) {
                                continue;
                            } else if fld.is_one(cv) {
                                pos_one_cols.push(c_col);
                            } else if cv == neg_one {
                                neg_one_cols.push(c_col);
                            } else if let Some(grp) =
                                grouped_consts.iter_mut().find(|(g_c, _)| *g_c == cv)
                            {
                                grp.1.push(c_col);
                            } else {
                                grouped_consts.push((cv, vec![c_col]));
                            }
                        }
                        cse_reducers.push(CseReducerKind::ConstFactored(ConstReducerCSE {
                            pos_one_cols,
                            neg_one_cols,
                            grouped_consts,
                        }));
                    } else {
                        cse_reducers.push(CseReducerKind::Dynamic {
                            rb_cb,
                            t_start,
                            t_len,
                        });
                    }
                }

                let free_words = st.n_free.div_ceil(64).max(1);
                let n_reds = st.reducers.len();
                let mut red_free_supp: Vec<Option<Vec<u64>>> = vec![None; n_reds];

                fn compute_red_supp(
                    r_idx: usize,
                    st_reducers: &[(u32, u32, u32)],
                    red_tail_cols: &[u32],
                    col_dispatch: &[u32],
                    free_words: usize,
                    memo: &mut [Option<Vec<u64>>],
                ) {
                    if memo[r_idx].is_some() {
                        return;
                    }
                    let mut bits = vec![0u64; free_words];
                    let (_, t_start, t_len) = st_reducers[r_idx];
                    let cols =
                        &red_tail_cols[(t_start as usize)..(t_start as usize + t_len as usize)];
                    for &c_u32 in cols {
                        let tag = col_dispatch[c_u32 as usize];
                        if (tag & TAG_FREE_BIT) != 0 {
                            let fc = (tag & !TAG_FREE_BIT) as usize;
                            bits[fc >> 6] |= 1u64 << (fc & 63);
                        } else if tag != TAG_GUARD_ZERO {
                            let child_r = tag as usize;
                            compute_red_supp(
                                child_r,
                                st_reducers,
                                red_tail_cols,
                                col_dispatch,
                                free_words,
                                memo,
                            );
                            let child_bits = memo[child_r].as_ref().unwrap();
                            for (dst, &src) in bits.iter_mut().zip(child_bits) {
                                *dst |= src;
                            }
                        }
                    }
                    memo[r_idx] = Some(bits);
                }

                for r_idx in 0..n_reds {
                    compute_red_supp(
                        r_idx,
                        &st.reducers,
                        &st.red_tail_cols,
                        &st.col_dispatch,
                        free_words,
                        &mut red_free_supp,
                    );
                }

                let n_pairs = st.pairs.len();
                let mut static_piv_pair_at_fc = vec![NONE_U32; st.n_free];
                let mut full_free_supp: Vec<Vec<u64>> = Vec::with_capacity(n_pairs);
                let mut wave_of_pair = vec![0u32; n_pairs];
                let mut terminal_pair_idx: Option<u32> = None;
                let mut max_nonterm_wave: Option<u32> = None;

                for (p_idx, p_op) in st.pairs.iter().enumerate() {
                    let mut supp = vec![0u64; free_words];
                    let p_cols = &st.pair_cols[(p_op.col_start as usize)
                        ..(p_op.col_start as usize + p_op.col_len as usize)];
                    for &c_u32 in p_cols {
                        let tag = st.col_dispatch[c_u32 as usize];
                        if (tag & TAG_FREE_BIT) != 0 {
                            let fc = (tag & !TAG_FREE_BIT) as usize;
                            supp[fc >> 6] |= 1u64 << (fc & 63);
                        } else if tag != TAG_GUARD_ZERO {
                            let r_bits = red_free_supp[tag as usize].as_ref().unwrap();
                            for (dst, &src) in supp.iter_mut().zip(r_bits) {
                                *dst |= src;
                            }
                        }
                    }
                    let limit_fc = if p_op.expected_lead_fc == NONE_U32 {
                        st.n_free
                    } else {
                        p_op.expected_lead_fc as usize
                    };
                    let mut w_dep = 0u32;
                    for fc in 0..limit_fc {
                        if ((supp[fc >> 6] >> (fc & 63)) & 1) == 1 {
                            let dep_pair = static_piv_pair_at_fc[fc];
                            if dep_pair != NONE_U32 {
                                let dp = dep_pair as usize;
                                w_dep = w_dep.max(wave_of_pair[dp] + 1);
                                for wi in (fc >> 6)..free_words {
                                    supp[wi] |= full_free_supp[dp][wi];
                                }
                            }
                        }
                    }
                    wave_of_pair[p_idx] = w_dep;
                    if p_op.is_terminal_unit {
                        terminal_pair_idx = Some(p_idx as u32);
                    } else {
                        max_nonterm_wave =
                            Some(max_nonterm_wave.map_or(w_dep, |cur| cur.max(w_dep)));
                        if p_op.expected_lead_fc != NONE_U32 {
                            static_piv_pair_at_fc[p_op.expected_lead_fc as usize] = p_idx as u32;
                        }
                    }
                    full_free_supp.push(supp);
                }

                let n_waves_step = max_nonterm_wave.map_or(0, |mw| (mw as usize) + 1);
                let k = st.n_active_pivots;
                let saved_invs = n_waves_step.saturating_sub(1);
                let est_muls_per_saved_inv = if saved_invs == 0 || k <= 1 {
                    0
                } else {
                    (k * (k - 1) * st.n_free) / (6 * saved_invs) + 3
                };

                let mode = if (n_waves_step <= 1 && terminal_pair_idx.is_none())
                    || (saved_invs >= 1 && est_muls_per_saved_inv <= inv_equiv)
                {
                    total_waves += 1;
                    CseStepMode::ProjectiveSingleBatch
                } else {
                    let mut waves: Vec<Vec<u32>> = vec![Vec::new(); n_waves_step];
                    for (p_idx, p_op) in st.pairs.iter().enumerate() {
                        if !p_op.is_terminal_unit {
                            waves[wave_of_pair[p_idx] as usize].push(p_idx as u32);
                        }
                    }
                    total_waves += waves.len().max(1);
                    CseStepMode::MonicWavefronts {
                        waves,
                        terminal_pair_idx,
                    }
                };

                cse_steps.push(CseStep {
                    w_deg: st.w_deg,
                    u_deg: st.u_deg,
                    n_cols: st.n_cols,
                    n_free: st.n_free,
                    col_dispatch: st.col_dispatch.clone(),
                    reducers: cse_reducers,
                    red_tail_cols: st.red_tail_cols.clone(),
                    pairs: st.pairs.clone(),
                    pair_cols: st.pair_cols.clone(),
                    mode,
                    n_active_pivots: st.n_active_pivots,
                    rref_schedule: st.rref_schedule.clone(),
                    basis_extracts: st.basis_extracts.clone(),
                });
            }

            let n_dag_levels = if cse_steps.is_empty() {
                0
            } else {
                max_step_level + 1
            };
            let mut dag_levels: Vec<Vec<u32>> = vec![Vec::new(); n_dag_levels];
            for (s_idx, &lvl) in step_levels.iter().enumerate() {
                dag_levels[lvl].push(s_idx as u32);
            }
            let mut max_level_pivots = 0usize;
            let mut max_level_steps = 0usize;
            for lvl_steps in &dag_levels {
                max_level_steps = max_level_steps.max(lvl_steps.len());
                let pivs_in_lvl: usize = lvl_steps
                    .iter()
                    .map(|&si| cse_steps[si as usize].n_active_pivots)
                    .sum();
                max_level_pivots = max_level_pivots.max(pivs_in_lvl);
            }

            let cse_stats = CseCompileStats {
                total_param_exprs_raw,
                unique_param_exprs_cse: unique_params.len(),
                const_folded_init_gens,
                dynamic_init_gens: dynamic_init_gens.len(),
                total_active_reducers,
                const_factored_reducers,
                dag_levels: n_dag_levels,
                total_waves,
                cse_compile_ms: t0.elapsed().as_secs_f64() * 1e3,
            };

            CseCompressedConeSLP {
                fld: raw.fld,
                alpha_inv: raw.alpha_inv,
                beta: raw.beta,
                max_z_deg: raw.max_z_deg,
                basis_offsets: raw.basis_offsets.clone(),
                const_basis_template,
                unique_params,
                dynamic_init_gens,
                steps: cse_steps,
                dag_levels,
                max_step_cols: raw.max_step_cols,
                max_step_free: raw.max_step_free,
                max_step_pivots: raw.max_step_pivots,
                max_level_pivots,
                max_level_steps,
                cone_stats: raw.stats.clone(),
                cse_stats,
            }
        }

        #[inline(always)]
        #[allow(clippy::too_many_arguments)]
        fn add_mul_dynamic_zip_cse<F: ConeField>(
            acc: &mut SparseFieldAcc<F>,
            f: F::Elem,
            neg_f: F::Elem,
            f_is_pos_one: bool,
            f_is_neg_one: bool,
            neg_one: F::Elem,
            cols: &[u32],
            coeffs: &[F::Elem],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) {
            if f_is_pos_one {
                for (&cc_u32, &rv) in cols.iter().zip(coeffs) {
                    if !fld.is_zero(rv) {
                        ops.adds += acc.add_single(cc_u32 as usize, fld.neg(rv), fld);
                    }
                }
            } else if f_is_neg_one {
                for (&cc_u32, &rv) in cols.iter().zip(coeffs) {
                    if !fld.is_zero(rv) {
                        ops.adds += acc.add_single(cc_u32 as usize, rv, fld);
                    }
                }
            } else {
                for (&cc_u32, &rv) in cols.iter().zip(coeffs) {
                    if fld.is_zero(rv) {
                        continue;
                    }
                    let prod = if fld.is_one(rv) {
                        neg_f
                    } else if rv == neg_one {
                        f
                    } else {
                        ops.muls += 1;
                        fld.mul(neg_f, rv)
                    };
                    ops.adds += acc.add_single(cc_u32 as usize, prod, fld);
                }
            }
        }

        #[inline(always)]
        fn add_mul_slice_cse<F: ConeField>(
            acc: &mut SparseFieldAcc<F>,
            f: F::Elem,
            neg_f: F::Elem,
            neg_one: F::Elem,
            tail: &[(u32, F::Elem)],
            fld: &F,
            ops: &mut FieldOpCounts,
        ) {
            if tail.is_empty() {
                return;
            }
            if fld.is_one(f) {
                for &(cc_u32, rv) in tail {
                    ops.adds += acc.add_single(cc_u32 as usize, fld.neg(rv), fld);
                }
            } else if f == neg_one {
                for &(cc_u32, rv) in tail {
                    ops.adds += acc.add_single(cc_u32 as usize, rv, fld);
                }
            } else {
                for &(cc_u32, rv) in tail {
                    let prod = if fld.is_one(rv) {
                        neg_f
                    } else if rv == neg_one {
                        f
                    } else {
                        ops.muls += 1;
                        fld.mul(neg_f, rv)
                    };
                    ops.adds += acc.add_single(cc_u32 as usize, prod, fld);
                }
            }
        }

        #[inline]
        #[allow(clippy::too_many_arguments)]
        fn run_phase_a_cse<F: ConeField>(
            st: &CseStep<F::Elem>,
            p_op: &CompiledPairOp,
            basis_offsets: &[(u32, u32)],
            basis_vals: &[F::Elem],
            col_acc: &mut SparseFieldAcc<F>,
            free_acc: &mut SparseFieldAcc<F>,
            neg_one: F::Elem,
            fld: &F,
            ops: &mut FieldOpCounts,
        ) -> Result<(), FallbackReason> {
            let (b_off, b_len) = basis_offsets[p_op.compiled_basis_id as usize];
            let r_cols = &st.pair_cols
                [(p_op.col_start as usize)..(p_op.col_start as usize + p_op.col_len as usize)];
            let r_coeffs = &basis_vals[(b_off as usize)..(b_off as usize + b_len as usize)];

            col_acc.prepare(st.n_cols, fld);
            free_acc.prepare(st.n_free, fld);
            for (&c, &v) in r_cols.iter().zip(r_coeffs) {
                col_acc.set_nonzero(c as usize, v, fld);
            }

            let mut cur_idx1 = (r_cols[0] as usize) >> 12;
            while let Some((c, f)) = col_acc.next_and_clear(&mut cur_idx1, fld) {
                if fld.is_zero(f) {
                    continue;
                }
                let tag = st.col_dispatch[c];
                if (tag & TAG_FREE_BIT) != 0 {
                    free_acc.set_nonzero((tag & !TAG_FREE_BIT) as usize, f, fld);
                } else if tag == TAG_GUARD_ZERO {
                    col_acc.clear_all(fld);
                    free_acc.clear_all(fld);
                    return Err(FallbackReason::PrunedReducerNonzero);
                } else {
                    let f_is_pos_one = fld.is_one(f);
                    let f_is_neg_one = !f_is_pos_one && f == neg_one;
                    let neg_f = fld.neg(f);
                    match st.reducers[tag as usize] {
                        CseReducerKind::ConstFactored(ref cr) => {
                            for &col_u32 in &cr.pos_one_cols {
                                ops.adds += col_acc.add_single(col_u32 as usize, neg_f, fld);
                            }
                            for &col_u32 in &cr.neg_one_cols {
                                ops.adds += col_acc.add_single(col_u32 as usize, f, fld);
                            }
                            if f_is_pos_one {
                                for &(cv, ref c_list) in &cr.grouped_consts {
                                    let prod = fld.neg(cv);
                                    for &col_u32 in c_list {
                                        ops.adds += col_acc.add_single(col_u32 as usize, prod, fld);
                                    }
                                }
                            } else if f_is_neg_one {
                                for &(cv, ref c_list) in &cr.grouped_consts {
                                    for &col_u32 in c_list {
                                        ops.adds += col_acc.add_single(col_u32 as usize, cv, fld);
                                    }
                                }
                            } else {
                                for &(cv, ref c_list) in &cr.grouped_consts {
                                    ops.muls += 1;
                                    let prod = fld.mul(neg_f, cv);
                                    for &col_u32 in c_list {
                                        ops.adds += col_acc.add_single(col_u32 as usize, prod, fld);
                                    }
                                }
                            }
                        }
                        CseReducerKind::Dynamic {
                            rb_cb,
                            t_start,
                            t_len,
                        } => {
                            let (rb_off, _) = basis_offsets[rb_cb as usize];
                            let red_cols = &st.red_tail_cols
                                [(t_start as usize)..(t_start as usize + t_len as usize)];
                            let red_coeffs = &basis_vals
                                [(rb_off as usize + 1)..(rb_off as usize + 1 + t_len as usize)];
                            add_mul_dynamic_zip_cse(
                                col_acc,
                                f,
                                neg_f,
                                f_is_pos_one,
                                f_is_neg_one,
                                neg_one,
                                red_cols,
                                red_coeffs,
                                fld,
                                ops,
                            );
                        }
                    }
                }
            }
            Ok(())
        }

        pub fn replay_cse_cone<F: ConeField>(
            slp: &CseCompressedConeSLP<F>,
            ws: &mut CseReplayWorkspace<F>,
            x_r: F::Elem,
            y_r: F::Elem,
        ) -> (ReplayVerdict<F::Elem>, FieldOpCounts) {
            let fld = &slp.fld;
            let one = fld.one();
            let neg_one = fld.neg(one);
            let mut ops = FieldOpCounts::default();

            ops.adds += 1;
            let diff = fld.sub(x_r, slp.beta);
            let zr = if fld.is_one(slp.alpha_inv) {
                diff
            } else {
                ops.muls += 1;
                fld.mul(diff, slp.alpha_inv)
            };
            ws.z_pows[0] = one;
            for d in 1..=slp.max_z_deg {
                ops.muls += 1;
                ws.z_pows[d] = fld.mul(ws.z_pows[d - 1], zr);
            }

            for (pid, pp) in slp.unique_params.iter().enumerate() {
                ws.param_vals[pid] = pp.eval_with_zpows_counted(&ws.z_pows, y_r, fld, &mut ops);
            }

            ws.batch_vals.clear();
            ws.batch_map.clear();
            for (ig_idx, dig) in slp.dynamic_init_gens.iter().enumerate() {
                if let Some(lpid) = dig.lead_param_id {
                    let lv = ws.param_vals[lpid as usize];
                    if fld.is_zero(lv) {
                        return (
                            ReplayVerdict::NeedsFallback(FallbackReason::ZeroInitLead),
                            ops,
                        );
                    }
                    if !fld.is_one(lv) && lv != neg_one {
                        ws.batch_vals.push(lv);
                        ws.batch_map.push(ig_idx);
                    }
                }
            }
            if !ws.batch_vals.is_empty() {
                ws.batch_invs.resize(ws.batch_vals.len(), fld.zero());
                if !montgomery_batch_inv_counted(
                    &ws.batch_vals,
                    &mut ws.batch_invs,
                    &mut ws.batch_prefix,
                    &mut ws.batch_nonunit,
                    fld,
                    &mut ops,
                ) {
                    return (
                        ReplayVerdict::NeedsFallback(FallbackReason::ZeroInitLead),
                        ops,
                    );
                }
            }

            let mut b_pos = 0usize;
            for (ig_idx, dig) in slp.dynamic_init_gens.iter().enumerate() {
                let base = dig.val_offset as usize;
                ws.basis_vals[base] = one;
                let inv_opt = if b_pos < ws.batch_map.len() && ws.batch_map[b_pos] == ig_idx {
                    let inv = ws.batch_invs[b_pos];
                    b_pos += 1;
                    Some(inv)
                } else if let Some(lpid) = dig.lead_param_id {
                    let lv = ws.param_vals[lpid as usize];
                    if lv == neg_one {
                        Some(neg_one)
                    } else {
                        None
                    }
                } else {
                    None
                };
                for (i, term) in dig.tail_terms.iter().enumerate() {
                    let mut tv = match *term {
                        CseTailTerm::ConstVal(c) => c,
                        CseTailTerm::ParamId(pid) => ws.param_vals[pid as usize],
                    };
                    if let Some(inv) = inv_opt {
                        if !fld.is_zero(tv) {
                            if inv == neg_one {
                                tv = fld.neg(tv);
                            } else if !fld.is_one(inv) {
                                ops.muls += 1;
                                tv = fld.mul(tv, inv);
                            }
                        }
                    }
                    ws.basis_vals[base + 1 + i] = tv;
                }
            }

            for lvl_steps in &slp.dag_levels {
                ws.piv_entries.clear();
                ws.level_piv_ranges.clear();
                ws.step_piv_bases.clear();
                ws.level_pending.clear();
                ws.batch_vals.clear();

                for &s_idx_u32 in lvl_steps {
                    let st = &slp.steps[s_idx_u32 as usize];
                    let piv_base = ws.level_piv_ranges.len();
                    ws.step_piv_bases.push(piv_base);
                    ws.level_piv_ranges
                        .resize(piv_base + st.n_active_pivots, (0, 0));
                    ws.pivot_at_free[..st.n_free].fill(NONE_U32);

                    match st.mode {
                        CseStepMode::ProjectiveSingleBatch => {
                            ws.piv_leads[..st.n_active_pivots].fill(one);
                            for p_op in &st.pairs {
                                if let Err(reason) = run_phase_a_cse(
                                    st,
                                    p_op,
                                    &slp.basis_offsets,
                                    &ws.basis_vals,
                                    &mut ws.col_acc,
                                    &mut ws.free_acc,
                                    neg_one,
                                    fld,
                                    &mut ops,
                                ) {
                                    return (ReplayVerdict::NeedsFallback(reason), ops);
                                }

                                if p_op.expected_lead_fc == NONE_U32 {
                                    let mut f_idx1 = 0usize;
                                    while let Some((fc, f)) =
                                        ws.free_acc.next_and_clear(&mut f_idx1, fld)
                                    {
                                        if fld.is_zero(f) {
                                            continue;
                                        }
                                        let pidx = ws.pivot_at_free[fc];
                                        if pidx != NONE_U32 {
                                            let (ps, pe) =
                                                ws.level_piv_ranges[piv_base + pidx as usize];
                                            if pe > ps + 1 {
                                                let dj = ws.piv_leads[pidx as usize];
                                                if dj == neg_one {
                                                    ws.free_acc.neg_remaining(f_idx1, fld);
                                                } else if !fld.is_one(dj) {
                                                    ops.muls += ws
                                                        .free_acc
                                                        .scale_remaining(f_idx1, dj, neg_one, fld);
                                                }
                                                let piv_tail = &ws.piv_entries
                                                    [(ps as usize + 1)..(pe as usize)];
                                                add_mul_slice_cse(
                                                    &mut ws.free_acc,
                                                    f,
                                                    fld.neg(f),
                                                    neg_one,
                                                    piv_tail,
                                                    fld,
                                                    &mut ops,
                                                );
                                            }
                                        } else {
                                            ws.free_acc.clear_all(fld);
                                            return (
                                                ReplayVerdict::NeedsFallback(
                                                    FallbackReason::SyzygyRowNonzero,
                                                ),
                                                ops,
                                            );
                                        }
                                    }
                                    continue;
                                }

                                let exp_fc = p_op.expected_lead_fc as usize;
                                let is_term = p_op.is_terminal_unit;
                                let mut row_scale = one;
                                let mut f_idx1 = 0usize;
                                let mut lead_val_opt: Option<F::Elem> = None;

                                while let Some((fc, f)) =
                                    ws.free_acc.next_and_clear(&mut f_idx1, fld)
                                {
                                    if fld.is_zero(f) {
                                        continue;
                                    }
                                    if fc < exp_fc {
                                        let pidx = ws.pivot_at_free[fc];
                                        if pidx == NONE_U32 {
                                            ws.free_acc.clear_all(fld);
                                            return (
                                                ReplayVerdict::NeedsFallback(
                                                    FallbackReason::UnexpectedLeftNonzero,
                                                ),
                                                ops,
                                            );
                                        }
                                        let (ps, pe) =
                                            ws.level_piv_ranges[piv_base + pidx as usize];
                                        if pe > ps + 1 {
                                            let dj = ws.piv_leads[pidx as usize];
                                            if dj == neg_one {
                                                ws.free_acc.neg_remaining(f_idx1, fld);
                                                if is_term {
                                                    row_scale = fld.neg(row_scale);
                                                }
                                            } else if !fld.is_one(dj) {
                                                ops.muls += ws
                                                    .free_acc
                                                    .scale_remaining(f_idx1, dj, neg_one, fld);
                                                if is_term {
                                                    if fld.is_one(row_scale) {
                                                        row_scale = dj;
                                                    } else if row_scale == neg_one {
                                                        row_scale = fld.neg(dj);
                                                    } else {
                                                        ops.muls += 1;
                                                        row_scale = fld.mul(row_scale, dj);
                                                    }
                                                }
                                            }
                                            let piv_tail =
                                                &ws.piv_entries[(ps as usize + 1)..(pe as usize)];
                                            add_mul_slice_cse(
                                                &mut ws.free_acc,
                                                f,
                                                fld.neg(f),
                                                neg_one,
                                                piv_tail,
                                                fld,
                                                &mut ops,
                                            );
                                        }
                                    } else if fc == exp_fc {
                                        lead_val_opt = Some(f);
                                        break;
                                    } else {
                                        ws.free_acc.clear_all(fld);
                                        return (
                                            ReplayVerdict::NeedsFallback(FallbackReason::ZeroPivot),
                                            ops,
                                        );
                                    }
                                }

                                let Some(lead_val) = lead_val_opt else {
                                    return (
                                        ReplayVerdict::NeedsFallback(FallbackReason::ZeroPivot),
                                        ops,
                                    );
                                };

                                if is_term {
                                    while let Some((_, f_after)) =
                                        ws.free_acc.next_and_clear(&mut f_idx1, fld)
                                    {
                                        if !fld.is_zero(f_after) {
                                            ws.free_acc.clear_all(fld);
                                            return (
                                                ReplayVerdict::NeedsFallback(
                                                    FallbackReason::TrailingNonzeroAfterUnit,
                                                ),
                                                ops,
                                            );
                                        }
                                    }
                                    let unit_val = if fld.is_one(row_scale) {
                                        lead_val
                                    } else if row_scale == neg_one {
                                        fld.neg(lead_val)
                                    } else {
                                        ops.invs += 1;
                                        let inv_rs = fld.inv(row_scale);
                                        ops.muls += 1;
                                        fld.mul(lead_val, inv_rs)
                                    };
                                    return (ReplayVerdict::CertifiedUnsat { unit_val }, ops);
                                }

                                let ps = ws.piv_entries.len() as u32;
                                ws.piv_entries.push((exp_fc as u32, one));
                                while let Some((fc_t, f_t)) =
                                    ws.free_acc.next_and_clear(&mut f_idx1, fld)
                                {
                                    if !fld.is_zero(f_t) {
                                        ws.piv_entries.push((fc_t as u32, f_t));
                                    }
                                }
                                let pe = ws.piv_entries.len() as u32;
                                let pidx = p_op.produced_piv_id as usize;
                                ws.level_piv_ranges[piv_base + pidx] = (ps, pe);
                                ws.pivot_at_free[exp_fc] = pidx as u32;

                                let tail_len = pe - ps - 1;
                                if tail_len == 0 || fld.is_one(lead_val) {
                                    ws.piv_leads[pidx] = one;
                                } else if lead_val == neg_one {
                                    for entry in
                                        &mut ws.piv_entries[(ps as usize + 1)..(pe as usize)]
                                    {
                                        entry.1 = fld.neg(entry.1);
                                    }
                                    ws.piv_leads[pidx] = one;
                                } else {
                                    ws.piv_leads[pidx] = lead_val;
                                    ws.level_pending.push((ps, pe));
                                    ws.batch_vals.push(lead_val);
                                }
                            }
                        }

                        CseStepMode::MonicWavefronts {
                            ref waves,
                            terminal_pair_idx,
                        } => {
                            for wave in waves {
                                ws.wave_pending.clear();
                                let wave_b_start = ws.batch_vals.len();

                                for &p_idx_u32 in wave {
                                    let p_op = &st.pairs[p_idx_u32 as usize];
                                    if let Err(reason) = run_phase_a_cse(
                                        st,
                                        p_op,
                                        &slp.basis_offsets,
                                        &ws.basis_vals,
                                        &mut ws.col_acc,
                                        &mut ws.free_acc,
                                        neg_one,
                                        fld,
                                        &mut ops,
                                    ) {
                                        return (ReplayVerdict::NeedsFallback(reason), ops);
                                    }

                                    if p_op.expected_lead_fc == NONE_U32 {
                                        let mut f_idx1 = 0usize;
                                        while let Some((fc, f)) =
                                            ws.free_acc.next_and_clear(&mut f_idx1, fld)
                                        {
                                            if fld.is_zero(f) {
                                                continue;
                                            }
                                            let pidx = ws.pivot_at_free[fc];
                                            if pidx != NONE_U32 {
                                                let (ps, pe) =
                                                    ws.level_piv_ranges[piv_base + pidx as usize];
                                                let piv_tail = &ws.piv_entries
                                                    [(ps as usize + 1)..(pe as usize)];
                                                add_mul_slice_cse(
                                                    &mut ws.free_acc,
                                                    f,
                                                    fld.neg(f),
                                                    neg_one,
                                                    piv_tail,
                                                    fld,
                                                    &mut ops,
                                                );
                                            } else {
                                                ws.free_acc.clear_all(fld);
                                                return (
                                                    ReplayVerdict::NeedsFallback(
                                                        FallbackReason::SyzygyRowNonzero,
                                                    ),
                                                    ops,
                                                );
                                            }
                                        }
                                        continue;
                                    }

                                    let exp_fc = p_op.expected_lead_fc as usize;
                                    let mut f_idx1 = 0usize;
                                    let mut lead_val_opt: Option<F::Elem> = None;

                                    while let Some((fc, f)) =
                                        ws.free_acc.next_and_clear(&mut f_idx1, fld)
                                    {
                                        if fld.is_zero(f) {
                                            continue;
                                        }
                                        if fc < exp_fc {
                                            let pidx = ws.pivot_at_free[fc];
                                            if pidx == NONE_U32 {
                                                ws.free_acc.clear_all(fld);
                                                return (
                                                    ReplayVerdict::NeedsFallback(
                                                        FallbackReason::UnexpectedLeftNonzero,
                                                    ),
                                                    ops,
                                                );
                                            }
                                            let (ps, pe) =
                                                ws.level_piv_ranges[piv_base + pidx as usize];
                                            let piv_tail =
                                                &ws.piv_entries[(ps as usize + 1)..(pe as usize)];
                                            add_mul_slice_cse(
                                                &mut ws.free_acc,
                                                f,
                                                fld.neg(f),
                                                neg_one,
                                                piv_tail,
                                                fld,
                                                &mut ops,
                                            );
                                        } else if fc == exp_fc {
                                            lead_val_opt = Some(f);
                                            break;
                                        } else {
                                            ws.free_acc.clear_all(fld);
                                            return (
                                                ReplayVerdict::NeedsFallback(
                                                    FallbackReason::ZeroPivot,
                                                ),
                                                ops,
                                            );
                                        }
                                    }

                                    let Some(lead_val) = lead_val_opt else {
                                        return (
                                            ReplayVerdict::NeedsFallback(FallbackReason::ZeroPivot),
                                            ops,
                                        );
                                    };

                                    let ps = ws.piv_entries.len() as u32;
                                    ws.piv_entries.push((exp_fc as u32, one));
                                    while let Some((fc_t, f_t)) =
                                        ws.free_acc.next_and_clear(&mut f_idx1, fld)
                                    {
                                        if !fld.is_zero(f_t) {
                                            ws.piv_entries.push((fc_t as u32, f_t));
                                        }
                                    }
                                    let pe = ws.piv_entries.len() as u32;
                                    let pidx = p_op.produced_piv_id;
                                    let tail_len = pe - ps - 1;
                                    if tail_len == 0 || fld.is_one(lead_val) {
                                        ws.level_piv_ranges[piv_base + pidx as usize] = (ps, pe);
                                        ws.pivot_at_free[exp_fc] = pidx;
                                    } else if lead_val == neg_one {
                                        for entry in
                                            &mut ws.piv_entries[(ps as usize + 1)..(pe as usize)]
                                        {
                                            entry.1 = fld.neg(entry.1);
                                        }
                                        ws.level_piv_ranges[piv_base + pidx as usize] = (ps, pe);
                                        ws.pivot_at_free[exp_fc] = pidx;
                                    } else {
                                        ws.wave_pending.push((pidx, exp_fc as u32, ps, pe));
                                        ws.batch_vals.push(lead_val);
                                    }
                                }

                                if !ws.wave_pending.is_empty() {
                                    let w_slice = &ws.batch_vals[wave_b_start..];
                                    ws.batch_invs.resize(w_slice.len(), fld.zero());
                                    if !montgomery_batch_inv_counted(
                                        w_slice,
                                        &mut ws.batch_invs,
                                        &mut ws.batch_prefix,
                                        &mut ws.batch_nonunit,
                                        fld,
                                        &mut ops,
                                    ) {
                                        return (
                                            ReplayVerdict::NeedsFallback(FallbackReason::ZeroPivot),
                                            ops,
                                        );
                                    }
                                    for (k, &(pidx, exp_fc_u32, ps, pe)) in
                                        ws.wave_pending.iter().enumerate()
                                    {
                                        let inv = ws.batch_invs[k];
                                        for entry in
                                            &mut ws.piv_entries[(ps as usize + 1)..(pe as usize)]
                                        {
                                            if fld.is_one(entry.1) {
                                                entry.1 = inv;
                                            } else if entry.1 == neg_one {
                                                entry.1 = fld.neg(inv);
                                            } else {
                                                ops.muls += 1;
                                                entry.1 = fld.mul(entry.1, inv);
                                            }
                                        }
                                        ws.level_piv_ranges[piv_base + pidx as usize] = (ps, pe);
                                        ws.pivot_at_free[exp_fc_u32 as usize] = pidx;
                                    }
                                    ws.batch_vals.truncate(wave_b_start);
                                }
                            }

                            if let Some(term_idx) = terminal_pair_idx {
                                let p_op = &st.pairs[term_idx as usize];
                                if let Err(reason) = run_phase_a_cse(
                                    st,
                                    p_op,
                                    &slp.basis_offsets,
                                    &ws.basis_vals,
                                    &mut ws.col_acc,
                                    &mut ws.free_acc,
                                    neg_one,
                                    fld,
                                    &mut ops,
                                ) {
                                    return (ReplayVerdict::NeedsFallback(reason), ops);
                                }
                                let exp_fc = p_op.expected_lead_fc as usize;
                                let mut f_idx1 = 0usize;
                                let mut lead_val_opt: Option<F::Elem> = None;
                                while let Some((fc, f)) =
                                    ws.free_acc.next_and_clear(&mut f_idx1, fld)
                                {
                                    if fld.is_zero(f) {
                                        continue;
                                    }
                                    if fc < exp_fc {
                                        let pidx = ws.pivot_at_free[fc];
                                        if pidx == NONE_U32 {
                                            ws.free_acc.clear_all(fld);
                                            return (
                                                ReplayVerdict::NeedsFallback(
                                                    FallbackReason::UnexpectedLeftNonzero,
                                                ),
                                                ops,
                                            );
                                        }
                                        let (ps, pe) =
                                            ws.level_piv_ranges[piv_base + pidx as usize];
                                        let piv_tail =
                                            &ws.piv_entries[(ps as usize + 1)..(pe as usize)];
                                        add_mul_slice_cse(
                                            &mut ws.free_acc,
                                            f,
                                            fld.neg(f),
                                            neg_one,
                                            piv_tail,
                                            fld,
                                            &mut ops,
                                        );
                                    } else if fc == exp_fc {
                                        lead_val_opt = Some(f);
                                        break;
                                    } else {
                                        ws.free_acc.clear_all(fld);
                                        return (
                                            ReplayVerdict::NeedsFallback(FallbackReason::ZeroPivot),
                                            ops,
                                        );
                                    }
                                }
                                let Some(lead_val) = lead_val_opt else {
                                    return (
                                        ReplayVerdict::NeedsFallback(FallbackReason::ZeroPivot),
                                        ops,
                                    );
                                };
                                while let Some((_, f_after)) =
                                    ws.free_acc.next_and_clear(&mut f_idx1, fld)
                                {
                                    if !fld.is_zero(f_after) {
                                        ws.free_acc.clear_all(fld);
                                        return (
                                            ReplayVerdict::NeedsFallback(
                                                FallbackReason::TrailingNonzeroAfterUnit,
                                            ),
                                            ops,
                                        );
                                    }
                                }
                                return (ReplayVerdict::CertifiedUnsat { unit_val: lead_val }, ops);
                            }
                        }
                    }
                }

                if !ws.level_pending.is_empty() {
                    ws.batch_invs.resize(ws.batch_vals.len(), fld.zero());
                    if !montgomery_batch_inv_counted(
                        &ws.batch_vals,
                        &mut ws.batch_invs,
                        &mut ws.batch_prefix,
                        &mut ws.batch_nonunit,
                        fld,
                        &mut ops,
                    ) {
                        return (ReplayVerdict::NeedsFallback(FallbackReason::ZeroPivot), ops);
                    }
                    for (k, &(ps, pe)) in ws.level_pending.iter().enumerate() {
                        let inv = ws.batch_invs[k];
                        for entry in &mut ws.piv_entries[(ps as usize + 1)..(pe as usize)] {
                            if fld.is_one(entry.1) {
                                entry.1 = inv;
                            } else if entry.1 == neg_one {
                                entry.1 = fld.neg(inv);
                            } else {
                                ops.muls += 1;
                                entry.1 = fld.mul(entry.1, inv);
                            }
                        }
                    }
                }

                for (local_i, &s_idx_u32) in lvl_steps.iter().enumerate() {
                    let st = &slp.steps[s_idx_u32 as usize];
                    if st.basis_extracts.is_empty() {
                        continue;
                    }
                    let piv_base = ws.step_piv_bases[local_i];
                    ws.pivot_at_free[..st.n_free].fill(NONE_U32);
                    for pidx in 0..st.n_active_pivots {
                        let (ps, pe) = ws.level_piv_ranges[piv_base + pidx];
                        if pe > ps {
                            let lead_fc = ws.piv_entries[ps as usize].0 as usize;
                            ws.pivot_at_free[lead_fc] = pidx as u32;
                        }
                    }

                    ws.rref_done[..st.n_active_pivots].fill(false);
                    for &root_pidx_u32 in &st.rref_schedule {
                        let root_pidx = root_pidx_u32 as usize;
                        if ws.rref_done[root_pidx] {
                            continue;
                        }
                        ws.rref_stack.clear();
                        ws.rref_stack.push(root_pidx);
                        while let Some(&pidx) = ws.rref_stack.last() {
                            if ws.rref_done[pidx] {
                                ws.rref_stack.pop();
                                continue;
                            }
                            let (ps, pe) = ws.level_piv_ranges[piv_base + pidx];
                            let mut pushed_child = false;
                            for i in (ps as usize + 1)..(pe as usize) {
                                let fc = ws.piv_entries[i].0 as usize;
                                let p2 = ws.pivot_at_free[fc];
                                if p2 != NONE_U32 && !ws.rref_done[p2 as usize] {
                                    ws.rref_stack.push(p2 as usize);
                                    pushed_child = true;
                                }
                            }
                            if pushed_child {
                                continue;
                            }
                            let lead_fc = ws.piv_entries[ps as usize].0;
                            ws.rref_acc.prepare(st.n_free, fld);
                            for i in (ps as usize + 1)..(pe as usize) {
                                let (fc, v) = ws.piv_entries[i];
                                let p2 = ws.pivot_at_free[fc as usize];
                                if p2 == NONE_U32 {
                                    ops.adds += ws.rref_acc.add_single(fc as usize, v, fld);
                                } else {
                                    let r2_tail = &ws.rref_rows[p2 as usize][1..];
                                    add_mul_slice_cse(
                                        &mut ws.rref_acc,
                                        v,
                                        fld.neg(v),
                                        neg_one,
                                        r2_tail,
                                        fld,
                                        &mut ops,
                                    );
                                }
                            }
                            let out = &mut ws.rref_rows[pidx];
                            out.clear();
                            out.push((lead_fc, one));
                            let mut idx1 = ((lead_fc as usize) + 1) >> 12;
                            while let Some((fc, f)) = ws.rref_acc.next_and_clear(&mut idx1, fld) {
                                if !fld.is_zero(f) {
                                    out.push((fc as u32, f));
                                }
                            }
                            ws.rref_done[pidx] = true;
                            ws.rref_stack.pop();
                        }
                    }

                    for ext in &st.basis_extracts {
                        let base = ext.val_offset as usize;
                        let len = ext.len as usize;
                        ws.basis_vals[base..(base + len)].fill(fld.zero());
                        ws.basis_vals[base] = one;
                        for &(nfc, slot) in &ext.fc_to_slot {
                            ws.fc_slot_lookup[nfc as usize] = slot;
                        }
                        let rrow = &ws.rref_rows[ext.piv_id as usize];
                        let mut unexpected = false;
                        for &(fc, val) in &rrow[1..] {
                            let slot = ws.fc_slot_lookup[fc as usize];
                            if slot == NONE_U32 {
                                unexpected = true;
                                break;
                            }
                            ws.basis_vals[base + (slot as usize)] = val;
                        }
                        for &(nfc, _) in &ext.fc_to_slot {
                            ws.fc_slot_lookup[nfc as usize] = NONE_U32;
                        }
                        if unexpected {
                            return (
                                ReplayVerdict::NeedsFallback(FallbackReason::UnexpectedRrefSupport),
                                ops,
                            );
                        }
                    }
                }
            }

            (ReplayVerdict::NeedsFallback(FallbackReason::ZeroPivot), ops)
        }

        /// Cold fallback solver on real 256-bit NIST P-256 (`secp256r1`) when `replay_cse_cone` returns `NeedsFallback`:
        /// instantiates `param` at `(target.x, target.y)`, runs generic pole-weighted F4 + quotient minimal-polynomial
        /// root extraction, and lifts + verifies the 256-bit curve-point sum `sum P_i == target`!
        pub fn solve_p256_fallback_sat(
            param: &SymRRParametricSystem<Fp256Field>,
            curve: &CurveP256,
            tower: &MultiRadixTowerP256,
            target: AffinePt256,
            ops: &mut FieldOpCounts,
        ) -> Option<Vec<AffinePt256>> {
            let raw_eqs = param.instantiate_at_target(target.x, target.y, ops);
            let (gb, _wdeg, _mcols) =
                wf4_solve_cone_field(&raw_eqs, &param.weights, &param.fld, ops);
            if gb.len() == 1 && gb[0][0].0.udeg == 0 {
                return None;
            }
            let sols =
                extract_cone_field_solutions(&gb, param.n_vars, &param.weights, &param.fld, ops);
            for sol in &sols {
                if let Ok(pts) =
                    extract_curve_points_sym_rr_p256(param, curve, tower, target, sol, ops)
                {
                    return Some(pts);
                }
            }
            None
        }

        /// Deterministic bounded-retry wrapper around 2-point trace learning `learn_raw_f4_trace_2pt_with_ops`.
        pub fn learn_2pt_with_retry<F: super::fp::ConeField, G: Fn(usize) -> (F::Elem, F::Elem)>(
            param: &SymRRParametricSystem<F>,
            cfg: &ConeLearnConfig,
            sample_fn: G,
            max_attempts: usize,
        ) -> Result<RawF4Trace<F>, String> {
            for attempt in 0..max_attempts {
                let (r0_x, r0_y) = sample_fn(2 * attempt);
                let (r1_x, r1_y) = sample_fn(2 * attempt + 1);
                if let Ok(raw) = learn_raw_f4_trace_2pt_with_ops(param, r0_x, r0_y, r1_x, r1_y, cfg)
                {
                    return Ok(raw);
                }
            }
            Err("failed to learn 2-point F4 trace within retry budget".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ntt_multiradix_resultant::fp::{Fp64Field as NttFp64Field, SplitMix64 as NttSplitMix64};
    use ntt_multiradix_resultant::ntt_poly::{up_add, up_eval};
    use weighted_multiradix_cone::fp::{
        FieldOpCounts as ConeFieldOpCounts, Fp64Field as ConeFp64Field,
    };
    use weighted_multiradix_cone::json_sha::sha256_hex;

    #[test]
    fn test_01_curve_safety_rejects_special_isogenous_supersingular_anomalous() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // Singular (`Delta == 0`: `y^2 = x^3 - 3x + 2`)
        assert!(
            ResultantCurveFp::new_ordinary_checked(P_M31, P_M31 - 3, 2, N_M31_PRIME_ORDER).is_err()
        );
        assert!(CurveFp::new_checked(1009, 1009 - 3, 2).is_err());
        // Special CM `j = 0` (`a = 0`) and `j = 1728` (`b = 0`)
        assert!(ResultantCurveFp::new_ordinary_checked(103, 0, 7, 97).is_err());
        assert!(ResultantCurveFp::new_ordinary_checked(103, 5, 0, 104).is_err());
        assert!(CurveFp::new_checked(1009, 0, 7).is_err());
        assert!(CurveFp::new_checked(1009, 5, 0).is_err());
        // 2-isogenous (`j = 54000`, `y^2 = x^3 - 15x + 22`; `j = 287496`, `y^2 = x^3 - 11x + 14`) and 3-isogenous
        assert!(check_non_special_and_non_2_3_isogenous_mod_p(54_000, P_M31).is_err());
        assert!(check_non_special_and_non_2_3_isogenous_mod_p(287_496, P_M31).is_err());
        assert!(check_non_special_and_non_2_3_isogenous_mod_p(P_M31 - 12_288_000, P_M31).is_err());
        assert!(CurveFp::new_checked(1009, 1009 - 15, 22).is_err());
        assert!(CurveFp::new_checked(1009, 1009 - 11, 14).is_err());
        // Tate `F_p`-isogenous (`4p - t^2` square or `3 * square`)
        assert!(check_non_tate_isogenous_to_special(101, 100).is_err());
        assert!(check_non_tate_isogenous_to_special(79, 67).is_err());
        // Supersingular (`t == 0 => #E == p + 1`)
        assert!(check_non_tate_isogenous_to_special(P_M31, P_M31 + 1).is_err());
        assert!(CurveFp::new_checked_with_known_order(107, 107 - 3, 5, Some(108)).is_err());
        // Anomalous (`#E(F_p) == p`)
        assert!(ResultantCurveFp::new_ordinary_checked(
            P_MULTIRADIX_20B,
            P_MULTIRADIX_20B - 3,
            5,
            P_MULTIRADIX_20B,
        )
        .is_err());
        assert!(CurveFp::new_checked_with_known_order(103, 103 - 3, 5, Some(103)).is_err());
        let (c, _) =
            ResultantCurveFp::discover_smallest_prime_order_curve(P_MULTIRADIX_20B).unwrap();
        c.assert_rules();
    }

    #[test]
    fn test_02_m31_division_poly_and_nist_p256_programmatic_certification() {
        let (m31, g31) = certify_m31_smallest_prime_order_curve().unwrap();
        m31.assert_rules();
        assert_eq!(m31.b, B_M31_SMALLEST_PRIME_ORDER);
        assert_eq!(m31.order_n, N_M31_PRIME_ORDER);
        assert!(m31.mul(g31, m31.order_n).infinity);

        let p256_res = ResultantCurveP256::nist_p256_checked();
        assert!(p256_res.is_on_curve(p256_res.gen_g));
        assert!(p256_res.mul(p256_res.gen_g, ResultantU256::R).infinity);

        let p256_cone = ConeCurveP256::nist_p256_checked();
        assert!(!p256_cone.j_invariant.is_zero());
    }

    #[test]
    fn test_03_2prime_ntt_and_karatsuba_exact_parity_m31() {
        let fld = NttFp64Field::new(P_M31);
        let plan = MultiPrimeNttPlan::new(2);
        let mut rng = NttSplitMix64::new(0x1234_5678_9ABC_DEF0);

        for &(la, lb) in &[(17usize, 29usize), (95, 113), (364, 560)] {
            let a: Vec<u64> = (0..la).map(|_| rng.range(0, P_M31)).collect();
            let b: Vec<u64> = (0..lb).map(|_| rng.range(0, P_M31)).collect();
            let mut ops_sb = NttFieldOpCounts::default();
            let mut ops_k = NttFieldOpCounts::default();
            let mut ops_n = NttFieldOpCounts::default();
            let p_sb = up_mul_schoolbook(&a, &b, &fld, &mut ops_sb);
            let p_k = up_mul_karatsuba(&a, &b, &fld, &mut ops_k);
            let p_n = plan.mul_polys(&a, &b, &fld, &mut ops_n);
            assert_eq!(p_sb, p_k);
            assert_eq!(p_sb, p_n);
            if la >= 300 {
                assert!(ops_n.muls < ops_k.muls && ops_k.muls < ops_sb.muls);
                assert!(ops_n.ntt_butterfly_muls > 0 && ops_n.crt_muls > 0);
            }
        }
    }

    #[test]
    fn test_04_9prime_ntt_and_karatsuba_exact_parity_p256() {
        let fld = ResultantFp256Field::new();
        let plan = MultiPrimeNttPlan::new(9);
        let mut rng = NttSplitMix64::new(0x2560_2026_F00D_CAFE);

        let a: Vec<ResultantFp256> = (0..130)
            .map(|_| {
                ResultantFp256(ResultantU256([
                    rng.next_u64(),
                    rng.next_u64(),
                    rng.next_u64(),
                    rng.next_u64() >> 2,
                ]))
            })
            .collect();
        let b: Vec<ResultantFp256> = (0..140)
            .map(|_| {
                ResultantFp256(ResultantU256([
                    rng.next_u64(),
                    rng.next_u64(),
                    rng.next_u64(),
                    rng.next_u64() >> 2,
                ]))
            })
            .collect();

        let mut ops_sb = NttFieldOpCounts::default();
        let mut ops_k = NttFieldOpCounts::default();
        let mut ops_n = NttFieldOpCounts::default();
        let p_sb = up_mul_schoolbook(&a, &b, &fld, &mut ops_sb);
        let p_k = up_mul_karatsuba(&a, &b, &fld, &mut ops_k);
        let p_n = plan.mul_polys(&a, &b, &fld, &mut ops_n);
        assert_eq!(p_sb, p_k);
        assert_eq!(p_sb, p_n);
        assert!(ops_n.crt_muls > 0 && ops_n.ntt_butterfly_muls > 0);
    }

    #[test]
    fn test_05_newton_reciprocal_divrem_and_subproduct_tree_exact_parity() {
        let fld = NttFp64Field::new(P_M31);
        let plan = MultiPrimeNttPlan::new(2);
        let mut rng = NttSplitMix64::new(0xABCD_EF01_2345_6789);
        let mut ops = NttFieldOpCounts::default();

        let mut m_poly: Vec<u64> = (0..220).map(|_| rng.range(0, P_M31)).collect();
        m_poly.push(1);
        let pmod_ntt = PrecomputedModulus::build(
            m_poly.clone(),
            PolyMulMode::MultiPrimeNtt,
            Some(&plan),
            &fld,
            &mut ops,
        );
        let pmod_kara =
            PrecomputedModulus::build(m_poly.clone(), PolyMulMode::Karatsuba, None, &fld, &mut ops);

        for &flen in &[221usize, 350, 439, 710] {
            let f_poly: Vec<u64> = (0..flen).map(|_| rng.range(0, P_M31)).collect();
            let (q_sb, r_sb) = up_divrem_schoolbook(&f_poly, &m_poly, &fld, &mut ops);
            let (q_ntt, r_ntt) = pmod_ntt.divrem(
                &f_poly,
                PolyMulMode::MultiPrimeNtt,
                Some(&plan),
                &fld,
                &mut ops,
            );
            let (q_kara, r_kara) =
                pmod_kara.divrem(&f_poly, PolyMulMode::Karatsuba, None, &fld, &mut ops);
            let (q_gen, r_gen) = up_divrem_fast(
                &f_poly,
                &m_poly,
                PolyMulMode::MultiPrimeNtt,
                Some(&plan),
                &fld,
                &mut ops,
            );
            assert_eq!(q_sb, q_ntt);
            assert_eq!(r_sb, r_ntt);
            assert_eq!(q_sb, q_kara);
            assert_eq!(r_sb, r_kara);
            assert_eq!(q_sb, q_gen);
            assert_eq!(r_sb, r_gen);
        }

        let pts: Vec<u64> = (0..180u64).map(|i| 1000 + 17 * i).collect();
        let tree = SubproductTree::build(
            pts.clone(),
            PolyMulMode::MultiPrimeNtt,
            Some(&plan),
            &fld,
            &mut ops,
        );
        let ys: Vec<u64> = (0..180u64)
            .map(|i| (i * i * 31 + 7 * i + 19) % P_M31)
            .collect();
        let interp =
            tree.lagrange_interpolate(&ys, PolyMulMode::MultiPrimeNtt, Some(&plan), &fld, &mut ops);
        let evals = tree.multipoint_eval(
            &interp,
            PolyMulMode::MultiPrimeNtt,
            Some(&plan),
            &fld,
            &mut ops,
        );
        assert_eq!(evals, ys);
        for (i, &x) in pts.iter().take(15).enumerate() {
            assert_eq!(up_eval(&interp, x, &fld, &mut ops), ys[i]);
        }
    }

    #[test]
    fn test_06_half_gcd_exact_parity_random_and_degenerate_quotients() {
        let fld = NttFp64Field::new(P_M31);
        let plan = MultiPrimeNttPlan::new(2);
        let mut rng = NttSplitMix64::new(0x46CD_2026_1111_2222);
        let mut ops = NttFieldOpCounts::default();

        let a1: Vec<u64> = (0..610).map(|_| rng.range(1, P_M31)).collect();
        let b1: Vec<u64> = (0..585).map(|_| rng.range(1, P_M31)).collect();
        let g1_sb = up_gcd_schoolbook(&a1, &b1, &fld, &mut ops);
        let g1_ntt = up_fast_gcd(
            &a1,
            &b1,
            PolyMulMode::MultiPrimeNtt,
            Some(&plan),
            &fld,
            &mut ops,
        );
        assert_eq!(g1_sb, g1_ntt);

        let common: Vec<u64> = (0..48).map(|_| rng.range(1, P_M31)).collect();
        let u_fac: Vec<u64> = (0..420).map(|_| rng.range(1, P_M31)).collect();
        let mut q_gap = vec![0u64; 35];
        q_gap[0] = 7;
        q_gap[34] = 3;
        let v_fac: Vec<u64> = (0..385).map(|_| rng.range(1, P_M31)).collect();
        let u_full = up_add(
            &plan.mul_polys(&v_fac, &q_gap, &fld, &mut ops),
            &u_fac[..120],
            &fld,
            &mut ops,
        );
        let a2 = plan.mul_polys(&common, &u_full, &fld, &mut ops);
        let b2 = plan.mul_polys(&common, &v_fac, &fld, &mut ops);

        let g2_sb = up_gcd_schoolbook(&a2, &b2, &fld, &mut ops);
        let g2_ntt = up_fast_gcd(
            &a2,
            &b2,
            PolyMulMode::MultiPrimeNtt,
            Some(&plan),
            &fld,
            &mut ops,
        );
        let g2_kara = up_fast_gcd(&a2, &b2, PolyMulMode::Karatsuba, None, &fld, &mut ops);
        assert!(g2_sb.len() >= 48);
        assert_eq!(g2_sb, g2_ntt);
        assert_eq!(g2_sb, g2_kara);
    }

    #[test]
    fn test_07_multiradix_odd_v7_and_mixed_v14_3arm_resultant_bit_exact_parity() {
        let (curve, gen_g) =
            ResultantCurveFp::discover_smallest_prime_order_curve(P_MULTIRADIX_20B).unwrap();
        let fld = NttFp64Field::new(curve.p);

        for (rad, m, expected_deg_ml) in [(vec![7usize], 5usize, 35usize), (vec![2, 7], 5, 364)] {
            let tw = MultiRadixTowerFp::find_good_for_curve(&curve, rad.clone()).unwrap();
            let (planted, random_pts) =
                sample_planted_and_random_fp(&curve, gen_g, &tw, m, 2, 2, 0x8888_2026);

            let e_sb = MultiRadixResultantEngine::build(
                fld,
                ResultantArm::FrozenR3Schoolbook,
                curve.a,
                curve.b,
                tw.alpha,
                tw.beta,
                tw.c_top,
                rad.clone(),
                m,
            );
            let e_ka = MultiRadixResultantEngine::build(
                fld,
                ResultantArm::KaratsubaNewtonRecip,
                curve.a,
                curve.b,
                tw.alpha,
                tw.beta,
                tw.c_top,
                rad.clone(),
                m,
            );
            let e_nt = MultiRadixResultantEngine::build(
                fld,
                ResultantArm::NttNewtonRecipHalfGcd,
                curve.a,
                curve.b,
                tw.alpha,
                tw.beta,
                tw.c_top,
                rad,
                m,
            );
            assert_eq!(e_nt.stats.deg_m_left, expected_deg_ml);

            for (pt, _) in &planted {
                let o_sb = e_sb.solve_abscissae_at_xr(pt.x);
                let o_ka = e_ka.solve_abscissae_at_xr(pt.x);
                let o_nt = e_nt.solve_abscissae_at_xr(pt.x);
                assert_eq!(o_sb.g_r_ul, o_nt.g_r_ul);
                assert_eq!(o_ka.g_r_ul, o_nt.g_r_ul);
                assert_eq!(o_sb.c_elim_first, o_nt.c_elim_first);
                assert_eq!(o_ka.c_elim_first, o_nt.c_elim_first);
                assert_eq!(o_sb.g_hit_first, o_nt.g_hit_first);
                assert_eq!(o_sb.candidate_x_tuples, o_nt.candidate_x_tuples);
                assert!(verify_curve_sum_witness_fp(
                    &curve,
                    &o_nt.candidate_x_tuples,
                    *pt,
                    m,
                ));
            }
            for pt in &random_pts {
                let o_sb = e_sb.solve_abscissae_at_xr(pt.x);
                let o_ka = e_ka.solve_abscissae_at_xr(pt.x);
                let o_nt = e_nt.solve_abscissae_at_xr(pt.x);
                assert_eq!(o_sb.g_r_ul, o_nt.g_r_ul);
                assert_eq!(o_ka.g_r_ul, o_nt.g_r_ul);
                assert_eq!(o_sb.c_elim_first, o_nt.c_elim_first);
                assert_eq!(o_sb.g_hit_first, o_nt.g_hit_first);
            }
        }
    }

    #[test]
    fn test_08_real_256bit_p256_multiradix_v7_and_v14_resultant_witness_recovery() {
        let curve = ResultantCurveP256::nist_p256_checked();
        let fld = ResultantFp256Field::new();

        // 1. Real 256-bit NIST P-256 `|V| = 7` (`Radix_(7)`, `m = 5`): 3-arm SB / Karatsuba / 9-Prime NTT parity
        let tw7 = ResultantMultiRadixTowerP256::find_good_for_p256(&curve, vec![7]);
        let (planted7, random7) =
            sample_planted_and_random_p256(&curve, &tw7, 5, 1, 1, 0x9999_2026);
        let e7_sb = MultiRadixResultantEngine::build(
            fld,
            ResultantArm::FrozenR3Schoolbook,
            curve.a,
            curve.b,
            tw7.alpha,
            tw7.beta,
            tw7.c_top,
            vec![7],
            5,
        );
        let e7_ka = MultiRadixResultantEngine::build(
            fld,
            ResultantArm::KaratsubaNewtonRecip,
            curve.a,
            curve.b,
            tw7.alpha,
            tw7.beta,
            tw7.c_top,
            vec![7],
            5,
        );
        let e7_nt = MultiRadixResultantEngine::build(
            fld,
            ResultantArm::NttNewtonRecipHalfGcd,
            curve.a,
            curve.b,
            tw7.alpha,
            tw7.beta,
            tw7.c_top,
            vec![7],
            5,
        );

        let sat7 = planted7[0].0;
        let o7_sb = e7_sb.solve_abscissae_at_xr(sat7.x);
        let o7_ka = e7_ka.solve_abscissae_at_xr(sat7.x);
        let o7_nt = e7_nt.solve_abscissae_at_xr(sat7.x);
        assert_eq!(o7_sb.g_r_ul, o7_nt.g_r_ul);
        assert_eq!(o7_ka.g_r_ul, o7_nt.g_r_ul);
        assert_eq!(o7_sb.c_elim_first, o7_nt.c_elim_first);
        assert_eq!(o7_sb.candidate_x_tuples, o7_nt.candidate_x_tuples);
        assert!(verify_curve_sum_witness_p256(
            &curve,
            &o7_nt.candidate_x_tuples,
            sat7,
            5,
        ));
        let u7_sb = e7_sb.solve_abscissae_at_xr(random7[0].x);
        let u7_nt = e7_nt.solve_abscissae_at_xr(random7[0].x);
        assert_eq!(u7_sb.g_r_ul, u7_nt.g_r_ul);
        assert_eq!(u7_sb.c_elim_first, u7_nt.c_elim_first);

        // 2. Real 256-bit NIST P-256 `|V| = 14` (`Radix_(2,7)`, `m = 4`): Karatsuba vs 9-Prime NTT parity + witness recovery
        let tw14 = ResultantMultiRadixTowerP256::find_good_for_p256(&curve, vec![2, 7]);
        let (planted14, random14) =
            sample_planted_and_random_p256(&curve, &tw14, 4, 1, 1, 0x1414_2026);
        let e14_ka = MultiRadixResultantEngine::build(
            fld,
            ResultantArm::KaratsubaNewtonRecip,
            curve.a,
            curve.b,
            tw14.alpha,
            tw14.beta,
            tw14.c_top,
            vec![2, 7],
            4,
        );
        let e14_nt = MultiRadixResultantEngine::build(
            fld,
            ResultantArm::NttNewtonRecipHalfGcd,
            curve.a,
            curve.b,
            tw14.alpha,
            tw14.beta,
            tw14.c_top,
            vec![2, 7],
            4,
        );
        let sat14 = planted14[0].0;
        let o14_ka = e14_ka.solve_abscissae_at_xr(sat14.x);
        let o14_nt = e14_nt.solve_abscissae_at_xr(sat14.x);
        assert_eq!(o14_ka.g_r_ul, o14_nt.g_r_ul);
        assert_eq!(o14_ka.c_elim_first, o14_nt.c_elim_first);
        assert_eq!(o14_ka.candidate_x_tuples, o14_nt.candidate_x_tuples);
        assert!(verify_curve_sum_witness_p256(
            &curve,
            &o14_nt.candidate_x_tuples,
            sat14,
            4,
        ));
        let u14_ka = e14_ka.solve_abscissae_at_xr(random14[0].x);
        let u14_nt = e14_nt.solve_abscissae_at_xr(random14[0].x);
        assert_eq!(u14_ka.g_r_ul, u14_nt.g_r_ul);
        assert_eq!(u14_ka.c_elim_first, u14_nt.c_elim_first);
        assert!(u14_nt.candidate_x_tuples.is_empty());
    }

    #[test]
    fn test_09_pole_weighted_auxfirst_collapses_multiradix_8_and_14_staircases() {
        let (curve, gen_g) = CurveFp::find_p_plus_1_divisible_curve(4_000, 10_000, 336).unwrap();
        let cfg = F4Config {
            parallel_la: false,
            record_unsat_cert: true,
            ..Default::default()
        };

        let shapes8 = vec![vec![2, 2, 2], vec![2, 4], vec![4, 2], vec![8]];
        let towers8 = MultiRadixTower::build_matched_dickson_t2_family(&curve, &shapes8).unwrap();
        let unsat8 = sample_unsat_target(&curve, gen_g, &towers8[0], 0x1111);
        let (sat8, sat8_pts) = sample_planted_tuple(&curve, &towers8[0], 3, 0x2222).unwrap();

        let mut ref_unsat: Option<(u32, usize)> = None;
        let mut ref_sat_stair = None;
        for tw in &towers8 {
            let sys_u = build_multiradix_pkm_system(
                &curve,
                tw,
                PresentationKind::BalRootSlopeQuad,
                GradingKind::PoleWeightedAuxFirst,
                ControlKind::Tower,
                3,
                unsat8,
                None,
                0,
            )
            .unwrap();
            let res_u = f4_solve_wgrevlex(&sys_u.eqs, &sys_u.weights, curve.p, &cfg);
            assert!(res_u.metrics.inconsistent);
            let cert_u = certify_groebner_basis(
                &sys_u.eqs,
                &res_u.basis,
                res_u.unsat_cert.as_ref(),
                &sys_u.weights,
                curve.p,
                CertPruneMode::FirstCriterionOnly,
            );
            assert!(cert_u.buchberger_certified);
            if let Some((dw0, fc0)) = ref_unsat {
                assert_eq!(res_u.metrics.wdegree_reached, dw0);
                assert_eq!(res_u.metrics.max_free_cols, fc0);
            } else {
                ref_unsat = Some((res_u.metrics.wdegree_reached, res_u.metrics.max_free_cols));
            }

            let sys_s = build_multiradix_pkm_system(
                &curve,
                tw,
                PresentationKind::BalRootSlopeQuad,
                GradingKind::PoleWeightedAuxFirst,
                ControlKind::Tower,
                3,
                sat8,
                Some(&sat8_pts),
                0,
            )
            .unwrap();
            let res_s = f4_solve_wgrevlex(&sys_s.eqs, &sys_s.weights, curve.p, &cfg);
            assert!(!res_s.metrics.inconsistent);
            let cert_s = certify_groebner_basis(
                &sys_s.eqs,
                &res_s.basis,
                res_s.unsat_cert.as_ref(),
                &sys_s.weights,
                curve.p,
                CertPruneMode::FirstCriterionOnly,
            );
            assert!(cert_s.buchberger_certified && cert_s.pairs_chain_skipped == 0);
            let (_, sig) =
                enumerate_staircase(&res_s.basis, sys_s.n_vars, &sys_s.weights, 1024).unwrap();
            if let Some(ref s0) = ref_sat_stair {
                assert_eq!(&sig, s0);
            } else {
                ref_sat_stair = Some(sig);
            }
        }

        let sys_unw_222 = build_multiradix_pkm_system(
            &curve,
            &towers8[0],
            PresentationKind::BalRootSlopeQuad,
            GradingKind::UnweightedGrevlex,
            ControlKind::Tower,
            3,
            unsat8,
            None,
            0,
        )
        .unwrap();
        let sys_unw_8 = build_multiradix_pkm_system(
            &curve,
            &towers8[3],
            PresentationKind::BalRootSlopeQuad,
            GradingKind::UnweightedGrevlex,
            ControlKind::Tower,
            3,
            unsat8,
            None,
            0,
        )
        .unwrap();
        let res_unw_222 = f4_solve_wgrevlex(&sys_unw_222.eqs, &sys_unw_222.weights, curve.p, &cfg);
        let res_unw_8 = f4_solve_wgrevlex(&sys_unw_8.eqs, &sys_unw_8.weights, curve.p, &cfg);
        assert_eq!(ref_unsat.unwrap().1, res_unw_8.metrics.max_free_cols);
        assert!(res_unw_222.metrics.max_free_cols > res_unw_8.metrics.max_free_cols);

        let shapes14 = vec![vec![2, 7], vec![7, 2], vec![14]];
        let towers14 = MultiRadixTower::build_matched_dickson_t2_family(&curve, &shapes14).unwrap();
        let unsat14 = sample_unsat_target(&curve, gen_g, &towers14[0], 0x3333);
        let mut dws = Vec::new();
        let mut fcs = Vec::new();
        for tw in &towers14 {
            let sys = build_multiradix_pkm_system(
                &curve,
                tw,
                PresentationKind::BalRootSlopeQuad,
                GradingKind::PoleWeightedAuxFirst,
                ControlKind::Tower,
                3,
                unsat14,
                None,
                0,
            )
            .unwrap();
            let res = f4_solve_wgrevlex(&sys.eqs, &sys.weights, curve.p, &cfg);
            let cert = certify_groebner_basis(
                &sys.eqs,
                &res.basis,
                res.unsat_cert.as_ref(),
                &sys.weights,
                curve.p,
                CertPruneMode::FirstCriterionOnly,
            );
            assert!(cert.buchberger_certified);
            dws.push(res.metrics.wdegree_reached);
            fcs.push(res.metrics.max_free_cols);
        }
        assert!(dws.windows(2).all(|w| w[0] == w[1]));
        assert!(fcs.windows(2).all(|w| w[0] == w[1]));
    }

    #[test]
    fn test_10_sym_rr_multiradix_dickson_composition_and_bottom_up_schur_parity() {
        assert_eq!(elem_sym_pole_weights(4), vec![2, 4, 6, 8]);
        let fld = ConeFp64Field::new(65_537);
        let wc = [1u64, 2, 3, 4];
        let c_top = 12_345u64;
        for shapes in [
            vec![vec![2, 2, 2], vec![2, 4], vec![4, 2], vec![8]],
            vec![vec![2, 2, 3], vec![3, 4], vec![4, 3], vec![2, 6], vec![12]],
            vec![vec![2, 7], vec![7, 2], vec![14]],
            vec![vec![2, 2, 2, 2], vec![2, 2, 4], vec![4, 4], vec![16]],
        ] {
            let ref_eqs = dickson_multiradix_mod_elem_sym(&fld, &shapes[0], c_top, 4, 7, &wc);
            for sh in &shapes[1..] {
                let cur_eqs = dickson_multiradix_mod_elem_sym(&fld, sh, c_top, 4, 7, &wc);
                assert_eq!(ref_eqs, cur_eqs);
            }
        }

        let (curve, _) = CurveFp::find_p_plus_1_divisible_curve(10_000, 30_000, 64).unwrap();
        let nested = MultiRadixTower::build_nested_binary_dickson_t2(&curve, 6).unwrap();
        let tw = nested.get(&3).unwrap();
        let (sat_r, sat_pts) = sample_planted_tuple(&curve, tw, 3, 0x8888).unwrap();
        let sys = build_multiradix_pkm_system(
            &curve,
            tw,
            PresentationKind::BalRootSlopeQuad,
            GradingKind::CurvePoleAuxFirst,
            ControlKind::Tower,
            3,
            sat_r,
            Some(&sat_pts),
            0,
        )
        .unwrap();

        let cfg_on = F4Config {
            parallel_la: false,
            use_bottom_up_schur: true,
            record_unsat_cert: true,
            ..Default::default()
        };
        let cfg_off = F4Config {
            use_bottom_up_schur: false,
            ..cfg_on.clone()
        };
        let r_on = f4_solve_wgrevlex(&sys.eqs, &sys.weights, curve.p, &cfg_on);
        let r_off = f4_solve_wgrevlex(&sys.eqs, &sys.weights, curve.p, &cfg_off);
        assert_eq!(r_on.basis, r_off.basis);
        assert_eq!(r_on.metrics.wdegree_reached, r_off.metrics.wdegree_reached);
        assert_eq!(r_on.metrics.max_cols, r_off.metrics.max_cols);
        assert_eq!(r_on.metrics.max_free_cols, r_off.metrics.max_free_cols);

        let cert_ok = certify_groebner_basis(
            &sys.eqs,
            &r_on.basis,
            None,
            &sys.weights,
            curve.p,
            CertPruneMode::FirstCriterionOnly,
        );
        assert!(cert_ok.buchberger_certified && cert_ok.pairs_chain_skipped == 0);
        let mut bad_basis = r_on.basis.clone();
        bad_basis.pop();
        let cert_bad = certify_groebner_basis(
            &sys.eqs,
            &bad_basis,
            None,
            &sys.weights,
            curve.p,
            CertPruneMode::FirstCriterionOnly,
        );
        assert!(!cert_bad.buchberger_certified);
    }

    #[test]
    fn test_11_sym_rr_cse_cone_v14_zero_false_negatives_and_witness_recovery() {
        let (curve, gen_g) = CurveFp::find_p_plus_1_divisible_curve(30_000, 45_000, 336).unwrap();
        let tw = MultiRadixTower::build_matched_dickson_t2_family(&curve, &[vec![2, 7]])
            .unwrap()
            .remove(0);
        let param = build_sym_rr_for_fp64_tower(&curve, &tw, 3).unwrap();
        let raw = learn_2pt_with_retry(
            &param,
            &ConeLearnConfig::default(),
            |attempt| {
                let pt = sample_unsat_target(&curve, gen_g, &tw, 0x6000 + attempt as u64);
                (pt.x, pt.y)
            },
            16,
        )
        .unwrap();
        let min_c = compile_minimal_refutation_cone(&raw);
        let cse = compile_cse_compressed_cone(&min_c);
        let mut ws = CseReplayWorkspace::for_cse_slp(&cse);

        let f4_cfg = F4Config {
            parallel_la: false,
            record_unsat_cert: true,
            ..Default::default()
        };
        let mut cert_unsat_cnt = 0usize;
        for k in 0..20u64 {
            let ut = sample_unsat_target(&curve, gen_g, &tw, 0x6100 + k);
            let (v, _) = replay_cse_cone(&cse, &mut ws, ut.x, ut.y);
            if matches!(v, ReplayVerdict::CertifiedUnsat { .. }) {
                cert_unsat_cnt += 1;
                if cert_unsat_cnt <= 2 {
                    let mut bops = ConeFieldOpCounts::default();
                    let eqs = instantiate_sym_rr_mpolys_fp64(&param, ut, &mut bops);
                    let res = f4_solve_wgrevlex(&eqs, &param.weights, curve.p, &f4_cfg);
                    assert!(res.metrics.inconsistent);
                }
            }
        }
        assert!(cert_unsat_cnt >= 16);

        for k in 0..4u64 {
            let (sr, _) = sample_planted_tuple(&curve, &tw, 3, 0x6200 + k).unwrap();
            let (v, _) = replay_cse_cone(&cse, &mut ws, sr.x, sr.y);
            assert!(matches!(v, ReplayVerdict::NeedsFallback(_)));
            let mut ops = ConeFieldOpCounts::default();
            let eqs = instantiate_sym_rr_mpolys_fp64(&param, sr, &mut ops);
            let res = f4_solve_wgrevlex(&eqs, &param.weights, curve.p, &f4_cfg);
            let mut vops = 0u64;
            let (_, sols) = extract_fp_solutions_from_gb(
                &res.basis,
                param.n_vars,
                &param.weights,
                curve.p,
                &mut vops,
            );
            assert!(sols.iter().any(|s| {
                extract_curve_points_sym_rr_fp64(&param, &curve, &tw, sr, s, &mut ops).is_ok()
            }));
        }
    }

    #[test]
    fn test_12_real_256bit_p256_v7_and_v14_active_cone_replay_and_sat_witness() {
        let p256 = ConeCurveP256::nist_p256_checked();
        for rad in [vec![7usize], vec![2, 7]] {
            let tw256 = ConeMultiRadixTowerP256::find_good_dickson_t2(&p256, rad, 6);
            let param = build_sym_rr_for_p256_tower(&p256, &tw256, 3).unwrap();
            let r0 = p256.mul_u64(p256.gen_g, 123_457);
            let raw = learn_raw_f4_trace_with_ops(&param, r0.x, r0.y, &ConeLearnConfig::default())
                .unwrap();
            let min_c = compile_minimal_refutation_cone(&raw);
            let cse = compile_cse_compressed_cone(&min_c);
            let mut ws = CseReplayWorkspace::for_cse_slp(&cse);

            for k in 1..=5u64 {
                let ut = p256.mul_u64(p256.gen_g, 999_000 + k * 31);
                let (v, _) = replay_cse_cone(&cse, &mut ws, ut.x, ut.y);
                assert!(matches!(v, ReplayVerdict::CertifiedUnsat { .. }));
            }
            let (sr, _) = tw256.sample_planted_distinct_tuple(&p256, 3, 0x7777);
            let (v, _) = replay_cse_cone(&cse, &mut ws, sr.x, sr.y);
            assert!(matches!(v, ReplayVerdict::NeedsFallback(_)));
            let mut fops = ConeFieldOpCounts::default();
            assert!(solve_p256_fallback_sat(&param, &p256, &tw256, sr, &mut fops).is_some());
        }
    }

    #[test]
    fn test_13_paired_cold_pure_ic_ntt_resultant_vs_schoolbook_bit_exact_parity() {
        let p = find_congruence_prime_near(36_000, 112, Some(7));
        let (curve, gen_g) = ResultantCurveFp::discover_smallest_prime_order_curve(p).unwrap();
        let tw = MultiRadixTowerFp::find_good_for_curve(&curve, vec![2, 7]).unwrap();
        let secret_x = 12_345 % (curve.order_n - 2) + 1;

        let r_sb = solve_ecdlp_multiradix_pure_ic(
            "unit_test",
            "test13_v14_m4",
            ResultantArm::FrozenR3Schoolbook,
            &curve,
            gen_g,
            &tw,
            4,
            secret_x,
            0xABCD_1010,
            None,
        )
        .unwrap();
        let r_ntt = solve_ecdlp_multiradix_pure_ic(
            "unit_test",
            "test13_v14_m4",
            ResultantArm::NttNewtonRecipHalfGcd,
            &curve,
            gen_g,
            &tw,
            4,
            secret_x,
            0xABCD_1010,
            None,
        )
        .unwrap();

        assert!(r_sb.verified_xg_eq_q && r_ntt.verified_xg_eq_q);
        assert_eq!(r_sb.recovered_x, secret_x);
        assert_eq!(r_ntt.recovered_x, secret_x);
        assert_eq!(r_sb.rel_queries, r_ntt.rel_queries);
        assert_eq!(r_sb.rel_hits, r_ntt.rel_hits);
        assert_eq!(r_sb.descent_queries, r_ntt.descent_queries);
        assert!(r_ntt.total_cold_equiv_muls_i30 < r_sb.total_cold_equiv_muls_i30);
    }

    #[test]
    fn test_14_cold_pure_ic_weighted_cone_v14_radix_2_7_wiedemann_solve() {
        let (curve, gen_g) = CurveFp::find_p_plus_1_divisible_curve(2_000, 4_500, 336).unwrap();
        let max_fb = ((0.45 * (curve.order_n as f64).sqrt()).ceil() as usize) - 1;
        let tw =
            MultiRadixTower::build_matched_dickson_t2_family_capped(&curve, &[vec![2, 7]], max_fb)
                .unwrap()
                .remove(0);
        let rec = run_cold_pure_ic_solve(
            "unit_test_pure_ic",
            "ut_grp",
            "ut_v14_r2_7",
            &curve,
            gen_g,
            &tw,
            PureIcSolverMode::SymRrMultiRadixCseCone,
            3,
            173,
            0x9999,
        )
        .unwrap();
        assert!(rec.verified_xg_eq_q && rec.recovered_x == 173 && rec.fb_gate_passed);
    }
}
