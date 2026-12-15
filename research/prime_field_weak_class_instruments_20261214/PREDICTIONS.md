# PREDICTIONS — frozen 2026-12-14, before any measurement

Study `PRIME-FIELD-WEAK-CLASS-INSTRUMENTS-20261214`. Protocol: `PROTOCOL.md` (same commit).
These are written down so the outcome can be scored against them instead of against a story told
afterwards. Every number below is a prediction, not a measurement.

| id | prediction | how it is scored |
| --- | --- | --- |
| **P1** | Every natural class (`A` anomalous, `K1` embedding degree 1, `S` supersingular, `B` small trace) is **blind**: no Holm-corrected `p < 0.01` in any of the 180 cells (3 bit sizes x 5 classes x 4 `T` x 3 instruments, excluding the A/A rows). | count of corrected detections in `A`/`K1`/`S`/`B`; 0 confirms |
| **P2** | The A/A control (`O2` vs `O`, `delta = 0`) is non-significant in at least 95% of its 36 cells at the raw 0.01 level, and in 100% after Holm. | A/A detection counts |
| **P3** | The positive control is detected: at `delta = 0.40` and `T >= 256`, the per-curve I1 detection rate is at least 0.8 at every bit size. | detection-rate table |
| **P4** | `delta_min(T)` scales as `T^(-1/2)`: `delta_min(T) * sqrt(T)` is constant within a factor 1.5 across `T in {64, 256, 1024, 4096}`, at every bit size. | ratio of max to min of `delta_min * sqrt(T)` |
| **P5** | `delta_min` does not depend on `p`: at fixed `T`, the swept `delta_min` is the same bracket at `b = 16`, `17` and `18`. | per-`b` comparison at fixed `T` |
| **P6** | This study's sensitivity strictly dominates the 2026-11-04 baseline (36 curves per class, `p <= 2^14`, minimum detectable shift about `0.13` in `u` at 50% power): `delta_min(T = 4096)` at 80% power is below `0.13`. | direct comparison |
| **P7** | The instrument costs **more** than the attack it would screen for, at these sizes: instrument group operations per curve at `T = 4096` exceed the matched negation-map Pollard rho solve's on the same `(class, b)` by at least 10x. A per-curve screen of cost `~T log r` only pays against a `~0.886 sqrt(r)` solve once `sqrt(r) >> T log r`, i.e. far above 18 bits. | cost table; the ratio `instrument_group_ops / rho_group_ops` per `(class, b)` |

**Prior for P1.** The abscissa multiset of `E(F_p)` satisfies Weil-type character-sum bounds
uniformly in the trace, so a first-order Legendre or interval statistic of `T` sampled abscissae has
null fluctuation `Theta(T^(-1/2))` with no trace-dependent mean term; the same holds for the
difference autocorrelation I3 at second order. The prior literature row in the lead
(`anomalous-qtt-20261104`: no difference from ordinary curves) agrees. P1 is therefore the
*expected* outcome, and the deliverable of this run is the quantified sensitivity, not a detection.

**What would make this run interesting.** P1 failing in `A`, `K1` or `S` with P2 and P3 holding.
That is the only outcome that opens the lead, and it is the outcome this protocol is built to be
able to see.

**What would make this run void.** P3 failing (the instrument has no power, so blindness means
nothing) or P2 failing (the null is miscalibrated, which is exactly how the 2026-11-04 `I1` run was
invalidated: `weakclass-20261104` recorded `I1 INVALID (miscalibrated A/A gate)`).
