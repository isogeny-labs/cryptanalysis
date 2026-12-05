# Local run provenance

| Item | Recorded value |
| --- | --- |
| Source checkout | isogeny-labs/cryptanalysis at 8678e3fc5c8cd15bcff7af02d3dd3d4af81dfeb6 |
| Rust compiler | rustc 1.100.1 (20ddd0171 2026-11-25) |
| Build command | rustc --edition 2021 -C opt-level=3 -D warnings --extern prime_field_auxiliary_ic=PATH compare.rs -o compare |
| Runner SHA-256 | 5da477338e59d49ef2b5a7de4267013e8ea46389a3adbd84e8e2e00104517ad3 |
| Native release library SHA-256 | 3f70d0d8f8940fdc4a5d6da8057ccb883382edd0511fd5e8e7d558bd4a844b9e |
| Host | Linux x86_64 cloud VM, Intel Xeon Platinum 8573C |
| Placement | One process pinned to logical CPU 2, five visible CPUs |
| Original run command | taskset -c 2 ./compare seeds.csv run-01 |
| Replay command | taskset -c 2 ./compare seeds.csv replay |

The first pass and replay exited successfully. Their fixture and witness
files matched byte for byte. Each pass emitted 743,760 target and witness
rows and performed checked group addition on every returned witness. The
timings are exploratory local observations. [pcc:unverified]

The protocol, seed panel, and Rust harness retain their original bytes.
[Input digests](input-source.sha256) and [output digests](output-sha256.txt)
pin both captures. The large raw witness files and timing captures remain
in the originating workspace. This session has no configured AWS identity
for the repository artifact store, so remote archival and closed benchmark
records are pending. The [replay instructions](REPLAY.md) reconstruct the
deterministic fixtures and witnesses from the committed inputs. Fresh
timing data carries its own run identity.

A fresh release build using the packaged Cargo manifest ran the full panel
twice. All four fixture and witness SHA-256 checks matched the original
captures. [pcc:unverified]
