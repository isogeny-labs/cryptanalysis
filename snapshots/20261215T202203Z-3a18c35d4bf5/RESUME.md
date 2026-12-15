# Resume: cryptanalysis @ claude/pq-diem-lines-20261208

## Goal
Lever 5 of 8 of the owner's parallel "All in parallel" programme (2026-12-08).
The user answered "All" (2026-12-15): open the draft PR, pursue the owner's
prime-field index-calculus list in docs/ACTIVE.md, AND implement study (b).
ACTIVE effort now: study (b) `pq-gttd-20261215` — the reduced-base
double-large-prime (Diem / Gaudry–Thériault–Thomé–Diem) plane-quartic line
path, measured against the full-base baseline of record. Owner criterion:
every verified, measured improvement over the index-calculus baseline is a
success; a null/negative is reported faithfully; distance to rho is the
distance remaining, not a pass/fail gate.

DONE AND ON PR #2951 (draft): `pq-diem-20261208` (faithful NULL) and
`pq-fold-20261209` (fold ablation, LA crossover at p≈6007), both measured,
bench records closed, independently fact-checked. Branch is pushed; the
old push blocker was a stale branch, not credentials (see below).

DONE 2026-12-15, prime-field IC list (owner's pinned direction, 2026-12-13): [pcc:unverified]
- Item 2 (`src/indexcalc.c:1697`, the Hensel lift fabricating a residual):
  FIXED — the lift now returns CA_ERR_INTERNAL instead of substituting a zero
  residual, with the one legitimate "skipped row" case marked explicitly.
  Verified in the audit's own regime: tests/test_indexcalc.c:553 drives the
  Lanczos+Hensel path at p=14636773816760213 (q=16777259, e=2) and passes, so
  the branch was not reachable there. Commit 4e4f48392.
- Item 3 (`src/linalg.c` composite moduli): RESOLVED AS NOT A BUG, and the
  audit's claims corrected in ACTIVE.md. Reachability is false: indexcalc.c:2178
  passes q = f.f[i].p, a PRIME, and q^e goes through Hensel, so Pohlig–Hellman
  is why the solver only ever sees primes. Severity is false: the dense path
  already tests invertibility (linalg.c:151) exactly as linalg.h:62 contracts,
  and lanczos() verifies A x == b over every row (linalg.c:1344), so a
  zero-divisor breakdown yields CA_ERR_SINGULAR, never CA_OK with a wrong x.
  Added the `sparse-composite` regression test (200 systems; 0 solved / 200
  refused / 0 other, identical before and after) and a defensive early exit.
  Commit 322fc0b03.
- Item 1 (unblock the IC suite tests): premise already fixed upstream —
  ic_affine_pipeline_probe.rs:113 now has ns_per_fp_mul and the suite tests
  build. Triage of the remaining failures is IN FLIGHT (see Runs in flight).

## Lead / hypothesis
The reduced-base double-large-prime capability is ALREADY IN THE SHIPPED
ENGINE — no new engine code is needed, which is the same shape of finding as
the fold study one level up. `--fb-limit N` truncates the stable
(degree, pi, r) place ordering (ordered_factor_base, pipeline.rs:4303, reached
on the line path via fb_limit_eff at :4808) and `--large-primes k` is already
wired in through resolve_places (ic.rs:531), which admits out-of-base places
as large-prime columns and feeds the existing singleton/elimination machinery.
`hec inspect` even PRINTS the recipe: reduced_factor_base = {"fb_limit": 159,
"large_primes": 2, note: "Gaudry-Thome-Theriault-Diem double large primes ...
(run with --bound 1 --fb-limit N --large-primes 2)"} at P=2003.

Scratch feasibility (pilot seed 2170582160, P=2003; scratch, NOT evidence): [pcc:unverified]
- base: fb 2004/2004, limit 0, recovered 2382784, verified, total 71.1M, 2.01s.
- --fb-limit 1002 --large-primes 2 (ALPHA=0.5): fb 1002/2004, limit 1002,
  accepted_by_count [424, 888, 492], 839 LP columns, SAME recovered + group.n,
  verified. total 110.1M, 2.62s.
- --fb-limit 159 --large-primes 2 (the engine's own p^(2/3) sizing): fb
  159/2004, accepted_by_count [4, 173, 1670], 1574 LP columns, SAME recovered,
  verified. total 748.8M, 15.96s.
- MECHANISM to watch: at fb=159 the matrix still has columns_in=1733, because
  the 1574 large-prime columns are added back. Shrinking the base does not
  shrink the linear algebra unless elimination removes LP columns faster than
  they are created. This is why a loss is plausible on this small ladder.
- The fold is NOT active on --model plane-quartic (no `fold` block in either
  arm), so the fb_limit/lp_on fold exclusion introduces no confound here.

## Spec
`suite/docs/highgenus/evidence/pq-gttd-20261215/` — PREREG.md FROZEN with
three dated pre-outcome amendments (prose-lint clean):
- Amendment 1: pin realized nb to the band [30, 33] via a deterministic seed
  search, stream label `pq-gttd-20261215/seed/v1|0x5968a5a9d200330e|pinned|<p>|<i>|<k>`,
  first k whose nb is in band, cap k < 256. Residual spread disclosed: the band
  still admits 16x in N and 4x in sqrt(N).
- Amendment 2: the capability already ships, so NO new flag is built; gate G0
  is VACUOUS (reported as vacuous, never as a gate that passed); P3 is
  confirmed before the grid; implementation/unit-test/clippy steps are marked
  not applicable with that reason rather than silently skipped.
- Amendment 3: ALPHA=0.5 is a DEFECT of the freeze (the method's base fraction
  shrinks as q^(-1/g), so a constant alpha keeps the base at Theta(q) and the
  q^(4/3) behaviour cannot appear at any ladder size). Nothing frozen is
  removed; one arm is ADDED, `dlpg` at round(P^(2/3)) = 159/400/737/1170, a
  closed form in P and g read from no outcome. P7-P9 written before its data.
Runner `gttd_ab.sh` (frozen), summarizer `gttd_summary.py`. Arms: base, dlp,
dlp1, dlpg, rhop, rho. Ladder {2003, 8009, 20011, 40009}. Binary
`suite/target/release/ca-ic` (NO engine change in this study).

## State
- PREREG + Amendments 1-3 + runner + summarizer committed and pushed.
- Pinned-seed search RUNNING (pin_all.log): hits so far P=2003 i=1 k=5
  seed=190345921 nb=32 places=1950; i=2 k=8 seed=1231073758 nb=31 places=2036;
  i=3 k=7 seed=1395554640 nb=33 places=1988; P=8009 i=1 k=0 seed=112705170
  nb=31 places=8001. Hit rate ~1/7 at P=2003. inspect costs ~3.4s at P=2003 and
  ~57.6s at P=40009, so the top rung is the expensive one (expected ~6 draws).
- NOT YET DONE: pin_seeds.tsv, resume checkpoint push, bench record init,
  pilot, measured grid, summary/README/PDF/raw archive, fact-check.

## Next steps (in order; the hooks refuse run launchers before 1 and 2)
1. `scripts/checkpoint.sh push` (this note must be complete first).
2. `python3 tools/benchrec.py init --slug pq-gttd-line-ic --problem ...`,
   then run every grid invocation under `benchrec.py run`.
3. Write pin_seeds.tsv from pin_all.log (P, i, seed, hit, places, nb, draws).
4. Pilot: `PILOT=1 bash gttd_ab.sh OUT/pilot` (harness check only, no tunable).
5. Measured grid: `bash gttd_ab.sh OUT/measured` — serial, RAYON_NUM_THREADS=1,
   pass 2 replays the first pinned cell per rung as the A/A control. Do NOT run
   it while the cargo suite test is still compiling (CPU contention pollutes the
   secondary wall-clock numbers; counted units are primary regardless).
6. `gttd_summary.py measured OUT/measured --json summary.json --md tables.md`,
   then README.md + a 1-page PDF + raw archive + close the bench record.
7. Independent fact-check subagent recomputing every table from raw.
8. Update PR #2951's body with the run report; tick the ACTIVE lines.

## Runs in flight
- Pinned-seed search: /tmp/claude-0/s/662313651859/scratchpad/gttd/pin_all.log
  (driver pin_all.sh, pid noted at launch; 4 rungs x 3 replicates, cap k<256).
- Full suite test triage for ACTIVE item 1: `cargo test --release -p
  cryptanalysis-suite --lib --bins --tests`, log
  /tmp/claude-0/s/662313651859/scratchpad/suite-tests.log. Still COMPILING as
  of this note. Earlier measurement on this branch: 4,517/4,519 with 28 distinct
  failures and 2 hangs in sym_techniques::trails; highgenus lib subset 169
  passed / 1 failed (plane_trigonal::tests::
  genus_four_plane_line_rows_feed_a_verified_dlp, unwrap on None at
  plane_trigonal.rs:1613); 10 of 11 named highgenus failures did NOT reproduce,
  so there is invocation/environment dependence that is NOT yet closed.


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
 [pcc:unverified]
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
