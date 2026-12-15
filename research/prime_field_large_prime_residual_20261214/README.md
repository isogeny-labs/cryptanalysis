# Large-prime residual relations for prime-field index calculus (lead L9)

Prime-field index-calculus lead `prime_field_large_prime_residual_20261214`.
Branch `research/prime-large-prime-residual-20261214`, PR
isogeny-labs/cryptanalysis#2828, Conductor task `T-737`.

## Question

A failed decomposition test leaves a residual `R - P_1 - ... - P_{m-1}`.
Treating that residual as one large prime turns a refusal into a **partial**
relation. Does that conversion buy independent rank per charged operation, once
the cycle-finding graph and the final linear algebra are charged too?

## Arms

Three arms from the lead's frozen protocol, plus one disambiguation, all over
the **same** frozen list of 2000 targets and all charged in the same unit
(adds + muls + invs, table lookups counted separately):

| arm | row | how it is found |
|---|---|---|
| `full-m3` | weight 3, all base | for every signed base point, probe `R -+ P3` against the base pair table |
| `1lp-m3` | weight 3, one large prime | for every signed base **pair**, test whether `x(R -+ S)` lies in the large-prime set |
| `2lp-m4` | weight 4, two large primes | for every signed base pair, probe `R -+ S` against the large-prime pair table |
| `2lp-m3` | weight 3, two large primes | the literal reading of the lead's lookup sentence: a single signed base point against the large-prime pair table |

`full-m3` is the baseline the lead's close and advance conditions are measured
against.

## Protocol

[`AMENDMENT-20261214.md`](AMENDMENT-20261214.md) is the governing document: it
records that the first session never received the lead's frozen protocol (the
brief was truncated in the handoff), restates the divergences item by item, and
redirects the work to the lead's protocol, which is the authoritative one. The
earlier [`PROTOCOL.md`](PROTOCOL.md) and its panel are retained as a
supplementary sweep, status "not completed, stopped on a resource limit"; no
cell of it is reported as a result. [`SEEDS.json`](SEEDS.json) is reused
unchanged: same root, same PRNG, same child-stream derivation rules.

## Layout

- [`AMENDMENT-20261214.md`](AMENDMENT-20261214.md) — the governing protocol
  statement and the divergence record.
- [`PROTOCOL.md`](PROTOCOL.md) — the superseded reconstruction, kept as frozen.
- [`SEEDS.json`](SEEDS.json) — `experiment-seeds/v1`: splitmix64 root, every
  child-stream derivation rule, the instance list of the superseded panel.
- [`native/lp-residual/`](native/lp-residual) — the zero-dependency Rust crate:
  harvester, tables, union-find with 2-core peeling, incremental rank, exact
  Markowitz sparse Gaussian elimination, a matched negation-map Pollard rho
  reference, and the report generator. Every multiplication, inversion,
  addition, group operation and table lookup is charged through one module.
- [`REPORT.md`](REPORT.md) — the question, inputs and source hashes, raw
  successes and failures, independent checks, measured costs, claim limits and
  the decision.
- [`lean/`](lean) — Lean 4 core-only proofs with their axiom receipt:
  `LpResidual.lean` (the union-find forest/edge-count identity and the 1LP/2LP
  row weights, the lead's two named Lean deliverables) and
  `LargePrimeResidual.lean` (the elimination identities the pipeline rests on).
- `cells.csv`, `weights.csv`, `results-summary.json`, `report-tables.md`,
  `rank-per-op.svg`, `host.json` — the receipts.

## Standing

Public synthetic toy instances only. Every number in this directory is an
unverified assertion tagged `[pcc:unverified]` until a signed verdict exists.
**No `PCC-*` id is minted by this work**: the commit carries no coordinate-input
evaluator `f(E, G, x(Q), y(Q))`, so under the repository's Coordinate-Input Gate
it earns zero claims. No sub-rho, end-to-end, ECDLP-breakthrough or NIST-size
claim is made or implied.

## Reproduce

```sh
cd native/lp-residual
cargo test --release
cargo clippy --release --all-targets -- -D warnings
taskset -c 16 ./target/release/lp-residual selftest
taskset -c 16 ./target/release/lp-residual l9-fixtures \
  --root 08a9308ec2f9d94efec90f2f19023546a6925907323418a2f6a8e448dc31d620
cd ../..
taskset -c 16 ./native/lp-residual/target/release/lp-residual l9 \
  --root 08a9308ec2f9d94efec90f2f19023546a6925907323418a2f6a8e448dc31d620 \
  --seeds SEEDS.json --out .
cd lean && lake build
```

Every cell is a deterministic function of the seed root, so rerunning
reproduces `cells.csv` byte for byte.
