# Regularity two directly from S₄ coefficients

**One 54-entry monomial block works on all 891 fixed algebras over $\mathbb F_{13}$.** The constant and the three plain coordinates leave 50 auxiliary variables. The 1,482 equations have degree of regularity exactly two. Their rows alone span the full affine ideal through degree two. The [constructor](main.rs) reindexes the original grid and symmetric quartic coefficients without the quartic image, quotient basis, dimension or survivor list. [pcc:unverified]

| Uniform input construction | [#2825](../s4_blocks_20261213/README.md) | This block |
|---|---:|---:|
| Regularity | 3 | 2 |
| Auxiliary variables | 42 | 50 |
| Equations | 810 | 1,482 |
| Rows at regularity | 37,260 | 1,482 |
| Columns at regularity | 17,296 | 1,485 |
| Dense positions per input | 644,448,960 | 2,200,770 |

The result is for the constructed presentations on the [width-11 panel](../s4_symbolic_20261213/cases.csv). It gives no bound on the solving degree of the original generators. The number of auxiliary variables is minimal for a uniform regularity-two presentation retaining the original three coordinates. The row minimum below assumes all supplied equations have degree exactly two and one fixed row count must achieve full affine quadratic span. [pcc:unverified]

## Constructing the equations

Read [block.txt](block.txt) in order. An entry $abc$ represents $u^a v^b r^c$ in the elementary symmetric variables. Slot 0 is 1, and slots 1 through 3 are $r,v,u$. A product of two slots represents the sum of their exponents. Choose the lexicographically first sorted pair for each sum. The 1,485 pairs cover all 680 plain monomials through degree 14. [pcc:unverified]

* **805 consistency equations.** For each other pair equate its product with the chosen one. Each auxiliary occurs in a relation expressing it as a product of two earlier slots. Substitution identifies the consistency quotient with the plain polynomial ring. [pcc:unverified]
* **394 grid equations.** Use the 78 original grid generators $G$ of [#2807](../s4_symbolic_20261213/README.md). For each multiplier degree $d=0,1,2,3$, include $u^d G$ for all rows. For the 12 rows with second index 11 include all degree-$d$ multipliers in $u,v$. For the unmodified product include all degree-$d$ multipliers in $u,v,r$. Take the union before lifting each term by its chosen pair. [pcc:unverified]
* **283 quartic equations.** Lift $mQ$ for every plain monomial $m$ through degree ten except $r^{10},vr^9,v^2r^8$. These are multiplier indices 220, 221 and 222. [pcc:unverified]

Both unshifted input families occur. Every added shift is a consequence after substitution, so the generated ideal is exactly the graph ideal. Omitting three shifts preserves that equality automatically. Preserving the quadratic row span takes a separate argument. [pcc:unverified]

## Affine rank and quadratic heads

Write $P_j$ for the plain polynomials through degree $j$. Substitution from the lifted quadratic columns onto $P_{14}$ has kernel spanned by the 805 consistency rows. In each fiber the relations form a star with the chosen pair at its center. [pcc:unverified]

For the grid, the degree-$11+d$ heads have ranks 78, 91, 105 and 120 for $d=0,1,2,3$. The [independent audit](audit.rs) checks these ranks for each mask. To see the structure, use the previous degree basis times $u$ for the terms divisible by $u$. At $u=0$ the unmodified product is $F=\prod_i(vx_i-r)$ and the eleven single replacements have heads $vF/(vx_i-r)$. These 12 binary forms are independent by evaluation at $(1,x_i)$. Multiplying them by $v^d$ covers the binary terms divisible by $v^d$. The additional $v^{d-j}r^j F$ for $1\le j\le d$ cover the remaining terms by triangularity in the power of $v$. Thus the shifts reduce through degree 14 to $P_{10}$. The 286 distinct multiset points give the matching dimension by evaluation. [pcc:unverified]

Let $S$ denote the $n$ grid points where $Q$ vanishes. On the grid algebra, multiplication by $Q$ has rank $286-n$ and kernel the functions supported on $S$. Write $D$ for projection onto the three omitted coefficients of a representative in $P_{10}$. If $D$ maps that kernel onto $\mathbb F_{13}^3$, subtract a kernel element with the same omitted coefficients from any multiplier. Its product with $Q$ is unchanged and the new multiplier uses only retained terms. [pcc:unverified]

The [search](trim.py) builds cardinal functions independently on the support of each multiset, then multiplies by the linear grid factors at nodes outside the support. This gives a nonzero scalar multiple of the grid indicator. Only its degree-ten coefficients are needed. The first triple tested had full projected rank for every input. For verification the Rust audit instead forms the full 286 by 286 monomial evaluation matrix $V$ and solves $V^T W=[e_{220},e_{221},e_{222}]$. It checks each coefficient identity and verifies rank three on the rows of $W$ indexed by $S$. The selected multipliers therefore give all $286-n$ image directions. [pcc:unverified]

The total affine rank is

$$805+394+(286-n)=1485-n.$$

This reaches the evaluation upper bound. Independently, the 54 block monomials have evaluation rank $n$ on each $S$. Hence every quadratic head can be completed to a vanishing polynomial by adding an affine form. Since the rows span every such vanishing polynomial, their highest parts span all 1,431 homogeneous quadratics. Every row is quadratic, so regularity is exactly two. Equivalently, projection to the heads loses precisely $54-n$ dimensions. [pcc:unverified]

## Optimality and selection

Any regularity-two presentation reduces all higher monomials to affine forms. Thus its number of slots including the constant is at least $n$. Inputs (7671,0) and (8123,0) have $n=54$. With three plain variables this forces at least 50 auxiliaries. Conversely, the unmodified [first SAT candidate](trials.txt) at size 54 reached all 891 interpolation targets. The [search](search.py) constrains degree-seven slots, mandatory vertices and edge neighbors, and two-factor coverage with positive-degree factors for all degrees two through fourteen. This enforces triangular splitting for every chosen higher slot. The panel was used in selection and verification. [pcc:unverified]

Inputs (7671,9) and (8123,2) have $n=3$. With at least 54 slots the affine quadratic slice has dimension at least $\binom{55}{2}-3=1482$ on these inputs. When every generator is quadratic, it contributes one row at this degree. Thus 1,482 is the minimum uniform row count under the stated conditions. The matrix is allowed to be redundant on other inputs. This leaves open designs exploiting linear generators, input-specific counts or different completeness requirements. [pcc:unverified]

## Matched costs

| Across all 891 inputs | Equations | Dense matrix positions | Post-input construction products |
|---|---:|---:|---:|
| [#2824 direct](../s4_affine_20261213/README.md) | 16,768 | 41,131,752 | 2,395,137,284 |
| [#2825](../s4_blocks_20261213/README.md) | 721,710 | 574,204,023,360 | 0 |
| Degree seven, all shifts | 1,323,135 | 1,964,855,475 | 0 |
| Degree seven, three shifts removed | 1,320,462 | 1,960,886,070 | 0 |

The new literal matrix has about 293 times fewer positions than #2825 and 47.7 times as many as #2824. The equation stream grows from 41,712,063 to 103,248,009 nonzero terms counting repeated use across cases. Keeping all quartic shifts would write 103,334,868 terms. All policies start with the same 78 grid polynomials and quartic. Lifting copies coefficients and writes fixed signs, charging no field additions, multiplications or inversions. Counts exclude input generation, indexing, copying, discovery, certification and subsequent elimination. Dense positions count rows times columns. No runtime or memory-use measurement is inferred. [pcc:unverified]

## Reproduction

After the checkpoint gate run `./replay.sh` with an optional new absolute output path for the stream. B specifies the ordered block. C lists two equal pairs. G and Q list the mask or parameter, original row index, plain multiplier index and coefficient-index-index triples. Use the common B and C rows and the matching G and Q sections. Multipliers are sorted by total degree, then ascending lexicographic exponent triple. See [input pins](inputs.sha256), [digests](outputs.sha256), [per-case ranks](results.csv.xz) and [protocol](protocol.txt). [pcc:unverified]

The Rust constructor runs before the audit. The [independent translation](reference.py) takes only the unshifted rows from the pinned #2825 stream to reproduce the new equations, then checks the expected table using the parent dimensions. The [tests](test_pair.py) verify every consistency row and triangular split, join parent measurements by input and check the dimension arithmetic. The [trim search](trim.py) reruns separately. Reproduce candidate selection with `exp compute -- python3 -B search.py /tmp/pair-search.cnf` using CaDiCaL 2.1.3. SAT is unnecessary to verify the published positive witness. [pcc:unverified]

[PairLift.lean](PairLift.lean) proves completion of arbitrary heads from interpolation and kernel completeness, removal of coefficients by a kernel correction, the rank sandwich, and the two arithmetic minima from the dimension and row bounds. The polynomial instantiation and finite calculations remain outside Lean. The [axiom report](lean-axioms.txt) lists no axioms for heads and trim, and propext, Classical.choice and Quot.sound across the remaining declarations. No external kernel replay was run. PCC-20261214-4d1dcb awaits independent verification. [pcc:unverified]
