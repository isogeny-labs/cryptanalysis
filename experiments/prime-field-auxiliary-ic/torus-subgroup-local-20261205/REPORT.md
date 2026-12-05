# Local torus, Vélu, and random-base comparison

The panel ran against the release Rust library from the integration branch. It used 30 field/depth/seed cases on three toy prime fields. The two passes produced byte-identical target/witness files and factor-base metadata. Each pass replayed all returned signed sums outside the timed interval. The measurements are exploratory CPU observations. [pcc:unverified]

At the largest setting (p=131,071, depth 6, 18 usable columns), the two-summand warm medians were 241 ns per query with the circuit and 744 ns with direct subtraction. On replay the medians were 213 and 686 ns. The two-summand circuit took longer in both F127 settings. Four-summand timing differences varied across the two passes. At the largest matched size the four-summand torus, Vélu, and random bases covered 41.1%, 42.0%, and 41.3% of sampled targets. [pcc:unverified]

## Same-base timing

Ratios are torus divided by direct time. Values above 1 indicate more time for the torus arm. Each entry is the median of five paired ratios. The cold total includes recorded preparation, workspace creation and priming, and one 2,048-query batch. Both arms are charged the common torus basis preparation. The direct arm is additionally charged conversion from that prepared base. The last column shows the median ratio of larger to smaller time of the two four-summand direct timings in a replicate.

| p | Depth | Columns | m=2 warm | m=2 cold | m=4 warm | m=4 cold | m=4 direct repeat ratio |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 127 | 3 | 1 | 2.68× | 2.64× | 0.91× | 1.01× | 1.05× |
| 127 | 4 | 4 | 1.47× | 1.47× | 1.00× | 1.00× | 1.06× |
| 8,191 | 4 | 2 | 0.99× | 0.99× | 1.02× | 1.02× | 1.06× |
| 8,191 | 5 | 6 | 0.83× | 0.83× | 0.95× | 0.95× | 1.08× |
| 131,071 | 5 | 7 | 0.71× | 0.71× | 1.07× | 1.07× | 1.03× |
| 131,071 | 6 | 18 | 0.33× | 0.33× | 0.98× | 0.98× | 1.20× |

Each matched arm agreed on whether every target had a decomposition. In this engine, the norm-one membership circuit runs on the two-summand path. The four-summand path shares scalar signed-pair lookup across the two encodings.

## Equal-size coverage

Entries are percentages of observed targets admitting a signed decomposition. All three arms used direct decomposition. Larger structured bases were uniformly subsampled to match the smaller base. F127 totals repeat the full affine population across five base seeds. At the larger fields each row pools five 2,048-target samples.

| p | Depth | Matched columns | m=2 torus / Vélu / random | m=4 torus / Vélu / random |
|---:|---:|---:|---:|---:|
| 127 | 3 | 1 | 1.9% / 1.9% / 1.9% | 1.9% / 1.9% / 1.9% |
| 127 | 4 | 4 | 29.6% / 27.4% / 28.5% | 92.6% / 88.1% / 90.4% |
| 8,191 | 4 | 2 | 0.1% / 0.0% / 0.1% | 0.3% / 0.2% / 0.2% |
| 8,191 | 5 | 6 | 0.9% / 1.0% / 1.0% | 11.2% / 10.3% / 10.0% |
| 131,071 | 5 | 7 | 0.0% / 0.1% / 0.1% | 1.2% / 1.3% / 1.2% |
| 131,071 | 6 | 18 | 0.4% / 0.5% / 0.6% | 41.1% / 42.0% / 41.3% |

Matched-column preparation includes original base construction and any conversion to the direct representation. The table gives median microseconds across replicates. Vélu includes the search for the auxiliary coset representative. Enumeration of the target curve and construction of the query corpus are shared fixture costs and are logged separately.

| p | Depth | Torus (µs) | Vélu (µs) | Random (µs) |
|---:|---:|---:|---:|---:|
| 127 | 3 | 2.0 | 4.7 | 1.6 |
| 127 | 4 | 2.6 | 7.3 | 2.3 |
| 8,191 | 4 | 3.4 | 8.7 | 2.6 |
| 8,191 | 5 | 5.4 | 13.9 | 3.6 |
| 131,071 | 5 | 6.3 | 16.8 | 4.3 |
| 131,071 | 6 | 11.8 | 29.6 | 7.2 |

The [protocol](PROTOCOL.md), [seed manifest](seeds.csv), and [Rust harness](compare.rs) reproduce the target and witness streams. The [provenance and storage status](PROVENANCE.md) record the original run, output digests, and archival dependency. The replay checksum excludes timings.
