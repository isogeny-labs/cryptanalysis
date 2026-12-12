//! HyperSolver: the Delfs–Galbraith attack on the supersingular isogeny
//! problem via (2,3)-isogeny ladders.
//!
//! Implements the ideas of Panny, Rueger, Sferlazza, Udovenko,
//! *HyperSolver: Asymptotically and Concretely Accelerating the
//! Delfs–Galbraith Attack using Isogeny Ladders* (Dec 2026): instead of a
//! linear random walk through the supersingular ℓ-isogeny graph, the search
//! phase explores a two-dimensional *(2,3)-isogeny ladder* — a grid of
//! j-invariants in which every node is obtained either as a random root of
//! a (non-backtracking) modular polynomial along a railing, or as the unique
//! common 2/3-neighbour ("pushout") of two previously known nodes, via an
//! inversion-free gcd.  With width and height `Θ(log p)` the ladder visits
//! each node with a constant number of `F_p` ring operations, which is the
//! source of the paper's `Θ(log p)`-factor asymptotic improvement over
//! Delfs–Galbraith for arbitrary characteristic.
//!
//! See `research/hypersolver-ladder-20261210/PREREG.md` for the scope and
//! the verification plan of the ladder (search) phase.  The §4 vectorization
//! meet-in-the-middle (the second Delfs–Galbraith phase) lives in
//! [`vectorization`]; see `research/hypersolver-vectorization-20261211/`.
//! Still out of scope (recorded there): the paper's oriented ideal actions
//! (we work at the `j`-invariant level), the §5 CUDA implementation, and
//! the §6 quaternion post-processing.

pub mod estimator;
pub mod field;
pub mod ladder;
pub mod modular;
pub mod poly;
pub mod vectorization;
pub mod velu;
