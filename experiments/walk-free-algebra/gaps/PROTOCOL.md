# Does exponent spacing justify a scan before choosing an evaluator?

## Question and locked rules

The [previous panel](../selector/REPORT.md) suggested a test on long sparse batches in the unit box. We compare two possible explanations. Exponent gaps might distinguish supports where a Horner plan is expensive. Alternatively, simply lowering the threshold for Taylor might capture the same benefit. All observations are exploratory local CPU measurements. [pcc:unverified]

Keep the original Rust `suggest_method` (B) at `c5ca41247699abc3a495fa6a443431ffec9d9e9a` unchanged. H and T always use compiled Horner and factored Hasse–Taylor respectively. Both alternatives consult B first and keep it outside these candidate bands. Require B to choose H and all radii to be one.

| Dimension | Nonzero terms after normalization | Minimum queries |
|---:|---:|---:|
| 3 | 64–127 | 1,024 |
| 4 | 200–399 | 2,048 |

The threshold-only control C chooses T in the band. The gap rule G scans the sorted exponent vectors in the band and chooses T if at least ceil(terms / 3) Horner scale exponents exceed one. For every variable and fixed prefix of earlier exponents, count differences between consecutive distinct exponents and the difference between zero and the lowest exponent. Each scale counts once. The score ignores coefficient cancellations, input zeros and the magnitude beyond two. It is a structural proxy. Only G pays for this scan in timed runs. Build only one plan and do not cache results.

## Inputs

Freeze the seed panel, score, comparison and all fixture hashes before timing. Study `horner-gaps/v1` uses three independent 64-bit master seeds in order, `5e16b90c7a43d821`, `afa0327d1884c65e`, `1936be7245d0ca8f`. CPython 3.12.14 MT19937 uses the full unsigned big-endian SHA-256 of ASCII `horner-gaps/v1|{seed:016x}|{dimension}|{degree}|{terms}|{radius}|{purpose}`. Record distinct stream digests once per group. All layouts of a group intentionally share the ordered coefficient vector and query order. All policies and repetitions use identical fixture bytes.

Use four equally sized sparse supports per unit-box group. The (dimension, degree per axis, term count) triples are (3,8,72), (4,6,240), (3,10,90) and (4,7,300). The first two are the earlier costly shapes. Each support includes both opposite corners so coordinate maxima and total degree agree.

- **Adjacent and spaced** share exactly terms / 3 distinct prefixes of length dimension minus one. Include the first and last lexicographic prefixes and sample the rest without replacement from the interior (`prefixes`). In each prefix use last exponents (0,1,2) for adjacent, except (degree−2, degree−1, degree) on the last prefix. For spaced use (0, floor(degree / 2), degree). This holds the branching structure of the compiled Horner tree fixed.
- **Compact** takes the first terms−1 entries of the full lexicographic tensor and the top corner. **Uniform** samples the interior without replacement (`uniform`) and adds both corners.
- Add uniform radius-two controls on both earlier shapes, unit-box fully dense controls on both earlier shapes, and two dense unit-box controls inside the bands (three variables of degree four and four of degree three).
- Draw coefficients in lexicographic order from ±1, ±2, ±3 (`coefficients`). Independently shuffle complete cycles of the coordinate box (`queries`). Take 1, 256, 1,024, 2,048 and 8,192 queries as prefixes. This gives 66 fixtures and 330 batches. Use the existing independent Python arbitrary-precision sum of monomials on every point. Check every result of every process against those answers outside the clock.

## Matched timing and decision criteria

Each batch uses ten blocks of five fresh release Rust processes. With H,T,B,C,G indexed 0 through 4, add each offset 0 through 4 modulo five to (0,1,4,2,3) then run each sequence and its reverse. Each arm appears twice per position, and every ordered neighbor pair appears twice. Add a B/B noise pair per batch. Use the first allowed logical CPU, one thread, RLIMIT_AS 128 MiB, 45 seconds per worker, Taylor bases (2,3,5), 1,024 centers and 65,536 temporary slots. Keep all process statuses. Reject incomplete comparisons. No data-dependent retries or tuning.

Reuse the batch worker's continuous clock from dispatch through compilation and output writes. Parsing and canonicalization, reserving output, checks, process startup and memory sampling are outside the timer. Record dispatch including feature extraction, setup, evaluation, total and whole-process Linux VmHWM. The score printed by a separate untimed inspection is never supplied to a selector. The table of expected routes and oracle data is pinned before timing.

Within a workload use medians of ten observations. The hindsight reference is the smaller fixed median (H on ties). A policy's choice loss is its chosen fixed median minus that reference. Record the signed gap from each policy's own total median to hindsight separately. Count positive choice losses as misses. Label a fixed winner clear only if all ten pairs favor it and the median of winner-relative ratios (loser/winner) is at least 1.05.

The primary comparison sums medians once per eligible sparse unit-box batch (60 batches across all seeds). Test G against B and C separately. Require at least 5% less summed total time, lower total on every seed, and lower summed choice loss for a favorable comparison. Evidence for the added gap scan requires both comparisons to pass. Report null or adverse results, all-panel outcomes, six or more repeated block contrasts, B/B noise, support, dimension, batch size, decision cost and memory. Compare adjacent and spaced directly at matched shapes. The secondary dense controls can expose shared mistakes. Reproduction requires bit-identical fixture bytes, scores, routing and mathematical outputs. Wall times and memory may vary. No isolated performance or generalization claim is intended.

### Pre-timing count correction, 2026-12-12

The parenthetical estimate of 60 above omitted a factor of two. The eligibility rule defines **120** primary batches. There are three seeds, four sparse layouts and two shapes in each dimension. Three-variable cases have three eligible counts and four-variable cases have two. Thus 3 × 4 × (2 × 3 + 2 × 2) = 120. This correction precedes fixture generation and all timing. The shapes, thresholds, outcome criteria and 330 total batches are unchanged.
