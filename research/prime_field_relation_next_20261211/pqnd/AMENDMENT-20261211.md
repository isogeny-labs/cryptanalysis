# Pre-outcome amendment: exact revolving-door implementation

Date: 2026-12-11. No successor decoder panel, holdout fixture, or measured cost
outcome has been produced. This amendment repairs only the Gray schedule
specification before implementation outcomes.

The recursive order sketched in `PROTOCOL.md` candidate R step 2 has an invalid
boundary orientation at larger `n` and is withdrawn before use. Replace it with
Knuth's revolving-door switch algorithm R3--R5, as implemented by Sage
`sage.combinat.gray_codes.combinations` (source consulted at
`https://raw.githubusercontent.com/sagemath/sage/develop/src/sage/combinat/gray_codes.py`).
The initial combination is `(0,...,k)` with sentinel `B`; the odd/even switch
rules generate every `(k+1)`-subset exactly once and every transition removes
one element and adds one. The seeded Fisher--Yates column-label permutation is
unchanged. The proposed forward/reverse direction draw is removed because the
switch rule is traversed forward only; this avoids storing or reversing the full
schedule. PRNG accounting therefore covers exactly the `B` Fisher--Yates draws.

The same pre-outcome accounting review also makes the child-seed KDF explicit:
every seeded decode (original PQND, Gray fresh, pivot reuse, and projective
Stern) charges one BLAKE3 KDF block in `prng_blake3_blocks`, in addition to all
stream refill blocks and uniform draws. Exhaustive search has no seed KDF. This
changes no field operation, fixture, schedule, or parent A count.

A Rust unit control must check, for every `1 <= k <= n < 10`, exact coverage of
`binomial(n,k)` distinct subsets, one departure and one arrival per transition,
and termination after the final subset. The same control checks the state used
by both Gray fresh and pivot-reuse decoders. All other protocol parameters,
cost terms, correctness gates, holdout cells/seeds, and stop rules are unchanged.
This is a pre-outcome repair, not a post-outcome schedule selection. All future
results remain `[pcc:unverified]`.
