# Fixed-m tensor successor — working notes

All findings and execution outcomes in this successor are `[pcc:unverified]`.

## Frozen question and scope

Continue lane 8 by (1) auditing and, where mathematically feasible, discharging the exact `SemaevNondeg`/`DilationNondeg`, Weil-dependent `FactorBaseVar`, Schoof/factorization and priced sparse-LA bridges; and (2) either proving a genuinely reachable new BTN `root_u>0` regime or running an explicitly non-source-admitted forced native-source cell with complete frozen abstract-meter pricing and exact same-target `rho.negation_v2`.

No fallback-only cell, native-width substitution, production target, complete-practical-ECDLP claim, `docs/ACTIVE.md` edit, PR or research-branch push is permitted. The local branch starts at integrated commit `4243f4d4080ea2eba3ee2d27eeb45791501ba3df`.

## Pre-outcome source audit

- Lane 8's exact public-admission obstruction remains: `Setup::new` stores graph size in `usize`, while `parameters` computes `root_u=lambda/131072`. On the 64-bit host every public graph has `root_u=0`. No new reachable regime is supplied by that source.
- Committed crypto source `81782b7101bd5e79f97138726c0363d397487310` contains two relevant formal bridges not present in lane 8's proof map: `KaarelsonSemaevTorsionRepairBridge.lean` and `KaarelsonFactorBaseVarianceBridge.lean`. Their exact SHA-256 digests are frozen in `inputs.json`.
- The first file's `dilationNondeg_of_polynomial_witness'` proves the root-counting implication from an explicitly supplied nonzero bounded-degree polynomial witness and proves the inverse-square fibre bound. It does not construct that witness. Its `semaevNondeg_of_corrected_parts` is only an exact constructor from degree, forward vanishing and tuple nondegeneracy; those three inputs remain external.
- The second file proves `FactorBaseVar ↔ CharacterVariance` under odd characteristic and nonsingularity and expands the character second moment into ordered-pair correlations. Its final implication still assumes the ordinary-pair Weil bound and numerical budget. This is a discharged algebraic bridge, not an unconditional Weil or variance theorem.
- The pinned fast-ecdlp README still names Semaev, Weil, Schoof, rigorous factoring and sparse linear algebra as outside Lean. The v2 `L114` sources prove relation-lattice membership, local recovery and CRT/final-check correctness, not sparse-solver existence, probability or price.
- Native `factoring.rs` implements exact bounded divisor-network factorization and `primality.rs` implements exact bounded primality plus checked Pocklington/AKS routes. These are executable finite controls with explicit resource limits, not a formal Schoof implementation or an asymptotic factorization bridge.

## Frozen experiment choice

The BTN alternative selected before outcomes is the permitted forced cell. The frozen protocol fixes one synthetic curve `y²=x³+2x+1/F_5`, prime order seven, generator `(0,1)` and target `(3,3)`. The evaluator alone knows the fixture scalar `3`. Forced root parameters are `u=1,a=2,length=4,radix=2,array=16`; every public count takes an active packet/mode root and uses exact direct children. Functional shortcuts are disabled. This is not source-admitted and does not validate the asymptotic source algorithm.

The reference invokes the actual crypto `rho_walk_with_policy` with `NegationClasses`, `RhoWalk::negation()` and `WalkPolicy::v2()` on the same target. Both arms use native `Curve` arithmetic and the same frozen `native-meter/v1` abstract cost: the weighted sum of every `Meter::charge` call, with every label retained. This is complete within that declared abstract model, not a bit-operation, calibrated-GAE, memory or wall-time price.

Protocol, predictions, inputs and seed manifest are frozen under `research/prime_field_relation_next_20261211/fixed_m_tensor/` before any Lean replay or native run. The seed manifest fixes native SplitMix64 seed 701, rho StdRng seed 2026121101 and one intentional same-stream replay. No independent performance replication is claimed.

## Coordination and access notes

`conductor_check_conflicts` returned `allow` for the two successor artifact scopes. Two attempts to attach to T-173 through `coord_start_work` returned internal HTTP 500; this is an orchestration failure, not a scientific blocker. No non-successor team scope was claimed.

The lead-atlas command was attempted at `/home/adamburan/work/crypto-autoresearcher/tools/lead_atlas.py --match 'hashed factor base tensor fixed-m Semaev Weil'`, but that local checkout's file is VLT1/opaque data and Python raised `Non-UTF-8 code`. Research-kb was therefore used as the readable prior-art index; no miss is treated as absence.

## Outcomes

Not yet run. This section will be replaced with actual commands, exits, negative/inconclusive results and the exact proof map after the frozen checkpoint.
