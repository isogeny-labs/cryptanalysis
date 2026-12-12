# Six-term successor summary

All rows are `[pcc:unverified]`. Correctness controls pass; uniform admission fails on the fresh signed B8 exact-miss gate.

Raw/replay SHA-256: `892cdaec84a6e419986f48617e0f68a7a12e9d0f69a49cdb1f3b56036a309299` (byte-identical replay).

| fresh exhaustive control | targets | exact misses | candidate witnesses | probe gate | charged-work gate | resident-entry gate |
|---|---:|---:|---:|---|---|---|
| fresh_f101_b9 | 108 | 0 | 5326 | True | True | True |
| fresh_generated_b8 | 2748 | 1432 | 1792 | False | False | True |

F101/B9 has no exact misses, so its signed work gates are vacuous. The generated B8 control has 1,432 exact misses and fails both unscaled signed gates.

| natural B | cells | accepted | exact misses | witness rows | generic probes | circuit probes | generic group ops | circuit group ops | charged circuit work | max block | max resident entries |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 12 | 3 | 0 | 18 | 6 | 5280 | 21120 | 5879 | 56036 | 55914 | 55 | 194 |
| 20 | 3 | 3 | 0 | 289 | 27360 | 136800 | 56247 | 384459 | 408169 | 228 | 474 |
| 28 | 3 | 3 | 0 | 2299 | 78624 | 471744 | 308465 | 1447882 | 1792786 | 546 | 882 |

The rank prefixes are 1/2/3 descriptor rank, 34/35/36 matrix rank, false/false/true target uniqueness, and false/false/true acceptance; the final recovered scalar is 17 with both arithmetic replays.

The fresh special panel found batch 7/23 residual [3, 23] and recovered 17 with both replays.

No wall-time benchmark, benchrec record, rho comparison, PCC claim, canonical graph update, PR or research push was made.
