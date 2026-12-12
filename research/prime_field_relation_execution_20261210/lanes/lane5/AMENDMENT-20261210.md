# Pre-outcome amendment: exact fixture prime and enumeration

Date: 2026-12-10, before any fixture or decoder outcome.

The frozen protocol's deterministic curve search began at `p=1009`. Before
running it, a desk calculation showed that the largest cell has
`binom(18,4)=3060` possible planted-weight circuits. At that small prime, the
random-base order of magnitude of several alternative circuits per target would
make the requirement of four unique circuits on one admitted base unlikely to
succeed within 512 attempts. This is a fixture-admission feasibility issue, not
a decoder outcome.

The protocol is therefore amended before execution to begin the same prime-order
curve search at `p=1000003`, the exact prime used by
`crypto:research/prime_field_ic_lab_20261205/notes/frob_test.sage`. Subsequent
candidate primes remain increasing. Point enumeration uses exact Tonelli--Shanks
square roots with naive small-prime unit controls instead of a quadratic scan.
No panel cell, replicate, target count, seed, prediction, decoder, accounting
rule, uniqueness gate, rank gate, or stop condition changes. The larger prime
also matches the published exact Wronskian fixture more directly.

The amended protocol and this note are checkpointed before fixture generation.
