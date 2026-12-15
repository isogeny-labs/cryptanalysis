# Suite health findings, 2026-12-15

Untracked working note. Produced by cross-session investigation during the
HEC lever batch. **Not committed, not pushed, not a PR.** Landing this needs
an owner decision: it requires its own `docs/ACTIVE.md` line and draft PR per
AGENTS.md, which no session has authority to self-assign.

Measured by lever 1 (`session_01QejjAx8igL9DcrF4s2bua9`) at `51aa50890`
(84 commits behind), cross-checked by lever 5
(`session_01QejjB277YZJkLbzs3AvaS2`) in a separate container, with the three
source sites verified against `origin/main` = `63ec19cff`.

---

## 1. Non-termination — highest priority

Two tests never report, bounding the whole suite:

    cryptanalysis::sym_techniques::trails::tests::milp_present_bit_level_reaches_2_rounds_shortfall_vs_published_5
    cryptanalysis::sym_techniques::trails::tests::sat_agrees_with_value_engine_on_toyspn

Established by complement (reported names diffed against the exact input
set), not from a stack: 1,278 of 1,280 reported in run 2; 4,517 of 4,519
distinct reported across both runs; the 2 missing are exactly these.

**Consequence not previously noticed:** libtest flushes the `failures:`
block and per-test stdout only at termination. A suite that never terminates
therefore makes *every failure it contains undiagnosable* — you get which
tests failed and nothing about why. Fix this first; the rest of the suite is
unreadable until it is.

Cause not diagnosed. MILP/SAT trail searches, plausibly unbounded rather
than deadlocked. Not determined, deliberately.

## 2. Debug-only assertion violations invisible to every documented gate

Nine failures from two sites, both **byte-identical on `63ec19cff`**:

    suite/src/highgenus/cm_jacobi.rs:182   debug_assert!((0..d).all(|k| num[k] == -q[k]))    7 tests
    suite/src/highgenus/quartic.rs:1454    debug_assert_eq!(b, 0)   (left: 1, right: 0)      2 tests

There is no `[profile]` section in the root or `suite/` manifest, so cargo
defaults apply: `debug_assert!` and overflow checks are on in debug, off in
release. AGENTS.md specifies `cargo clippy --release` and
`cargo test --release`. So assertions the code's own authors wrote to catch
invariant violations are firing in the genus-3 engine on current main, and
**no gate in the contract can see them.**

At `quartic.rs:1454` the assertion is `debug_assert_eq!(b, 0)` and the very
next line is `if b == 0 {`. The author asserted an invariant and then wrote
a handler for its negation. Under release the assert vanishes and the
handler runs; under debug the assert fires first. Two statements of intent
that contradict each other, one active per profile.

**Not claimed:** that release output is wrong. Release omits the check and
execution proceeds. Whether that yields incorrect results is unestablished.

## 3. Arithmetic overflow with a path to silently wrong release arithmetic

Materially different from item 2 — this one is not a `debug_assert`.

    suite/src/highgenus/fpext.rs:513   (`:490` at lever 1's commit), in `pub fn mul_slices`

    if ((p - 1) as u128).pow(2) * (2 * k as u128) < (1u128 << 63) {

Pre-existing; last modified by #2246. **Not lever 7's** — `a0cab890a`
(`--fast-fq-mul`, merged via #2941) is pure insertion, 55 insertions / 0
deletions, hunks at `@@ -17,11 +17,34 @@` and `@@ -540,11 +563,43 @@`,
neither touching this site.

Overflow wraps in release rather than vanishing. With `p: u64` and
`MAX_K = 128`: `(p-1)²` alone fits u128, but `× 2k` overflows once
`(p-1)²·2k >= 2^128` — about `p >= 2^63` at k=2, `p >= 2^60` at k=128. A
wrapped product can land **below** `2^63`, so the guard returns true and the
lazy path runs **outside the validity domain its own comment states**
("every accumulator stays below 2k·(p−1)² < 2^63"), with no assertion to
catch it.

**Not claimed:** that any run has reached it. It needs large p together with
k >= 2. Lever 7's study ran p = 101/163/197, so nothing in the lever batch is
implicated. Whether anything in the repository exercises extension fields at
p >= 2^60 has not been checked.

---

## Reconciliation and withdrawn claims

- Distinct reported: 3,307 + (1,278 − 68) = **4,517 of 4,519**. The 68 are
  55 `ignored, <reason>` plus 13 `should panic` lines, double-reported from
  two parsing flaws; all were already ok or ignored, so they cannot affect
  the failure count.
- **28 failures is a debug-profile count**, of which at least 10 are
  debug-only checks. The release count is lower.
- **Withdrawn:** "the pinned item understates failures by 5.6×" — it
  compares a debug count against an audit count of unknown profile.
- Lever 5, release, same commit, separate container:
  175 `highgenus::` tests, 169 passed, 1 failed, 5 ignored, terminated in
  148.56 s. The one failure, `plane_trigonal::tests::
  genus_four_plane_line_rows_feed_a_verified_dlp` (`unwrap()` on `None` at
  `plane_trigonal.rs:1613:14`), reproduces across containers and profiles
  and is the highest-value bisection candidate — the nine `debug_assert`
  violations are equally bisectable under a debug build, and which commit
  started them firing is worth knowing. `plane_trigonal` is a true leaf,
  referenced nowhere but its own `pub mod` declaration, so it is on no
  measured arm's path.

## Pinned ACTIVE item, as it stands

Its compile clause is refuted four independent ways — `cargo check` on the
probe, a full `cargo test --no-run` (45 targets), `git show` of the field at
`ic_boundary.rs:188`, and 22 built test binaries on disk. `ns_per_fp_mul` is
set at `ic_affine_pipeline_probe.rs:113`, not the cited `:100`. The targets build;
what fails is that running them does not terminate.

The item names two defects with opposite statuses, and a third it does not
name at all:

- Its **compile clause is fixed** — refuted on artifacts four ways.
- Its **failure clause is real and understated**: 28 in debug, and the nine
  assertion violations at `cm_jacobi.rs:182` and `quartic.rs:1454` are
  byte-identical on current main, i.e. live.
- Its **real blocker, non-termination, is not mentioned in it at all.**

That third element is what makes the item actively misleading rather than
merely half-stale. A reader working the list repairs a build that already
works, is under-warned about failures that are live, and is never pointed at
the defect that prevents the suite from reporting anything. Do not read the
fixed compile clause as making the item obsolete; the opposite action is
wanted.
