# Follow-up controls for polynomial evaluation

## Factored Hasse table construction

Compare the scalar derivative builder at commit `23236b99a110f0e782e80dbf88af544632521bf9` with an axiswise contraction of the same coefficient tensor. The contraction uses coefficients of `(u + Y)^j`, computed via the Pascal recurrence modulo each CRT prime power. Both builders must agree on metadata and every table entry, on both historical corpora and the nine frozen radius-three grid fixtures. Existing exact output must replay byte-for-byte. A zero polynomial, a sparse layout, and a composite base exercise boundary cases.

The timed comparison uses the same nine polynomials, bases, center limit, and precision. Collect six alternating AB/BA pairs and six scalar/scalar control pairs for construction. The timer includes allocating and releasing both output tables. Keep direct and warm query timings from the same input run. No new randomness is used. The factored builder uses a caller-provided scratch coefficient budget and reports budget exhaustion. Its existing scalar counterpart remains available for sparse and wider layouts.

Record setup time, online time, table payload model, the source revision, and the exact output and timing digests. The experiment succeeds on complete exact parity and measured resource reporting. Faster construction is the tested hypothesis.
