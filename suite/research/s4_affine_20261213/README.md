# When do quadratic equations recover the full affine slice in degree three?

The minimum is **16,768 generators in total** on the 891 fixed S₄ algebras. Each input attains its own minimum with one affine Macaulay matrix. Repeating elimination through degree three cannot reduce that minimum on any input. This costs exactly one additional equation on 522 cases compared with the 16,246 generators of [#2821](../s4_qbudget_20261213/README.md). In all 522, appending the **first omitted relation** suffices. [pcc:unverified]

| Equations | Full in one pass | Full only after iteration | Still deficient |
|---|---:|---:|---:|
| Original compact stream | 367 | 2 | 522 |
| Append one row on each forced input | 889 | 2 | 0 |
| Append and change two projections | 891 | 0 | 0 |
| Direct construction | 891 | 0 | 0 |

The last row has the lowest construction product count among these choices. The second row preserves every original equation. [pcc:unverified]

## Three different rank conditions

Use the fixed width-11 algebras over $\mathbb F_{13}$ with plain elementary symmetric coordinates and at most nine triangular quadratic auxiliaries. Keep the minimum regularity and then minimum coordinate count proved in #2821. The equations have total degree at most two and generate the graph ideal $I$. Let $P_j$ denote polynomials of degree at most $j$. [pcc:unverified]

* Homogeneous regularity at most three requires the ideal of the highest homogeneous parts to contain every cubic.
* One-pass affine completeness requires the span of all monomial multiples of the supplied equations of total degree at most three to equal $I\cap P_3$.
* Iterated completeness starts with the same rows. Whenever cancellation exposes new lower-degree rows, include all of their multiples through degree three. Continue to equality or stabilization.

A full affine span implies full cubic span by projection here, since interpolation is complete through degree two. The converse fails on 524 of the original systems. The classifications concern these presentations and this degree cap. They do not resolve the solving degree of the original summation equations. [pcc:unverified]

## Lower bounds

The 50 regularity-two systems already attain the #2821 equation bound. Their independent affine relations and all surviving quadratic heads give the entire slice through degree three by multiplication and reduction. For the 841 remaining systems let $r$ count variables and $n$ be the quotient dimension. The fixed minimum size forces affine independence for every admissible lift of that size. The original three coordinates are independent modulo constants on these inputs. If an auxiliary depended affinely on earlier coordinates, substitution would remove it while preserving full cubic span, contradicting coordinate minimality. Thus every nonzero supplied equation has degree two. [pcc:unverified]

Set $T=\binom{r+2}{3}$ and $Q=\binom{r+2}{2}-n$. Full cubic span reduces all higher monomials through degree two. Hence $Q$ is the number of independent relations through degree two and $T+Q$ is the dimension of $I\cap P_3$. From $g$ generators there are $rg$ variable multiples and $g$ unshifted equations. The homogeneous and affine lower bounds are respectively

$$m=\lceil T/r\rceil,\qquad b=\lceil(T+Q)/(r+1)\rceil.$$

**Obstruction to iteration.** Suppose $g=m<Q$ and $rm=T$. The cubic heads of the $rm$ variable multiples must be independent, since they span a space of dimension $T$. A linear combination of all rows dropping to degree two therefore uses only unshifted equations. Their heads are independent as well, since a dependency would also give one among their multiples. No new lower row appears, and repeating the same operation preserves this space forever. The deficit is exactly $Q-m$. Equivalently the low part of the row span is the kernel of cubic projection, of dimension at most $(r+1)m-T=m$. [pcc:unverified]

Consequently the iterated lower bound is $m+1$ in this tight case and $m$ otherwise. The [integer check](test_affine.py) enumerates possible counts, confirms this bound equals $b$ on every regularity-three input and verifies that the two policies achieving one-pass completeness meet it. Equality of the two lower bounds is panel-specific. The 522 tight cases have the following unavoidable deficits at size $m$. [pcc:unverified]

| Missing dimensions | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Cases | 137 | 86 | 32 | 85 | 74 | 50 | 58 |

This gives the full count tradeoff at the chosen size. At fewer than $m$ equations cubic span fails. At $m$ the minimum possible affine deficit is $Q-m$ on the tight cases and zero elsewhere. At $b$ it is zero everywhere. One can extend an attaining list to any larger independent count through $Q$ with more quadratic relations. [pcc:unverified]

## Witnesses and exceptions

The [constructor](construct.py) consumes the coefficient-only complete stream from #2821. Its order matters. For the **direct** policy retain the first $b$ rows and mix in the remaining rows using the [parent formula](../s4_qbudget_20261213/compact.py). For row $i$ and omitted row $j$, both zero-based, take the inverse of $1+512z+16i+j$ modulo 65,537, then reduce it modulo 13. Use $z=0$ except on (7675,3) and (8059,6), which use $z=1$. This policy uses no parent projection table. Of the 891 systems, 303 need no mixing, 586 use zero and two use one. The [843 trials](trials.csv) cover all 841 regularity-three cases including the two initial failures. [pcc:unverified]

Alternatively keep the original compact equations. Where the lower bound increases, append the unmodified row of zero-based index $m$ in the complete stream. [Every first attempt](nested.csv) succeeded. The **repeat** policy stops there. The **nested** policy also replaces the two exceptional projections by code one, so it is nested precisely on the inputs requiring additional rows and unchanged on 367 others. [pcc:unverified]

The exceptions each have six variables, ten equations and 56 cubics. Their 70-row matrices have 84 columns. For (7675,3) rank rises from 68 to 69 and for (8059,6) from 69 to 70 after multiplying the newly exposed quadratic directions. Code one reaches the respective targets immediately. Thus the quartic consequences used by #2821 on these two inputs are optional under iteration. On the other 522 inputs the obstruction and the earlier degree-four certificates together show degree four is necessary and sufficient for the original compact equations to recover the slice. [pcc:unverified]

## Matched construction and matrix costs

| Policy | Generators | Products | Signed additions | Products with setup | First-pass rows | Dense entries |
|---|---:|---:|---:|---:|---:|---:|
| #2821 | 16,246 | 62,180,319 | 61,569,415 | 2,395,337,514 | 162,056 | 39,970,514 |
| Direct | 16,768 | 61,980,089 | 61,369,185 | 2,395,137,284 | 167,138 | 41,131,752 |
| Nested | 16,768 | 62,180,276 | 61,569,372 | 2,395,337,471 | 167,138 | 41,131,752 |
| Repeat | 16,768 | 62,180,319 | 61,569,415 | 2,395,337,514 | 167,138 | 41,131,752 |

The direct projection saves 200,230 products by mixing fewer omitted rows. Products decrease on 524 cases and tie on 367. This increases first-pass height by 5,082 rows across the panel. The summed width is 180,176 columns and the largest dense matrix has 461,370 entries. All constructions charge 26,502 inversions after setup. Counts include the complete symbolic construction and each nonzero mixing operation, including unit coefficients. As in #2821, copies, indexing, coefficient generation, discovery and verification are excluded. Matrix entries count available positions, with no timing or elimination arithmetic estimate. [pcc:unverified]

The [independent checker](audit.rs) evaluates every equation on the reconstructed points and checks each homogeneous layer. It orders the affine columns by descending degree, rebuilds the entire lower basis for iteration and checks against $\binom{r+3}{3}-n$ using the actual uneliminated variable count. On the two exceptions it processes 150 additional rows collectively. The [screen](screen.rs) instead multiplies only newly inserted low pivots. Identical systems within an input share the same checked result after exact row comparison. The [rank table](ranks.csv.xz) records deficit after each pass and total rows processed. The [direct](direct.csv.xz), [nested](nested.csv.xz) and [repeat](repeat.csv.xz) tables retain construction and setup costs. [pcc:unverified]

## Replay and proof scope

After the checkpoint gate run `./verify.sh`, optionally supplying a new absolute file path to retain the direct stream. See [protocol](protocol.txt), [input pins](inputs.sha256) and [stream hashes](streams.sha256). [AffineSpan.lean](AffineSpan.lean) proves the one-pass bound from row capacity and completeness, the low rank bound from projection and tightness, stability of a stationary dimension trace under equality propagation, and the resulting strict obstruction for every iteration. The bridge from polynomial spans to those hypotheses and the finite computations remain outside Lean. The [axiom report](lean-axioms.txt) lists propext and Quot.sound, with no axioms for stability. No external kernel replay was run. PCC-20261214-9f8671 awaits independent verification. [pcc:unverified]
