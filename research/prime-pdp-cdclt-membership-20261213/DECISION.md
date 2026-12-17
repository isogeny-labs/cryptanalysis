# Membership CDCL(T) decision

**Accounting correction (2026-12-13).** The original record below uses
online plus verification operations. The [protocol](PROTOCOL.md) specifies
online operations for ranking and the large-base comparisons. The
[online audit](results/development-online.json) of the same rows selects
`12-0` again. Online slopes were 2.263 planted and 2.080 exact-UNSAT.
The two UNSAT comparisons passed online (0.904x and 0.913x). Both planted
comparisons failed (7.064x and 1.333x), as did both slope tests.
Verification reverses both UNSAT wins. The original verdict stands.
The summary's batch projections include the target-selection oracle but omit
point generation and planted sums. Full cost accounting remains incomplete.
See the [report](report.md) for scope. Original record follows unchanged.

Status: `KILL_MEMBERSHIP_CDCLT`

The frozen 48-query tiny panel passed exact projected-model parity across
`F_{p^2}` brute force, strict-pair direct enumeration, filtered Sinz one-hot,
and all four compact CDCL(T) schedules. SAT witness mutations, an explicitly
unsound semantic clause, truncated/corrupted proof transcripts, and removal
of a comparator output unit were all detected. Artifact:
`results/tiny.json`, SHA-256
`068222c21c7fb4a0ecbc4bf823959a324dcc804f40c802d7de4b5874e17bd39c`.

## Development gate

Development gate: `KILL_MEMBERSHIP_CDCLT`

Winner: `12-0`

All 120 candidate rows were complete and independently verified: planted
targets were SAT, exact-UNSAT targets were UNSAT, 30 distinct canonical IRs
were used, and no row was censored. The independent audit recomputed the raw
rung files without reading the generated summary and matched it exactly.

The selected schedule failed every performance condition:

| metric | planted | exact-UNSAT | gate |
| --- | ---: | ---: | ---: |
| charged `F_p`-operation Theil-Sen exponent | 2.236503 | 2.153494 | both `< 1.90` |
| decision Theil-Sen exponent | 2.251077 | 2.073051 | both `< 1.90` |

At the two largest development bases, charged candidate/direct operation
ratios were 7.006x (planted) and 3.389x (UNSAT) at `B=96`, then 1.333x and
3.653x at `B=192`. None was below 1. The other three schedules also had a
worst-class charged-operation exponent between 2.343 and 2.374. Therefore no
mathematically equivalent contraction order separated from the quadratic pair
frontier.

The holdout (`B=384,768`) and reserve (`B=1536`) remain unopened, exactly as
preregistered. This verdict kills the current shared-membership compact
CDCL(`F_p`) representation/schedule family as an index-calculus relation
oracle. It does not prove that all SAT or tensor formulations are impossible.

Primary summary: `results/development-summary.json`, SHA-256
`ec0167b797bba24f5bd47323fddc400f31ad9461bf933a7c329967c17bf18305`.
Independent audit: `results/development-audit.json`, SHA-256
`87c71ebbd8eb9a6174aa30775ccfc31398065a731f184dd3072e7adc157fbddc`.
All raw hashes are in `results/SHA256SUMS`. `[pcc:unverified]`

