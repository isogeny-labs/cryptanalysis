# Report: mod-prime screen for the rational dependency tail

Study id: `CHEON-TAIL-SCREEN-20261214`. Producer-side standing
`[pcc:unverified]` throughout; no PCC id is minted. Date 2026-12-14.
Thread: `prime_field_relation_next_20261211` (lane 9a successor),
cryptanalysis repo, conductor T-855 (the attach path returned internal 500
on all attempts, as it did for T-173 earlier; the task exists on the
conductor and no valid lease is claimed), branch
`research/cheon-tail-screen-20261214`.

## 1. Question and decision

**Question.** Can a mod-prime screen — a lossless necessary-condition
filter over the exact relation box — reject cells that cannot produce a
`|a|,|b|<=8` dependency, at lower expensive-class charged cost, with
every certified relation row preserved, on the selector panel's cells?

**Decision** `[pcc:unverified]`. Yes. The screen is lossless by the
reduction homomorphism and empirically exact on the frozen panels: every
certified relation row and every coordinate-only recovery set is
preserved against the frozen selector panel on all six held-out primes
(P4), the dev double-run produces identical ordered relation rows
(P1), and the rational tail falls on every cell where the screen rejects
anything: p=43 dev 96,768 -> 43,176 ops (-55.4%), p=101 118,800 ->
52,272 (-56.0%), p=103 39,968 -> 22,412 (-43.9%), p=107 23,264 ->
11,252 (-51.6%). One frozen prediction misses: P3 (rejection rate >= 50%
on p=101/103/107) holds at p=101 (59.5%) and p=107 (52.0%) but fails at
p=103 (44.2%) — retained as a negative, not re-bet.

## 2. Corpus and protocol

Frozen protocol `PROTOCOL.md` with `PREDICTIONS.json`, `input.json`,
`seed_manifest.json` and `FREEZE.json` (freeze commit `2539f5201`, before
outcomes). Source curve unchanged: `E0: y^2 = x(x^2 - x + 16)`. Corpus is
the selector panel's: development primes 31, 43 (paired double-run);
held-out primes 59, 83, 101, 103, 107, 109, compared row-for-row against
the frozen selector results (byte-pinned in-tree at SHA-256
`f59ef8d4a0fc91635330c98c9272ddbcce3a76f7b291136cf6622d5cccf860a8`). All
parameters carry over unchanged. Screen primes: `{1009, 1013}`, frozen
before outcomes. The original H-XEDN-4a5b50 32-pair corpus is VLT1
ciphertext remotely and is not claimed to be replayed.

## 3. The screen and its losslessness

A candidate cell yields the lift curve `E: Y^2=X(X^2+AX+B)` and two
integer global points `P=(sigma*t^2, t*w)`, `Q=(tau*u^2, u*z)`.
Reduction modulo a good prime `ell` (odd, `ell` not dividing
`disc(E)=B(A^2-4B)`) is a group homomorphism on integer points, so a
rational relation over the protocol's box forces the same relation in
`E(F_ell)`. The screen searches the exact box in `E(F_ell)` by
meet-in-the-middle: cache `[a]P_bar` (`a=1..8`) and `[b]Q_bar`
(`b=-8..8\{0}`) by iterated addition, then for every `(a,b)` passing the
gcd filter check `S = [a]P_bar + b*Q_bar` against `O` (the `T=O` case)
and against each reduced rational 2-torsion point (2-torsion satisfies
`-T=T`, so the `T != O` case is the equality `S == T_bar`). A cell is
rejected only when every good screen prime finds no witness; a prime
dividing the discriminant makes the screen unable to decide, so the cell
passes conservatively (no skip occurred on this panel: `prime_skips=0`
everywhere).

**Cost model.** The screen's small-field work is a separate counter class
(`screen_mod_add_calls`, `screen_witness_checks`) and is never folded into
rational totals; the compared quantity is the rational tail
(`rational_add_calls + rational_scalar_mul_calls +
rational_on_curve_checks + xedni_replay_calls`). No cross-class total is
claimed; no timing.

## 4. Results

### 4.1 Phase E — development double-run

| p | vacuous | relations identical (ordered) | summary identical | targets identical | unscreened tail | screened tail | rejections |
|---|---------|-------------------------------|-------------------|-------------------|-----------------|---------------|------------|
| 31 | yes | yes (0 relations) | yes | yes (0/1) | 0 | 0 | 0 |
| 43 | no | yes (16 relations) | yes | yes (4/4) | 96,768 | 43,176 | 116/208 (55.8%) |

Screen cost at p=43: 31,803 modular additions and 26,763 witness checks
(separate counter class). `[pcc:unverified]`

### 4.2 Phase S — held-out cells (screened run vs frozen selector reference)

| p | relations | non-alias rank | rejections | rejection rate | screened tail | frozen tail | tail change | targets (screened = frozen) |
|---|-----------|----------------|------------|----------------|---------------|-------------|-------------|------------------------------|
| 59 | 2 | 0 | 0/2 | 0% | 960 | 960 | equal (no rejections) | 2/2 = 2/2 |
| 83 | 0 | 0 | 0 | vacuous | 0 | 0 | equal | 0/2 = 0/2 |
| 101 | 1 | 0 | 144/242 | 59.5% | 52,272 | 118,800 | -56.0% | 5/10 = 5/10 |
| 103 | 4 | 0 | 38/86 | 44.2% | 22,412 | 39,968 | -43.9% | 4/6 = 4/6 |
| 107 | 4 | 0 | 26/50 | 52.0% | 11,252 | 23,264 | -51.6% | 4/6 = 4/6 |
| 109 | 0 | 0 | 0 | vacuous | 0 | 0 | equal | 0/1 = 0/1 |

Every relation row and every recovery set is identical to the frozen
selector panel (validation script, committed); non-alias rank beyond
degree three is zero on every cell; every cell's `valid` flag is true and
every returned coordinate-only candidate is coordinate-checked and
correct. `[pcc:unverified]`

The two p=59 relation cells both passed the screen (they carry the frozen
dependencies), which is the losslessness direction at its finest: a cell
with a certified dependency is never rejected.

### 4.3 Prediction verdicts

- **P1 (dev equivalence):** holds — ordered relation identity, summary
  identity, tail-or-better and target-set identity on both development
  cells.
- **P2 (tail reduction):** holds — strictly reduced on every non-vacuous
  cell with rejections (p=43, 101, 103, 107); equal tail on zero-rejection
  cells (p=59, 83, 109) per the frozen definition.
- **P3 (rejection rate >= 50%):** **fails at p=103** (44.2%); holds at
  p=101 (59.5%) and p=107 (52.0%). Retained as a negative: the rejection
  rate is cell-dependent, and a single screen prime pair does not deliver
  a uniform >=50% cut.
- **P4 (output invariance):** holds — identical rows and recovery sets
  against the frozen selector panel, zero non-alias rank, promotion still
  fails.
- **P5 (fixtures):** holds — all 29 fixture rows (27 unique certified
  relations of the two frozen panels) satisfy the mod-`ell` relation for
  their certified `(a,b,T)` at both screen primes, and the box search
  finds a witness for each (unit control).

## 5. Interpretation (labelled separately from measurements)

The screen converts the dominant per-cell cost (rational certification +
dependency search with replays, ~400 BigRational operations per accepted
cell) into a cheap small-field necessary-condition check (~150 u64
modular additions per cell at the frozen primes), rejecting 44-60% of
accepted cells on the dense panels. The tail reduction tracks the
rejection rate closely, as the model predicts. The screen does not change
what the family produces: the relation output is the frozen selector
output, row for row, and the promotion conjunction still fails — the
family still has no non-alias source row at these sizes.

The p=103 miss is informative: its lift curves pass the screen at a higher
rate (44.2%) than the ~23%-per-prime coincidence estimate, so the
independence heuristic underestimates the pass rate at that cell. A
third screen prime, or a per-cell adaptive choice of primes, is the named
successor if a uniform cut is wanted; the current two-prime set is frozen
and was not changed post-outcome.

## 6. Limits and retained negatives

- Toy fields only (p <= 109) and small subgroups (r <= 11); no asymptotic
  rate, no wall-time result, no timing tier, no deployed-target claim.
- P3 misses at p=103 — retained, not re-bet (the frozen set `{1009,
  1013}` was not changed after outcomes).
- Non-alias rank zero is a bounded negative on this panel, not an
  impossibility theorem.
- The p=83 and p=109 cells are vacuous/degenerate controls; their equal
  cost is retained.
- Mixed-sign box-fallback arms are unscreened by design (they never
  produced a dependency on any frozen panel; their tail is charged as the
  box in both arms of every comparison).
- The screen's small-field work is a separate counter class; no combined
  cross-class total is claimed.
- The rustup shim was removed from `~/.cargo/bin` during the session
  (observed, cause unknown); the stable toolchain under `~/.rustup`
  (rustc 1.100.1, 2026-11-25 — the same toolchain used all session) was
  invoked directly. Disclosed in `environment.json`.
- Budgets: release build 12m24s (frozen budget 45m), panel run 48.4s and
  replay 51.9s (frozen budget 90m) — no deviation.

## 7. Sources checked

- research-kb (`search_knowledge`, 2026-12-14): queries "reduction mod
  prime elliptic curve relation sieve dependence detection" and "meet in
  the middle point decomposition small field screen dependency box"; best
  hits `crypto-autoresearcher:knowledge/literature/KN-LIT-4866.md`
  (KATAN meet-in-the-middle; symmetric-cipher context),
  `H-ENDO-001`, `H-ECDLP-60de36` — no direct predecessor for this screen;
  no supersession.
- Lead atlas (`crypto-autoresearcher` knowledge/leads/ecdlp): VLT1
  ciphertext in this checkout; matcher not runnable (disclosed).
- Frozen predecessor evidence (read-only): `cheon_lifting/results.json`,
  `cheon_silent_selector_20261214/results.json` (SHA-256
  `f59ef8d4...860a8`), both PROTOCOLs, both REPORTs.

## 8. Reproduction

```sh
# unit controls (22 tests: fixtures, double-run, mutations, conventions):
cd suite && cargo test --release --lib cheon

# panel (run twice; byte-identical):
CARGO_TARGET_DIR=suite/target cargo build --release \
  --manifest-path research/prime_field_relation_next_20261211/cheon_tail_screen_20261214/Cargo.toml
suite/target/release/cheon-tail-screen-replay \
  --input research/prime_field_relation_next_20261211/cheon_tail_screen_20261214/input.json \
  --output results.json

# validation against the frozen selector reference:
python3 research/prime_field_relation_next_20261211/cheon_tail_screen_20261214/validate_evidence.py
```

Raw outputs: `results.json`, `results-replay.json` (SHA-256
`186a3c9710acbfc2673e81896ec00df24023c6763872c9ff8c04959fc93e75ed`,
byte-identical), `summary.json`, `validation.json`, `environment.json`.