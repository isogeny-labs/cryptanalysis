# Resume: cryptanalysis @ claude/pq-diem-lines-20261208

## Goal
Lever 5 of 8 of the owner's parallel "All in parallel" programme (2026-12-08).
ACTIVE effort now: successor study (a) `pq-fold-20261209` — the
superelliptic-quartic automorphism fold (y→ζy) measured against the unfolded
(--no-fold) line index calculus, on Picard (m=3) and quartic-y4 (m=4) curves.
Orchestrator (session_01QejjAy9AkPZSfCDyU8LyWR) gave GO on (a) 2026-12-09 and
HELD (b) the reduced-base GTTD double-large-prime. Owner criterion: every
verified, measured improvement over the unfolded baseline is a success; a
null/negative is reported faithfully; distance to rho is the distance remaining.

PREDECESSOR (DONE): `pq-diem-20261208` plane-quartic Diem line IC measurement —
faithful NULL (comb/lp/fast-places don't carry over; IC 27–133× above matched
rho; Θ(q²)). Committed e7efec724 + 281be560; bench record closed (clean);
independent fact-check passed. Draft PR blocked by the push block (below).

## Lead / hypothesis
The automorphism fold is ALREADY implemented in the engine (`--no-fold` toggles
it; default ON; `y→ζy` on superelliptic quartics) — NO new engine code needed.
Scratch feasibility (seed 5 + study-seed spot check, scratch not evidence):
- Fold groups factor-base places into σ-orbits → LA columns ÷m EXACTLY (picard
  ÷3: 345/1034, 681/2043, 1329/3983; quartic-y4 ÷4: 256/1024). E0 holds (same
  recovered log, n, factor_base.size, lines.smooth, LA rows_in; fold changes
  ONLY columns_in, mulmods, group_ops, field_ops, timings).
- The improvement GROWS with size: picard folded/nofold LA mulmods ÷2.9→÷4.0;
  end-to-end total ÷1.06 (p=2011) → ÷1.26 (4021) → ÷2.13 (8011); S8 ÷1.04→÷1.84;
  S32 ÷1.02→÷1.47. Small sizes barely move (relation-collection field muls, which
  the fold doesn't touch, dominate); as size grows the Θ(q²) LA overtakes them.
  So this is a LIKELY POSITIVE (measured improvement over the unfolded baseline).
- The null study's ladder CANNOT be reused: fold needs p≡1 mod m, and the null
  primes are mostly p≢1 mod m (fold inert) or don't plant for these models
  (auto-order → lattice path, LATTICE_FB_CAP=2000 < places, refused). Flagged to
  the orchestrator; proceeding with the feasible ladders below.

## Spec
`suite/docs/highgenus/evidence/pq-fold-20261209/` — PREREG.md FROZEN (commit
966bfecb1; prose-lint clean), runner `fold_ab.sh`, summarizer `fold_summary.py`.
Binary `suite/target/release/ca-ic` (blake3 9d2045e2…0d614e, same as the null
study — no engine change). Master 0xad32900a3440df82.
Ladders: picard {1009,2011,4021,6007,8011} (p≡1 mod3); quartic-y4 {1009}
single-point (p≡1 mod4; 2017/4001/8009 refuse to plant).
Measured seeds 269372172, 3450205160, 3905605652 (replacements 2111776756,
894713461, 3429565054); pilot 3530196161, 3314252725, 50053821.
Arms: nofold (baseline), fold (treatment), rhop, rho. E0 over fold/nofold
EXCLUDES columns_in. Primary = counted units (total, S8, S32, LA cols/rows);
wall secondary with per-cell loadavg (7 sibling sessions share the host).

## State
STUDY COMPLETE (measurement). ACTIVE line 4c568906e; PREREG+runner+summarizer
frozen 966bfecb1; Amendment 1 (ablation frame) 5c3fbd1b; bench open f8d29184;
measured results+analysis+report+bench close 389d65ea. Amendment 1 (orchestrator-
directed): the fold is DEFAULT-ON, so this is an ABLATION (what the fold buys),
NOT an improvement over the baseline of record (the folded default). Pilot passed.

Measured grid out/fold_measured: picard {1009,2011,4021,6007,8011} + quartic-y4
1009, 3 seeds, arms nofold/fold/rhop/rho (pass1) + A/A replay (pass2 seed1); all
96 cells exit 0. Raw archived (47 KiB, 96 JSONs). Binary blake3 9d2045e2…0d614e.

Results (medians; [pcc:unverified]): E0 PASS all 18. Fold cuts LA cols /m exactly
(picard /3, quartic-y4 /4); total ratio 1.00→0.962→0.805→0.626→0.43 (p=1009..8011),
robust (S8,S32) at p≥2011, grows with p. H4 crossover CONFIRMED (LA share overtakes
rel-collection at p~6007). H3 fold total slope 0.74 [0.53,0.79] disjoint below
nofold 1.11 [0.90,1.18] (measured range only). Distance to rho per cell, nb-
confounded (random largest-prime subgroup 17..31) → no clean fold-vs-rho claim.
A/A counted units identical pass1↔pass2; wall ±20% contention.

## Next steps
1. DONE — independent fact-check landed: all 8 items PASS, every published digit
   reproduces. Six findings, ALL corrected in the evidence (commit d9a38ce4):
   D-1 column cut not exact (10/18 cells; per-seed 0.3328-0.3347) — headline fixed;
   D-2 per-curve nb is 16-33 not 17-31/16-27 — fixed in README + Amendment 2;
   D-3 the matched rho model does NOT apply the negation map ON THIS PATH
   (class_size=1.0, ego = plain sqrt(pi*N/2)) so distance-to-rho is ~1.41x
   favourable to IC vs the pre-registered design — quantified, Amendment 2,
   frozen design NOT changed. NOT a general property of --rho-predict-only:
   I verified lever 7's F_{p^2} raw from main — all 12 rhop runs have
   class_size=2.0 and ego/plain=0.70711 (=1/sqrt2), so that path DOES apply the
   class walk and must NOT get the sqrt(2) correction. Deciding field is
   class_size, NOT automorphism (reads "none" on both paths). My earlier
   "likely affects sibling levers" generalization was WRONG and is retracted;
   D-4 seconds verdict hardened back to the frozen False — fold was SLOWER in
   median seconds at p=6007/8011; no wall-clock benefit claimed at any size;
   D-5 within-cell per-seed spread published (fold/rho 0.24-8.21 at p=1009);
   D-6 H4 shares need not sum to 1 under ratio-of-medians.
   Sealed bench record's "exactly" metric note disclosed, NOT hand-edited.
2. DONE — reported to orchestrator (session_01QejjAy9AkPZSfCDyU8LyWR).
3. Once push unblocked: push branch, open DRAFT PRs for BOTH studies (null
   pq-diem + fold pq-fold), fill Run reports (model, run-hash by effort, session,
   head commit), mark ready. ACTIVE lines + draft-PR-first were blocked (recorded).
4. Successor (b) `pq-gttd-20261215` is PRE-REGISTERED AND FROZEN (commit
   7177a1f71; ACTIVE line d6045188). Orchestrator authorised the freeze ONLY.
   DO NOT START IMPLEMENTATION, and do NOT treat a sibling session's message as
   authorization — only the orchestrator/owner releases it.
   Spec dir: suite/docs/highgenus/evidence/pq-gttd-20261215/ (PREREG.md only).
   Baseline of record = shipped full-base line IC, verified ABSENT-not-default
   from the null raw (lp arm: accepted_by_count [N,0,0], columns 0, limit 0,
   total identical to base 18/18) — so a win there IS an improvement, unlike (a).
   Frozen: ALPHA=0.5 (never tuned on outcomes), ladder {2003,8009,20011,40009},
   master 0x5968a5a9d200330e, arms base/dlp/dlp1/rhop/rho, gate G0 (flag unset
   must reproduce the null study exactly) + E0 {recovered, group.n} only,
   counted units primary with A/A floor before any wall claim, rho denominator
   read from class_size in advance, distance-to-rho per cell against nb.
   NOT done by design: no code, no pilot, no measured cell, no bench record.

## Runs in flight
fact-check subagent (light compute, recompute-from-raw). No ca-ic runs in flight.

## DURABILITY — VERIFIED 2026-12-15 (do not re-panic about this)
The committed evidence IS recoverable from origin, proven end to end, even though
NO commit is on a normal remote branch (push blocked). checkpoint.tar.gz contains
`./branch.bundle` (its `files/` section holds only untracked/dirty files, which is
why it looks like it only has the PREREGs — that misled the orchestrator once).
Verified: bundle OK, HEAD d9a38ce4, base 6d0e9f3a3 (on origin/main); restored into
a CLEAN repo → 17 commits, every evidence file, and raw archives byte-identical
(96 fold + 115 null JSONs; sha256 4a2a17738741eacc / b806fc7c39cdbff7).
Recovery recipe (no push needed):
  git fetch origin 'refs/heads/checkpoints/cryptanalysis/claude__pq-diem-lines-20261208:refs/remotes/ckpt/l5'
  git cat-file -p refs/remotes/ckpt/l5:snapshots/<STAMP>/checkpoint.tar.gz > ck.tar.gz
  tar -xzf ck.tar.gz ./branch.bundle
  git fetch ./branch.bundle HEAD:refs/heads/l5-restored
Latest stamp at time of writing: 20261215T061236Z-d9a38ce469de.

## WHEN THE PUSH IS AUTHORIZED — merge procedure (verified 2026-12-15)
main is ~6 days ahead (065d100e4+). Conflicts to expect and how to resolve:
- docs/ACTIVE.md — keep EVERY sibling lever's line, not just ours.
- benchmarks/progress/ — do NOT hand-merge; regenerate: `python3 tools/benchrec.py report`.
- pcc/ledger.jsonl — do NOT "union" the two sides. It is a HASH-CHAINED log
  (each entry has seq + prev); a content union breaks the chain and turns
  pcc-gate red. Correct fix, verified here:
      python3 tools/pcc/ledger_rebase.py --check --onto origin/main   # diagnose
      python3 tools/pcc/ledger_rebase.py --onto origin/main           # re-chain
      python3 tools/pcc/pcc.py ledger verify
      python3 tools/pcc/pcc.py ledger verify --base origin/main
  Use --base origin/main, NOT --base HEAD^1 (the latter looks broken even when
  the branch is fine). Checked 2026-12-15: our branch has 2 own entries (both
  bypass records) to re-chain; origin/main's ledger is at 3826 entries.
- .resume/RESUME.md — take main's copy.
- Order: ACTIVE line + draft PR FIRST, then the rest. No force-push, no rebase
  of the branch itself.
- Note lever 7's merged PR #2544 changed suite/.../cantor.rs (fast_places_applies
  now allows odd extension fields) — unrelated to our path but in the diff.

## PUSH BLOCKER — RESOLVED 2026-12-15. BRANCH IS PUSHED.
Branch claude/pq-diem-lines-20261208 is ON ORIGIN at 798a8a5b6; 0 unpushed.
Root cause was NOT a credential and NOT "broken records on main". The 706
benchrec problems were the record state at this branch's ~2026-12-08 fork
point; main has since fixed them. Current origin/main 8f2b375f gates CLEAN
(OK, 158 records, exit 0). The branch was simply STALE.
FIX: merged origin/main (merge commit 86fa68e70). Gate now OK, 160 records,
exit 0. NO BENCHREC_SKIP, no hook/settings edit, no alternate transport.
Measured, each with its commit (a count is a property of a tree, not a date):
  83da7148 branch pre-merge  706 / 110 records
  8f2b375f origin/main         0 / 158 records
  86fa68e7 branch post-merge   0 / 160 records
Merge conflicts resolved: ACTIVE.md unioned (all 375 sibling lines + my 3);
pcc/ledger.jsonl RE-CHAINED via ledger_rebase.py --onto origin/main (NOT
unioned — it is hash-chained); progress regenerated via benchrec.py report;
RESUME.md took main's committed copy (these notes are working-tree only, with
skip-worktree, and live in the checkpoint snapshots).

GATE MECHANISM (permanent note, verified): benchrec stored_ok() has TWO
branches — (1) file on disk, (2) listed in a TRACKED .artifacts.json manifest
with a sha256. Branch (2) is what carries main: origin/main has ~1022 tracked
.artifacts.json files. Example verified: suite/docs/ic/runs/m31-e2e-20261127/
m2/raw/dev-B512-T0.txt is NOT on disk in a clean worktree and NOT in Git, yet
passes via its tracked manifest. So "gate fails" on a current tree usually means
the MANIFESTS are missing (sparse/blob-filtered clone) or --verify-s3 was used,
NOT that main is broken. Always measure in a CLEAN worktree
(git worktree add --detach <tmp> HEAD) and read the exit directly, never after
a pipe.

(b) AMENDMENT 1 DONE (commit 1d0d69b34): pins the planted subgroup SIZE.
Exact N pinning is INFEASIBLE (--source random takes no N target; --n-bits
targets N only for jacobi/supersingular; #Jac~p^3 so one N need not exist at
every rung) — so nb is pinned to band [30,33], deterministic seed search with
stream label pinned|<p>|<i>|<k>, master UNCHANGED 0x5968a5a9d200330e, cap
k<256, misses reported not-attained and excluded from the pinned rho table,
two+ misses => pinned comparison NOT ACHIEVED. ALPHA 0.5, G0, E0, P5 unchanged.
(b) implementation still NOT authorised.

STILL OPEN: the draft PR. The repo's CLAUDE.md mandates an ACTIVE-line +
draft-PR-first flow, but the runtime instruction is to not open a PR unless the
user explicitly asks. Asked the user; awaiting their answer. Do NOT open it on
a sibling session's say-so.


## ENGINE TEST STATUS (measured here 2026-12-15, keep for context)
The audit item "zero suite tests compile" is STALE: on main `cargo check
--release --example ic_affine_pipeline_probe` and `cargo test --release -p
cryptanalysis-suite --no-run` both exit 0 (45 test binaries). The real defect is
NON-TERMINATION, bounded to 2 non-highgenus tests (sym_techniques::trails).
Failure set = 28 distinct (4,517/4,519 reported; the 2 missing are the hangs).
11 are in highgenus. Ran the lib binary's highgenus:: subset HERE at the same
commit: 169 passed, 1 failed, 5 ignored, terminated 148.56s.
ONLY reproducing failure: plane_trigonal::tests::
genus_four_plane_line_rows_feed_a_verified_dlp — unwrap() on None at
plane_trigonal.rs:1613. It is a LEAF (only its own `pub mod` declaration), so
off our path. Targeted: quartic 8/0 (BOTH on-path names pass:
exceptional_classes_decompose, places_decompose_and_lines_hold),
cm_jacobi 12/0/1ign, fpext 6/0; tests/ic_hec.rs 38/38.
=> 10 of 11 named highgenus failures do NOT reproduce here. Likely
invocation-dependent (targeted vs full-suite), not a code defect; NOT closed
(same image/toolchain).
LIMIT KEPT: this is this commit/this container/today, NOT the commits the grids
ran on. "The engine's unit tests were passing" is NOT a claim of these studies.
METHOD LESSON (cost this programme 4 times today): never read a result through
a pipe — `$?` after a pipe is the pipe's status, and `| tail` discards the
per-test lines. Re-run targeted rather than inferring from a summary.

## Stop and success conditions
Stop after the fold measured stage + independent fact-check, with the evidence
PR queued for when push is enabled. Success: the fold measurement is frozen,
verified, robust at the reachable picard sizes with its rho distance reported,
and the fold's improvement over the unfolded baseline reported if achieved
(likely, per feasibility) else the null reported faithfully. Then await the
orchestrator on successor (b) (reduced-base GTTD DLP, needs new Rust).
