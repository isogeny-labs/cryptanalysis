# When exponent gaps are worth measuring

On the 120 eligible long sparse batches, the gap rule took **16.0% less time than the original selector** and **8.3% less than lowering the term threshold alone**. Both comparisons include scanning costs and met the [frozen criteria](PROTOCOL.md) across three new seeds. The result depends on the mixture of supports. Removing compact supports in a follow-up calculation reduced the advantage over the lower threshold to **1.7%**. These are exploratory local CPU measurements. [pcc:unverified]

**Recommendation.** Keep the gap rule opt-in. It helps when compact and widely spaced supports occur together. On the two previously costly uniformly sampled shapes, both new rules made the same decisions. Those cases alone give no reason to pay for the scan.

## How the choice works

The [original selector](../selector/REPORT.md) uses dimension, term count, box radius and batch size. The two alternatives keep its choice except for long unit-box batches that it assigns to Horner. The candidate ranges are 64–127 terms and at least 1,024 queries for three variables, or 200–399 terms and at least 2,048 queries for four variables.

The lower threshold always chooses factored Hasse–Taylor in that range. The gap rule counts Horner scaling steps with exponent greater than one and chooses Taylor when the count reaches one third of the term count. One pass over sorted terms suffices. Only the chosen representation is compiled. See the [Rust implementation](../../../crates/walk-free-algebra/src/polynomial/gaps.rs).

For each batch the statistic is the median of ten totals measured from dispatch through the final output write. Each table sums these medians once per batch. Hindsight takes the lower fixed median per batch. A miss means choosing the higher fixed median, and the difference is its choice loss. A clear miss requires all ten paired fixed times to favor the other method and a median ratio of at least 1.05.

| Eligible sparse batches | Total ms | Median dispatch ns | Median peak KiB | Largest peak KiB | Misses (clear) | Choice loss ms |
|---|---:|---:|---:|---:|---:|---:|
| Always Horner | 1,112.98 | 60 | 1,345 | 1,544 | — | — |
| Always Taylor | 1,016.90 | 60 | 1,431 | 1,744 | — | — |
| Original selector | 1,108.93 | 173 | 1,339 | 1,544 | 62 (39) | 194.76 |
| Lower threshold | 1,015.50 | 253 | 1,428 | 1,744 | 58 (35) | 98.69 |
| Gap rule | **931.11** | 939 | 1,369 | 1,744 | **14 (4)** | **9.93** |
| Hindsight | 918.22 | — | — | — | — | — |

The gap rule's measured excess over hindsight was 12.89 ms (1.40%). This includes 9.93 ms of choice loss. Dispatch medians summed to 0.147 ms for the gap rule and 0.032 ms for the lower threshold. The remaining differences include timing noise from measuring each policy in a separate process. Peak values use whole-process Linux VmHWM, including the input, outputs and setup. Median columns summarize workload medians.

| Seed in protocol order | Batches | Original ms | Lower threshold ms | Gap rule ms | Hindsight ms |
|---|---:|---:|---:|---:|---:|
| 1 | 40 | 376.62 | 349.20 | 317.05 | 311.70 |
| 2 | 40 | 367.40 | 334.76 | 309.32 | 304.12 |
| 3 | 40 | 364.90 | 331.54 | 304.74 | 302.40 |

## What the matched supports show

Each adjacent/spaced pair shares its coefficient vector, queries, prefix tree, nonzero term count and maximum degrees. Only the final-axis exponents differ. This changes the values of the polynomial, so intermediate cancellations may differ too. The median spaced/adjacent time ratio was **1.254 for Horner** and **0.984 for Taylor**. The spaced Horner median was higher in all 30 pairs.

In 16 of 30 pairs Horner had the lower median for adjacent exponents and Taylor for spaced exponents. Only four of those switches were clear on both sides. Taylor won both medians in eight pairs, Horner in six. The gap rule always switched, accounting for all 14 primary misses.

| Support, 30 batches each | Horner ms | Taylor ms | Original ms | Lower threshold ms | Gap rule ms | Gap choice loss ms |
|---|---:|---:|---:|---:|---:|---:|
| Adjacent | 241.63 | 257.13 | 241.50 | 256.05 | 241.37 | 8.23 |
| Spaced | 307.96 | 253.76 | 307.20 | 253.62 | 255.83 | 1.70 |
| Compact | 179.38 | 252.64 | 180.21 | 251.66 | 180.06 | 0.00 |
| Uniform | 384.01 | 253.38 | 380.01 | 254.18 | 253.84 | 0.00 |

The gap rule saved 71.59 ms on compact supports out of its 84.39 ms net advantage over the lower threshold. Compact supports also change the tree's branching structure. In the 60 adjacent and spaced batches alone, the gap rule took 497.20 ms versus 509.67 ms for the lower threshold, a 2.45% reduction. In all 90 noncompact batches those totals were 751.05 and 763.84 ms. These sensitivity checks followed the main analysis and fall short of the original 5% margin.

**Where the scan missed.** On the adjacent four-variable degree-seven shape with 300 terms at 8,192 queries, the rule kept Horner on all three seeds. Taylor had lower medians on all three, with one clear win. The combined loss was 5.94 ms and the largest individual miss cost 2.20 ms. For dense three-variable degree-four controls, the scan found no wide gaps and retained Horner, costing 7.21 ms over nine eligible controls. The lower threshold made the opposite mistake on dense four-variable degree-three controls, costing 23.21 ms.

**Earlier costly shapes.** On the uniformly sampled 8,192-query cases below, both alternatives chose Taylor on all three seeds. The fixed comparison was clear for every seed. The gap rule saved time against the original and incurred a small measured excess over the lower threshold.

| Dimension, degree, terms | Original ms | Lower threshold ms | Gap rule ms | Hindsight ms |
|---|---:|---:|---:|---:|
| 3, 8, 72 | 27.91 | 20.13 | 20.52 | 20.04 |
| 4, 6, 240 | 98.84 | 74.94 | 75.28 | 74.34 |

## All 330 batches, including short batches and controls

| Queries per fixture | Horner ms | Taylor ms | Original ms | Lower threshold ms | Gap rule ms | Hindsight ms |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 0.94 | 92.63 | 0.94 | 0.94 | 0.94 | 0.94 |
| 256 | 53.69 | 141.85 | 46.37 | 46.03 | 46.20 | 46.28 |
| 1,024 | 211.51 | 286.27 | 156.82 | 156.19 | 154.54 | 151.76 |
| 2,048 | 423.51 | 480.56 | 304.40 | 320.63 | 283.66 | 280.91 |
| 8,192 | 1,705.86 | 1,650.88 | 1,194.83 | 1,099.15 | 1,041.29 | 1,025.99 |
| **All** | **2,395.51** | **2,652.19** | **1,703.36** | **1,622.94** | **1,526.63** | **1,505.87** |

The gap rule reduced the full sum by 10.4% against the original and 5.9% against the lower threshold. Their miss counts were 27, 75 and 68 respectively, costing 18.50, 203.33 and 123.26 ms. In table order, the five measured policies reached maximum peaks of 1,796, 3,024, 1,876, 1,872 and 1,872 KiB. No alternative scans at 1 or 256 queries, or at radius two. Small differences among identical choices reflect dispatch and process variation. Hindsight is a reference from two other processes, so a policy can occasionally measure below it.

## Reliability and replay

Ten balanced blocks produced ten primary original/gap time ratios between 1.136 and 1.229 and lower-threshold/gap ratios between 1.061 and 1.127. The ten blocks share the same three independent seeds. Across all 330 extra original/original pairs, the larger/smaller ratio had median 1.032, nearest-rank 95th percentile 1.342 and maximum 8.87. All runs were retained. The shared host had no physical isolation. This is a workload-specific result with no isolated benchmark standing or cryptographic performance inference.

The Rust counter agreed with a separate prefix-set implementation on all 512 supports of a 3 × 3 exponent grid. The 17,160 timed and control processes checked **39,540,072 outputs** against independent Python arbitrary-precision answers after timing. The 760,386 query positions include repeated points and overlapping prefixes. No worker failed. All five policies rejected a deliberately incorrect pair of answers with the correct sum.

Fresh generation reproduced every fixture byte, score and routing decision. A separate 1,650-process replay checked 3,801,930 outputs. Both CSVs regenerated identically. The [earlier selector](../selector/REPORT.md) retained its original source hash and replayed all 672 choices and 2,926,368 outputs. The first generator attempt stopped on a list-concatenation error before writing any fixtures. It was corrected before the freeze. The [protocol](PROTOCOL.md) records the pre-timing correction of the primary denominator.

Use Linux x86-64, CPython 3.12.14, Rust 1.87.0 and the repository root. Follow the repository's checkpoint instructions before running. The original run used logical CPU 0 on an AMD EPYC 9V74, one worker at a time, 128 MiB address space and 45 seconds per process. The frozen timing revision was `3df7634a2498ff09fd35984cd2c4774484f628d3`. The diagnostic script was added afterward.

```sh
set -eu
d=experiments/walk-free-algebra/gaps
out="$(mktemp -d)"
export CARGO_TARGET_DIR="$out/target" PYTHONDONTWRITEBYTECODE=1
export POLYNOMIAL_WORKER="$CARGO_TARGET_DIR/release/break_even"
cargo build --locked --offline --release --manifest-path crates/walk-free-algebra/Cargo.toml --bin break_even
cargo test --locked --offline --manifest-path crates/walk-free-algebra/Cargo.toml --all-targets
python3 -m unittest discover -v -s "$d"
python3 "$d/fixtures.py" "$out/fixtures" "$POLYNOMIAL_WORKER"
python3 "$d/compare.py" replay "$out/fixtures" "$POLYNOMIAL_WORKER" "$out/replay.jsonl"
```

For a fresh timing comparison, continue in the same shell. The raw log retains all process records. The summary gives each arm's medians and block totals in ns, along with peak KiB, choices and loss per batch. The grouped CSV includes all ten block totals per group in ms.

```sh
python3 "$d/compare.py" run "$out/fixtures" "$POLYNOMIAL_WORKER" "$out/raw.jsonl"
python3 "$d/compare.py" summarize "$out/fixtures" "$out/raw.jsonl" "$out/tables"
python3 "$d/diagnostics.py" "$out/tables/summary.csv"
```

The original local evidence directory was `/workspace/scratch/walk-free-rust-evidence/gaps`. No S3 benchmark-series entry was made. Timing digests identify this run only.

| Artifact | SHA-256 |
|---|---|
| fixtures/manifest.json | `5fead0c1beabefb06387cf8d282044cf28b47971b2933e608b7bd2ec865b0bc9` |
| break_even | `445c550f1741ff271c9ad610ab8fd3f3481a09d11c50511204b484aa1748a96a` |
| raw.jsonl | `9d0b66492a1da1ecea2301d30f0cc6a8a959f518391863c50ac60763278a8466` |
| replay.jsonl | `bb2181c0c7229366ff59fad29822e2ac102ae51e5264a51a7316a803a9d903e9` |
| tables/summary.csv | `e94bb18c184632d6439658e9e2b5c488b3fe4383ac0cb4a82ff733601b51a271` |
| tables/groups.csv | `9163fbd5d4543b7470cd5ec7d00336dd8945a6ae2a6c80a4ab92b2fec31dab53` |
