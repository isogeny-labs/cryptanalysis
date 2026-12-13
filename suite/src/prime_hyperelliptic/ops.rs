//! Compatibility hooks for producer arithmetic that records operation tallies.
//!
//! Cryptanalysis intentionally does not mirror the producer's pricing runtime.
//! These private no-op hooks preserve the arithmetic source bytes without
//! exposing or implying operation-count evidence.

/// No-op guard matching the producer's validation-scope hook.
pub(crate) struct ValidationGuard;

/// Enter a no-op validation scope.
#[inline]
pub(crate) fn validating() -> ValidationGuard {
    ValidationGuard
}

/// Ignore a producer field-addition tally.
#[inline]
pub(crate) fn fp_add(_count: u64) {}

/// Ignore a producer field-multiplication tally.
#[inline]
pub(crate) fn fp_mul(_count: u64) {}

/// Ignore a producer field-squaring tally.
#[inline]
pub(crate) fn fp_sqr(_count: u64) {}

/// Ignore a producer field-inversion tally.
#[inline]
pub(crate) fn fp_inv(_count: u64) {}

/// Ignore a producer word-operation tally.
#[inline]
pub(crate) fn word_op(_count: u64) {}
