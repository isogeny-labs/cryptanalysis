# Resume: cryptanalysis @ research/prime-log-image-u3-ex-20261213

## Goal
Lead C of the prime-field IC workstream (draft PR #2796, Conductor T-701): measure exact Gowers U^2/U^3, additive energy E^+ and
multiplicative energy E^x of discrete-log images log_G(V) of constructible factor bases V on toy ordinary prime-order curves
(p in 1279..8191), against size-matched random negation-closed nulls, with planted-quadratic-Bohr and CM (j=0, j=1728) orbit
positive controls. Closes IDEA-20261109-6a9a3d (a statistics lead; not an attack). Everything is `[pcc:unverified]`.

## Lead / hypothesis
IDEA-20261109-6a9a3d (U^3 inverse theorem: quadratic-phase correlation invisible to U^2/kappa) plus the new E^x detector
(CM orbit bases are multiplicative cosets in F_N^*). H0: all ordinary families flat (|z|<3). Falsifier: a (family, stat) with |z|>=3
same sign on >= 3 independent curves => open lead. Prototype: /home/adamburan/work/prime-field-ic-resumption-20261213/track3_gowers_u3.

## Spec
research/prime_log_image_u3_ex_20261213/PROTOCOL.md + SEEDS.json (frozen, commit "frozen PROTOCOL.md and SEEDS.json"; root b50e44...).
Crate: research/prime_log_image_u3_ex_20261213/native/log-image-u3-ex (zero-dependency Rust; tests + clippy -D warnings pass).
Brief: /home/adamburan/work/prime-field-ic-resumption-20261213/briefs/{COMMON_RULES,LEAD_C_U3}.md.

## State
Done: protocol/seeds frozen and pushed; crate written, 12 unit tests pass (brute-force U^3 at N=31, dilation invariance, planted fires,
CM j=0 and j=1728 controls, split graph); clippy clean. Not yet done: the frozen panel run, Lean file, REPORT.md, benchrec decision,
ACTIVE.md tick (conductor blocks path:docs/ACTIVE.md via T-510; re-check). No frozen outcome exists yet.

## Next steps
1. cd research/prime_log_image_u3_ex_20261213/native/log-image-u3-ex && cargo build --release
2. taskset -c 18 ./target/release/log-image-u3-ex run --research-dir ../.. --out ../..   (writes results-summary.json, cells.csv, nulls.csv, timings.csv, z-heatmap.svg)
3. taskset -c 18 ./target/release/log-image-u3-ex replay --research-dir ../.. --out ../..  (must say IDENTICAL x3)
4. lean/LogImageEnergy.lean (lake build, #print axioms), REPORT.md with embedded z-heatmap.svg, session log, PR body (lint-prose), gh pr ready 2796, gh pr merge 2796 --auto --merge, track.

## Runs in flight
none (a short smoke run to /tmp precedes the frozen run; the frozen run command is step 2 above, host this machine, CPU 18, 1 thread)

## Stop and success conditions
Stop when the panel, replay, Lean file and REPORT.md exist and the PR is merged or tracked 3 quiet check-ins. Decision per PROTOCOL.md:
negative-for-this-protocol / open lead / obstructed / inconclusive. Budget: panel is about minutes to ~1h at 1 thread.

## Open questions
Whether p=8191 x 3 curves finishes in budget (then report the number scored). Whether benchrec records are required for a statistics
run (the hook only gates benchmark launchers).
