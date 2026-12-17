//! Arity-three disjoint-window chained-S3 prime-field CDCL(Fp) propagator.
#![allow(dead_code)]

pub mod cdclt;
pub mod curve;
pub mod field;
pub mod proof;
pub mod selector;

pub use cdclt::{
    enumerate_all_models_compact_cdclt, CdclOutcome, CdclSolver, CdcltStats, ChainedS3LambdaTheory,
    PairSchedule, PreparedChainedS3Setup, ProofEvent, ProofSink, TranscriptProofSink,
};
pub use curve::{
    canonical_ir, canonical_ir_sha256, exhaustive_fp2_models, generate_instance_for_class,
    generate_instance_for_class_with_stats, generate_rung_curve_and_windows,
    generate_rung_curve_and_windows_from_label, make_development_fixture,
    merge_windows_as_shared_factor_base, sample_random_curve_point, validate_instance, CurveFp,
    InstanceGenerationStats, M3Instance, PointFp, PointFp2, PreparedTwoWindow, SignedWitness,
    SupportSemantics, TargetClass,
};
pub use field::{
    is_square_mod, sqrt_mod_canonical, DeterministicRng, FpOps, MontDomain,
};
pub use proof::{
    mutate_sat_certificate, mutate_unsat_transcript, verify_signed_group_replay,
    verify_unsat_transcript, ChunkedProofBuffer, IndependentFpExplanationChecker, MutationKind,
    ProofVerifyStats, StreamingDrattChecker, VerificationError,
};
pub use selector::{
    sizing_comparison_row, CompactBinarySelector, Lit, SinzOneHotSelector, SizingComparisonRow,
};
