# Choosing an integer polynomial evaluator before preprocessing

The frozen selector met the [mixed-panel criterion](PROTOCOL.md) on both held-out seeds. Across 672 batches, it used **34.4% less compute time than always compiling Horner** and **56.1% less than always building a factored Hasse–Taylor table**. It finished **1.17% above** the sum obtained by choosing the lower fixed median for each workload in hindsight. The benefit depended on batch size and radius. These are local exploratory CPU observations. [pcc:unverified]

The practical exception is important. For radius two the selector always chose Horner, and every Horner median was lower than its Taylor counterpart. For the unit box, the selector still missed some of the largest savings on sparse polynomials. Use the selector as an opt-in heuristic for this family. There is no evidence here about cryptographic workloads, asymptotic complexity or other machines.

## Matched time and memory

Each workload consists of a polynomial, a coordinate box and a known query count. Each arm ran in six fresh processes, one in each permutation of the three policies. Total includes dispatch, building exactly one representation and evaluating the full batch into an output array. The main statistic sums each workload's median total once. A long batch contributes more wall time than a short one.

| Policy | Sum of medians (ms) | Seed 1 (ms) | Seed 2 (ms) | Median peak (KiB) | Largest observed peak (KiB) |
|---|---:|---:|---:|---:|---:|
| Always Horner | 4,254.17 | 2,161.32 | 2,092.84 | 1,282 | 2,060 |
| Always Taylor | 6,346.84 | 3,202.02 | 3,144.83 | 1,340 | 4,304 |
| Selector | 2,788.93 | 1,414.62 | 1,374.31 | 1,284 | 2,096 |
| Lower fixed median per batch | 2,756.63 | 1,397.78 | 1,358.85 | 1,285 | — |

The last row is a reference calculated from the fixed arms. Its memory column uses the peak of the time winner. Each median peak is the median across workload medians of Linux VmHWM, including parsing, input data, the process image, outputs and setup. Maxima cover all six measured blocks. The selector's median dispatch interval was 140 ns, compared with 60 ns in each fixed arm. The clocks and policy dispatch are common costs, so the 80 ns difference is descriptive.

For dense four-variable degree-seven polynomials at 8,192 queries, both seeds show why the radius matters. With radius one the selector chose Taylor, taking 26.07 and 26.20 ms against Horner's 264.28 and 263.50 ms. With radius two the selector chose Horner. Its peak was 1,994 KiB on both seeds, while the fixed Taylor arm reached median peaks of 4,188 and 4,192 KiB.

## Where the rule lost time

| Queries | Taylor choices / 96 | Horner ms | Taylor ms | Selector ms | Hindsight ms | Misses (clear) | Choice cost ms |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 0 | 1.70 | 248.44 | 1.77 | 1.70 | 0 (0) | 0.00 |
| 64 | 0 | 28.74 | 272.14 | 28.00 | 28.56 | 1 (0) | 0.18 |
| 112 | 12 | 48.03 | 296.25 | 48.69 | 46.42 | 9 (3) | 2.58 |
| 256 | 12 | 108.28 | 359.40 | 87.27 | 88.05 | 5 (2) | 0.15 |
| 512 | 26 | 214.42 | 477.89 | 158.83 | 156.79 | 11 (1) | 0.33 |
| 1,024 | 26 | 427.31 | 712.07 | 291.18 | 292.33 | 6 (5) | 1.18 |
| 8,192 | 26 | 3,425.69 | 3,980.65 | 2,173.18 | 2,142.78 | 8 (8) | 27.41 |

The selector took 4.0% more time than Horner at one query and 1.4% more at 112. At 64 queries it made exactly the same choices as fixed Horner, so the small difference is timing variation. The independently measured selector can even finish below the hindsight reference on a subset. Removing all 8,192-query batches still leaves totals of 615.75 ms for the selector and 828.48 ms for Horner. This last sensitivity check is descriptive.

| Box and support | Horner ms | Taylor ms | Selector ms | Hindsight ms | Misses | Choice cost ms |
|---|---:|---:|---:|---:|---:|---:|
| Radius 1 dense | 1,764.99 | 440.71 | 413.26 | 403.14 | 28 | 9.12 |
| Radius 1 sparse | 353.65 | 287.93 | 237.79 | 217.97 | 12 | 22.71 |
| Radius 2 dense | 1,760.71 | 3,326.81 | 1,764.44 | 1,760.71 | 0 | 0 |
| Radius 2 sparse | 374.82 | 2,291.39 | 373.43 | 374.82 | 0 | 0 |

A **miss** means that the chosen method's fixed median exceeded the other fixed median. The difference is its **choice cost**. Of 40 misses, 19 were clear under the six-pair 5% rule. The other 21 came from the 61 unresolved comparisons. The 22 mistaken Horner choices cost 27.09 ms and the 18 mistaken Taylor choices cost 4.74 ms. The measured gap to hindsight was 32.29 ms, including 31.83 ms of choice cost. The remaining 0.46 ms includes dispatch and process-to-process variation.

At 8,192 queries the same four patterns caused all eight misses across both seeds. Each was clear. All were in the unit box.

| Variables | Degree per axis | Support | Terms | Chosen | Extra fixed time per seed (ms) |
|---:|---:|---|---:|---|---:|
| 4 | 6 | Sparse | 240 | Horner | 7.76 / 7.88 |
| 3 | 8 | Sparse | 72 | Horner | 3.19 / 2.96 |
| 3 | 4 | Dense | 125 | Horner | 1.84 / 2.08 |
| 2 | 6 | Dense | 49 | Taylor | 0.90 / 0.79 |

The largest absolute miss was 7.88 ms on the sparse four-variable case. The largest proportional miss was 46.8% on the sparse three-variable case. The two sparse patterns at 8,192 queries account for 68.5% of the entire choice cost. A next test could distinguish small dense supports from sparse supports with larger exponent gaps. That test needs another held-out panel.

## Timing variability and exactness

Each block sums one timing per arm per workload, in milliseconds. The permutation is the within-workload order. H denotes Horner, T denotes Taylor and S denotes the selector.

| Order | H | T | S |
|---|---:|---:|---:|
| HTS | 4,340.19 | 6,510.56 | 2,880.77 |
| HST | 4,325.87 | 6,432.43 | 2,805.35 |
| THS | 4,294.70 | 6,540.99 | 2,840.03 |
| TSH | 4,310.15 | 6,525.81 | 2,844.22 |
| SHT | 4,354.84 | 6,398.47 | 2,836.65 |
| STH | 4,294.14 | 6,461.62 | 2,865.80 |

Across the six paired panel totals, Horner/selector ranged from 1.498 to 1.542 and Taylor/selector from 2.255 to 2.303. These six blocks reuse the same two seeds. The 1,344 additional Horner/Horner controls had a median larger/smaller ratio of 1.022, a 95th percentile of 1.546 and a maximum of 10.97. All observations were retained. The host was shared and the CPU was pinned without physical isolation. Small differences, especially between the selector and the method it chose, warrant caution. These timings have no Tier 0 or Tier 1 standing.

All 14,784 worker invocations completed, including controls. Each compared every output in order against the separate Python arbitrary-precision monomial sum after timing. The 975,456 query positions across batches include overlapping prefixes and repeated coordinates. Repetitions across workers produced 21,460,032 output checks. A negative control with two wrong answers whose errors cancel in the checksum failed in all three arms as expected.

A fresh generation reproduced all fixture bytes. One further invocation per arm and batch checked 2,926,368 outputs, with identical choices and answer traces. Both CSVs regenerated byte-for-byte from the original raw events. This is a local replay of the recorded experiment. No external verifier signed the results.

## Replay

The [protocol](PROTOCOL.md) fixes the rule, fresh seeds, sampling, budgets and analysis. Source for timing was `2a8048901a1bcdaef8ca899081341faf699e550b`. The [replay](replay.py) and [trace digest](ROUTES.sha256) were added afterward. The worker ran on Linux x86-64, AMD EPYC 9V74 logical CPU 0, Rust 1.87.0 and CPython 3.12.14. Limits were 128 MiB virtual address space and 45 seconds per process. No S3 admission or benchmark-series entry was made.

From the repository root on Linux, use a fresh output directory. Follow the repository's checkpoint rule before experiments.

```sh
set -eu
out="$(mktemp -d)"
d=experiments/walk-free-algebra/selector
export CARGO_TARGET_DIR="$out/target" PYTHONDONTWRITEBYTECODE=1
export POLYNOMIAL_WORKER="$CARGO_TARGET_DIR/release/break_even"
cargo build --locked --offline --release --manifest-path crates/walk-free-algebra/Cargo.toml --bin break_even
python3 -m unittest discover -v -s "$d"
python3 "$d/panel.py" generate "$out/fixtures"
python3 "$d/replay.py" "$out/fixtures" "$POLYNOMIAL_WORKER" "$out/routes.tsv"
```

For new timings, continue in the same shell. The summary stores the three arm medians and all six block totals per batch in nanoseconds. The aggregate adds all 48 dimension, degree, support and radius combinations. The raw stream retains the worker output, process status, invocation order, input digest, CPU, software versions and worker digest.

```sh
python3 "$d/panel.py" run "$out/fixtures" "$POLYNOMIAL_WORKER" "$out/raw.jsonl"
python3 "$d/panel.py" summarize "$out/fixtures" "$out/raw.jsonl" "$out/summary.csv"
python3 "$d/aggregate.py" "$out/summary.csv" "$out/groups.csv"
```

Original evidence is in `/workspace/scratch/walk-free-rust-evidence/selector` on the experiment host. The input and route digests are portable. The worker and timing digests identify this run only.

| File | SHA-256 |
|---|---|
| fixtures/manifest.json | `620170c7cffe575a0b4ceb333e40acad8791892145b990289eca7cb199c22309` |
| routes.tsv | `a82817194de1ee7fee287c330b3e940883383017f64ab8017036572c07c4ef5f` |
| break_even | `0d771980b8f78e096097245805ef7e543785954ac38810e09895affcce7637ff` |
| raw.jsonl | `bca48770d2f0a6e6cb4bcd1d28d9fc6cb03eacb471fc0a9b02767585efdd6bb5` |
| summary.csv | `f343bdb3deff0e8252af7f14564670d9d08235d4dde2c6c49f18378ac4b29d74` |
| groups.csv | `b6fa569bf946ef7846061adc26afbae24030b16bda9ed90662b5a8c86b4c41af` |
