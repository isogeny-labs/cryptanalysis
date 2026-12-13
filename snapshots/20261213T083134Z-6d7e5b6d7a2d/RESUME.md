# Resume: cryptanalysis @ codex/prime-pdp-cdclt-membership-20261213

## Goal

Determine whether native `F_p` CDCL(T) on the exact arity-three shared
factor-base membership predicate has a counted-work exponent below the generic
quadratic `2+1` enumeration frontier. Preserve a verified negative if it does
not. This is a public/toy prime-field index-calculus diagnostic, not an attack
on a private or production target.

## Lead / hypothesis

The lead is the unclosed successor to Lead 2B, merged in cryptanalysis PRs
#1845 and #1847. Compact binary selectors removed the one-hot representation
wall on disjoint windows, but UNSAT work still approached pair enumeration.
The new hypothesis is that one shared factor base plus canonical strict order
`i0 < i1 < i2` exposes reusable membership structure. Four exact pair
contraction schedules are searched on development only. The frozen
development gate requires verified charged-field-operation and decision
slopes below 1.90 and a strict win over direct enumeration at B=96 and B=192.

## Spec

- Protocol: `research/prime-pdp-cdclt-membership-20261213/PROTOCOL.md`
- Seed manifest: `research/prime-pdp-cdclt-membership-20261213/SEEDS.json`
- Decision ledger: `research/prime-pdp-cdclt-membership-20261213/DECISION.md`
- Editable evidence flow: `research/prime-pdp-cdclt-membership-20261213/evidence-flow.mmd`
- Implementation: `crates/prime-field-m3-cdclt/`
- Branch commit before outcomes: `6d7e5b6d`
- Draft PR: https://github.com/isogeny-labs/cryptanalysis/pull/2749
- Frozen tiny fixture: `E/F_7: y^2=x^3+3`, order 13, B=3..6, all finite targets.
- Development: s=2..6, B=12..192, three planted and three exact-UNSAT targets per rung.
- Holdout: s=7,8, sealed until a development PASS. Reserve s=9 is sealed until a holdout PASS.
- Master seed: `8f31d4e2b7296ac05c418ef397da206bb1f44509ce783ad26e901bc45f6a728d`.
- Exact baseline: batched strict-pair direct `2+1` enumeration with independent witness replay.

## State

No membership-screen outcome has been opened. The protocol was committed and
pushed at `e50c3718`; the implementation and tests were committed and pushed
at `6d7e5b6d`. Full crate tests passed: 9 library tests, 2 legacy screen tests,
1 static-CNF test, 1 compact-chord integration test, and 3 shared-membership
tests; zero failures. The shared tests exhaustively compared Fp2 brute force,
direct enumeration, filtered Sinz, and all four compact schedules over all 48
tiny queries. The archived v2 hashes remained exact. New-bin Clippy passed
with `-D warnings` after allowing three documented Rust-1.100 legacy lints
outside the new path. No benchmark or wall-time claim is made. All counted
work artifacts will be under
`research/prime-pdp-cdclt-membership-20261213/results/`, each below 64 KiB and
committed to Git. Per owner direction, this effort uses no S3.

## Next steps

1. From `/workspace/cryptanalysis-cdclt`, push and gate this checkpoint:
   `CHECKPOINT_TRANSPORT=git scripts/checkpoint.sh push`
   then `CHECKPOINT_TRANSPORT=git scripts/checkpoint.sh gate`.
2. Run frozen tiny controls:
   `RUSTUP_HOME=/workspace/.toolchains/rustup CARGO_HOME=/workspace/.toolchains/cargo CARGO_TARGET_DIR=/workspace/.cargo-target-membership cargo run --release --manifest-path crates/prime-field-m3-cdclt/Cargo.toml --bin m3-membership-screen -- --panel tiny --output-dir research/prime-pdp-cdclt-membership-20261213/results`
3. Validate `results/tiny.json` with `jq`, commit it, push it, and push another Git checkpoint.
4. Run frozen development exactly once:
   `RUSTUP_HOME=/workspace/.toolchains/rustup CARGO_HOME=/workspace/.toolchains/cargo CARGO_TARGET_DIR=/workspace/.cargo-target-membership cargo run --release --manifest-path crates/prime-field-m3-cdclt/Cargo.toml --bin m3-membership-screen -- --panel development --output-dir research/prime-pdp-cdclt-membership-20261213/results`
5. Validate every generated JSON file, independently recompute the slopes and
   ratios, and write the immutable development result to `DECISION.md`.
6. If and only if development passes, commit/push the decision and a fresh Git
   checkpoint, then run the sealed holdout with the recorded winner. On a
   development failure, do not open holdout; preserve
   `KILL_MEMBERSHIP_CDCLT` and move to the next ranked prime-field lead.
7. Produce a source-linked report, editable diagram, inspected PDF, update
   `docs/ACTIVE.md`, mark PR #2749 ready, and arm merge when checks are green.

## Runs in flight

None. Selected cloud environment:
`ccarenv_b64_Y2NhcmVudl81ZjFhMTM1MzZkMWM4MTkxYmEzZDA2MTg4ZmFmNzAyZQ`.
There are no local, S3, or remote jobs to collect.

## Stop and success conditions

Correctness failure invalidates the candidate and must be diagnosed before a
performance verdict. Development failure of any frozen gate yields
`KILL_MEMBERSHIP_CDCLT` and seals holdout. Development and holdout PASS permit
only the reserve rung; even a reserve PASS still owes complete relation
collection, linear algebra, descent, and matched-rho accounting before any
index-calculus speedup claim. Stop a run on missing/censored rows, artifact
size at or above 64 KiB, proof or witness replay failure, an unpushed source
change, or a failed checkpoint gate. No private targets, S3, or uncharged
oracle inputs are permitted.

## Open questions

The development winner and verdict are intentionally unknown. If the family
is killed, rank the next lead from the existing prime-field evidence rather
than tuning thresholds or opening sealed inputs. The six-term sparse-jet lead
is already closed by crypto PR #7752 and must not be recycled as a positive.
