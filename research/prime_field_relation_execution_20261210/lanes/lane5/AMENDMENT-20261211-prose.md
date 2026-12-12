# Post-outcome prose and packaging amendment

This amendment changes no scientific prediction, input, seed, target, algorithm, or acceptance criterion.

- Three `[pcc:unverified]` evidence-scope tags were added to `PROTOCOL.md` after the frozen run so the repository prose lint could be applied honestly to the protocol text. The original protocol SHA-256 was `0b4d9548d3b3bc34b2f8bfabfdac7f4efd37c94ce67442575176d4e75e7ef5d2`; the amended protocol SHA-256 is `16cb80aed57328ef98f00b4ffc10d3e556ff40ab41b4a20a8e31a07b58787c18`.
- `FREEZE.json` records the amended protocol digest so the decoder's custody check can run. This is a post-outcome receipt amendment, not a new experiment or a change to the frozen scientific gate.
- Large raw evidence files are restored from producer commit `59f8631b602e532eb79caf5d1dc645e6986c677b` for replay but are not retained in the final tree. `ARTIFACTS.json` records their hashes and restoration instructions; S3 upload failed with `NoCredentials`.
- The combined PDF uses a smaller baseline JPEG and lossless object cleanup to remain below 64 KiB. Its nine-page report and visual content are preserved.

All outcomes remain `[pcc:unverified]`.
