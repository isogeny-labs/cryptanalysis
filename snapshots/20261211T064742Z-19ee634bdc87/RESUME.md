# Resume: cryptanalysis @ research/prime-field-relation-search-20261210

## Goal
Chase the eight prime-field PDP relation-finding lanes in parallel and pursue classical and recent lifting strategies as a ninth lane. The objective is a coordinate-defined relation and witness locator with exact independent-rank output and fully charged cold cost. Public benchmark, published challenge, toy, and synthetic instances only. Draft PR #2592. All scientific and performance results remain `[pcc:unverified]` unless signed PCC standing says otherwise.

## Lead / hypothesis
The prior assessment `research/prime_field_pdp_relations_20261210/REPORT.md` separates high-upside missing algorithms from executable solver work and alternative relation sources. The nine lanes are: (1) split-graph extraction; (2) GAG, balanced splitting, and cone replay; (3) translation-stable `Report_T`; (4) six-term coordinate locator; (5) Wronskian sparse-circuit decoding; (6) selected generalized-Jacobian sections; (7) isogeny transport; (8) fixed-m and tensor/BTN audits; (9) classical Xedni and recent global/function-field lifting. The lifting lane must test recent literature rather than assume that older negative results cover new constructions.

## Spec
Common acceptance contract: arbitrary targets are accepted only by public curve coordinates; planted decompositions are correctness controls, never natural-yield estimates. Every lane must freeze a protocol, predictions, exact inputs, seed manifest and logical child streams before outcomes, and push its own resume checkpoint before any experiment. Pair compatible arms on identical public inputs. Retain all failures, timeouts, censored cells, and replay evidence. Use existing Rust arithmetic first and add Rust unit controls for missing capabilities. Charge setup, misses, witness recovery, independent rank, linear algebra, target descent, memory, and verification. Each lane writes a source-linked report, editable SVG and combined PDF under `research/prime_field_relation_execution_20261210/lanes/<lane>/` and notes under `research_notes/prime_field_relation_execution_20261210/`.

## State
Task branch `research/prime-field-relation-search-20261210` and draft PR #2592 are committed and pushed. Lane worktrees were created from commit `0ec8a6ce0`; each lane commits locally without pushing or opening another PR, and the parent cherry-picks reviewed commits into the integrated branch. Lane 7 is integrated at parent commit `d2fc773f5`: its bounded archival source-native gate stayed closed, so no transport panel ran; its six-page report, protocol, visual, hashes and prose checks passed. The baseline inventory is integrated at `24ec4a9a7`, with mechanical prose-tag cleanup completed at `10e75afef`; its four-page PDF, SVG and prose checks now pass. Lane 3 is integrated through `19ee634bd`: exact explicit and translated `Report_T` controls plus a scoped APB(w) lower bound. Independent Rust tests/clippy, bitwise evidence replay, Lean build and `#print axioms` passed; no fresh lean4checker pass is asserted. The other lanes remain in flight. Previous unrelated checkpoint preserved at `/tmp/opencode/RESUME-prime-mitm-before-relation-search.md`.

## Next steps
1. Launch all nine lanes with disjoint artifact scopes.
2. For each lane, verify that its protocol, seed manifest, checkpoint, report, SVG and PDF exist before reviewing outcomes with `git show <lane-commit>`.
3. Integrate each reviewed lane using `git cherry-pick <lane-commit>` and resolve only lane-specific conflicts.
4. Run final prose/link/SVG/PDF checks and independent replay of any claimed positive control.
5. Update `docs/ACTIVE.md` with PR #2592, mark the integrated PR ready, enable auto-merge, and track it to merge.

## Runs in flight
Nine lane sessions are being launched. Each records its own command, host, worktree, protocol, checkpoint, raw output and collection instructions in its lane `RESUME.md` before starting a measured run. No parent experiment or cloud job is currently running.

## Stop and success conditions
Stop a lane at its frozen kill criterion, at a proved scoped obstruction, or when its authorized resource limit is exhausted; record negative and inconclusive outcomes rather than converting them to impossibility claims. A component success requires exact witnesses and lower fully charged cost against the named same-instance baseline. An ECDLP improvement requires complete cold single-target recovery, independent rank and replay, growing sizes, and matched optimized rho. The integrated task is complete when all nine lanes have evidence-backed dispositions, source-linked visual reports, and a checked integrated report and PDF in PR #2592.
