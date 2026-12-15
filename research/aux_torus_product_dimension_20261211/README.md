# Auxiliary-torus product-dimension audit

**Status:** artifacts complete; draft PR #2625, unmerged; no PCC-verified claim  
**Branch:** `kimi/aux-torus-product-dimension-20261211`  
**Primary benchmark:** NIST P-256, full prime-order group, uniform unknown scalar

## Question

Does the power-of-two auxiliary torus available when `2^s | p+1` make Semaev relation finding cheap enough to beat Pollard rho at a concrete, non-galactic crossover?

The work separates three claims:

1. a paper proof of the grid-norm coefficient-degree/determinantal barrier;
2. an exact per-target Chebyshev-enumeration algorithm and its full single-target cost;
3. deterministic toy-field measurements, explicitly distinguished from P-256 extrapolation.

## Artifacts

- `REPORT.md`: scoped research note and closest prior work.
- `COST_BARRIER.svg`: explanatory proof/cost diagram.
- `REPORT.pdf`: concise three-page report including the vector diagram.
- `render_report.py`: deterministic, ASCII-safe PDF builder.
- `suite/examples/aux_torus_product_dimension.rs`: dependency-free Rust reproduction and six unit controls.
- `rust-results.txt`: deterministic output from the release build.
- `VALIDATION.md`: exact commands, final results, corrected failures, and PDF visual-inspection record.
- `SHA256SUMS`: evidence hashes.

## Validation

The Rust source is checked with `rustfmt`, strict Clippy, six tests, and release execution. The checks cover the leading-coefficient identity for `S4`, interpolation, frozen norm degree/density values, every modular-gcd leaf root set, constructed-relation recovery, deterministic reruns, public-prime `v2(p+1)` values, and P-256 extrapolation arithmetic.

No universal impossibility theorem, deployed-curve attack, PCC-verified claim, Lean proof, or asymptotic improvement is claimed. The central grid-norm theorem currently has a readable paper proof; its Lean formalization is explicitly open.

## Repository and tracking limitations

- Direct branch creation in `isogeny-labs/cryptanalysis` is blocked by the organization's OAuth App access policy (HTTP 403). This PR therefore originates from `aburan28/cryptanalysis`.
- The fork default is based at `007ee6bd2ae1a6af8c7c103109981b7d60014303`, while upstream `main` was `e5fda5d096d5c36504af1799ef3f43df3035bec7` when inspected. The branch writer cannot pin a fork branch directly to that upstream commit. Unrelated upstream files are not synchronized into this PR.
- `docs/ACTIVE.md` is 180,568 bytes and the remote writer requires full-file replacement. Replacing it would also import unrelated changes into this stale-fork PR, so task tracking and this limitation are recorded here instead.
- The lead-atlas/research-kb services were not available in this session. Public primary papers and repository records were checked directly; absence from those searches is not treated as proof of literature-wide novelty.
