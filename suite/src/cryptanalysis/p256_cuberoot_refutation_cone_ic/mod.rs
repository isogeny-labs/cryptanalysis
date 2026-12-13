//! Pure-Index-Calculus NIST P-256 Cube-Root Solver, Learn-Once F4 Minimal Active Refutation-Cone
//! Replay Engine, and Native Rust Branch-1 PKM / `T_2`-Dickson Buchberger Gröbner-Basis Certifier.
//!
//! ## Mandatory Research Constraints Enforced Programmatically
//!
//! 1. **Strictly Ordinary Non-Special Prime-Order Curves (`j != 0, 1728`)**:
//!    Every target curve `E/F_p` (and 256-bit NIST P-256 `secp256r1`) passes
//!    [`verify_ordinary_non_special_curve`] or [`verify_nist_p256_ordinary_guard`] before any
//!    experiment or solve, rejecting singular curves (`Delta == 0`), `j == 0`, `j == 1728`,
//!    2- and 3-isogenous curves (`Phi_2(j, {0, 1728}) == 0`, `Phi_3(j, {0, 1728}) == 0`),
//!    all-degree Tate `F_p`-isogenous curves (`4p - t^2` a square or `3 * square`),
//!    supersingular (`t == 0 mod p`), anomalous (`#E(F_p) == p`), low-MOV (`p^k == 1 mod n`
//!    for `1 <= k <= 64`), non-prime-order instances, and oversized factor bases
//!    (`|B| >= 0.45 * sqrt(n)`). Small-prime test curve orders are computed via `O(p)`
//!    addition-only quadratic-residue scanning ([`count_points_qr_bitset`]) with zero BSGS.
//! 2. **100% Pure Index Calculus (`[x]G = Q` verified)**:
//!    Zero Baby-Step Giant-Step (BSGS), zero Pollard `rho` or kangaroo walks, zero
//!    distinguished-point tables, zero MITM / Wagner group-sum collision trees, and zero
//!    Pohlig-Hellman subroutines appear anywhere in factor-base construction, algebraic point
//!    decomposition, sparse Wiedemann linear algebra, or target descent.

pub mod curve_safety;
pub mod dickson_towers;
pub mod fp_arith;
pub mod grevlex_f4;
pub mod kaarelson_vieta_m6;
pub mod pkm_systems;
pub mod refutation_cone;
pub mod weighted_f4;
pub mod wiedemann_la;

pub use curve_safety::*;
pub use dickson_towers::*;
pub use fp_arith::*;
pub use grevlex_f4::*;
pub use kaarelson_vieta_m6::*;
pub use pkm_systems::*;
pub use refutation_cone::*;
pub use weighted_f4::*;
pub use wiedemann_la::*;

#[cfg(test)]
mod tests;
