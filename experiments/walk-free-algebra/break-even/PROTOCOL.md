# Held-out break-even experiment

The question is whether compiled integer Horner or a factored Hasse–Taylor table has lower total evaluation time when both use the same public integer polynomial and ordered queries. The previous study measured a single query batch for each shape. This experiment varies the cost of reusing a preprocessed representation.

## Frozen workload

- Dimensions 1, 2, 3, and 4. Two degrees per coordinate by dimension are (13, 41), (7, 19), (5, 11), and (3, 8).
- Both dense tensors and sparse supports. A sparse tensor takes one tenth of the full support, rounded down with at least two terms, including the constant term and top corner. All coefficients are independent draws from {-3, -2, -1, 1, 2, 3}. Both supports use each of the query boxes [-1, 1]^m and [-2, 2]^m.
- Two independent replicate seeds, `0x2d9ce04b950a73d1` and `0x7b089ca6d4362fe5`. Shape-specific and stream-specific seeds are the unsigned big-endian SHA-256 of the exact ASCII text `break-even/v1|{seed:016x}|{dimension}|{degree}|{density}|{radius}|{stream}`, interpreted as a Python integer. `random.Random` from CPython 3.12.14 uses MT19937. Separate streams choose support, coefficients, and queries.
- Query counts 1, 64, 1,024, and 8,192, as prefixes of one sequence per fixture. The sequence uses independent shuffles of the complete coordinate box, cycling once it is exhausted. The timed interface still evaluates each query. Repeated coordinates provide no cached answers to either evaluator.
- One core, 128 MiB process virtual address limit and 45 seconds per invocation for both methods. Taylor uses bases (2,3,5), with a 1,024-center and 65,536-temporary-slot cap. A budget rejection remains in the evidence. The Horner plan also runs within the common process limit.

## Checks and measurements

Generate all 64 held-out instances before running either implementation. The fixture generator uses independent Python integer arithmetic to compute the exact answer for every possible coordinate tuple, with no Rust evaluator involved. A separate native pass checks both Rust methods on every query, in order, against those answers. In each timed subprocess the worker validates a prefix checksum outside the measured interval using the frozen Python answers.

Each fixture has six fresh-process pairs with execution order AB, BA, AB, BA, AB, BA and two fresh-process Horner/Horner pairs. Both arms receive the same fixture bytes and are pinned to the same allowed logical CPU. Measure representation setup after common parsing and polynomial normalization. Measure cumulative warm evaluation and the same wrapping sum over the query prefixes. At each prefix record whole-process peak resident memory from Linux `VmHWM`. The peak includes common input storage, loader memory, and any setup peak. There is no RSS baseline subtraction in the comparison. Record baseline RSS, baseline high-water mark, and the Taylor fixed-width representation model as context. Measure total as setup plus warm evaluation. Console I/O, process launch, verification, and memory sampling are outside the measured intervals.

A clear total-time result for a fixture and query count requires all six paired ratios to favor one arm and a median ratio of at least 1.05 in that direction. The same rule applies to warm time. Anything closer is unresolved. Report where Taylor has a clear win and the first tested count with that win. No extrapolated count is treated as a measured crossover. Peak resident-memory results are descriptive medians of whole-process high-water marks. Repeat-level failures and A/A controls are retained. All outputs and evidence are local exploratory results outside the S3 benchmark series unless separately admitted.
