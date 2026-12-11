# Resume: cryptanalysis @ research/prime-field-relation-lane-5-20261210

## Goal

Complete research lane 5 of T-171: specify and test a genuinely new
pinned-quotient nullspace decoder (PQND) for the prescribed-element
minimum-weight circuit problem from Frobenius--Stickelberger jets. Compare it
with full exhaustive prescribed-element search and a planted random-base
control; verify decomposition witnesses and independent relation rank. Deliver
local commit, lane notes, REPORT.md, editable SVG and combined PDF. No
docs/ACTIVE edit, PR, git push, PCC claim, paid cloud, or non-toy target.

## Lead / hypothesis

Contracting the prescribed target turns a weight-k prescribed circuit into a
k-column circuit in a k-dimensional quotient. Sampling (k+1)-column information
sets and lifting one-dimensional nullspaces can find that circuit with expected
first-hit work on the order of binom(B,k)/(k+1), while an exact lower-weight
screen preserves minimum-weight certification. The random-base arm tests
whether any observed gain is generic rather than jet-specific. This is not a
BM/Prony recurrence test or another determinant identity experiment.

## Spec

Frozen protocol: `research/prime_field_relation_execution_20261210/lanes/lane5/PROTOCOL.md`.
Frozen seed manifest: `research/prime_field_relation_execution_20261210/lanes/lane5/SEED_MANIFEST.json`.
Parent commit: `0ec8a6ce0578426ecbdac91cdeababeeb54aaec1`.
Planned Rust module: `suite/src/cryptanalysis/frobenius_stickelberger_decoder.rs`;
CLI: `suite/src/bin/lane5_fs_decoder.rs`. Panel: k=2,3,4; three B values per k;
eight replicates and four targets per cell; jet and matched random arms.
Primary cost: exact modular additions+multiplications+inversions, including
lower-weight exclusion and final checks. Public/private fixture JSON and derived
seeds must be frozen and hashed before the measured decode.

## State

Protocol, predictions, panel, operation accounting, seed derivation and pairing
are frozen. No fixture or decoder outcome has been generated. The worktree is
`/home/adamburan/work/wt-prime-field-relation-lane-5-20261210` on branch
`research/prime-field-relation-lane-5-20261210`. The initial protocol checkpoint
was pushed to the checkpoint Git ref. Conductor correction moved the parent to
T-173; the corrected execution artifact root returns `allow` on conflict check.
`coord_start_work` currently returns an internal error rather than a lease, but
all work remains confined to the explicitly delegated lane files. The old search
artifact directory was moved once, as instructed, to
`research/prime_field_relation_execution_20261210/lanes/lane5/`; no old search
path is used.
The Rust decoder module and CLI now exist. Seven unit controls passed; the
first CLI build found two ordinary Rust errors (an elided lifetime and JSON
newline append), both repaired. A pre-outcome fixture amendment changed the
curve search start to the published exact Wronskian prime 1000003 and added
Tonelli--Shanks with naive small-prime controls, avoiding an admission-feasibility
problem at 1009 without changing the panel or gates. The lead atlas CLI in `/home/adamburan/work/crypto-autoresearcher`
failed on a non-UTF-8 `tools/lead_atlas.py`; research-kb positive/negative
queries and primary source reads were used instead. Those reads found the
earlier elliptic-code ISD enumeration prediction, now cited in the protocol;
PQND tests a distinct target-contracted construction without claiming a new
generic ISD paradigm. No raw measurements exist yet.

## Next steps

1. Push this protocol/seed checkpoint using `CHECKPOINT_TRANSPORT=auto scripts/checkpoint.sh push`.
2. Implement the Rust field/jet/RREF kernels, exhaustive decoder, PQND, fixture
   generator, exact rank checks, seed receipt and replay controls.
3. Run unit tests and clippy; generate and freeze public/private fixtures and
   derived seeds without running the measured decoders; push a second checkpoint.
4. Run the frozen panel and representative exact-count replays; retain every
   row and rejection. Inspect outputs before interpretation.
5. Write `research_notes/prime_field_relation_execution_20261210/lane5.md` and
   `research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md`, create
   editable SVG and combined PDF, run final checks, push a results checkpoint,
   and commit locally. Return the SHA, evidence and next discriminating action.

## Runs in flight

Measured run and reporting are complete. Results SHA-256
`e26735632ce5b041a5706b9b6d2ff4462859e9b9283b107eaeeed1669ce26077`;
REPORT SHA-256
`2edc879558a9fc2edb74ee63d2f1c6abb6e8ba729d980586f1ab0b25a26d1158`;
combined PDF SHA-256
`19f3c004d0f972f703b6283eee872cef8277e3ce586f225962681af3b3e27d9f`.
All 144 decoder-output pairs, private witnesses, jet group decompositions,
relation ranks, and 12 internal replays pass; a second full run is byte-identical.
Largest-B pooled PQND/exhaustive A ratios are: k2 jet 0.263564, random 0.260617;
k3 jet 0.239820, random 0.250890; k4 jet 0.283586, random 0.285691. Extended
A+unrank+GCD ratios remain below 1. Three individual negative target rows remain
(1.298576, 1.270831, 1.168983); every four-target case ratio is below 1. No
degenerate solves or censored cells occurred; five rank-deficit fixture attempts
were retained. Notes, REPORT.md, VALIDATION.md, editable SVG and 9-page combined
PDF are written. Prose lint is clean; all artifact sizes pass. The exact full
clippy gate remains blocked by 33 pre-existing errors with no lane reference;
scoped clippy and all nine tests pass. No cloud job or benchmark is running.
Local commit `59f8631b602e532eb79caf5d1dc645e6986c677b` is complete and the
post-commit semantic/exact-count replay passed. No runs are in flight. Push the
final Git checkpoint and return the commit, evidence and next action to the
parent. Do not open a PR or push the research branch. Planned measured
command after the fixture checkpoint:
`cd suite && cargo run --release --bin lane5_fs_decoder -- run --config ../research/prime_field_relation_execution_20261210/lanes/lane5/SEED_MANIFEST.json --fixtures ../research/prime_field_relation_execution_20261210/lanes/lane5/fixtures_private.json --out ../research/prime_field_relation_execution_20261210/lanes/lane5/results.json`.

## Stop and success conditions

Stop after all frozen panel rows and representative replays are retained and
checked, or record explicit censoring with its cause. Success for the asked
cost question requires valid unique minimum witnesses, rank preservation, and
PQND/exhaustive charged field-work ratio below one at the largest B for each k;
the random control and all negative/inconclusive results must be reported. Any
arithmetic defect invalidates interpretation until fixed and rerun from the
same frozen fixtures. No asymptotic decoder impossibility claim is permitted
from BM-like behavior or this finite panel.
