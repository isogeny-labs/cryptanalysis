# P-224 signed selected-kernel branch protocol

## Status and objective

Freeze this protocol before implementing or executing the producer.  The goal
is to close one finite exceptional branch of the P-224 correspondence: every
element of the already selected order-27 source kernel must be recognized from
its exact source point and sent to the actual Khuri--Makdisi identity.  This is
not a generic signed Tian lift, a homomorphism proof off the kernel, a
polarized transpose, either multiplier-three composition, or a DLP reduction.

The parent revision is merge commit `faba88385dae35e02f71445c7d8fde722603128f`.
The bound inputs are:

| input | SHA-256 |
| --- | --- |
| `src/finite_field_theta.py` | `bf5566e3ccce6ea7667f0e2ea3f95021f49f096ed1b387bb2800fc5a5bf60df4` |
| `artifacts/evidence.json` | `09e9574645c8a3598309ad0abdab747e112d2bd694861f6fac13931cd2c1e9e7` |
| `artifacts/p224_destination_weil_bridge.json` | `84e735cbe747a38d2948f810051eb6faaa921412f84bc07ea3f294376d768c84` |
| `artifacts/p224_point_map_status.json` | `0079bd48265b99fb5ae5a0f8a1a7994eac2ec7cd3c31eaf9c57e77ee0d5ae3a1` |
| `artifacts/p224_jacobian_km.json` | `7ae8c8ce25af2fd15031b96b4cc091fb9efa41d3131eace2a34501092a154928` |
| `artifacts/p224_additive_root_p.json` | `9f428e22deb85b793f998a1429451070496749a494cb1bb18cdb1056c3e0279e` |
| `artifacts/p224_signed_orientation.json` | `d65b5be555ccd27f79015e1a6e1292bb14c9659a26d56d5c9dfce228c32456c6` |
| `artifacts/p224_rational_translated_atlas.json` | `3f948b5cd80c13f6054c576c5f1240c66c0854e1a165a3bd8e43156562f383ce` |

## Exact source kernel

Instantiate `P224ThetaEngine` and use its coefficient order
`(a,b,c) in F_3^3`.  Independently read the P-224 kernel record from
`artifacts/evidence.json`.  Require:

1. the retained kernel certificate has cardinality 27, is killed by three,
   maximal isotropic, Frobenius-stable, and has three trivial factor
   intersections;
2. the three engine generators agree exactly with the three retained encoded
   generators;
3. all 27 coefficient triples and all 27 source point triples are distinct;
4. direct elliptic arithmetic kills every coordinate of every enumerated
   source point by three.

Canonicalize a source point triple by encoding each affine coordinate in the
engine field and using an explicit infinity marker.  Build a reverse table
from that encoding to the coefficient triple.  The signed kernel branch is a
strict lookup in this table and returns the destination zero only on a hit.

## Complete quotient-fiber execution

Let `G` be the engine's frozen generic source argument and let `K_G` be its
normalized 64-coordinate quotient Kummer image.  For every one of the 27
kernel elements `k`, execute the quotient map on `G+k` and require exact
coordinate equality with `K_G`.  Record the coefficient triple, canonical
source digest, and image digest for every row.  No generator-only extrapolation
is accepted by this protocol.

## Signed destination zero

Decode the destination bridge's canonical origin divisor and reconstruct its
degree-eight Khuri--Makdisi base space.  Require:

1. the backend zero has rank 14 and equals the canonical-origin divisor space;
2. every strict source-kernel lookup returns that exact zero matrix;
3. `0+0=0` and `-0=0` in the ordinary backend;
4. the selected nonzero `pi(P)` divisor from the bound orientation/root
   artifacts is not equal to zero.

The kernel branch may use the exact equality lookup because its domain is the
finite selected kernel.  It must not claim to evaluate a generic source point.

## Mandatory negative controls

All controls are fixed before execution:

1. the transverse 3-torsion source point `(P_basis,0,0)` is absent from the
   reverse kernel table, is rejected by the signed branch, and its quotient
   Kummer image at `G+(P_basis,0,0)` differs from `K_G`;
2. deleting coefficient `(2,2,2)` makes the table incomplete and must fail the
   27-element coverage finalizer;
3. replacing the branch output by the selected nonzero `pi(P)` space must fail
   exact equality with the backend zero;
4. changing one bound input digest must fail before engine or Jacobian
   construction.

## Pass, persistence, and claim boundary

Write `artifacts/p224_signed_kernel_branch.json` before a failing exit.  Pass
only if all 27 direct quotient-fiber rows, all 27 signed zero lookups, both
ordinary zero laws, all bound-input checks, and all four negative controls
pass.  Record phase and total wall times.

A pass certifies only the exact selected-kernel exceptional branch in a signed
destination backend.  It does not recover either member of a generic Tian
`{D,-D}` pair from source coordinates, select the generic sign, cover any
other exceptional or addition chart, prove global homomorphism behavior,
construct `pi^dagger`, verify `pi^dagger*pi=[3]`, or change ECDLP complexity.
