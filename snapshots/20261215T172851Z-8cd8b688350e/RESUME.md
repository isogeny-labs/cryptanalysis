# Resume: cryptanalysis @ claude/hec-fq2-mul-20261215

## Goal
Faster F_(p^2) arithmetic for the genus-3 hyperelliptic index-calculus relation
stage: a specialised k=2 product behind the default-off flag `--fast-fq-mul`.
Study `hec-fq2mul-20261215`, successor to the merged fast-places study
`hec-fq2-20261208` (PR #2544). Tracking draft PR #2941. Owner success criterion:
every verified, measured improvement over the current index-calculus baseline is
a success; the gap to matched rho is distance remaining, not a gate;
relabelling/accounting are not improvements; a null result is reported faithfully.

## Lead / hypothesis
`Fp::mul` over an odd extension field dispatches to `OddExt::mul`, which
zero-initialises scratch sized for MAX_K = 128 on EVERY product (taps() builds
[(usize,u64);128] and re-derives the fixed modulus taps; the lazy path a
[0u64;256]; OddExt::mul three [0u64;128] arrays) to carry k=2 coefficients.
Specialising k=2 -- (a0 b0 + r0 a1 b1) + (a0 b1 + a1 b0 + r1 a1 b1) t, accumulated
raw and reduced once per coefficient, exactly what the generic lazy path already
computes -- removes that. HYPOTHESIS CORRECTION recorded in the PREREG: the
ACTIVE line's "Karatsuba and/or lazy reduction" was falsified -- lazy reduction
is already implemented, Karatsuba buys ~3% -- so the lever is the specialisation.
The fast path returns the SAME field element, so NO counted quantity changes and
the only metric that can move is time.

## Spec
`suite/docs/highgenus/evidence/hec-fq2mul-20261215/PREREG.md` (frozen before any
pilot; strict identity gate E0', arms d2/walk with --fast-places on in both plus
rhop, time as the only outcome metric, A/A band, seeds). Runner `mul_ab.sh`,
summarizer `mul_summary.py`, registered micro-benchmark `suite/tests/mul_bench.rs`
(component M). Code at commit a0cab890a; PREREG/tooling at 8cd8b6883. Binary
`suite/target/release/ca-ic` sha256
2f34e1d88d9966da34fa97689ff0133e47b0f39c1a3ca2b21b93138bf36a14fe. Master seed
0x6a2b345e2e492aa8; measured seeds 1176289754, 2168167822, 3652630401
(replacements 1521519012, 802248201, 247998292); pilot seeds 1463638704,
3624255955, 785624351. Sizes P = 101, 163, 197 (walk at <= 163).

## State
Done: feasibility (scratch microbench: current product ~92 ns vs specialised
~19 ns, 0.20x; Karatsuba ~3% only; lazy reduction already present), implementation
behind the default-off flag, unit test
`fast_small_k_product_matches_the_generic_product` (passes: generic vs fast equal
for p=5,7,101,163,197,65537,2^31-1 at k=2 and for p=3, k=3,4 where the guard keeps
the generic path, 4000+ random and edge inputs plus inverse round-trips), clippy
clean in the four touched files, frozen PREREG + runner + summarizer + component M
(M measured: 128-132 ns/mul off -> 22.5-23.2 ns on, ratio 0.171-0.179, both chains
end on the same element). Scratch A/B at p=101 seed 777: every counter identical
(counted total 116280022 both), recovered logarithm equal, seconds_total
13.707 -> 5.228 (0.381x), relations.seconds 13.264 -> 4.960 (0.374x).
Not yet: bench record, pilot, measured grid, A/A pass, summary/README/PDF/archive,
independent fact-check, evidence PR.

## Next steps
1. `python3 tools/benchrec.py init --slug hec-fq2mul --problem hec-g3-fp2-mul-ab`
   and export BENCHREC.
2. Pilot (harness check, selects nothing):
   `SIZES="101 163" SEEDS=1463638704 REPLAY_SEEDS= CELL_TIMEOUT=900 python3 tools/benchrec.py run $BENCHREC -- bash suite/docs/highgenus/evidence/hec-fq2mul-20261215/mul_ab.sh <out>/pilot`
   then `python3 -I mul_summary.py measured <out>/pilot --test-seeds 1463638704`.
3. Measured: `python3 tools/benchrec.py run $BENCHREC -- bash .../mul_ab.sh <out>/measured`
   (serial, nothing else running; every seed replayed), then
   `python3 -I mul_summary.py measured <out>/measured --json summary.json --md tables.md`
   and again with `--as-frozen`. Check `single_host` is true in the summary; if the
   container moved hosts mid-stage, re-run the whole stage (PREREG execution rule).
4. Component M under the bench record; then README with disclosures, one-page PDF,
   raw archive (<64 KiB), close the record, tick the ACTIVE line, independent
   fact-check by a separate subagent, evidence PR (ready) with a Run report.

## Runs in flight
none

## Stop and success conditions
Stop after the measured stage and the evidence PR. Success: E0' holds in every
pair and the median seconds_total ratio clears the A/A band at the registered
sizes. A failure of E0' means the fast product is not the generic product and is
reported as a defect, not an improvement; an effect inside the A/A band is
reported as not separated from timing noise.

## Open questions
- Push gate: the benchrec pre-push hook fails on ~700 pre-existing records on main
  (invalid S3 token), none of them this branch's; the owner added a permission rule
  in this session allowing BENCHREC_SKIP for pushes that carry no benchmark data.
  The orchestrator (session_01QejjAy9AkPZSfCDyU8LyWR) accepted that route and is
  reporting it to the owner. S3 invalid here, so the raw archive is committed.
- research-kb reachability to be recorded in the README before any novelty claim
  (none is intended: the lever is an ordinary specialisation of a schoolbook product).
- Model: configured claude-fable-5-2; the user switched the session to
  claude-opus-5, effort_level medium; run hash rh1-f33478c69ab0e9c4 from the
  workspace trunk at 9b47aa4bf848d817aac5006381404916c2ed1f7f.
- Follow-up named in the PREREG as out of scope: the same MAX_K scratch sits in
  OddExt::inv and in the generic k >= 3 path.
