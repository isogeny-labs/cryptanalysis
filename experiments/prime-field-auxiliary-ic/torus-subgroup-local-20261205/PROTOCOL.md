# Local auxiliary factor-base comparison

The finite comparison uses only synthetic curves over Mersenne toy fields
of sizes 127, 8191, and 131071. Use depths (3,4), (4,5), and (5,6),
respectively, with five fixed replicates each. On F127 use the existing
curve with a=2 and b=51. On the other fields use the first nonsingular
curve with a=2 and b in 1..=128 whose order is prime, determined by exact
point counting. The auxiliary source is y²=x³+x. Use its first
canonical affine point of exact order p+1 as the coset representative.

Each replicate samples 2048 affine targets uniformly with replacement
using SplitMix64 on the enumerated point list. Sample the target stream
once and share it across arms. Use all 108 affine targets for the F127
coverage control. The seed file names target, random-base, and both
subsampling streams separately.

## Same-base comparison

Use the actual norm-one subgroup circuit with Backend::Auto. Use
direct_control on the same prepared factor base. Assert identical
ordered representatives and identical per-target decomposition existence.
For both m=2 and m=4, time two runs per arm in ABBA or BAAB order,
alternating by replicate. Record original torus preparation and incremental
direct conversion separately. Both share the torus preparation. Measure
workspace construction plus one priming query separately from the warm
2048-query batch. Replay every returned signed sum against its target
using the curve's checked group operation, after timing. Use the spread
between the paired direct timings as a local noise check.

The four-summand implementation uses a common signed-pair workspace
regardless of the encoding. Its priming interval includes lazy pair-table
construction. The comparison is a check on that common path.

## Coverage comparison

Match the number of retained columns to the smaller of the torus and Vélu
bases in each field/depth pair. Uniformly subsample structured bases if
needed. Sample the random base independently at that same size. Use the
same direct decomposition path for all three bases, at m=2 and m=4.
Report the fraction of queries with a decomposition. Time each original
base preparation and each conversion to matched columns. Point counting
and the fixed target corpus are shared fixture setup, reported separately.
Auxiliary source search is charged to the Vélu preparation.

## Execution and interpretation

Use the release native Rust library and a single allowed CPU. Keep exact
raw CSV, ordered targets, base columns, and returned signed witnesses.
Repeat the full panel and compare those data exactly, excluding timing.
Report paired median ratios and coverage counts. These are exploratory
local observations on toy groups. No Pollard rho comparison, end-to-end
ECDLP timing, or asymptotic estimate is part of this run.

Seed derivation takes the first eight SHA-256 digest bytes as a big-endian
u64. The input is master bytes `2d7b06f14e85a9c3582fd671be04f39c`, one zero byte, and
ASCII `ca-aux-local/v1/<p>/<depth>/<replicate>/<phase>`.
