# Minimum detectable quadratic-phase correlation of the Gowers-`U^3` panel (power study for #2796)

Status: **finished** (2026-12-14). Draft PR isogeny-labs/cryptanalysis#2829 opened as the task's first step (owner rule,
2026-11-16) and marked ready when the work was checked. Conductor task `T-739`. Report: `REPORT.md` (decision in its
section 1; the paragraph posted on #2796 in its section 12). Machine-derived verdicts: `results-summary.json`.

## Question
What quadratic-phase correlation can the `U^3` instrument detect as a function of group order and density, and does the
closure in PR isogeny-labs/cryptanalysis#2796 hold above that threshold?

This is the named "Next discriminating test" of #2796's own `REPORT.md`:

> A power study: plant quadratic-phase structure at graded strength in `|B| ~ p^0.5` and find the smallest planted
> strength at which `U^3` fires at `N <= 8200`; only then would larger `N` (FFT is `O(N^2 log N)`) change the closure.
> Not done here.

#2796 decided `negative-for-this-protocol` for ordinary x-interval, Kummer, Dickson and split-graph factor-base log
images, but its own `U^3` positive control fired in only 7 of 15 ordinary cells (none at `p = 1279`), so the reach of that
closure was left unmeasured. This study measures the reach.

## Answer (every number `[pcc:unverified]`)
* Under #2796's own rule the planted control's 50 % power threshold is `Gamma_17 in [0.50, 1.00]`, reached in 8 of 15
  cells and never in the other 7; 80 % power in 7 of 15. Every real x-interval base has `Gamma_17 <= 0.63`, below its
  cell's 50 % floor: the closure is **uninformative** at these sizes (valid for `rho >= rho_min`, underpowered below).
* `rho_min(N)` has no measurable rate: at these densities the `U^3` statistic is 58-90 % the additive energy of the
  set, and detection of the control depends on the Legendre class of its frequency modulo `N` (decisive in 6 of 14
  extension cells, `z = 147` vs `0.5` at `N = 4194599`), not on its phase correlation.
* A frequency-agnostic phase-correlation rule `Gamma*` read from the same receipts has 50 % power from
  `Gamma_17 in [0.15, 0.85]` in all 15 cells and places all 63 real ordinary bases of #2796 at `|z| <= 2.99`.
* x-interval bases stay `|z| < 3` at every order reached, #2796's (`<= 2.36`) and up to `N = 4194599` (`<= 1.90`).

## Mechanism (instrument provenance)
`native/u3-power/src/{stats,ec,families,sha256}.rs` are copied **verbatim** from #2796's crate; see `SHA256SUMS`.
The statistic is therefore not re-implemented, and `parity.csv` recomputes every deterministic row of #2796's committed
`cells.csv` (88 match, 0 mismatch) as a gate before any power number is interpreted. The extension arm uses an exact
sparse evaluation of the same quantity (`sparse.rs`), checked against the dense code and against brute force.

## Frozen protocol and post-outcome work
`PROTOCOL.md` (frozen 2026-12-14 before any measurement; amendments dated inside) and `SEEDS.json` (root written
first). Everything computed after the outcome is labelled post-outcome in code, receipts and report: the frequency
sweep by dilation class, the additive-energy decomposition, the x-interval bases on the extension orders, the
`Gamma*` rule and `replay-check`.

## Standing
Public synthetic toy instances only (`N <= 4194599`). Every number in this directory is an unverified assertion tagged
`[pcc:unverified]` until a signed verdict exists. No `PCC-*` id is minted: no coordinate-input evaluator
`f(E, G, x(Q), y(Q))` is built here, so by the `AGENTS.md` Coordinate-Input Gate this study is entitled to zero. No
sub-rho, ECDLP-advance or NIST-size claim is made or implied; the gap to Pollard rho is not measured and is unknown,
never zero.

## Layout
| path | what |
|---|---|
| `REPORT.md` | question, inputs and hashes, results with failures, checks, costs, limits, decision, the #2796 paragraph |
| `results-summary.json` | every verdict of the report, derived from the receipts by `summary.rs` |
| `PROTOCOL.md`, `SEEDS.json` | frozen before measurement |
| `SHA256SUMS` | hashes of sources, protocol, seeds and receipts |
| `ref-2796-cells.csv`, `parity.csv` | #2796's committed per-cell observations; the parity gate |
| `native/u3-power/` | the crate (copied instrument + `phase.rs`, `sparse.rs`, `main.rs`, `posthoc.rs`, `summary.rs`, `figs.rs`) |
| `power-summary.csv`, `thresholds.csv`, `power-run.log` | main arm: firing rate per (cell, dial, theta); threshold brackets |
| `power-nulls.csv`, `power-replicates.csv` | raw nulls and replicates (artifacts store, `.artifacts.json`) |
| `locate.csv` | where #2796's real bases sit on the `Gamma` axis |
| `ext-summary.csv`, `ext-thresholds.csv`, `ext-nulls.csv`, `ext-run.log`, `ext-degeneracy.csv` | extension panel (sparse `U^3`, `N` to 4194599) and its degeneracy flags |
| `ext-freqsweep*.csv`, `ext-freqsweep.log` (`ext-freqsweep-nulls.csv` in the store) | post-outcome frequency sweep by dilation class |
| `ext-real-bases.csv`, `ext-real-bases.log` | x-interval bases on the extension orders |
| `replay-check.json` | deterministic replay receipt |
| `power.svg`, `ext-power.svg` | figures |
| `lean/` | `U3Power.lean` (expansion, `m_h = C_a(h)`, the Gowers identity un-normalised), `QuadPhaseDilation.lean` (generator independence of `Gamma*`), `axiom-audit.txt` |

## Reproduce
```
cd native/u3-power && cargo test --release && cargo build --release
B=target/release/u3-power; R=../..
$B parity --research-dir $R && $B power --research-dir $R && $B locate --research-dir $R && $B svg --research-dir $R
$B extpower --research-dir $R && $B diagnose --research-dir $R && $B extreal --research-dir $R
$B freqsweep --research-dir $R && $B extsvg --research-dir $R && $B replay-check --research-dir $R
$B summary --research-dir $R          # writes results-summary.json from the receipts
cd ../lean && lake build && ../../tools/lean/proof-gate.sh .
```
`power` takes about 2 h single-threaded, `extpower` about 70 min, `replay-check` 12 min; raw files over 64 KiB are
hydrated with `ARTIFACTS_REMOTE=file://<clone of isogeny-labs/artifacts>/store python3 tools/artifacts/artifacts.py pull research/prime_log_image_u3_power_20261214`.
