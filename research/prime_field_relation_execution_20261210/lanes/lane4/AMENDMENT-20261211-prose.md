# Post-outcome prose and packaging amendment

This amendment changes no scientific prediction, input, seed, target, algorithm, or acceptance criterion.

- Six `[pcc:unverified]` evidence-scope tags were added to `PROTOCOL.md` after the frozen run so the repository prose lint could be applied honestly to the protocol text. The original protocol SHA-256 was `93805c9fd45e7f00aa6d905bb1204f5a6ff77a673cc2d50992db6ff3fec0acfa`; the amended protocol SHA-256 is `facc3d18198c5af5b63d33b65081ba02dcdfaed8f320fb753e93382746117dd1`.
- The original raw output is preserved as `raw_frozen_original.jsonl`, SHA-256 `e4aca268d4874d24ae7258cbf1250ce8431da79c30f37577d5c7fb7774b43019`.
- Because the run header binds the protocol digest, `raw.jsonl` and `raw_replay.jsonl` are regenerated from the amended protocol. They must be byte-identical to each other. The original raw file is not overwritten by this note; it is retained separately.
- `REPORT.pdf` is compressed below the repository's 64 KiB small-report threshold using font subsetting, object streams, and lossless structural cleanup. The seven-page report and visual content are unchanged.

This is a repeatability and packaging amendment, not an independent replicate, a new experiment, or a change to the frozen scientific gate. All outcomes remain `[pcc:unverified]`.
