# Resume cryptanalysis PR 2933
## Goal
Check a second proper cubic cover for the order-11 CM19 example.
## Lead / hypothesis
Crypto #3904 and #5302 predict denominator F. Reject a mismatch or projection failure.
## Spec
research/cm19_complement_20261215/PROTOCOL.md. Exhaustive fixed F7, no sampling.
## State
Build A stopped at missing root C sources. Build B lacked cuda header. Hydrated tracked dependencies. Rust source in suite/src/cryptanalysis/cm19. See DERIVATION.md and PROTOCOL.md. Build C unexecuted. Source D adds the graph and status fixes. Verify the source and checkpoint before each execution. D Clippy failed outside changed files. Unchanged CM19 source proceeds to release tests after merge. E exited 101 for missing fixture. F release tests with tape hydrated under scratch cm19-f. Compare stable strict lint on merged and clean base. Prior report in crypto #8348.
## Next steps
W joint boundary test. Preserve each attempt in its own directory. Resume from this commit and integrate after H.
V boundary test. Preserve each attempt in its own directory. Resume from this commit and integrate after H.
U precision test. Preserve each attempt in its own directory. Resume from this commit and integrate after H.
T agreement test. Preserve each attempt in its own directory. Resume from this commit and integrate after H.
S rational closure test. Preserve each attempt in its own directory. Resume from this commit and integrate after H.
R history test. Preserve each attempt in its own directory. Resume from this commit and integrate after H.
Q alternating chain test. Preserve each attempt in its own directory. Resume from this commit and integrate after H.
P quartic trace test. Preserve each attempt in its own directory. Resume from this commit and integrate after H.
M kernel fields test. Preserve each attempt in its own directory. Resume from this commit and integrate after H.
L iterated chain test. Preserve each attempt in its own directory. Resume from this commit and integrate after H.
K mixed basis test. Preserve each attempt in its own directory. Resume from this commit and integrate after H.
K mixed basis test. Preserve each attempt in its own directory. Resume from this commit and integrate after H.
J generic three-torsion test. Preserve each attempt in its own directory. Resume from this commit and integrate after H.
J generic three-torsion test. Preserve each attempt in its own directory. Resume from this commit and integrate after H.
I isolated integration source for paired counts. Fast-forward lane/cm19-complement-20261215 after H Cargo receipt.
G reports published. Recheck module ordering change at 154ec528 using locked release tests. H protocol committed. Preserve all diagnostics.
In cryptanalysis use CHECKPOINT_TRANSPORT=git scripts/checkpoint.sh gate then cd suite and cargo build --locked --release --bin ca-icx. Follow PROTOCOL.md and retain all diagnostics.
F completed with six tests passing. G completed. See qualification for CLI output and guards. Render reports next. Strict lint inherited failures preserved.
## Runs in flight
Release filters on 154ec528. H direct target passed, see ddde0a86. Cargo target queued after library rebuild.
## Stop and success conditions
Stop on invalid identities or controls. Fixed CLI only with one worker, 120 seconds, 2 GiB. No paid runs.
## Open questions
Proper proof, geometric kernel and complete costs remain open.
