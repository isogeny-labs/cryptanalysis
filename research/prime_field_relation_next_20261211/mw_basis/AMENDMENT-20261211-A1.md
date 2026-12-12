# Pre-outcome amendment A1 — actual infinity fibre and general Shioda corrections

Frozen before any enumeration, group-law, lattice, specialization, or scalar
outcome. This amends `PROTOCOL.md`; it does not relax any promotion gate.

Static degree analysis shows that the original all-`I_1`/smooth-infinity E8 route
cannot be assumed for this interpolation. If the finite discriminant has degree
6, minimality at infinity uses `v=1/u`, `X=v^2 x`, `Y=v^3 y`, giving

```
A_inf = v^2 (4+10v)
B_inf = v^4 (36+4v+7v^2)
ord_v(Delta_inf) = 6.
```

The infinity fibre must therefore be classified explicitly; the predicted type
is `I_0*`, not smooth. The experiment must compute and retain the orders of
`c4`, `c6`, and `Delta` and accept `I_0*` only under the standard matching
minimal-model criteria.

For six finite `I_1` fibres and one `I_0*` fibre, Shioda–Tate gives geometric
rank at most 4. The basis certificate is amended accordingly: four independent
sections, exact height Gram determinant `1/4`, and integral coordinates for every
enumerated section are required for a full geometric/arithmetic MW basis. This
uses unimodularity of the rational elliptic surface's NS lattice, triviality of
the trivial-lattice determinant factor `det(U+D_4)=4`, and the proved torsion
bound below. Any other rank or determinant leaves the basis uncertified.

Heights must include the infinity correction. For an arbitrary section written
with rational-function coordinates, compute `(P.O)` from finite and infinite
poles of `x`, and compute the infinity component by reduction in the minimal
`v`-model. Under `I_0*`, identity-component sections have correction 0 and each
nonidentity simple component has correction 1. The component of a difference is
computed by exact group arithmetic, so pair corrections require no guessed
component labels. Heights are then obtained by exact polarization
`<P,Q>=(h(P+Q)-h(P)-h(Q))/2`; naive degree polarization alone is not accepted.
As a control, directly computed finite/infinity intersections may be compared,
but are not required for the primary Gram.

Nonidentity torsion is excluded within this certified fibre configuration:
integral or nonintegral sections satisfy `(P.O)>=0`, the sole possible local
correction is at most 1, and hence `h(P)=2+2(P.O)-contr_inf(P)>=1`, whereas
nonidentity torsion would have height 0. If the fibre certificate fails, this
torsion argument and the determinant certificate are both invalid.

All original target-independence, arbitrary-public specialization,
coordinate-only recovery, no-planted-relation, height-window, resource, and
reporting requirements remain unchanged. The height window still covers all
integral sections of the frozen degree shape; under the valid `I_0*` certificate
these have heights 1 or 2 when `(P.O)=0`.
