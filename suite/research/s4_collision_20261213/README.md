# The first multiplier collision on the cubic multiset grid

## Which layer can change?

Write $R=K[u,v,r]$, with $R_j$ homogeneous of total degree $j$. Take the [shared grid](../s4_shared_grid_20261212/README.md) of width $w\ge5$, grid normal form $N$ below degree $w$, and $Q$ a total quartic monic in $r$. Write $q=Q_4$. The multiplier budget includes every monomial of degree at most $k$ applied to **each** original equation. Use the [optimal constant row basis](../s4_row_span_20261213/README.md) after that expansion. Regularity means the first degree filled by the ideal of individual highest forms.

By the [normal-form identity](../s4_one_round_20261213/README.md), the expanded span below degree $w$ is $N(QR_{\le k})$. Nothing changes for $k<w-4$. Set $k=w-4$ throughout the rest of the note. Lower multiplier degrees simply give $QR_{\le w-5}$. The only new source is $N(QR_{w-4})$.

Define the map

$$
A:R_{w-4}\longrightarrow R_{w-1}/qR_{w-5},
\qquad p\longmapsto [N(pQ)_{w-1}].
$$

Its domain has dimension $a=\binom{w-2}2$. Its target has dimension $b=\binom{w+1}2-\binom{w-3}2=4w-6$. At widths 11 and 12 these pairs are $(36,38)$ and $(45,42)$. Width 12 is the first at which surjectivity is dimensionally possible. The inequality by itself says nothing about actual rank. [pcc:unverified]

### Computing A with just two layers

Write each grid generator as $G_i=G_{i,w}+G_{i,w-1}+\cdots$. The grid heads form a basis of $R_w$. Solve $pq=\sum c_i G_{i,w}$. Then

$$
A(p)=\left[p Q_3-\sum_i c_i G_{i,w-1}\right].
$$

Indeed subtracting the same combination of whole generators already brings the degree below $w$. The implementation carries only the two highest layers through elimination and appends the $qR_{w-5}$ rows in the degree-$(w-1)$ rank calculation. The resulting codimension $b-\operatorname{rank}A$ is an **upper bound** on the actual deficit. Zero certifies a drop. A positive value may require more information. [pcc:unverified]

## Exact correction for lower-degree cancellations

Let $B(p)$ be the ordinary remainder in $r$ of $N(pQ)$ on division by the full monic $Q$. Then $B(p)$ has $r$ exponent below four, total degree below $w$, and its degree-$(w-1)$ part is the canonical representative of $A(p)$ modulo $q$. This follows degree by degree since replacing $r^4$ by the tail of $Q$ cannot raise total degree. The removed multiple of $Q$ has multiplier degree at most $w-5$.

The filtered span below $w$ is consequently the direct sum
$$
QR_{\le w-5}\oplus \operatorname{im}B .
$$
The splitting respects total degree. In a degree order breaking ties by largest $r$ exponent, the leading monomial of any nonzero multiple of $Q$ is divisible by $r^4$. It cannot cancel against a representative with $r$ exponent below four. Thus a sum bounded by degree $d$ has both summands bounded by $d$. [pcc:unverified]

Take a degree-compatible echelon basis of $\operatorname{im}B$. Its degree-$(w-1)$ heads represent $\operatorname{im}A$. The lower rows span $B(\ker A)$, of dimension $\operatorname{rank}B-\operatorname{rank}A$. Let $L$ consist of the heads of those **filtered** lower rows. In $R/(q)$ the exact missing dimension at $w-1$ is

$$
\delta=b-\dim\left(\operatorname{im} A+
\sum_{\ell\in L} [\ell R_{w-1-\deg\ell}]\right).
$$

The sum takes place in degree $w-1$, and the actual cutoff is below $w$ exactly when $\delta=0$. Indeed the splitting supplies every possible head below $w$ and the original grid fills degree $w$. If $A$ is injective, or more generally $B(\ker A)=0$, the two-layer deficit is exact. Nonzero lower rows alone do not guarantee additional directions after multiplication. [pcc:unverified]

## One drop in 65 S₄ cases

![Rank deficits before and after multiplication of lower heads](report.svg)

At $w=12,t=8$, multiplier degree 8 is the first possible change. The map has rank 37 in dimension 42. The lift has eight lower pivots, all at degree 10, and their products supply the five missing directions in degree 11. Degree 10 still lacks 30 directions. Thus the cutoff drops from 12 to 11. This is a counterexample to necessity of surjectivity of $A$. At $w=12,t=0$ the same ranks and lower pivot count leave one direction missing. Even those three counts together cannot decide the drop. [pcc:unverified]

At every width the thin map misses at least one direction in every S₄ case. The exact deficit is smaller in 53 of 65 cases, including all 13 at width 13, where none fills degree 12. The controls show why the bottom layers matter. The two quartics have identical degree-four and degree-three parts and identical thin ranks. Their exact deficits are $w$ and 1 respectively throughout the panel. [pcc:unverified]

At the exceptional input, the two-layer test costs 392,952 multiplications and leaves the decision open. The lift uses 1,635,773 multiplications versus 1,591,704 for full filtration. It saves inversions (307 versus 426) at a cost of 44,069 extra multiplications. The full reference remains competitive. [pcc:unverified]

The next question is why one direction survives so often. Test whether a linear functional annihilating all heads at degree $w-1$ is evaluation at a projective direction. Compare the exceptional case against its width-12 neighbors and check whether any such obstruction persists under larger multiplier budgets.

## Verification and cost model

The [fixed protocol](protocol.txt) uses the same $a=b=1$ resultant over $\mathbb F_{13}$ as the earlier study. The grid uses all multisets of size three from $0,\ldots,w-1$. The fourth coordinate ranges over the whole field. The two synthetic controls at each width are separate from the S₄ counts.

The [Rust test](main.rs) checks three computations.

1. Keep two grid layers, reduce the products and append the quartic heads. Return only the rank of $A$.
2. Reduce the boundary products by the full grid and then by $Q$. Check the high pivot count against that rank. Insert $Q$ itself and compute the homogeneous deficit profile from the filtered basis.
3. Build every grid remainder through multiplier degree $w-4$ recursively by variable shifts. Omit quartic division. Check both the affine rank identity and the entire profile through the first zero against method 2. The methods share grid inputs and rank primitives. Width 9 also checks the profiles for $t=0,3$ against [the previous run](../s4_threshold_20261213/results.csv).

Each method charges its own grid elimination once per case. A pivot normalization charges an inversion and one multiplication per nonzero entry. A cancellation charges one multiplication and one subtraction per nonzero pivot entry. The [CSV](results.csv) separates those operations. Index shifts, copying, input construction, modular reductions and test assertions are excluded. Only the last two methods compute the whole profile. The counts describe these implementations and give no wall-clock or solver estimate.

Run `./verify.sh` after the lab checkpoint gate. The first [CI replay](https://github.com/isogeny-labs/cryptanalysis/actions/runs/49196790575/job/151344571061) used 4b79cbbb8. The workflow compares the checked-in CSV and axiom log on subsequent runs. Generate the [PDF](report.pdf) with `python3 report.py` followed by `rsvg-convert -f pdf -o report.pdf report.svg`. PCC-20261214-6eae78 records the finite claim pending independent verification. [pcc:unverified]

### Partial formalization

The pinned Lean command `lean Collision.lean` checked [two implications](Collision.lean). For coefficients indexed by natural numbers with weights, `Collision.separate` assumes the support box, the two zero-summand rules and a leading witness outside the box. It proves that a degree bound on the sum bounds both summands. For any lift and zero-preserving projection, `Collision.noLower` gives the kernel equivalence. The [axiom log](lean-axioms.txt) lists propext, Classical.choice and Quot.sound for the former and no axioms for the latter. The polynomial leading witness, grid reduction, rank formula and finite results remain outside Lean. No fresh external kernel replay was run. [pcc:unverified]
## Sources checked

The linked local studies supply the generator, previous profiles, grid identity and interpolation bound. The internal records below concern genericity and quasi-subfields and supply background only.

- source:c033f44cf64a84845a5911cf527c9c6b — crypto-autoresearcher:ledger/proposals/IDEA-20260901-2fb77b.yaml
- source:6bb3c6480fd2f9069035edc8bc23b09e — crypto-autoresearcher:knowledge/leads/ecdlp/ic-binary/LEAD-ICB-quasi-subfield-polynomials.yaml
