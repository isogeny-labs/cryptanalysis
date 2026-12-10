# Genus-2 lever pilot (historical seed only)

Exploratory screen, `[pcc:unverified]`. No fresh validation cell is used.
Model: hyperelliptic genus 2, Jacobi-sum source, historical seed 1, requested
N lower bounds 16/20/24/28 bits. One process per arm and size, external timeout
120 seconds. Failures are retained.

Arms:

- `walk`: `--relations walk`.
- `comb`: walk plus `--restart-comb 8`.
- `fast`: walk plus `--fast-places`.
- `decomp`: `--relations decomposition`.
- `decompfold`: decomposition plus `--decomp-fold`.

Observables (`[pcc:unverified]`): verified log, actual N, external wall, engine total, relation rows,
IC group operations, LA columns and mulmods. Predictions: comb reduces restart
setup work; fast places preserves mathematical outputs; decomposition folding
halves its columns. No timing winner or asymptotic behavior is predicted.
The selected fresh-seed protocol will disclose this pilot and use a different
seed panel. Every process runs under a benchrec record.
