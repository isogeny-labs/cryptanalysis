# Selecting an evaluator before compiling a batch

**Question.** Can a cheap decision reduce total compute time over a fixed mix of ordinary integer polynomial workloads? The hypothesis is that routing large batches in the unit box to Taylor can pay for mistakes near the crossover. A competing hypothesis is that ignoring gaps and coefficient magnitudes makes the mistakes more expensive than the savings. This is an exploratory CPU experiment, outside the benchmark series.

## Decision frozen before timing

Use only the prior [broad and refinement measurements](../break-even/REPORT.md) to set thresholds. Their summary SHA-256 digests start with `9a56df1cbc7f` and `fea2194f7435`. All clear Taylor total wins were at radius one. The two large dense shapes first clearly favored Taylor at 96 and 112 queries. The sparse 40, 172 and 656 term cases and the dense univariate 42 term case suggested waiting for larger batches. These observations motivate a hand-chosen approximation, with no fitted coefficients or runtime calibration.

Use Horner unless every axis has radius one. In the unit box use Taylor when the normalized nonzero term count reaches the applicable threshold. A dash means always Horner.

| Variables | <112 queries | 112–511 | ≥512 |
|---|---:|---:|---:|
| 1 | – | – | 40 |
| 2 | – | 128 | 40 |
| 3 | – | 200 | 128 |
| 4 | – | 1,024 | 400 |

Use Horner for other dimensions. The selector reads only existing metadata and at most four radii. Compile just the chosen representation. No speculative builds, retries with another method, or answer caching. Freeze source, thresholds, manifest and analysis before collecting any timings.

## Held-out panel and replay

Study `selector/v1` reuses the unmodified [break-even generator and Python integer oracle](../break-even/study.py) at commit `7bfc971172e255d5a8a7f1f7af3cd5a10eb7bfea`. The two independent 64-bit master seeds in replicate order are `d4293ec73a1b50f6` and `6751cf20398fba42`. No earlier seeds or degrees in the same dimension are used. For dimensions 1 through 4, use per-axis degrees (31,39,47), (6,10,20), (4,8,12), (4,6,7) respectively. Cross each with dense and sparse support and radii 1 and 2. Each of the 96 cases uses prefixes 1, 64, 112, 256, 512, 1,024 and 8,192. Each prefix is a new batch with a known length, for 672 workloads.

CPython 3.12.14 MT19937 is initialized with the full SHA-256 of ASCII `break-even/v1|{seed:016x}|{dimension}|{degree}|{density}|{radius}|{purpose}` interpreted as an unsigned big-endian integer. Record digests for support (sparse only), coefficients and queries in the generated manifest. Dense support is full. Sparse keeps the corners and samples the interior of the lexicographic list without replacement for max(2, floor(10% of all terms)) total. Coefficients are uniform on ±1, ±2, ±3. Each query cycle independently shuffles the full integer box. The Python oracle sums monomials using arbitrary-precision integers for every point. Hash the common fixture including answers and order. Replay requires identical manifests, answers and routing, while timings and RSS may vary.

## Matched measurements

Run the three arms in all six permutations of Horner, Taylor and selector in that order of enumeration, using a fresh single-threaded release Rust worker per arm and prefix. Then run two extra Horner/Horner pairs per workload as noise controls. No randomized schedule. Pin every subprocess to the first allowed logical CPU with RLIMIT_AS 128 MiB and a 45 s timeout. Taylor uses bases (2,3,5), 1,024 centers and 65,536 temporary slots. Log all invocations including failures. No timing verdict on incomplete data.

Common parsing and polynomial normalization, reserving the common output array, process launch, sampling memory and checking results are outside the clock. Start before dispatch, split after dispatch and after compilation, then time all queries including writing each output. Charge the full continuous interval to each arm, including dispatch and both intermediate clock reads. Compare **every** output from **every** subprocess in order against the Python answers after the timer. Record whole-process Linux VmHWM in KiB, including inputs, outputs and setup. Do not subtract a baseline. Keep the compiled representation live through the last query.

Use each arm's median of six totals per workload. Define the hindsight reference as the lesser fixed median (Horner breaks ties), with the associated arm's median peak. A wrong choice costs the selected fixed median minus that minimum. Count only positive costs as misses. Separately compare actual selector median to hindsight, including overhead and noise. Label a fixed result clear only when all six paired ratios favor one method and the median ratio in that direction is at least 1.05. Keep ambiguous rows and distinguish clear misses. Report paired ratios and A/A dispersion.

Primary comparison sums medians once per workload. Call the mixed panel favorable only if the selector sum is at least 5% below **both** fixed sums and lower than each fixed sum for each seed separately. Also give the six paired panel totals, results by prefix, shape and radius, worst penalties, failures to improve, selection time, and peak memory. The panel total weights slow workloads heavily. It does not estimate a deployment workload distribution. Never tune on the held-out timings.
