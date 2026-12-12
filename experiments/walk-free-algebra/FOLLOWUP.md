# Follow-up controls for polynomial evaluation

- [Factored Hasse construction results](FACTORED-RESULTS.md)
- [Last-use circuit schedule results](SCHEDULE-RESULTS.md)
- [Compiled multivariate Horner results](HORNER-RESULTS.md)
- [Mixed-radix interval packing results](PACKING-RESULTS.md)
- [Held-out Horner/Taylor break-even results](break-even/REPORT.md)
- [Choosing an evaluator on fresh polynomial batches](selector/REPORT.md)
- [Measuring exponent gaps on matched sparse supports](gaps/REPORT.md)

From the repository root, run `bash experiments/walk-free-algebra/verify.sh`. The verifier creates a unique output directory, regenerates the Python inputs, checks their hash, validates the Rust crate, and checks two exact native replays against the pinned output hash. It does not run timed comparisons. Use the optional output-parent argument to retain evidence at a specific location.

## Factored Hasse table construction

Compare the scalar derivative builder at commit `23236b99a110f0e782e80dbf88af544632521bf9` with an axiswise contraction of the same coefficient tensor. The contraction uses coefficients of `(u + Y)^j`, computed via the Pascal recurrence modulo each CRT prime power. Both builders must agree on metadata and every table entry, on both historical corpora and the nine frozen radius-three grid fixtures. Existing exact output must replay byte-for-byte. A zero polynomial, a sparse layout, and a composite base exercise boundary cases.

The timed comparison uses the same nine polynomials, bases, center limit, and precision. Collect six alternating AB/BA pairs and six scalar/scalar control pairs for construction. The timer includes allocating and releasing both output tables. Keep direct and warm query timings from the same input run. No new randomness is used. The factored builder uses a caller-provided scratch coefficient budget and reports budget exhaustion. Its existing scalar counterpart remains available for sparse and wider layouts.

Record setup time, online time, table payload model, the source revision, and the exact output and timing digests. The experiment succeeds on complete exact parity and measured resource reporting. Faster construction is the tested hypothesis.

## Last-use product circuit working storage

Compile the existing balanced shared product DAG into a topological program that reuses a value slot after its final read. Retain all requested outputs until result collection. Instructions read their operands before writing the destination, so a multiplication can overwrite its final-use input. The schedule changes value storage and instruction metadata while preserving the arithmetic operations.

Use the same three factor patterns at degrees through 64 and through 128 over the field of order 257. Compare the scheduled evaluator against both full-retention evaluation and dense Horner at every field element. Test repeated operands, duplicate outputs, empty products, and an empty output list. Add a scheduled-slot record per fixture and check that removing the added records recovers the prior exact output byte-for-byte. Separately report working value slots and persistent instruction bytes. No randomness is introduced.

Time six alternating warm A/B pairs over all inputs per fixture and six A/A controls. Record schedule construction separately. Report the exact output and raw timing digests. Success requires exact parity, measured costs, and explicit slot and metadata accounting.

## Compiled multivariate Horner baseline

Compile the existing canonical sparse coefficient lists into a tree grouped by variable and descending exponent. Use exponent gaps in the Horner recurrence and checked signed arithmetic. Compare every historical fixed and answer-dependent query and every extended dense grid query against direct checked evaluation and the exact Taylor table. Add sparse gap cases on the complete radius-two integer grids:

| Variables | Terms as (exponents, coefficient) |
|---:|---|
| 2 | ((0,0), -3), ((1,11), 7), ((19,0), -2), ((17,15), 5) |
| 3 | ((0,0,0), 11), ((25,0,5), -3), ((4,21,0), 7), ((0,3,18), -6), ((1,1,0), 2) |

Use the existing center budget and bases (2,3,5) for the Taylor references. The sparse fixture table can use scalar construction, since the compiled Horner arm does not require a rectangular tensor. Measure six alternating direct/Horner and six alternating Horner/Taylor warm pairs, six direct A/A pairs, and six Horner compilation samples. Each arm evaluates the same ordered queries and reduces the same answers. Additional regression checks cover exponent gaps at zero and negative inputs, checked overflow, dimension failures, and the empty-variable constant. The previous exact replay must remain unchanged after filtering the new sparse rows.

## Mixed-radix CRT packing

For each of the 576 historical four-value words, use the input-specific absolute coefficient-sum bound evaluated on the absolute query coordinates. Compare the mixed product of the four interval widths with a common width based on the largest of those four bounds. Record the exact packed bit width and the minimum precision for the common CRT bases (2,3,5) under both encodings. Bounds and bases are predeclared public data, and range metadata and the cost of deriving it are outside the word-width metric.

Check that per-lane intervals reconstruct every original value. Compute the residues by modular Horner encoding of the individual lanes, then recover the word with CRT and decode. Invalid endpoints, an undersized CRT product, singleton intervals, and checked overflow have unit controls. Exact output must replay byte-for-byte after appending the new rows, and filtering the mixed-radix rows must recover the prior run unchanged. This is an exact size and correctness comparison without timing claims.
