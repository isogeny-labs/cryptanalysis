# Sharp cubic row counts for a single span

**The single-span cutoff drops from six to four** on all thirteen ambient graphs of [#2863](../multiset_falls_20261214/README.md). Keep the same 1,365 quartic rules and use one common list of monomial multipliers. The first five cubic rows suffice at degree five. The first 31, 32 or 33 suffice at degree four. These are the minimum total numbers of exact-degree-three input rows for recovering every relation through degree three at the respective caps, with the common quartics fixed. Counts include the original cubic. [pcc:unverified]

| Single-span cap | Parameter $t$ | Cubic rows | Extra rows | Variable steps to generate extras | Saturation exponent |
|---|---|---:|---:|---:|---:|
| 6 | all, original system | 1 | 0 | 0 | 4 |
| 5 | all | 5 | 4 | 8 | 3 |
| 4 | 0, 1, 4, 5, 8, 10, 11, 12 | 31 | 30 | 66 | 2 |
| 4 | 7 | 32 | 31 | 68 | 2 |
| 4 | 2, 3, 6, 9 | 33 | 32 | 70 | 2 |

Without choosing a length by parameter, 33 works uniformly at cap four and is necessary for the worst case. The construction explicitly performs variable multiplication and reduction in advance. The original iterative closure already works at degree four. No improvement in elapsed time or in the iterative degree is inferred. [pcc:unverified]

## One list and why it works

Let $P_i$ denote polynomials of degree at most $i$ in the twelve variables. As in [#2862](../multiset_ambient_20261214/README.md), evaluation of $P_3$ is an isomorphism onto functions on the 455-element grid. Write $N$ for the unique representative there. If $q$ is the original constraint, supply $g_i=N(qm_i)$, starting with $m_1=1$. All 429 resulting rows have degree exactly three. Each differs from $qm_i$ by an element of the common ideal, and the original row remains present. This proves equality of ideals. The common quartic heads fill degree four, while at most 33 cubic heads cannot fill its preceding layer of dimension 364. Top-form regularity stays four. [pcc:unverified]

The [ordered list](list.json) uses indices 0 through 11 in parent variable order. It starts with the empty product, six pairs, twelve pure cubes and fourteen squarefree triples. For example, the five-row construction uses the unit and the pairs $(0,3),(1,6),(2,11),(4,10)$. The first candidate in the [protocol](protocol.txt) passed. No shuffle or target-specific relabeling was used. [pcc:unverified]

To construct the list, temporarily number the variables 1 through 12 and give the homogenizing variable label 0. Translate the triples $\{0,1,4\}$ and $\{0,2,7\}$ modulo 13. The two sets of directed differences partition the twelve nonzero residues, so every distinct label pair occurs once. Take the six triples containing 0, and the first fourteen remaining triples in sorted order. Add all thirteen pure cubes including the cube of label 0. Dehomogenizing gives the stated monomials. Two different padded cubics cannot share a degree-two divisor. Thus multiplying them by the thirteen labels gives 429 distinct degree-four words. This prevents a forced collision on the largest rank targets. Independence after evaluation is a separate finite check. [pcc:unverified]

## Minimum counts and exact degrees

For prefix length $k$ the single span at cap $D$ contains all monomial multiples of the supplied rows of total degree at most $D$, with linear combinations allowed. Its intersection with $P_3$ is exactly
$$W_{D,k}=\sum_{i=1}^k N(g_i P_{D-3}),\qquad D\ge3.$$
The common multiples reduce to zero. Conversely normal reduction of each displayed product subtracts only common multiples within the cap. The full target space has dimension $m=455-n$ for a fiber of size $n$, by interpolation on the ambient grid. [pcc:unverified]

Any exact cubic can contribute at most $\dim P_{D-3}$ directions, regardless of how it was constructed. Thus the necessary row count is at least $\lceil m/91\rceil=5$ at cap five and $\lceil m/13\rceil$ at cap four. These bounds concern completeness through degree three. They do not bound arbitrary presentations with other input degrees or the cost of finding just a subset of relations. [pcc:unverified]

The independent computations give the following ranks for every prefix $1\le k\le33$. [pcc:unverified]

- At cap three the rank is $k$.
- At cap four the rank is $\min(13k,m)$.
- At cap five it is $91k-\binom{k}{2}$ for $k\le4$ and $m$ thereafter. With the unit and disjoint quadratic pairs, two different multipliers among the first four share one product in their quadratic extensions, accounting for the pairwise losses. [pcc:unverified]

Full rank recovers the entire target space by ideal containment. It also recovers all relations through each higher cap by normal reduction. At cap three no prefix supplies a quadratic relation. At cap four the five-row prefix still supplies none, whereas the full quadratic relation space has dimension $91-n>0$. Thus each chosen prefix has the stated exact cutoff even for recovering every quadratic relation. The degree-compatible Gröbner basis containment cutoffs follow from [#2863](../multiset_falls_20261214/README.md), since such a basis needs quadratic rows and its reduced version has degree at most three. [pcc:unverified]

## Hilbert functions and saturation

Homogenize the displayed generators individually and write $h$ for the homogenizing variable. The Hilbert function of the input quotient starts with $1,13,91$. From degree $D=3$ onward it is $455-\dim W_{D,k}$ by dehomogenizing and padding multiples, as in #2863. Saturation by $h$ gives the unchanged fiber Hilbert function $1,13,n,n,\ldots$. The torsion dimension is the difference. [pcc:unverified]

| Cubics | Degree 3 | Degree 4 | Degree 5 | Degree 6 onward |
|---|---:|---:|---:|---:|
| Original one | 454 | 442 | 364 | $n$ |
| First five | 450 | 390 | $n$ | $n$ |
| Optimal $k$ for cap four | $455-k$ | $n$ | $n$ | $n$ |

For the first five rows the nonzero degree-two torsion injects into degree four under $h^2$, since $W_{4,5}$ contains no quadratics. Torsion is zero starting in degree five, giving exponent three. For the cap-four choices it injects into degree three under $h$ and vanishes from degree four onward, giving exponent two. More generally the rank of $h^{D-2}$ from degree-two torsion is $91-n-\dim(W_{D,k}\cap P_2)$. At cap four this intersection has dimension $\max(0,\dim W_{4,k}-364)$ except at $t=10,k=28$, where it has dimension one instead of zero. The exception does not affect any optimal prefix. [pcc:unverified]

## Generation and verification costs

[Run](replay.sh) `./replay.sh --emit /tmp/T766-output 5` with a fresh directory to generate the five-row version. The other supported lengths are 31, 32 and 33, with 33 the default. This emits the same length for all parameters. The [summary](summary.csv) gives the minimum lengths when the fiber size is known. The constructor takes no sites and performs no target rank search. It uses the fixed #2862 ambient setup and translation, including the shared 573,382-term quartic table. [pcc:unverified]

[enrich.cpp](enrich.cpp) starts at $q$ and caches the normal form for each visited prefix of the multiplier words. Each new prefix uses one variable action. The dense loop adds the 91 coefficients of degrees below three to their destinations and accumulates $364\cdot455=165620$ coefficient products from the cubic layer before reducing modulo 13. Each parameter therefore takes 8 extra actions for five rows or 70 for the uniform 33. Across the thirteen inputs the original 5,481 constraint terms become 27,259 for five rows, 172,676 for minimal cap-four prefixes or 179,805 for the uniform list. These counts exclude the common table and verification. The theorem minimizes row counts, with no optimality claim for generation work. [pcc:unverified]

For a full replay use `./replay.sh /tmp/T766-audit`. Each binary row is 455 one-byte coefficients in #2862 basis order. The constraint file groups rows by parameter then by the order in the list. The C++ rank pass eliminates from the highest columns and records the total and through-quadratic dimensions at each cap. At cap five, prefixes longer than five inherit the already complete span. The two full canonical bases match the #2863 kernel digest. [verify.rs](verify.rs) independently uses direct evaluation of the multipliers and Sylvester values. It checks 195,195 constraint values and recovers quadratic intersections by adjoining the 91 columns of $P_2$ and taking the rank difference. The [tests](test_enrich.py) compare all 429 prefix records and costs. [Enrich.lean](Enrich.lean) verifies the sharpness implication from rank bounds and attainment, the numerical ranges and the ideal redundancy implication. The finite ranks, normal reductions and Hilbert arguments are outside Lean. [pcc:unverified]

PCC-20261214-5860bc awaits independent verification. [pcc:unverified]
