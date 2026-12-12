# ecdb lab-curve packages — M31, E2, M61, S59 (2026-12-11)

Evidence directory for the registry entries added to
`experiments/ic-candidate-catalog/curves.yaml` in PR #2626 (branch
`research/ecdb-lab-curve-registry-20261211`). Committed copy of the scratch package
generated under `/home/adamburan/work/ecdb-curve-packages/` on 2026-12-11; the build
script's absolute paths refer to the generating host. All arithmetic is producer-level
`[pcc:unverified]`.

## Curves and identities

| Alias | Curve | Field | EC1 |
| --- | --- | --- | --- |
| `m31` | y² = x³ + 2x + 14, n = 2147505293, G = (1, 814455902) | GF(2³¹−1) | `EC1P31Cfphb96a331a3f27` |
| `e2` | y² = x³ + 2x + 36, n = 2147506201, G = (5, 981327015) | GF(2³¹−1) | `EC1P31Cfphe885fdcc87fd` |
| `m61` | y² = x³ + 3, n = 157632877033, cofactor 14627932, G = (78862349111012854, 1899276942447683421) | GF(2⁶¹−1) | `EC1P61Cfph020ffb76580e` |
| `s59` | y² = x³ − 3x + 45, n = 288230376812331673, G = (3, 126240787029793324) | GF(288230376151711813) | `EC1P59Cfph95bf504e769f` |

Parameter sources: `experiments/prime-field-auxiliary-ic/m34-and-3arm-20261119/protocol_and_targets.json`
(sha256 `5aa4f11447fd3f9a94142c4cf0fb1e2591f4ccb2a853d6539d1efc2a9f6d448d`) and
`crates/prime-field-auxiliary-ic/examples/m31_public_fixture.rs` for m31/e2/m61.
S59 is a new fixture constructed for this change; its construction is fully
deterministic and documented in `s59/curve-record.json` (`construction` field):
p = smallest prime ≥ 2⁵⁸, a = −3 (s56 convention), b = 45 (first prime-order value,
Mestre method via `challenges/ecc/generate.py`, committed Rng LCG seed 20261211,
45 candidates tried), generator = first canonical point scanning x upward.
Unlike s56, no seed transcript is missing.

EC1 ids/uids use the registry identity rule
(`sha256_sorted_key_compact_utf8_json_of_field_and_curve`,
`experiments/ic-candidate-catalog/validate_semantics.py`); the recipe was verified
in-run by reproducing s56's UID `89d1f28a8527f4709853f99bf350944571bc333dfb4a726fc254f9034079b5d9`
before minting. ICV1 names are unresolved (they need crypto's canonical model hashing).

## Contents

- `<curve>/curve-record.json` — complete ecdb-schema data package: field, model,
  genus-1 invariants, trace/Frobenius data with complete discriminant factorization
  and conductor, group structure with order factorization, subgroup, twist data,
  ψ₂/ψ₃ data, endomorphism status, frozen protocol targets. Unknowns are null;
  isogenies/transfers/covers/measurements are null (none computed, none invented).
- `<curve>/ecbench-curve.json` — exact `prime_explicit` CurveSpec for crypto's
  ecbench `workloads.curves` array (s56 integration pattern). For m61 (cofactor
  curve), `group_order` is the full curve order and `r` the prime-order target
  subgroup; the spec's note field says so.
- `registry-candidates.yaml` — the pre-merge registry fragment (kept for
  provenance; the merged entries are in `curves.yaml` with `evidence_ref` set here).
- `verification/build_packages.py`, `verification/make_provenance.py` — generation
  tooling. `verification/provenance.json` — sha256 of every source read and of the
  scripts/logs. `verification/logs/` — full build log (s56 controls, per-curve
  computations) and the Rust cross-check log. `verification/rust-check/` — the
  cargo project for the Rust cross-check (path dependency on
  `crates/prime-field-auxiliary-ic`; rebuild with `cargo run --release`).

## Results (statuses per value in the records)

| | m31 | e2 | m61 | s59 |
| --- | --- | --- | --- | --- |
| #E | 2147505293 (prime) | 2147506201 (prime) | 2305843006203085756 = 2²·11²·30223·157632877033 | 288230376812331673 (prime) |
| trace t | −21645 | −22553 | 3010608196 | −660619859 |
| group structure | cyclic, prime order | cyclic, prime order | Z/22 × Z/104811045736503898 | cyclic, prime order |
| twist #E′ | 2147462003 = 53·40518151 | 2147461095 = 3·5·13·11012621 | 2305843012224302148 = 2²·3⁴·13²·42111239174233 | 288230375491091955 = 3³·5·2135039818452533 |
| D = t²−4p | −103·4423·17827 (fundamental) | −3·6857·392849 (fundamental) | −3·230658714² | 3²·37·41·2684401·19549807 |
| Frobenius-order conductor | 1 | 1 | 230658714 | 3 |
| End(E) | maximal = Z[π] (derived) | maximal = Z[π] (derived) | maximal = Z[ζ₃] (j=0 automorphism, proved) | unknown (conductor 1 or 3) |

m61 group structure: n₁ | gcd(#E, p−1) = 22 (theorem n₁ | q−1 for E(F_q));
candidates {2, 22}; 4000 sampled point orders (1962 valid) gave orders
{4764138442568359, 9528276885136718, 52405522868251949, 104811045736503898} —
all divide N/22 and none divisible by 121, excluding n₁ = 2 (which predicts points
of order divisible by 11² with probability ≈ 110/121 each). The sampling
distribution is recorded in the package.

## Verification

- `verification/logs/rust-check.log`: 19/19 checks via the lab's own crate
  (`Curve<31>`, `Curve<61>`): models, generators on curve, [n]G = O, [N]G = O for
  m61 (N = 2305843006203085756), every frozen protocol target on its curve.
- `verification/logs/build.log`: s56 controls (EC1 UID reproduction, twist
  factorization 71776123223343867 = 3³·2658374934197921, Frobenius-order conductor 3)
  and every per-curve computation.
- Registry gate: `python3 experiments/ic-candidate-catalog/validate_semantics.py`.

## Claim limits

No measurements, factor bases, leaderboard rows or ecbench runs are introduced.
ecdb import happens via the crypto-side registry mirror and redeploy, not in this
PR. The paired crypto mirror PR updates `crypto/docs/curves/ic/curves.yaml`
(byte-identical) with the `mirror-lock.json` hash updated here.
