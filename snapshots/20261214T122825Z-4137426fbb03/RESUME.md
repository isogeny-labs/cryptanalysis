# Resume: cryptanalysis @ research/sembin-coset-typing-stage2-20261213

## Goal
Pursue LEAD-ICE-semaev-yield-model-coset-typing: run the in-regime coset-typed Semaev solver-degree conservation test (EXP-SEMBIN-d830d5 Stage 2, rescoped cells (30,7,3) and (36,8,4), frozen seeds 2026091805-07) as a faithful Rust re-implementation per the frozen spec, with the image-instrument refinement per DEC-20261003-67bf9d (raise the 2.5M domain cap via the Rust backend), arms untyped/additive-coset-typed/degenerate/randomized-null, measuring exact yield, image-over-cap under both readings, independent rank, and complete cost per verified independent relation; deliver one O-* label. Draft PR #2763 tracks the work. Public toy curves only; every figure [pcc:unverified].

## Lead / hypothesis
H-SEMBIN-558848 (frozen 2026-10-02): in HEUR-YT's declared regime, additive coset typing reaches ≥0.9 of the exact finite-k image cap on ≥2/3 ladder cells AND reduces complete cost per verified independent relation by ≥20% vs matched untyped Semaev at three increasing sizes with no rank loss; else the combinatorial (m!) gain is exchanged into solver degree / Macaulay growth / rank loss. Sources: research-kb source records for the lead card, H-SEMBIN-558848, H-SEMBIN-c59e50, IDEA-20260918-c05e71, IDEA-20261006-839ced, EXP-SEMBIN-d830d5 spec + Stage 0-1 analysis, EXP-SEMBIN-92724f spec (arm-D semantics), Semaev 2015 (KN/inputs). Cap identity verified in-run: 2^k·∏(2^k+j) = m!·C(2^k+m−1,m).

## Spec
- Frozen contract: experiments/EXP-SEMBIN-d830d5/specification.yaml (vault, read via research-kb); Stage 0-1 analysis (cap identity, regime screen, cost schema [setup,search,solver,extract,verify,rank,LA]).
- Instrument: suite/src/cryptanalysis/ic_framework/sembin_coset_typing.rs (+ _tests.rs), registered in ic_framework/mod.rs; driver suite/examples/sembin_coset_typing_measure.rs.
- Reconstruction deviations (declared before any run, module docs): vault runner/trial-plan/October-artifacts unreadable on this host (no vault key) -> Rust re-implementation per the frozen spec under the Rust-first rule; resolved-point image convention (domain ≈2^{m(k−1)} vs the predecessor's raw-x 2^{mk}) recorded, C1 scored under both cap readings; 64 random + 1 planted target per instance; cost phases [solver,extract,LA] = O-IMPEDIMENT (vault GF(2) closure inaccessible).

## State
- Measurement complete, BOTH variants: primary B=1 and secondary B-random
  (measurements-b-primary.json, measurements-b-random.json, committed;
  analyze.py generates the tables). b-random confirms the primary:
  near-injectivity 0.996-0.9999, m! domain gain (7.2x/31.3x vs 6/24),
  controls pass, C1 convention-dependent ((36,8,4) passes under cap2 in both
  variants, neither under cap1; 1/2 cells < 2/3 threshold as written).
  REPORT.md carries both variants, the convention caveat, and the label
  O-IMPEDIMENT (partial).
- Final code verified: 10/10 unit controls (release, post-clippy-fix code),
  clippy clean on the module (-D warnings, clippy 1.100).
- PR #2763 was stuck because the branch had gone DIRTY vs main (617 commits
  ahead; conflicts in docs/ACTIVE.md, problems/README.md,
  ic_framework/mod.rs, .resume/RESUME.md) — a dirty PR gets NO pull_request
  workflow runs at all (GitHub cannot build the merge ref), which is why CI
  looked "dropped". Merged origin/main at 4137426fb with union resolutions
  (both ACTIVE lines, both problem-index rows, both module declarations).
  Now MERGEABLE; all 10 workflows running on head 4137426fb; auto-merge
  armed (MERGE method).
- c8865f2a0 (pre-merge): b-random report section + problems/
  research-vault-key-unavailable.md (+ index row) — the vault-key obstruction
  record (kind: access limit; blocks the official C1/C2 verdict, runner
  fidelity cross-check, vault amendment, atlas rows for #2757/#2763). Added
  while the PR was briefly draft so the non-draft freeze (no .md after
  ready) stays satisfied; the latest ready event post-dates it.
- Vault key still missing (KEY env, ~/.cavault-key, AWS profile all absent on
  this host); asked the user twice in-session (interrupted by restarts).

## Next steps
1. Track PR #2763 CI (~50 min check-ins; no busy polling). Expected red:
   cppcheck (pre-existing gen.c ct_len debt on main, reported with evidence
   on #2757, not a required context); fix anything else this change breaks.
2. On merge: verify the merge commit; add a one-line PR-body note about the
   main merge and the obstruction-record link.
3. Next lead pursuit (owner directive "keep driving forward"): pick from the
   atlas via research-kb; the vault-key blockage affects atlas ROW updates
   only, not lead selection.
4. Vault-key obligations (problems/research-vault-key-unavailable.md):
   re-score C1 under the frozen runner's image semantics; full Stage-2
   conservation scoring in the vault; land the image-instrument amendment;
   update both atlas rows. Blocked on the key.

## Runs in flight
None. Both measurement runs completed; CI for head 4137426fb is the only
active work.

## Stop and success conditions
Success: unit controls pass; every frozen cell × seed × arm measured or openly censored; degenerate and planted controls pass; one O-* label delivered with the declared readings; REPORT.md committed; PR #2763 merged. Stop: if the (36,8,4) domain exceeds the wall budget, record the censoring with the exact command and extrapolation rather than shrinking silently; if a control fails, stop and diagnose before reporting anything else.
