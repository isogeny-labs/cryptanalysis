# P-224 signed selected-kernel branch protocol, version 2

## Superseded interpretation

Version 1 is retained at `P224_SIGNED_KERNEL_BRANCH_PROTOCOL.md`, SHA-256
`2857ba82faf1e96cd0009a1a61eca6fee0e36bcacd99119214c965c9a60c3a49`.
Its first execution failed on the keyed `curves` JSON schema.  After repairing
that parser, its second execution failed before any quotient-image receipt
because it interpreted `curves["P-224"].kernel` as the selected quotient
kernel.  That row is the shared P-224/P-256 kernel with generator matrix

```text
[1 0 0 1 0 1]
[0 1 0 2 1 0]
[0 0 1 1 2 2].
```

The P-224 quotient theta engine was constructed with the distinct kernel in
`curves["P-224"].zero_scalar_diagonal_incidence_alternate_kernel`, whose
generator matrix is

```text
[1 0 0 0 0 1]
[0 1 0 1 1 0]
[0 0 1 1 0 1].
```

This is the kernel with zero scalar-diagonal incidence that motivated the
current NIST transfer.  V1 therefore rejected a real input-selection error;
its criteria must not be weakened by accepting merely equivalent generators.

## Corrected bound kernel record

Freeze this V2 protocol before changing the producer.  Use exactly
`curves["P-224"].zero_scalar_diagonal_incidence_alternate_kernel` and require
that it has cardinality 27, is maximal isotropic, Frobenius-stable,
factor-transverse, has an empty `scalar_diagonal_incidence` list, and has the
second matrix above.  Its three encoded generators must equal the three
`P224ThetaEngine.kernel_generators` point triples exactly.  Independently
enumerate all 27 engine elements, require distinct coefficient and point
triples, and directly verify that multiplication by three kills every
coordinate.

The input files and SHA-256 values remain exactly those frozen in V1.  The
parent code revision for this correction is
`7a3a8af55c15099c167c10142b808ce91432e727`.  Neither failed run produced an
admissible kernel-image receipt.

## Unchanged execution and acceptance contract

All remaining V1 requirements are incorporated unchanged:

1. construct a strict exact-source reverse lookup for all 27 elements;
2. directly execute and persist all 27 normalized quotient images of `G+k`
   and require exact equality with the image of `G`;
3. reconstruct the canonical Khuri--Makdisi zero, route all 27 exact inputs to
   it, and verify `0+0=0` and `-0=0`;
4. distinguish the selected nonzero `pi(P)` divisor from zero;
5. reject the transverse `(P_basis,0,0)` input and require its quotient image
   to differ from the selected-kernel fiber;
6. reject deletion of coefficient `(2,2,2)`, substitution of nonzero `pi(P)`
   for zero, and any bound-input digest mutation;
7. write `artifacts/p224_signed_kernel_branch.json` before a failing exit and
   bind every restart receipt to this V2 protocol, the final producer hash,
   and all bound input hashes.

A pass certifies only the exact selected-kernel exceptional branch in a signed
destination backend.  It does not recover or select a generic Tian divisor,
cover any other exceptional chart, prove a global homomorphism, construct the
transpose, verify either multiplier-three composition, or reduce ECDLP
complexity.
