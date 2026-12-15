# Research vault key unavailable on this host

- **Status:** `open`
- **Kind:** access/tool limit (assistance restriction); not a mathematical or
  implementation obstruction
- **Affected work:** LEAD-ICE-semaev-yield-model-coset-typing Stage-2
  conservation verdict (PR cryptanalysis #2763); LEAD-ICP-elliptic-code-list-decoding
  atlas disposition (PR cryptanalysis #2757, merged); the vault amendment for the
  image instrument (DEC-20261003-67bf9d refine)
- **Next action owner:** owner (key provision); session (all downstream steps
  listed below, ready to run the moment the key is available)
- **Last updated:** 2026-12-14

## Problem

We cannot establish the official C1/C2 conservation verdict for the coset-typed
Semaev factor base, and cannot update the lead atlas, because the
`crypto-autoresearcher` research vault's AES-256-SIV (VLT1) encrypted objects
are unreadable on this host: no `KEY` environment variable, no
`~/.cavault-key`, and the AWS profile path to the key is unavailable. The
frozen runner (`experiments/EXP-SEMBIN-d830d5/implementation/run.py`), the
trial plan v2, the October Stage-2 artifacts (RUN-SEMBIN-a1bd6e) and the GF(2)
chained-Boolean closure modules are all vault objects. Without them the
reconstruction in PR #2763 can measure the image instrument and the mechanism
quantities, but cannot settle which image semantics the frozen C1 cap
comparison uses (resolved points vs raw abscissae — a factor ~2^{-m} that
decides the threshold) and cannot charge the solver/extract/LA phases needed
for C2.

The frozen spec, hypothesis packet (H-SEMBIN-558848, H-SEMBIN-c59e50),
IDEA-20260918-c05e71, IDEA-20261006-839ced, the Stage 0-1 analysis and the
predecessor spec (EXP-SEMBIN-92724f) were read via the research-kb catalog
(plaintext passages), which is why the reconstruction could be declared and
frozen before any run; the runner code and closure modules are not in the
catalog.

## Evidence and uncertainty

- **Observed:** `~/work/wt-lead-atlas-20261213` (fresh crypto-autoresearcher
  clone) contains only VLT1 ciphertext; `tools/vault/vaultctl.py unlock` has
  no key source on this host (checked `KEY` env, `~/.cavault-key`, AWS
  profile). research-kb catalog `/srv/research-kb/data/catalog.sqlite`
  (revision d47bbc48, 2026-11-20) served the spec passages; the implementation
  modules are absent from it. The user was asked for the key twice during the
  session (both question-tool calls interrupted by server restarts, no answer).
- **Derived or proved:** not established — the C1 shortfall under the frozen
  cap formula (median 0.73 at (30,7,3), 1.40 at (36,8,4) over cap₂) is
  convention-dependent, not failed on the merits; the measured near-injectivity
  (0.996–0.9999) and the m! domain gain (7.2×/31.3× vs 6/24) stand either way.
- **Suspected explanation:** the frozen runner's image counts raw x-tuples
  (domain 2^{mk}, ratio ≈ 1) rather than resolved curve points; the vault
  runner read would distinguish this from the resolved-point reading.
- **Missing capability:** the vault key (or plaintext mirrors of the runner,
  trial plan, October artifacts and closure modules).
- **What this evidence does not establish:** no official O-* label (that
  belongs to the Coordinator's vault review); no fidelity cross-check of the
  reconstruction against the frozen runner; no atlas disposition updates.

## What would unblock it

The owner provides the vault key on this host, or the blocked artifacts are
mirrored in plaintext (git or research-kb), or the affected work is run on a
host that has the key.

- [ ] `python3 tools/vault/vaultctl.py setup && unlock` succeeds in
  `~/work/wt-lead-atlas-20261213` (or an equivalent key source: `KEY` env or
  `~/.cavault-key` present on the session host), and
  `experiments/EXP-SEMBIN-d830d5/implementation/run.py`, the trial plan v2 and
  the GF(2) closure modules are readable.
- [ ] With that access: re-score C1 under the frozen runner's image semantics;
  run the full Stage-2 conservation scoring (chained-Boolean closure + solver +
  extract + LA, C2 charged end to end); land the image-instrument amendment;
  update the atlas rows for LEAD-ICE-semaev-yield-model-coset-typing and
  LEAD-ICP-elliptic-code-list-decoding.

The first condition is necessary; together they are sufficient for every item
above except the Coordinator's O-* review, which additionally requires the
vault run itself. Meeting them would settle C1's convention, charge C2 and
close the atlas follow-ups; it would not change the measurements already
landed in PR #2763.

## Next discriminating step

- **Action or proof obligation:** read `run.py` and the trial plan v2; extract
  the exact image semantics of the C1 cap comparison (what set the image is
  taken over, and the cap's element universe).
- **Inputs and controls:** the frozen spec passages already read via
  research-kb; the reconstruction's records in
  `research/sembin_coset_typing_stage2_20261213/measurements-b-*.json`.
- **Execution limits and stop condition:** read-only + re-scoring; no new
  experiments beyond what the runner's protocol frozen in the trial plan.
- **Outcomes and next actions:** runner image over resolved points → re-score
  C1 under a convention-consistent cap and report; runner image over raw
  abscissae → the measured ratios stand as-is and C1 fails as written (report
  honestly); runner unreachable after key provision → record why.
- **Recheck trigger:** key provision, plaintext mirror landing in the catalog,
  or a host switch.

A planned step is not a completed experiment. Apply the existing execution,
review, budget, and archival rules before acting on it.

## Resolution and history

- 2026-12-14: record created. PR cryptanalysis #2763 carries the reconstructed
  Stage-2 measurements (both rescoped cells exhaustively measured, all
  controls passing, label O-IMPEDIMENT (partial)) with the convention caveat;
  PR #2757 (merged) carries the elliptic-code verdict. The key request was
  made twice in-session without answer (server restarts interrupted the
  question tool); this record keeps the requirement open and visible.
