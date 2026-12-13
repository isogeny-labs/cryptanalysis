# One exact quadratic factor for the P-224 plane quartic

[pcc:unverified] Draft #2773. The deterministic verifier at 34104f125
passed on the equation pinned by #2758. The result is

    1 + 4733100108545601916421827343930821 T + p T² divides L(T).

The first qualifying fiber has ordinate 3. Both conjugate points
satisfy the quartic. Their difference is nonzero and killed by n.
The rational contact difference is killed by m and survives m/q.
The product qn exceeds the upper bound for |H(t)| by a factor
greater than 1.38. See METHOD.md for the proof and external inputs.
The only part imported from #2768 is primality of q. Neither the
sampling assumption of #2770 nor the proposed reconstruction is used.

## Replay

From suite run

    cargo test --release --lib quartic_order
    cargo run --release --example p224_factor | diff - ../research/p224_factor_20261213/expected.txt

The recorded output was obtained with an isolated release Cargo
harness importing the repository quartic_order module directly.
All eight module tests and isolated Clippy with warnings denied
passed. The small curve has L(T)=(1+3T²)³ from #2754, hence
L(−1)=64. Its nonzero conjugate difference vanished at 64 and
survived 65. Split-field and altered-point controls were rejected.

## Next obligation

Resolve whether the remaining quartic is the square of this factor.
A proof of rational q-rank three as in #2768 still suffices. A
different route is to certify the first two point counts as in #2754.
The verified single factor does not distinguish either multiplicity
two or three from multiplicity one.
