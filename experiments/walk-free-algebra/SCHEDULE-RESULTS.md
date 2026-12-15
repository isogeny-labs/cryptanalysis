# Last-use schedule for shared products

The scheduled product evaluator matched the full-retention circuit and independently expanded Horner evaluation on all 8,481 outputs across the six degree-64 and degree-128 families. The replay reproduced the new exact file byte-for-byte. Removing the six schedule records recovers the previous exact file, also byte-for-byte. All eleven Rust unit tests and Clippy passed.

The schedule pins requested outputs, releases an intermediate after its final read, and admits reuse of that slot for the same instruction's destination. A repeated operand is released once. The schedule uses the original topological order and the same field operations. Its persistent representation adds one destination per instruction and one arena size. Working value storage excludes the returned output vector, which both evaluators allocate.

| Max degree | Factors | Working slots, retained → scheduled | Model bytes, circuit → schedule | Warm ms, retained → scheduled | Schedule setup ms |
|---:|---|---:|---:|---:|---:|
| 64 | Nested distinct | 127 → 10 | 1,711 → 2,735 | 0.064458 → 0.059920 | 0.000771 |
| 64 | Disjoint | 243 → 11 | 3,203 → 5,155 | 0.122801 → 0.108298 | 0.001597 |
| 64 | Repeated block | 11 → 5 | 219 → 315 | 0.013104 → 0.013551 | 0.000131 |
| 128 | Nested distinct | 255 → 12 | 3,383 → 5,431 | 0.129320 → 0.122695 | 0.001517 |
| 128 | Disjoint | 498 → 13 | 6,522 → 10,514 | 0.260674 → 0.223327 | 0.002654 |
| 128 | Repeated block | 12 → 6 | 244 → 348 | 0.014903 → 0.015388 | 0.000125 |

For the degree-128 disjoint case the value buffer drops from 3,984 to 104 bytes. The **persistent instruction model grows** from 6,522 to 10,514 bytes, so the result favors transient workspace and still charges the schedule representation. The median paired scheduled/retained time ratio on this fixture was 0.865, with range 0.785–0.988 and median A/A arm ratio 0.977. The repeated-block warm medians were slightly higher with the compiled schedule. Wall times are local exploratory observations.

## Provenance

Tested commit `aedafab04d00`, Rust 1.87.0 release build, AMD EPYC 9V74 executor pinned to a single logical CPU for the timed run. Each warm comparison has six alternating A/B pairs and six baseline A/A controls. [Protocol](FOLLOWUP.md) · [Fixture provenance](INPUTS.md)

- Exact output SHA-256 `fabfb60fdd563ec7a68e89a586cca1450c9a3c323d8f1ad3ae5875f0808162a3`
- Raw timings SHA-256 `d218f3c98ddb8613e1eb29a8548872a229b3f2248457dd7ee3ec15553bd58549`
- Executable SHA-256 `76b44dea278f83ebb3822210a08f95e7d7db4309a8fa5e757b985fb29615bf4f`

Raw outputs reside under `/workspace/scratch/walk-free-rust-evidence/scheduled` on the executor. S3 credentials were unavailable.
