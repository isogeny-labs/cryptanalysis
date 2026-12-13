# P-224 opposite-trace cube passes all three trials

[pcc:unverified] #2770. Replay from suite with
`cargo run --release --example p224_rank` and compare stdout to
expected.txt. Protocol and tape were committed at afc09a41f.
The pinned equation, smoothness and Pic⁰ operations come from #2758.
The candidate for this curve is

    L(T) = (1 + 4733100108545601916421827343930821 T + p T²)³.

Here p is the P-224 field prime, n the standard elliptic order and
m = 2p+2−n. For q = 177594041488131583478651368420021457 the
Pocklington chain in #2768 (31736920f) proves primality.
The contact class D satisfies mD = 0 and (m/q)D ≠ 0.
Consequently (m/q)D has exact order q. This deterministic divisibility
result establishes rank at least one.

## Observations

| First valid ticket indices | Class A | mA | 3mA | (3m+1)A |
|---|---|---|---|---|
| 2, 0, 1 | nonzero | zero | zero | nonzero |
| 7, 5, 0 | nonzero | zero | zero | nonzero |
| 0, 1, 0 | nonzero | zero | zero | nonzero |

Each A is the sum of the three selected points minus 3P2. The three
independent draws do not establish linear independence of their classes.

## Bound for a false acceptance

Assume independent uniform tape bytes and correct arithmetic. As in
#2759 each eligible affine point has exactly one ordinate and slot
pair. The first valid pair is uniform given success with complete
splitting. Aborts only delete accepting outcomes. The two excluded
lines remove at most eight points, so there are at least
B = p+1−6·2^112−8 eligible points by Hasse–Weil. A noncollinear
triple lies on no canonical line, so Riemann–Roch gives h⁰ = 1.
Each accepted divisor class therefore accounts for at most six ordered
triples, including all permutations.

Write 3m = 27h. The replay checks h = m/9, gcd(h,p−1)=1 and
q divides m exactly once. Also 3m is prime to p by Hasse and m ≠ p.
For every prime ℓ dividing h, Frobenius fixes the rational ℓ-torsion
and acts on pairing values by the p-th power. Hence the rational
subspace is isotropic and has dimension at most three. Each higher
ℓ-power layer has at most the same rank by multiplication by ℓ.
If q-rank is at most two, the h-part therefore contributes at most
h³/q classes. Even allowing all geometric 27-torsion gives at most
27⁶ h³/q rational classes killed by 3m.

The exact integer comparison in the replay gives
6·27⁶ h³/(q B³) < 2^−95 per triple. Independence before abort checks
gives a joint bound below 2^−285. By #2768 rank three forces the
displayed polynomial. Thus if that polynomial is wrong, the probability
of this protocol accepting is below the joint bound. This is a sampling
error bound under the model, not a posterior probability or a bound on
implementation errors. Replays add no trials.

A deterministic rank-three certificate or independent point count
remains open. No conclusion follows about a cryptographic weakness.
