# The direction panel persists over F₂₃ at widths 14-15

**The F₁₃ Hasse grid capped at width 13 (#2812) and the cap is the field prime
(#2820). Over F₂₃ the direction panel runs at widths 14 and 15: all 27
codimension-one cases drop to w−1 with the single extra row u^(w−3), every gap
is a projective evaluation, and the quadratic restriction generalizes — the
exceptional value is the root of z³+z+1 (4 over F₂₃) and y(t) = 4 + 3/(t−4).**
[pcc:unverified]

[Rows](results.csv) · [Protocol](protocol.txt) · [Rust](main.rs) ·
[Figure](report.pdf) · [Width cap record](../../../problems/s4-hasse-grid-width-cap.md)

## Validation first

The whole construction is re-implemented field-generic — the pinned F₁₃ core
cannot be modified, because every s₄ suite pins it by SHA-256. The F₁₃ replay
control reproduces all 75 published #2793 rows byte for byte, including the
cost columns, before any F₂₃ row is trusted. The quartic is monic in r⁴ for
every t over both fields (checked before the run).

## Results

| | w=14 | w=15 |
|---|---:|---:|
| codimension-one cases | 13 | 14 |
| ... all drop to w−1 via u^(w−3), trials=1 | yes | yes |
| ... all rank-one (evaluation) | yes | yes |
| degree w−1 already filled at cap w−4 | 9 coordinates | 8 coordinates |
| exceptional t=4: gap / rational directions | 7 / 6 | 8 / 7 |

- **The one-row drop and the evaluation direction persist exactly as in F₁₃**
  (#2793): the first pairing monomial in layer order is u^(w−3), the annihilator
  is proportional to evaluation at the line direction, and the drop lands on
  w−1. The 27 drops cost 5,249,311 incremental field multiplications against
  196,222,294 for the full next layer. [pcc:unverified]
- **The restriction identity is verified over F₂₃ for all t ≠ 4**: with
  e = 4 (the root of z³+z+1), y = e + 3/(t−e), coeff(e,y) = [a, −2at, at²],
  coeff(t,t) = [0, b, c] with b ≠ 0, and S₄(e,y,z,t) = a²(bz+c)². Every
  observed direction is the line direction [1, e+y, ey] — 13 at w=14 and 14 at
  w=15, all matching. [pcc:unverified]
- **t=4 behaves like F₁₃'s t=7**: larger gap (7, 8), six and seven rational
  directions, growing with width as in the F₁₃ panel (3, 4, 5, 6, 7 there), and
  the one-row test does not apply.
- **New relative to F₁₃**: nine fourth coordinates at w=14 and eight at w=15
  already fill degree w−1 at cap w−4, so no drop is needed there. The
  gap-zero set shares {6, 8, 10, 15, 18, 19, 20, 21} at both widths.
- **Controls match F₁₃**: r⁴ keeps its w-dimensional gap at every cap with the
  24 plane directions and C(w+1,2) survivors; r⁴+u keeps [0:1:0] through cap
  w−2 with every next-layer pairing failing (78 and 91 trials).

## Consequence

The persistence question of #2793 is answered at widths 14-15: yes, for both
the drop and the evaluation. The restriction search named as the follow-up now
has its formula in two fields, (e, k) = (7, 5) over F₁₃ and (4, 3) over F₂₃;
deriving k from the exceptional root and the curve is the next obligation, and
explaining the gap-zero coordinates is the new observation.

## Verification and scope

Run `./verify.sh` from this directory after the lab checkpoint gate: it checks
the [file pins](inputs.sha256), rebuilds the test with overflow checks under
the lab gate and diffs the full output — the replay control and the panel —
against [results.csv](results.csv) byte for byte. No randomness, no timing
claims, no ECDLP claim: finite linear algebra over two small fields, recorded
as PCC-20261214-129fee awaits independent verification.

## Sources checked

The construction, cost model and published rows come from the linked local
studies; the knowledge base was queried for field-generic direction panels and
restriction identities and found nothing beyond the F₁₃-specific records. The
internal records below concern genericity and quasi-subfields and supply
background only.

- source:c033f44cf64a84845a5911cf527c9c6b — crypto-autoresearcher:ledger/proposals/IDEA-20260901-2fb77b.yaml
- source:6bb3c6480fd2f9069035edc8bc23b09e — crypto-autoresearcher:knowledge/leads/ecdlp/ic-binary/LEAD-ICB-quasi-subfield-polynomials.yaml