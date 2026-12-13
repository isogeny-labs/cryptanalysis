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

The frozen tiny panel passed all 48 exact queries and all mutation controls.
The development panel is also complete: 120/120 rows independently verified,
winner `12-0`, verdict `KILL_MEMBERSHIP_CDCLT`. Its charged `F_p`-operation
slopes were 2.236503 planted and 2.153494 exact-UNSAT; decision slopes were
2.251077 and 2.073051, all above the frozen 1.90 gate. At B=96 and B=192 the
candidate lost all four class comparisons to direct enumeration. Holdout and
reserve remain unopened. Raw tiny artifact:
`research/prime-pdp-cdclt-membership-20261213/results/tiny.json`, 5,938 bytes,
SHA-256 `068222c21c7fb4a0ecbc4bf823959a324dcc804f40c802d7de4b5874e17bd39c`.
Development summary is
`results/development-summary.json`; independent recomputation is
`results/development-audit.json`; hashes are in `results/SHA256SUMS`. The
protocol was committed and pushed at `e50c3718`; implementation/tests at
`6d7e5b6d`. Full crate tests
passed: 9 library tests, 2 legacy screen tests,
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
2. Commit and push the five raw rung files, generated summary, independent
   audit source/result, hash manifest, and immutable `DECISION.md` kill.
3. Push and gate another Git checkpoint. Do not run holdout or reserve.
4. Produce a source-linked report, editable diagram, inspected PDF, update
   `docs/ACTIVE.md`, mark PR #2749 ready, and arm merge when checks are green.
5. Rank and preregister the next materially distinct prime-field lead; do not
   retune this family or recycle the closed six-term sparse-jet lead.

## Runs in flight

None. Selected cloud environment:
`ccarenv_b64_Y2NhcmVudl81ZjFhMTM1MzZkMWM4MTkxYmEzZDA2MTg4ZmFmNzAyZQ`.
There are no local, S3, or remote jobs to collect.

## Stop and success conditions

The development failure is final for this preregistered family and seals
holdout/reserve. Preserve the complete negative evidence. No private targets,
S3, or uncharged oracle inputs are permitted. A successor must be materially
distinct and separately preregistered; threshold tuning or opening sealed rows
is forbidden.

## Open questions

The next-lead ranking remains open. Candidate directions must be checked
against the existing prime-field evidence before selection. The six-term
sparse-jet lead (crypto #7752) and this membership CDCL(T) family are closed
and must not be recycled as positives.
