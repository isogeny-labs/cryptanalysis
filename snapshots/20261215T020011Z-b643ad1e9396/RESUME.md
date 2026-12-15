# Resume: cryptanalysis @ research/prime-field-relation-cheon-lifting-20261211

## Goal

Continue lane 9a with the H-XEDN-4a5b50 Cheon/two-torsion prescribed-lift family: land the completed frozen panel via PR (#2895, cryptanalysis repo), then the documented next experiment — a same-sign/squareclass silent selector that avoids full ordinate-box enumeration on fresh coordinate-only targets and larger-prime held-out cells, retaining exact non-alias and direct-cost gates. Owner instruction 2026-12-14: work this thread; every item lands as a PR.

## Lead / hypothesis

H-XEDN-4a5b50 asks whether same-sign squareclasses permit a small exact dependency outside the conditional signed-square independence lemma. The silent-selector hypothesis: for a same-sign arm the box's two divisibility checks collapse to one congruence `det | Delta(j,k)` (Delta = C + B*m + A*s + p*s*m, m=j+k, s=j-k), so one linear solve per s in [-16,16] replaces the 289-cell box per representative pair, exactly (lossless) and cheaper. Design-time check: 18 frozen fixtures + 6,956 rep-pairs brute-force match, zero mismatches.

## Spec

Frozen selector protocol `research/prime_field_relation_next_20261211/cheon_silent_selector_20261214/` (PROTOCOL.md, PREDICTIONS.json, input.json, seed_manifest.json, FREEZE.json; freeze commit 85c97375b, before outcomes). Source curve y^2=x(x^2-x+16); dev primes 31/43 (equivalence vs box), held-out 59/83 (bridge) and 101/103/107/109 (larger, fresh). All parameters carried over from the frozen panel (t_max=64, 4 representatives, shifts [-8,8], |a|,|b|<=8, base k=min(6,r-1)). Rust capability `suite/src/cryptanalysis/cheon_selector.rs`; thin driver under the research directory. Cost = charged API operations only; no timing.

## State

Selector implemented and run. Frozen-panel regression: the refactored cheon_lift.rs reproduces results.json byte-identically at SHA-256 aced3ff...f229 (the first RelationRecorder pass miscounted non-alias rank — caught by this regression, fixed before any selector run). Selector panel results (SHA-256 f59ef8d4...860a8, two runs byte-identical): all six frozen predictions hold — P1 ordered relation identity on dev cells; P2 selector strictly below box on all six non-vacuous cells (ratios 0.4137-0.7456; p=43: 103,206 vs 175,048); P3 all dependencies same-sign, mixed-arm fallback found none (exercised at p=101); P4 non-alias rank zero everywhere; P5 identical recovery sets (p=101: 5/10, p=103/107: 4/6, p=109: 0/1), coverage incomplete; P6 held_out_promotion=false. Nine new certified dependencies at larger primes (p=101: 1, encoding the base identity 4G=2*(2G); p=103: 4; p=107: 4), all line aliases. Unit controls: 6 selector tests + 12 cheon_lift tests pass; clippy and rustfmt clean on the new files. PR #2895 (draft) carries the landing + this study.

## Next steps

1. Track PR #2895 to merge: CI (suite fmt/clippy/tests, research gate, pcc gate) green -> mark ready + `gh pr merge 2895 --auto --merge`. Pre-existing tree-wide fmt/clippy noise (files identical to origin/main) is reported, not fixed here.
2. If the owner wants the thread continued after landing: the selector's dense-yield behavior (p=101 ratio 0.73) suggests charging the rational tail too — e.g. early-reject candidates whose (j,k) cannot yield |a|,|b|<=8 dependencies — or moving to larger subgroups (r > 11) where the box's rejection density differs.
3. Retain limits: original 32-pair corpus not replayed; vacuous cells p=31/p=109 retained; verification cells charged separately; mixed arms out of selector scope by design.

## Runs in flight

None. Panel runs complete (run1 1m35.6s, run2 byte-identical; build 8m56s — both within the frozen budgets of 90m/45m). All raw outputs committed under research/prime_field_relation_next_20261211/cheon_silent_selector_20261214/.

## Stop and success conditions

Success = PR #2895 merged with the landing panel, the selector study and the byte-identical frozen regression all in-tree; every result [pcc:unverified]. Stop after merge + session log + ACTIVE.md tick. Any new protocol/corpus/prediction change requires a dated pre-outcome amendment; never substitute the original corpus claim or another 5077.a1 panel.