# P-224 signed selected-kernel branch protocol, version 3

## Retained V2 execution boundary

V2 is retained at `P224_SIGNED_KERNEL_BRANCH_PROTOCOL_V2.md`, SHA-256
`d25a3534e43ddd6d1cf43b98a0ed5454e91878e0bd5324ece65c35a2b60f2856`.
The corrected V2 producer has SHA-256
`fcd7cf8738101ad3d267b054c4f7316538066c20ab90dc07a0f5a04c600f6a00`
and receipt-state SHA-256
`11b74c03dc6d66ebda48f17db4f2ab98d7c10e04c288fd7a5f5978425b794173`.

That execution produced all 27 preregistered direct quotient-fiber receipts.
Every row has exact normalized image digest
`c10f3c1160ac070186bdbf804d0833c75101f637d084c8ba21a95f50ab3d3007`.
It then executed the two destination zero laws in 675.246803462 seconds.  The
ordinary Khuri--Makdisi backend returned
`model.equal(0+0,0) = true` and `model.equal(-0,0) = true`.

The V2 producer nevertheless rejected the run because its finalizer also
required the 14-space matrix digests of `0+0` and `-0` to equal the matrix
digest of the base-space representative.  That condition was not in V1 or V2.
Khuri--Makdisi classes can have different matrix representatives; the
backend's exact class-equality predicate is the registered group-law check.
The differing matrix digests are retained as diagnostics, not failures.

## Restart-safe admission

Freeze V3 before changing the producer.  V3 may admit only receipts with the
exact V2 producer and state hashes above.  For each of the 27 kernel receipts,
recompute the coefficient triple and source-product digest from the current
bound inputs, recompute the generic base image, and require the saved image
digest and exact-equality flag to match.  For the zero-law receipt, require its
exact label/state, both true backend equality flags, and retain both resulting
matrix digests.  No other V2 receipt or state is admissible.

All current bound input hashes remain those in V1 and V2.  All source-kernel,
destination-zero, transverse-input, missing-entry, wrong-output, and
bound-digest criteria remain unchanged.  The transverse quotient image was not
computed before the V2 finalizer failed and must execute freshly under V3.

The corrected finalizer passes the zero laws exactly when the two ordinary
backend equality flags are true.  It must not require equality of noncanonical
matrix encodings.  A unit control must show that true class equalities with
different diagnostic matrix digests pass, while either false equality fails.

## Claim boundary

A pass certifies only the exact selected-kernel exceptional branch in the
signed Khuri--Makdisi backend.  It does not recover or select a generic Tian
divisor, cover other exceptional charts, establish a global homomorphism,
construct `pi^dagger`, verify `pi^dagger*pi=[3]`, or reduce ECDLP complexity.
