//! Hash-function techniques over IR-described compression functions (WP5).
//!
//! * [`characteristic_search`]: generalized-condition propagation in all
//!   directions (bitsliced Boolean functions, carry-pair modular sums,
//!   two-bit conditions) and a three-phase guess-and-determine search for
//!   SHA-2 differential characteristics and conforming pairs.
//! * [`local_collision`]: generalized-condition machinery and the 9-step
//!   SHA-2 local collision.
//! * [`semi_free_start`]: reduced-step semi-free-start collisions for
//!   SHA-256, by local-collision placement and by SAT.
//! * [`dense_lc`]: a 25-step SHA-256 semi-free-start pair from one
//!   dense-difference local collision at step 8, and the schedule bound (25)
//!   for any single 9-step local collision.
//! * [`structured_sfs`]: SAT search with a prescribed message-difference
//!   word set spanning the message expansion and a register-difference
//!   window (the shape of the published 27- to 39-step attacks), on a
//!   direct 32-bit CNF of SHA-256.
//! * [`cnf`]: a CNF encoder that interprets the ARX part of the IR, used as
//!   the SAT backend.
//! * [`keccak_trails`]: Keccak-f\[1600\] differential trails: the round on
//!   differences, chi restriction weights, kernel trail-core searches over
//!   two and three rounds, and sampled trail probabilities.
//! * [`md_adaptor`]: lets the generic Merkle-Damgard attacks in
//!   `cryptanalysis::hash_attacks` run against any IR-described compression
//!   function.
//! * [`diff_linear`]: unified differential and linear cryptanalysis for hash
//!   functions: generalized-condition propagation and mask-trail search over
//!   ARX compression functions, Keccak structural differential summary, and
//!   empirical bit-level differential/linear-parity scans for every supported
//!   unkeyed hash.
//!
//! Nothing here is a claim about full-round security; results are
//! reduced-step demonstrations, each checked by evaluating the IR.

pub mod characteristic_search;
pub mod cnf;
pub mod dense_lc;
pub mod diff_linear;
pub mod keccak_trails;
pub mod local_collision;
pub mod md_adaptor;
pub mod semi_free_start;
pub mod structured_sfs;
