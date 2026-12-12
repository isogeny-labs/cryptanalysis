# Rust replay and extended algebra controls

See [the follow-up results and verifier](FOLLOWUP.md) for the newer construction, circuit, Horner, and packing experiments.

The Rust implementation matched the two frozen Python corpora. It also completed all deterministic extensions. These tests cover finite signed-shell counts, exact integer evaluation, shared product circuits, and output buffering.

## Correctness and coverage

| Control | Verified cases |
|---|---:|
| Signed-shell summaries from Python | 300 |
| Polynomials replayed across both seeds | 72 |
| Fixed queries | 2,304 |
| Answer-dependent queries | 1,152 |
| Modular truncation congruences | 6,912 |
| Packed CRT words | 576 |
| Historical product circuit outputs | 3,855 |
| Additional signed-shell summaries | 60 |
| Additional direct-versus-table grid evaluations | 1,197 |
| Additional degree-128 product family outputs, including the lower degrees | 4,626 |

The full Rust exact output was reproduced byte-for-byte. The Python exact result files also matched the previous local study byte-for-byte for each seed. The Rust unit suite passed nine tests. The Python unit suite passed seven tests. Rust formatting and Clippy with warnings denied passed.

At order 8,191, the powers-of-three fixture yielded 3,015 orbits at arity five, including 1,735 new orbits. Arity six added 279 orbits and completed the union of all 4,095 nonzero sign classes. On the consecutive weights, arity five yielded 40 orbits including six new ones, and the cumulative union reached 55 at arity ten. The exact coefficient count at a given arity was identical across those two fixtures. Per-shell identity counts, maximum orbit multiplicities, and collision energies are recorded in the exact output.

## Integer polynomial evaluation

Each row uses one frozen polynomial, every point in the radius-three grid, and identical points for direct and table evaluation. The warm time excludes preprocessing and resident data. Each entry is the median of six samples from an alternating, matched run. The final column counts the bytes of the fixed-width table representation, including its parameters. Online scratch and Python object overhead are outside that representation model.

| Variables | Degree per variable | Points | Direct ms | Warm table ms | Setup ms | Table bytes |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 2 | 7 | 0.0002 | 0.0018 | 0.0025 | 412 |
| 1 | 4 | 7 | 0.0003 | 0.0023 | 0.0059 | 576 |
| 1 | 6 | 7 | 0.0005 | 0.0022 | 0.0093 | 576 |
| 2 | 2 | 49 | 0.0045 | 0.0356 | 0.0488 | 3,796 |
| 2 | 4 | 49 | 0.0176 | 0.0524 | 0.3421 | 6,260 |
| 2 | 6 | 49 | 0.0410 | 0.0721 | 1.2438 | 9,340 |
| 3 | 2 | 343 | 0.1457 | 0.5043 | 1.5855 | 25,836 |
| 3 | 4 | 343 | 0.9819 | 1.5161 | 30.2417 | 90,136 |
| 3 | 6 | 343 | 3.2167 | 3.2760 | 226.0561 | 216,164 |

The paired warm/direct ratios for the last row ranged from 0.983 to 1.151, with median 1.022. The median ratio of the two A/A arm times was 1.004. Local timings place the largest warm fixture near parity and show a large setup cost. The other eight fixtures had higher warm median times than direct evaluation. These are exploratory measurements of this implementation and host.

## Circuits and batch memory

The degree-128 extension evaluates six polynomials over all 257 field elements for each factor family. Independent dense Horner evaluation uses 252 multiplications and depth 128 per family. The factor circuit has depth seven in every extended family.

| Factor family | Circuit multiplications | Retained circuit values | Dense model bytes | Circuit model bytes |
|---|---:|---:|---:|---:|
| Nested distinct | 127 | 255 | 2,128 | 3,383 |
| Disjoint | 246 | 498 | 2,128 | 6,522 |
| Repeated four-factor block | 8 | 12 | 2,128 | 244 |

The repeated block keeps four distinct roots at every degree. Its small circuit representation depends on the repeated factors. The nested fixture saves arithmetic operations while using a larger encoding than dense Horner.

At 32,768 generated values the materialized intermediate vector held 524,288 bytes of output payload. The streaming arm used the same exact reduction without an output vector. That result accounts specifically for the output buffer. The median times were 1.2440 ms and 1.2377 ms. The paired streaming/materialized ratios ranged from 0.970 to 1.016.

## Provenance and replay

Source commit `bfca06ea9a3d4e5854d65c99cb96f36038e17da0`. Rust and Cargo 1.87.0, LLVM 20.1.1, CPython 3.12.14, and x86-64 AMD EPYC 9V74. The native release run was pinned to one logical CPU using `taskset`. Use [INPUTS.md](INPUTS.md) for seed and fixture provenance, [PROTOCOL.md](PROTOCOL.md) for comparison boundaries, and [RESUME.md](RESUME.md) for the replay commands.

| Artifact | SHA-256 |
|---|---|
| Native executable | `c1c0791863318ab331d50ed096ab756680859a2ceee05c61f3e3a520f047ea13` |
| Native exact output, including deterministic replay | `23d25f93c499601538fad20944342b7bc541e90ee8dba998bdae1c54043a87f3` |
| Native raw timings | `3ede6933966a78402ea40ccf1fdc100de62839dc4299bb8bb430fdfd0baddea3` |
| Python exact output, seed 24719 | `57527e061c5509ca8a94f01d1b9269a8f717a4abef2f0613526000df3bb28b7f` |
| Python exact output, seed 95011 | `200ed5a026fc36145e621c203edbb9615c09d6fdbc1925cac84a19b18777a4c2` |
| Python raw timings | `546bb8a24d5c6e3b1170187443f65a5e8d7bd336e0b78dd3b3ef1e8e8449de98` |

Raw files are retained under `/workspace/scratch/walk-free-rust-evidence` on the Codex executor. The source and protocol checkpoint is on `checkpoints/cryptanalysis/codex__walk-free-algebra-rust-20261212`. This executor had no S3 artifact credentials, so the exploratory timings remain outside the repository benchmark series.

The original monograph PDF, C implementation, and trial corpus were unavailable. Reproducing its dynamic-arity speed and compression figures, or establishing its exponents and generic-group model correspondence, still requires those artifacts and separate arguments.
