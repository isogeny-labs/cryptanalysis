//! QRS-Tower / QRS-Split research crate (toy prime fields, msolve driver). Zero dependencies.
// Style-only clippy lints are allowed for the index-heavy toy arithmetic and the hand-written JSON/rho
// code; every correctness, suspicious and perf lint stays denied under `-D warnings`.
#![allow(
    clippy::needless_range_loop,
    clippy::manual_is_multiple_of,
    clippy::manual_div_ceil,
    clippy::should_implement_trait,
    clippy::inherent_to_string,
    clippy::type_complexity,
    clippy::ptr_arg,
    clippy::manual_strip,
    clippy::needless_lifetimes,
    clippy::unnecessary_map_or,
    clippy::comparison_to_empty,
    clippy::borrow_deref_ref,
    clippy::needless_late_init,
    clippy::too_many_arguments
)]
pub mod arith;
pub mod ec;
pub mod exp;
pub mod json;
pub mod msolve;
pub mod poly;
pub mod rho;
pub mod systems;
