//! Pure Index Calculus `(2,2)`-Self-Gluing, Twist-Gluing, Native Genus-1 Semaev `S_3`,
//! and `F_{q^2} -> F_q` Conjugate Weil-Descent Engine (`ICM-22`, `ICM-26`, `ICM-28..34`, `ICM-37`).
//!
//! Strict `ecdlp-index-calculus-only` compliance:
//! - Programmatically enforces `Delta(E) != 0`, `j(E) != 0, 1728`, Tate non-isogeny over the base
//!   field to `j in {0, 1728}`, non-supersingularity, non-anomalousness, high MOV embedding degree,
//!   and sub-square-root factor bases (`|B u L| < 0.45 * sqrt(n)`).
//! - 100% Pure Algebraic Index Calculus only: explicit coordinate factor base, balanced Mumford /
//!   Semaev algebraic decomposition, 1-LP signed gain-graph cycle reduction, modular linear algebra
//!   over `Z/nZ`, and `[x_rec]G == Q` on-curve verification.

pub mod ciani_genus3_descent_ic;
pub mod conjugate_descent_ic;
pub mod field_and_curve;
pub mod higher_covers_and_controls;
pub mod nist_p256_self_gluing;
pub mod prime_gluing_ic;
pub mod universal_self_gluing_and_kuhn3_ic;
