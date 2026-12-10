# Auxiliary-curve relation transport: an explicit rank-1 two-isogeny control

Date: 2026-12-10. Branch `opencode/xedni-auxiliary-curve-20261210`.
Conductor T-13993. Draft PR isogeny-labs/cryptanalysis#2580 was opened using
the explicit owner-qualified head after initial API errors.

Status: deterministic mathematical control, not a natural-yield or performance
claim. [pcc:unverified]

## Question

Can an auxiliary curve produce more useful Xedni relations than the source
curve? Such a curve is relevant only with an explicit verified map transporting
points and relations back to the source DLP. Rank or point count alone is not a
valid selection metric. [pcc:unverified]

## Explicit control

The local LMFDB `ec_q` index identifies `65.a1` and `65.a2` as rank-1,
analytic-rank-1 members of one class with a degree-2 isogeny. The simplified
models are:

```text
E  : y^2 = x^3 - 1323 x + 3942
E' : y^2 = x^3 + 5157 x + 31158
```

The source two-torsion point `(3,0)` determines the Vélu map. With `a=-1323`,
`v = 3*3^2+a = -1296`, so the codomain formulas give exactly

```text
a' = a - 5v = 5157
b' = b - 7*3*v = 31158.
```

The point map is

```text
x' = x - 1296/(x-3)
y' = y (1 + 1296/(x-3)^2).
```

The selected source points are the first three multiples of the rank-1
generator `G=(39,108)`: `G`, `2G=(147,-1728)`, and `3G=(103,980)`.
Their exact projective images are `(3,216)`, `(138,-1836)`, and
`(11255,138376,125)`. [pcc:unverified]

## Verification and outcome

`ca-icx xedni-auxiliary-control --input
suite/tests/fixtures/xedni_auxiliary_control.json` checks:

1. the kernel and exact codomain coefficients;
2. every source and transported point on its declared curve;
3. all nine pairwise identities `phi(P_i+P_j)=phi(P_i)+phi(P_j)`; and
4. exact relation certificates on both sides using the same modular-kernel/LLL
   limits and chord-origin indices.

Both sides certify four non-collinear relations. The auxiliary curve does not
increase relation yield in this control. [pcc:unverified]

| Diagnostic | Source | Auxiliary |
|---|---:|---:|
| Maximum coefficient bits | 12 | 15 |
| Auxiliary-curve group operations | 520 | 431 |
| Exact rational certificate checks | 4 | 4 |
| Certified non-collinear relations | 4 | 4 |

The auxiliary side uses fewer group operations in this fixed search, but its
coefficients are larger. These are stage diagnostics only: isogeny evaluation,
map construction, source replay, natural lift frequency, and end-to-end DLP cost
are not a measured speedup. [pcc:unverified]

## Interpretation and next step

An auxiliary curve can change the presentation and extraction cost, but an
isogeny preserves Mordell--Weil rank and transports the group structure. It does
not create a higher-rank shortcut. A useful auxiliary-curve lead needs a
verified map, transported source relations, and a full charged comparison.
[pcc:unverified]

The next discriminating panel should enumerate a small isogeny class, retain
every explicit map and dual, and compare certified useful-relation yield per
charged operation after transport. No auxiliary curve is promoted from this
single pair. [pcc:unverified]

## Sources checked

- LMFDB local `ec_q` index, source
  `postgresql://devmirror.lmfdb.xyz:5432/lmfdb/public.ec_curvedata`, extraction
  end `2026-10-19T16:41:00.621850+00:00`, 3,824,372 rows.
- LMFDB pages `https://www.lmfdb.org/EllipticCurve/Q/65/a/1` and
  `https://www.lmfdb.org/EllipticCurve/Q/65/a/2`: rank, analytic rank,
  equations, generators, and degree-2 class relation, accessed 2026-12-10.
- `suite/src/isogeny/velu.rs`: Vélu codomain and point-map formulas.
- Lead atlas `LEAD-ICP-isogeny-transported-relation-yield`,
  `LEAD-ICE-curve-presentation-invariance`, and
  `LEAD-STR-isogeny-transport-preprocessing`, queried with
  `python3 tools/lead_atlas.py --match "auxiliary curve isogeny Xedni relation
  yield transport"`.
- research-kb MCP was unavailable in this runtime; the CLI fallback reported
  `research-kb: no executable found`. This is a tooling limitation, not evidence
  of absent prior art.

## Visual and PDF

The editable transport/certificate flow is [`pipeline.dot`](pipeline.dot),
rendered as [`pipeline.svg`](pipeline.svg) and `pipeline.png`. The combined
report and visual are
[`xedni_auxiliary_curve_20261210.pdf`](xedni_auxiliary_curve_20261210.pdf).
