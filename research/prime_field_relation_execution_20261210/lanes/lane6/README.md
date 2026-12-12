# Lane 6 — selected generalized-Jacobian torsion-section census

This directory contains the bounded public/toy selected-section falsifier for parent task T-173. The exact inputs are the two F5 controls and all frozen S59 class samples; no easier replacement cohort is used. All outcomes are `[pcc:unverified]`.

## Layout

- `PROTOCOL.md`, `PREDICTIONS.md`, `AMENDMENT-20261210.md`: pre-outcome experiment definition and repairs.
- `inputs/`: parent and lane seed manifests plus the exact 771-row JSON seed fixture.
- `src/main.rs`: existing Rust Miller-jet evaluator with lane-local phase/rank accounting.
- `run_panel.sh`: frozen checkpoint-gated small-control, full-panel, replay, and analysis runner.
- `analyze.py`: non-arithmetic tabulation, Wilson intervals, and editable SVG generation.
- `validate_structure.py`: structural, count, cost-conservation, and replay checks without reimplementing arithmetic.
- `evidence/`: environment, input validation, commands, timing receipts, raw-output manifest, and validation records.
- `REPORT.md`, `analysis.md`, `summary.json`, `lane6.svg`, `lane6.pdf`: final source-linked report and combined visual (created after the run).
- `PROOF_MAP.md`: no-new-theorem statement and links to the existing partial Lean coefficient proof.

## Reproduce

From the repository root, after installing the pinned Rust toolchain and making the sibling `crypto` checkout available at the path recorded in `Cargo.toml`:

```sh
research/prime_field_relation_execution_20261210/lanes/lane6/run_panel.sh
python3 research/prime_field_relation_execution_20261210/lanes/lane6/render_pdf.py \
  --report research/prime_field_relation_execution_20261210/lanes/lane6/REPORT.md \
  --svg research/prime_field_relation_execution_20261210/lanes/lane6/lane6.svg \
  --output research/prime_field_relation_execution_20261210/lanes/lane6/lane6.pdf
```

The runner refuses to start until `.resume/RESUME.md` is complete and an append-only remote checkpoint succeeds. Raw S59 JSON remains out of Git when it exceeds policy thresholds; its SHA-256 and durable Git-checkpoint location are recorded in `evidence/`.
