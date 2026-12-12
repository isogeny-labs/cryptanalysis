# Raw evidence manifest

The full S59 JSON outputs exceed the repository's 1-MiB non-code threshold and are intentionally not added to Git. Artifact-store upload failed with `NoCredentials` (see `artifact-store-error.txt`). The raw files are retained in the append-only Git checkpoint:

- URI: `git+https://github.com/isogeny-labs/cryptanalysis#refs/heads/checkpoints/cryptanalysis/research__prime-field-relation-lane-6-20261210:snapshots/20261211T185116Z-207ca5f66319/`
- Restore: `CHECKPOINT_TRANSPORT=git scripts/checkpoint.sh restore git:cryptanalysis/research__prime-field-relation-lane-6-20261210/20261211T185116Z-207ca5f66319`
- The checkpoint's `untracked.tar.gz` contains the two raw files under `research/prime_field_relation_execution_20261210/lanes/lane6/evidence/`.

| file | bytes | SHA-256 |
|---|---:|---|
| `s59.json` | 4,431,521 | `08d4d0337ef9695ea13268adbf74ba01248f82c84ca5c3aa46bd9559e2fad8a6` |
| `s59-replay.json` | 4,432,323 | `a0d698fed0d55a92f75b4ae2d5dd1795061d63dd82977bdd2d06100890b26013` |
| `small.json` | 11,797 | `4a57391f7aa8d6daeee3f02792d1e34aa54571bcbe2d9b829336d2216f766e2c` |

`SHA256SUMS.txt` also pins the input, binary source, environment, logs, compact summary, analysis, and SVG. `validation.json` records structural/count/cost-conservation checks and exact mathematical replay excluding only nanosecond timings. The raw outputs and all reported results remain `[pcc:unverified]`.
