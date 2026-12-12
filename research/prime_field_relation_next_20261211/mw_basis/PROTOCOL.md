# Lane 9b successor frozen protocol — certified low-height MW basis and target link

Study id: `LANE9B-MW-BASIS-20261211`. Frozen 2026-12-11 before any enumeration,
group-law, lattice, specialization, or scalar-recovery outcome is computed.
Base commit: `4243f4d4080ea2eba3ee2d27eeb45791501ba3df`.
All producer-side results are `[pcc:unverified]`; no PCC claim is authorized.
Pre-outcome amendment `AMENDMENT-20261211-A1.md` replaces the smooth-infinity/E8
assumption with an explicit infinity-fibre classification and, for the predicted
`I_0*` case, a rank-4/determinant-`1/4` certificate with exact local corrections.

## Exact question and non-substitution rule

For the lane 9b coordinate-only interpolation, compute a certified low-height
Mordell–Weil (MW) basis and test whether its exact relations give an independent
target-link relation. Promotion requires all of:

1. a certified basis, with exact height Gram matrix, rank/saturation certificate,
   and explicit coefficient and height bounds for every relation used;
2. a target column outside the auxiliary column space over the subgroup-order
   field, not merely a target-bearing row;
3. exact specialization to arbitrary public `(E,G,Q)` supplied only by curve and
   point coordinates, with no scalar or generating endomorphism;
4. coordinate-only recovery of a candidate scalar and an independent `[d]G=Q`
   check; and
5. no planted global relation and no use of the archived toy grading scalar.

A toy-only relation, a known-scalar fixture, a rank count, or a dependent target
column is not promotion. If the basis or independent relation is unavailable,
record the precise obstruction and the exact height/coefficient window covered.
A bounded negative result is not an impossibility theorem.

## Frozen public input and interpolation

The sole numerical control is the existing public toy input

```
p = 43, r = 31
E: y^2 = x^3 + 7
G = (2,12), Q = (34,40)
```

The archived scalar is evaluator-only and is not read by the solver. Over
`F_43(u)`, use the lane 9b sections and coefficient polynomials

```
A(u) = 4 u^2 + 10 u
B(u) = 36 u^2 + 4 u + 7       (136 = 7 mod 43)
S(u) = (2, u+12)
T(u) = (34,40).
```

These are exactly `Construction.lean`'s `surfaceA` and `surfaceB` after reducing
the constant coefficient modulo 43. At `u=0`, the curve and sections specialize
to `(E,G,Q)`. The general arbitrary-input formula is read from that file; this
experiment does not alter it.

## Certified low-height basis procedure

1. Compute `Delta = -16(4A^3+27B^2)` exactly in `F_43[u]`. Record its degree,
   squarefree factorization, and the minimal model and Kodaira certificate at
   infinity under amendment A1. Six finite simple roots support six `I_1` fibres.
   The predicted `I_0*` infinity fibre must be proved by the exact `c4`, `c6`, `[pcc:unverified]`
   and discriminant orders; otherwise the basis certificate remains unavailable.
2. Exhaustively enumerate every polynomial `x` of degree at most 2 over `F_43`
   (`43^3` candidates, including zero). For each, test whether
   `f=x^3+A*x+B` is either zero or the square of a polynomial `y` of degree at
   most 3. Use exact polynomial gcd/squarefree arithmetic, not floating point.
   Retain both signs of every nonzero `y`, all zero-ordinate sections, `S`, and
   `T`. This is the complete frozen height-window candidate set; no sampling.
3. Under amendment A1's valid `I_0*` certificate, compute `(P.O)` and the
   infinity component exactly from rational-function poles and minimal-model
   reduction. Use `h(P)=2+2(P.O)-contr_inf(P)` and exact polarization for the
   Shioda Gram; finite `I_1` corrections vanish. Independently replay section
   addition and small-multiple height/degree controls. Any disagreement
   invalidates the affected height certificate rather than being silently
   repaired after outcomes.
4. Select an exact `Q`-linearly independent ordered subset from the enumerated
   sections, preferring `S` and `T` when independent. Compute its rational height
   Gram determinant and rank exactly. A full low-height MW basis is certified
   only when amendment A1's fibre and torsion certificates apply, the selected
   rank is 4, the Gram determinant is `1/4`, and every enumerated height-`<=2`
   section has an integral basis coordinate vector verified by the exact group `[pcc:unverified]`
   law. Otherwise report only the certified submodule/rank and name the missing
   saturation, rationality, or rank evidence.
5. For every enumerated section `R`, obtain its proposed basis coordinates from
   the exact Gram solve and verify `R-sum c_i B_i=O` by exact function-field
   group arithmetic. Record `max|c_i|`, the Euclidean coefficient norm, and the
   common section-height bound `H=2`. These root-minus-basis relations are the
   frozen relation family. Additionally enumerate all zero-sum relations of
   support at most 3 with coefficients in `{-1,0,1}` as an independent control.
   No relation outside this frozen family is used for the primary verdict.

## Exact specialization and independent-target test

Specialize every verified global relation at `u=0` by exact point addition on `[pcc:unverified]`
`E/F_43`. Use columns for the unknown logarithms of all non-`S` sections, with
the `T/Q` column kept separate from the other auxiliary columns; the known `S=G`
terms form the right-hand side. Reduce all coefficients modulo `r=31` and compute
exact ranks over `F_31`.

The independent-target gate is precisely

```
rank_F31(Aux) < rank_F31([Aux | target]).
```

This is the `b notin range(A)` condition proved by lane 9b `Interface.lean`. `[pcc:unverified]`
Report both ranks, the number of target-bearing and target-free rows, all
zero-yield cells, and the largest global coefficient used. If independence
holds, recover `d mod 31` by exact linear elimination using only public point
coordinates and relation coefficients, then check `[d]G=Q` by finite-curve
arithmetic. The target's archived scalar must not enter enumeration, relation
selection, elimination, or recovery. A coordinate-only exhaustive assignment of
auxiliary public toy logs may be used only as a post-hoc replay control, never as
the recovery algorithm.

Even a successful toy recovery establishes only the toy cell. Arbitrary-public
`(E,G,Q)` promotion additionally requires a general proof that the same bounded
relation family and independence certificate exist for every admissible input,
including the separate `x(G)=x(Q)` degenerate case. No such generalization is
assumed.

## Controls and invalidation

- **Interpolation control:** exact on-curve identities for `S,T` and exact
  specialization at zero; mutation of one coefficient must fail.
- **Enumeration control:** every accepted section satisfies the curve equation;
  every rejected `x` has a non-square nonzero `f` or nonsquare-zero obstruction;
  negation and `S,T` membership are checked.
- **Height control:** exact Gram symmetry, diagonal 2, positive definiteness of
  the selected basis, and small-multiple degree replay. Failure invalidates the
  E8/basis claim.
- **Relation control:** every global relation replays to `O`; every specialized
  relation replays to `O`; a one-coefficient mutation of a nontrivial relation
  must fail at least one of those checks.
- **Negative control:** target-free rows alone must not increase target-column
  rank. **Positive selector control:** appending a synthetic target-only finite
  fibre row must make the selector rank test pass, but is explicitly excluded
  from success evidence.
- **Scalar custody:** no known target scalar is supplied. Any recovered scalar is
  accepted only through the independent coordinate equation.

## Resources, outputs, and stop rules

Rust is the only mathematical implementation. The driver is a self-contained
Rust source under this successor artifact directory because the suite contains
no function-field MW enumerator; it uses no Sage, Python arithmetic, paid cloud,
GPU, benchmark, or wall-time claim. One deterministic local CPU process; each
build/run is capped at 10 minutes and 4 GiB. A deterministic replay must produce
byte-identical mathematical JSON output; this is repeatability, not independent
replication.

Artifacts: `mw_basis.rs`, `results.json`, `results-replay.json`, command/build
receipts, `REPORT.md`, `mapping.svg`, `REPORT.pdf`, and
`research_notes/prime_field_relation_next_20261211/mw_basis.md`. No
`docs/ACTIVE.md` edit, PR, ordinary research push, or edit to the original lane
9b files. Checkpoint the frozen protocol and resume state before the first run.

Stop after the complete frozen enumeration and selector test, or record the
exact failed certificate/dependency. Do not substitute a planted global relation,
extend the height window after seeing a zero yield, or extrapolate beyond `H=2`.
