# Resume: cryptanalysis @ claude/hec-explicit-add-20261208

## Goal
Lever 3 of 8 of the parallel genus-3 index-calculus programme (owner "All in parallel",
2026-12-08): explicit genus-3 addition and doubling formulas for imaginary hyperelliptic
curves y^2 = f(x), deg f = 7, h = 0, behind `--explicit-add` (default off), with Cantor as
the fallback for non-generic cases and a fallback counter. Study `hec-explicitadd-20261208`.
Owner criterion: every verified, measured improvement over the index-calculus baseline counts;
report the gap to the matched rho as distance remaining; relabelling/accounting are not
improvements. Parent session session_01QejjAy9AkPZSfCDyU8LyWR.

## Lead / hypothesis
The genus-3 Jacobian group law runs generic Cantor composition+reduction per add/double, which
carries many field inversions (measured: add 234M+11I, double 292M+14I at p=1,000,003, generic
weight-3). Explicit PWGP/KGMCT/Fan-Gong formulas specialise this to a branch-free F_p sequence
with far fewer inversions (measured: add 199M+3I, double 242M+3I). Group-op count and the
reduced divisors are unchanged, so places/stream/relations/matrix/logarithm are bit-identical;
only field ops and time change (identity gate E0). The relation path is ~74% of end-to-end at
nb 52, almost all group-law, so S_8/S_32 and end-to-end seconds should drop (per-op S_8~0.67,
S_32~0.46); `total` carries only mults so its drop is modest (~0.83-0.85 of the group-op mults).
Not an exponent change — a constant factor on the group law.

## Spec
suite/docs/highgenus/evidence/hec-explicitadd-20261208/PREREG.md (frozen 2026-12-09, before any
run), runner explicitadd_ab.sh. Master seed 0x50102f6b9eefe1ed; measured seeds 1643126333,
1602744998, 1116207130 (replacements 4185237885, 1927200262, 3414707118); pilot seeds 91964091,
820884747, 2062821381. Sizes nb 40,44,48,52 (walk at 40,44). Arms <family>_ea0/_ea1 on top of
--restart-comb 8 --fast-places; ea1 adds --explicit-add. rho models rhop, rhopa.

## State
DONE — full measured pipeline complete, committed locally on branch
claude/hec-explicit-add-20261208 (commits: b42e46ee ACTIVE line, a1be727 code/PREREG/runner,
4e50ed7d RESUME, a40a7ca summarizer+open record, 6463490f measured grid + evidence + closed record):
- Implementation explicit_add.rs (explicit_add/explicit_double -> Option<Divisor>, None=fallback),
  routed from cantor.rs add_divisors with fallback counter; flag plumbed pipeline.rs/ic.rs/CLI;
  default off. Differential unit tests pass (>=10^5 pairs identical to Cantor + all special cases;
  op-count calibration 234/11->199/3 add, 292/14->242/3 double). clippy clean in touched files.
- Measured grid (3 seeds, serial) + A/A replay ran under tools/benchrec.py run; 112 raw JSONs,
  zero errors, in /tmp/claude-0/s/724041149521/scratchpad/measured and archived as
  suite/docs/highgenus/evidence/hec-explicitadd-20261208/raw.tar.xz (24.8 KiB).
- Summarizer explicitadd_summary.py regenerated measured_summary.{md,json}; README.md with full
  disclosures; one-page PDF hec-explicitadd-20261208.pdf; benchmarks/20261209-hec-explicitadd/
  entry; bench record 20261209T0039Z-hec-explicitadd.json CLOSED status=measured with 6 metrics;
  progress report regenerated. pcc lint-prose README+PREREG: 0 findings. benchrec check: my record
  has no FAIL (706 pre-existing problems are not mine).

RESULT (verified, measured): deterministic 4.5-8% reduction in counted field muls per IC run on the
f14 family (total ratio 0.918 nb40 -> 0.955 nb52; A/A reproduces total to 1.000000), 1.6-5.9% on f2,
~none on the rho walk. Substantive E0 holds on every arm (f14/f2 zero-diff; walk differs only in
planner coeff plan.predicted.c_j = per-add mul count). Frozen P1 reported False solely from that one
derived coefficient (Gate-2 strip omitted it); gate NOT amended post-outcome. S32 0.70-0.81 / S8
0.83-0.90 reported separately, labelled partly inv(1) accounting. End-to-end wall medians <=1 but
within the A/A noise band (median 7.0%, p90 11.2%, max 17.1%); no clean wall speedup claimed.
Fallback rate 0.0004. P3-P7 hold; P2 miss (IC-inv 0.662 vs [0.20,0.45], diluted by fixed
non-addition inversions). Independent fact-check subagent launched 2026-12-09.

PUSHED & PR OPEN (2026-12-15): owner approved the push in-session via AskUserQuestion (honest framing:
pre-push benchrec hook fails on 706 pre-existing problems in 109 unrelated records, none mine; my
record closed/complete; BENCHREC_SKIP skips rather than satisfies the gate). Sequence done exactly as
the orchestrator specified: pushed ACTIVE-line commit b42e46ee1 -> opened DRAFT PR #2935 -> pushed the
remaining commits -> ticked docs/ACTIVE.md -> marked PR #2935 READY. Each BENCHREC_SKIP reason stated
the real situation; no --no-verify, no hook/settings edits. Subscribed to #2935 activity; tracking to
merge. Branch head at ready: 2297a36d5. PR body carries ## Run report (configured claude-fable-5-2 /
served claude-opus-4-8; thinking unresolved; run-hash fallback sha256(model|thinking|session|branch)[:16]
= opus d0ca8534bebfb8aa / fable c7738b70619d6693; session + head commit).

## Next steps
1. Track PR #2935 to merge: fix any CI failure my change causes, merge once green. Per orchestrator,
   store/artifacts/pcc-gate/research-gate pass despite the invalid S3 token; `records` may cancel
   (non-required). The local pre-push hook is the only hard wall and is already handled.
2. On merge, report to parent session_01QejjAy9AkPZSfCDyU8LyWR.

## Runs in flight
None. Measured grid + A/A replay DONE; independent fact-check DONE (2 presentation corrections applied).

## Stop and success conditions
Success achieved and recorded: E0 substantive identity holds; H1 counted-op improvement holds and is
robust (deterministic) at every registered size; gap to rho reported as distance remaining. Wall
improvement within noise (honestly reported, not claimed). Nothing further to run; only the
parent-gated push/PR remains.

## Open questions / blockers
- Parent HOLD on push/PR is the only thing between "done locally" and "PR ready". No technical gate
  blocks a plain push from here (see State).
- research-kb MCP unreachable (no novelty claim; PWGP/KGMCT/Fan-Gong cited as prior art).
- The explicit path uses 3 inversions per op (composition inverse + 2 reduction normalisations), not
  the literature's 1 (needs fraction-free bookkeeping); disclosed in PREREG/README.
- S3 upload has no creds here; raw.tar.xz is in Git (24.8 KiB) so CI uploads it by SHA-256.
- Serving model claude-opus-4-8 though session configured claude-fable-5-2 (both in the run report).
