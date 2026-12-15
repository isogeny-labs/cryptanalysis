# Multi-pair covers PR #2931

## Goal
Prove tight bounds for grouped certificates on ordered triples. Public synthetic data only.

## Lead / hypothesis
Extend #2749 exact pair guards to joint residue injectivity. Pack weak arithmetic progressions of multiples of h, then tile by quotient blocks.

## Spec
research/multipair_cover_20261215/PROTOCOL.md, frozen at aca72739b on codex/multipair-cover-20261215. No S3.

## State
Protocol pushed. Lower and upper proofs compile on Lean 4.34.1 at 92c336642. Work under /workspace/cryptanalysis-cdclt. Fresh replay and finite checks pending.

## Next steps
Use CHECKPOINT_TRANSPORT=git scripts/checkpoint.sh gate. From research/multipair_cover_20261215 run make check with Lean 4.34.1. Keep older panels sealed.

## Runs in flight
None. All commands run locally.

## Stop and success conditions
Require both lower and upper Lean proofs and independent audits under the protocol limits. Preserve failures, record limits and push the report.
