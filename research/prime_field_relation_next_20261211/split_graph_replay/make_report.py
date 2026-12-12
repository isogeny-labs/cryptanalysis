#!/usr/bin/env python3
"""Generate the lane report from retained receipts; no mathematical computation."""
from __future__ import annotations

import json
import lzma
from pathlib import Path


def integer(value) -> str:
    return "n/a" if value is None else str(value)


def ratio(value) -> str:
    return "n/a" if value is None else f"{value:.6f}"


def charged(ops) -> int:
    return ops["field_adds"] + ops["field_muls"] + ops["field_inversions"]


def main() -> None:
    lane = Path(__file__).resolve().parent
    replay = json.loads((lane / "replay-r1-summary.json").read_text())
    aggregate_record = next(row for row in replay["shards"] if row["path"].endswith("aggregate-arms.json.xz"))
    aggregate = json.loads(lzma.decompress(Path(aggregate_record["path"]).read_bytes()))
    replay_cells = aggregate["cells"]
    independent = json.loads((lane / "VALIDATION.json").read_text())
    fresh = json.loads((lane / "fresh-r1-summary.json").read_text())
    fresh_aggregate_record = next(row for row in fresh["shards"] if row["path"].endswith("aggregate-arms.json.xz"))
    fresh_aggregate = json.loads(lzma.decompress(Path(fresh_aggregate_record["path"]).read_bytes()))
    fresh_cells = fresh_aggregate["cells"]
    lines = [
        "# Split-graph independent replay and fresh same-arity ablation",
        "",
        f"**Status: historical replay {independent['status']}; fresh execution {fresh['summary']['execution_status']}; all outcomes `[pcc:unverified]`.** This is a two-summand exact field-operation component study, not a wall-time speedup, end-to-end IC1 result, Pollard-rho comparison, sub-rho claim, asymptotic law, or higher-arity result.",
        "",
        "## Frozen scope and inputs",
        "",
        "The [replay protocol](REPLAY_PROTOCOL.json), [fresh protocol](PROTOCOL.json), [predictions](PREDICTIONS.md), [seed manifest](SEEDS.json), and [hardware manifest](hardware.json) were committed/checkpointed before the measured runs. The historical source archive was hydrated from the sibling checkout's verified artifact cache after its SHA-256 matched `dce970f8e8808f35e19ba8a13082d0ed0486dd34b8018e48868bbc763cfa27b2`. No historical evidence file was edited. `[pcc:unverified]`",
        "",
        "The fresh cells are fixed as p131/d3, p137/d4, and p149/d3, with domain-separated SHA-256 streams and all affine targets of each newly selected public toy curve. The fixed and reversed no-cache arms isolate branch-completion ordering; fixed/reversed cached arms isolate full-root secant reuse. Common normal-form, branch-completion, witness, rank, setup, hash, group, and cache counters are retained separately. `[pcc:unverified]`",
        "",
        "## Independent historical replay",
        "",
        f"The source receipt and fresh replay were byte-identical at SHA-256 `{independent['source_receipt_sha256']}`. The independent Rust validator reconstructed {independent['shard_count']} shards and checked **{independent['target_runs_independently_checked']}** target runs and **{independent['historical_caps_independently_checked']}** historical caps. It did not execute the producer's Python validator. `[pcc:unverified]`",
        "",
        "The validator independently checked expected root sets, original-generator vanishing, curve membership, signed secant witnesses, affine group replay, ordered relation digests, exact RREF rank/recovery, representative replay rank maps, public-generator scalar replay, aggregate counter identities, and exact replay of charged counters. The 26 historical records remain censored and unchanged. This is local independent replay evidence, not a signed PCC verdict. `[pcc:unverified]`",
        "",
        "| Cell | Geometry | Dense | Original | Degree-preserving | Degree/dense | Degree/original | Rank |",
        "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for cell in replay_cells:
        for comparison in cell["comparisons"]:
            geometry = comparison["geometry"]
            arms = cell["arms"]
            dense = arms[f"{geometry}/same-base-dense"]["charged_field_ops"]
            original = arms[f"{geometry}/original-four-branch-secant"]["charged_field_ops"]
            degree = arms[f"{geometry}/degree-preserving-four-branch-sharing"]["charged_field_ops"]
            rank = arms[f"{geometry}/degree-preserving-four-branch-sharing"]["rank"]
            lines.append(f"| {cell['cell']} | {geometry} | {integer(dense)} | {integer(original)} | {integer(degree)} | {ratio(comparison.get('degree_preserving_over_dense_charged_field_ops'))} | {ratio(comparison.get('degree_preserving_over_original_charged_field_ops'))} | {integer(rank)} |")
    lines += [
        "",
        "The table reads the digest-pinned aggregate shard. Complete integer totals, stage counters, roots, witnesses, ranks, logs, and relation digests are in [replay-r1-summary.json](replay-r1-summary.json) and its deterministic evidence shards. `[pcc:unverified]`",
        "",
        "## Fresh-cell outcomes",
        "",
        f"Fresh execution completed {fresh['summary']['completed_cell_count']} cells and recorded {fresh['summary']['target_run_count']} target runs. Correctness={fresh['summary']['all_correctness_checks_pass']}; relation parity={fresh['summary']['all_relation_sets_match']}; scalar replay={fresh['summary']['all_scalar_replays_pass']}; ablation identities={fresh['summary']['all_ablation_identities_pass']}. `[pcc:unverified]`",
        "",
        "| Cell | Geometry | Dense | Original | Common fixed/no cache | Common fixed/cache | Common/dense | Common/original | Cache hits |",
        "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for cell in fresh_cells:
        for comparison in cell.get("comparisons", []):
            geometry = comparison["geometry"]
            arms = cell["arms"]
            dense = arms[f"{geometry}/same-base-dense"]["charged_field_ops"]
            original = arms[f"{geometry}/original-four-branch-secant"]["charged_field_ops"]
            common = arms[f"{geometry}/common-fixed-no-cache"]["charged_field_ops"]
            cached = arms[f"{geometry}/common-fixed-cache"]["charged_field_ops"]
            lines.append(
                f"| {cell['cell']} | {geometry} | {integer(dense)} | {integer(original)} | {integer(common)} | {integer(cached)} | {ratio(comparison['common_over_dense_charged_field_ops'])} | {ratio(comparison['common_over_original_charged_field_ops'])} | {comparison['fixed_cache_hits']} |"
            )
    lines += [
        "",
        "Every fresh row is reported, including nongraph controls and any negative/null cost result. A positive ratio above one is a loss against dense; zero cache hits are a valid null result. No fresh-cell sign is promoted to a scaling or end-to-end claim. `[pcc:unverified]`",
        "",
        "| Fresh cell | Curve slug | Order | Targets | Curve/graph attempts | Generated systems SHA-256 |",
        "| --- | --- | ---: | ---: | ---: | --- |",
    ]
    for cell in fresh_cells:
        evidence = cell["setup_evidence"]
        lines.append(f"| {cell['cell']} | {evidence['curve_slug']} | {cell['curve']['group_order']} | {cell['target_count']} | {evidence['curve_attempts']}/{evidence['graph_attempts']} | `{cell['generated_systems_sha256']}` |")
    lines += [
        "",
        "All three selected curves differ from the historical curves and use fresh target populations. Construction failures would remain visible in this table and the raw receipt. `[pcc:unverified]`",
        "",
        "| Candidate cell | Common normal forms | Branch completions/extraction | Witness | Rank/recovery | Fixed total | Cache hits |",
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for cell in fresh_cells:
        arm = cell["arms"]["candidate/common-fixed-no-cache"]
        stats = arm["degree_preserving_sharing"]
        lines.append(f"| {cell['cell']} | {charged(stats['common_normal_form_ops'])} | {charged(stats['branch_completion_ops'])} | {charged(arm['witness_ops'])} | {charged(arm['rank_ops'])} | {arm['charged_field_ops']} | {stats['secant_cache_hits']} |")
    lines += [
        "",
        "### Ablation accounting",
        "",
        "For each geometry, the receipt compares fixed versus reversed no-cache totals, fixed/reversed cache identities, and fixed versus reversed cached totals. The common-normal-form and branch-completion operation objects are stored per target and aggregated per arm. The exact cache effect is required to equal the witness-operation difference; any failure invalidates the affected comparison. `[pcc:unverified]`",
        "",
        "## Validation, commands, and failures",
        "",
        "The exact measured commands are recorded under `benchmarks/records/`: the successful replay is `20261212T0507Z-prime-split-graph-independent-replay-r2.json`, with independent validator `20261212T0550Z-prime-split-graph-independent-validator-r3.json` (validator r1/r2 are preserved as invalid F17-index and derived-f64 comparison failures) and fresh run `20261212T0429Z-prime-split-graph-fresh-ablation-r1.json`. The earlier `20261212T0429Z-prime-split-graph-independent-replay-r1.json` is preserved as an invalid pre-receipt hash-pin failure. The [source lock](source-lock.json) pins source files, binary, toolchain, checks, and preserved development failures. The [fresh storage validation](FRESH_VALIDATION.json) checks lossless shard reconstruction only; mathematical guards come from the Rust receipt. `[pcc:unverified]`",
        "",
        "The initial development build failed on two type errors and was corrected before the accepted run. A broad rustfmt check exposed unrelated pre-existing formatting drift; those unrelated edits were reverted. Direct AWS access lacked credentials, so the archive was obtained through the verified local artifact cache. Any later failure is retained in the source lock rather than hidden. `[pcc:unverified]`",
        "",
        "## Limits and next action",
        "",
        "No higher-arity, wall-time, end-to-end IC1, Pollard-rho, sub-rho, asymptotic, leaderboard, or canonical attack-graph claim is made. The next decision is limited to whether the parent integrates this independently checked replay and fresh ablation evidence; no promotion is authorized by this report. `[pcc:unverified]`",
        "",
        "The editable [split_graph_replay.svg](split_graph_replay.svg) and combined [REPORT.pdf](REPORT.pdf) contain the same scoped comparison. `[pcc:unverified]`",
        "",
    ]
    (lane / "REPORT.md").write_text("\n".join(lines))
    print(lane / "REPORT.md")


if __name__ == "__main__":
    main()
