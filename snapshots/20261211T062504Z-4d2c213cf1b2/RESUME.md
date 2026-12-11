# Resume: cryptanalysis @ research/prime-field-relation-lane-7-20261210

## Goal

Research lane 7 of T-173: decide whether a public toy isogeny pair has a source-native split-graph, PKM, or other special algebraic relation-production advantage worth transporting. Run source-generic, source-special, target-native matched-cardinality, and certified-transport arms only if that gate opens. Preserve exact EC1/ICV1 identity and kernel-certificate requirements, public/toy scope, existing Rust evidence, no paid cloud, and no PCC claim. Deliver bounded notes, REPORT.md, editable SVG and combined PDF, then commit locally without a PR or branch push.

## Lead / hypothesis

Suggested lead: `LEAD-ICP-isogeny-transported-relation-yield`; crypto R7.3 conductor-sensitive transport; split-graph/PKM special-base records; ecdb exact identity. Hypothesis to falsify: a measured source-native relation-production win exists on a source with a certified isogeny partner injective on the DLP subgroup, justifying a four-arm transport comparison. The bounded archival result rejects that gate for the searched candidates: recent PKM winners have prime full rational groups, while composite-order alternatives are stage-only or lose to source-generic arms. This is not universal nonexistence.

## Spec

Lane closure protocol: `research/prime_field_relation_execution_20261210/lanes/lane7/PROTOCOL.md`.
Conditional controls: `research/prime_field_relation_execution_20261210/lanes/lane7/PREDICTIONS.md`.
Frozen archival inputs and exact queries: `research/prime_field_relation_execution_20261210/lanes/lane7/INPUTS.json`, SHA-256 `b82c75dd8e62bd0d5c596c5c87756e747ca4a1bc7396d847004afe99b6074731`.
No-randomness manifest: `research/prime_field_relation_execution_20261210/lanes/lane7/SEED_MANIFEST.json`, SHA-256 `3cbc8334ee75acc7fd2d79e25a12f8f70fba4daa293364651678309d33aefb77`.
Screening record: `research/prime_field_relation_execution_20261210/lanes/lane7/screening.json`.
No randomized experiment was run, so no new seed schedule was fabricated. Any future admitted panel needs a prospective amendment, exact-width seeds and child streams, and a fresh checkpoint before outcomes.

## State

Complete: KB status and eight searches, including a negative form; full atlas sources for transport, split graph and PKM; current primary files through the 16-bit solver comparison; ecdb guide/schema and exact curve/result joins; exact registry identities. Key observations: 15-bit PKM closed-pipeline pooled charged GAE ratio 0.3054 but 6.2e5–3.3e6 times above rho; 14 exact recent PKM source records have prime full group order and cofactor 1; split-graph source orders 19, 79, 97 and 139 are prime; composite PKM28 special S=131.1524 versus generic S=86.8372 with unmatched 1006 versus 64 columns; Curve25519 trace S(w=0.1)=43843.9 versus proj-a 12.73; R7.3 exact census equality 120/120 without independent-rank or cost win; 16-bit resultant-GCD removes the F4 formulation advantage.

Decision: source-native gate closed, four-arm transport panel not run. No target EC1 or kernel certificate was invented. Wrong-map and noninjective controls remain future prerequisites. No new theorem and no PCC claim.

Artifacts created: `research_notes/prime_field_relation_execution_20261210/lane7.md`; lane7 `REPORT.md`, `REPORT.pdf`, `lane7.svg`, `build_report.py`, protocol, predictions, inputs, seed manifest and screening JSON. PDF build and text extraction passed; all six pages were rendered and visually inspected. Unicode subscript/ell glyphs that rendered as boxes were replaced with ASCII before the final build.

Coordination: initial T-171 overbroad-scope block; owner redirected to T-173 and corrected the artifact root. `conductor_check_conflicts` returned `allow` for the exact corrected lane paths. `coord_start_work(attach_to="T-173")` returned an internal error twice, not a scope conflict. The owner's explicit continuation instruction was followed; after correction, writes were confined to `research/prime_field_relation_execution_20261210/lanes/lane7/` and `research_notes/prime_field_relation_execution_20261210/lane7.md`, and old search paths were not used or edited.

Local commit: `4d2c213cf1b24d8390f2fe489c9c12a2348ebfc3` (`Record lane 7 source-native transport gate review`). Only the two corrected lane artifact paths are committed. Initial checkpoint: Git snapshot `20261211T061821Z-0ec8a6ce0578`, checkpoint commit `5d7e614232685feb2f8eb934fe8d366158b62096`. Corrected-root commit checkpoint: snapshot `20261211T062426Z-4d2c213cf1b2`, checkpoint commit `c5896507dd3bda89d8d43f6e8a2414adbf3b4849`. This resume-note update is the only state change after that checkpoint. No runs are in flight.

## Next steps

1. Push this final resume-note state with `scripts/checkpoint.sh push`, then run `scripts/checkpoint.sh gate` without further edits.
2. Verify `git status --short` shows only this gitignored resume file and return commit `4d2c213cf1b24d8390f2fe489c9c12a2348ebfc3` plus the report and checkpoint evidence to the parent.
3. Parent should mark lane 7 stopped at the source-native gate. Reopen only if a new composite-order public source supplies a measured source-native relation-production win and exact certified injective isogeny partner; then freeze a prospective source-only gate before any transport panel.

## Runs in flight

None. No solver, relation sampler, benchmark, cloud job, background process, or transport arm was started. No paid cloud was used.

## Stop and success conditions

Stop condition met: no searched candidate combined a measured source-native relation-production advantage with an admissible certified isogeny partner, so the four-arm panel was not run. Success for this lane is a committed, source-linked negative/inconclusive report with editable visual and combined PDF, exact source hashes and queries, explicit limits, no-new-theorem statement, and a durable checkpoint. A future reopening requires both a composite-order source-native win and exact source/target EC1/ICV1 plus a kernel certificate injective on the DLP subgroup. Any future timeout, unverified row, wrong map, noninjective subgroup, or missing phase cost blocks promotion rather than being relabelled as a negative result.

## Open questions

Could an unindexed or later public composite-order source show a genuine relation-production win with a certified partner? The bounded search cannot answer that universally. The next discriminating action then is a new source-only gate under a prospective protocol, not a redundant transport panel on the current candidates.
