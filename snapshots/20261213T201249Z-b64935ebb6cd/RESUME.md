# Resume: cryptanalysis @ research/elliptic-code-list-decoding-20261213

## Goal
Pursue lead **LEAD-ICP-elliptic-code-list-decoding** (atlas: `crypto-autoresearcher:knowledge/leads/ecdlp/ic-prime/LEAD-ICP-elliptic-code-list-decoding.yaml`): decide, with a costed paired test, whether Zhang–Liu elliptic-code list decoding (ePrint 2018/795, ProvSec 2019) finds the minimum-weight codewords of the factor-base evaluation code — i.e. the k-subsets of the factor base decomposing the target — more cheaply than plain enumeration of k-subsets, at p ≈ 2^16, B ≈ 2^8, k = 2..6. Draft PR #2757 tracks the work. Public toy curves only; every measured figure `[pcc:unverified]`.

## Lead / hypothesis
The lead card's desk check (report `ecdlp-leads-desk-20261104`, conclusions quoted on the card) predicts **no**: the Guruswami–Sudan agreement bound `t > sqrt(n·deg G)` exceeds `k` whenever `B > k`, so list decoding around a fixed received word cannot reach minimum-weight codewords (agreement with the zero word is exactly `k`); any received-word strategy must supply the missing agreement itself — about `k` guessed zero positions — which predicts enumeration-level cost. The authors' own 2019 talk says the method "is not efficient currently, and it is even not of square-root time". The card asks for a costed test to confirm or refute. **Prediction (frozen before runs):** arm L (exact list decoding) finds exactly the same relations as arm E (enumeration) at work per relation not below enumeration; the agreement profile shows every minimum-weight codeword at agreement exactly `k`, below both GS radius forms; verdict "enumeration in disguise", lead closes at cost-model scope with LEAD-ICP-generic-table-decomposition.

## Spec
- Preregistration (cells, seeds, arms, accounting, deviations): module docs of `suite/src/cryptanalysis/ic_framework/elliptic_code_decoding.rs` (frozen 2026-12-13, before any measurement run).
- Instrument: `suite/src/cryptanalysis/ic_framework/elliptic_code_decoding.rs` (+ `_tests.rs`), registered in `ic_framework/mod.rs`; measurement driver `suite/examples/elliptic_code_decoding_measure.rs`.
- Literature grounding: `KN-LIT-643` (vault), desk-report conclusions via the lead card, abstract + search-indexed PDF excerpts (full text behind Cloudflare — access limit recorded, fidelity check against the full text remains owed).
- Sources checked: research-kb `source:a72c3e22133bbec0e82a5f9c3cc5b59e` (lead card), `source:41f99c2724cff9892d4a711de0f38753` (KN-LIT-643); catalog `/srv/research-kb/data/catalog.sqlite`.

## State
- Construction verified by 7/7 module tests (dimension `k`, planted correspondence both directions, arm L == arm E set equality on toy cells, agreement bound `≤ k` below GS radius, mechanism check can fail, named refusals, reproducibility) `[pcc:unverified]`.
- Clippy gate run; the module is clean; pre-existing clippy errors on `origin/main` in untouched files (`characteristic_search.rs`, `ic/mod.rs`, `bsgs_fast.rs`, `ecc2k130_campaign.rs`, clippy 1.100) are reported on the PR, not fixed here.
- Measurement runs: not started at the time of this checkpoint.

## Next steps
1. Run the fast pre-registered cells: `cd suite && cargo run --release --example elliptic_code_decoding_measure` (writes `research/elliptic_code_decoding_20261213/measurements.json`).
2. Run the heavy cell S1.5 under `exp compute --` in the background; record censoring/extrapolation for S1.6 arm E (B = 256, k = 6) and the S3.6 B = 96 probe.
3. Write `research/elliptic_code_decoding_20261213/REPORT.md` (question, workload, controls, revisions+hashes, hardware, commands, raw measurements, correctness checks, costs, interpretation, limits); commit measurements JSON (< 64 KiB) with it.
4. Update the PR body with the measured table and verdict; mark ready; enable auto-merge; track to merge.
5. Follow-up owed (needs the vault key, unavailable on this host): update the atlas lead row disposition in `crypto-autoresearcher`.

## Runs in flight
None yet. (S1.5 arm E will run under `exp compute` once started; command recorded in Next steps.)

## Stop and success conditions
Success: every pre-registered fast cell measured with set equality `true` where both arms ran; heavy cells measured or openly censored with extrapolation; REPORT.md committed; PR #2757 merged. Stop: if a cell's arm L is infeasible within the wall budget, record the censoring and the exact command + extrapolation rather than shrinking the requirement silently; if the set equality fails anywhere, stop and diagnose before reporting anything else.
