# Lane 4 measured summary

Semantic replay: byte-identical JSONL (repeatability only). All generic/full-cascade witness sets match; all small-x outputs are subsets.

Exact full-cascade loop identity holds in all 12 checked cells: S3 quadratics + degenerate queries = B * generic probes.

## Exhaustive signed F_101/B8 control (108 residuals)

| arm | witnesses | probes | S3 quadratics | outer triples | admitted outer pairs | group ops | truth mismatches | unknown filtered |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| generic_full | 1770 | 48384 | 0 | 0 | 0 | 222694 | 0 | 0 |
| cascade_full | 1770 | 0 | 376424 | 24192 | 6048 | 1420202 | 0 | 0 |
| cascade_smallx | 1234 | 0 | 80698 | 5184 | 1404 | 99146 | 0 | 0 |

Small-x returned at least one witness on every one of the 108 residuals (unknown_filtered=0), but retained 1234/1770 witnesses. This is a toy coverage observation, not an exact-miss certificate.

## Affine-rank control (all-positive F_101/B35)

| arm | prefix | witness rows | descriptor rank | matrix rank | target unique | accepted |
|---|---:|---:|---:|---:|---|---|
| generic_full | 1 | 14874 | 1 | 34 | False | False |
| generic_full | 2 | 29757 | 2 | 35 | False | False |
| generic_full | 3 | 44642 | 3 | 36 | True | True |
| cascade_full | 1 | 14874 | 1 | 34 | False | False |
| cascade_full | 2 | 29757 | 2 | 35 | False | False |
| cascade_full | 3 | 44642 | 3 | 36 | True | True |
| cascade_smallx | 1 | 14865 | 1 | 34 | False | False |
| cascade_smallx | 2 | 29736 | 2 | 35 | False | False |
| cascade_smallx | 3 | 44608 | 3 | 36 | True | True |

## Natural residual aggregates (three 12-bit curves, eight residuals per cell)

| B | generic probes | cascade S3 | cascade/generic | small-x S3 | small-x/cascade S3 | small-x admission | small-x/generic witnesses | small-x found /24 | generic accepted cells | small-x accepted cells |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 12 | 5280 | 63279 | 11.984659 | 0 | 0.000000 | 0.000000 | 0.000000 | 0 | 0/3 | 0/3 |
| 20 | 27360 | 546678 | 19.980921 | 4157 | 0.007604 | 0.008772 | 0.000000 | 0 | 3/3 | 0/3 |
| 28 | 78624 | 2199347 | 27.972973 | 20121 | 0.009149 | 0.008818 | 0.002003 | 5 | 3/3 | 0/3 |

The B28 small-x arm has one cell with descriptor rank 3 but matrix rank 5 and no unique target. Thus descriptor rank alone is not the scalar gate.

## Unselected special-collision panel (F_101/B12, 24 residuals)

| arm | witnesses | descriptor rank | matrix rank | collision batches | residual | (alpha_i,beta_i) | (alpha_j,beta_j) | recovered | u64 verified | BigUint verified | accepted |
|---|---:|---:|---:|---|---|---|---|---:|---|---|---|
| generic_full | 195 | 3 | 13 | 0,15 | [21, 66] | (100,53) | (73,61) | 17 | True | True | True |
| cascade_full | 195 | 3 | 13 | 0,15 | [21, 66] | (100,53) | (73,61) | 17 | True | True | True |
| cascade_smallx | 127 | 3 | 13 | 0,15 | [21, 66] | (100,53) | (73,61) | 17 | True | True | True |

Direct check: (73-100)/(53-61) = 27/8 = 17 (mod 109), and both representations give residual log 20. The collision was found in the unselected stream, with witnesses in both batches.
