# Regularity two on all 182 wide grids

**One 57-slot block attains both size bounds at widths 12 and 13.** It contains 23 monomials and 34 polynomials of eight terms each. There are 53 auxiliary variables after keeping the constant and the three elementary symmetric coordinates. Each input gets 1,643 quadratic equations. The [finite audit](audit.csv.xz) finds all 1,596 quadratic heads and affine rank $1653-n$, where $n$ is the quotient dimension. [pcc:unverified]

The fixed field is $\mathbb F_{13}$. All 13 parameters are used on each of the 13 distinct twelve-element subsets and the full field. This includes parameter 7, with 29–38 zeros on the smaller grids and 42 on the full grid. These are ranks and arithmetic costs of these particular presentations. They give no solving degree claim about the original inputs. [pcc:unverified]

| Width | Cases | Dimension | Grid rows | Retained quartic rows | Consistency rows |
|---|---:|---:|---:|---:|---:|
| 12 | 169 | 10–55 | 605 | 354 | 684 |
| 13 | 13 | 26–57 | 514 | 445 | 684 |

## Why mix the slots

An affine quotient whose degree-two heads span all quadratics is spanned by the constant and variables, by induction on degree. The full grid at parameter 0 has dimension 57. With at least 57 slots the space of polynomials through lifted degree two has dimension at least 1,653. On (7679,9) and (8187,2) the quotient dimension is ten. To span the vanishing slice through degree two with a fixed count of quadratic generators therefore requires at least 1,643 rows. These minima concern a uniform presentation with all generators of degree exactly two and full affine span at that degree. Linear generators with extra shifts and input-specific counts are outside this argument. [pcc:unverified]

**A triangular monomial block of size 57 fails.** In the [SAT encoding](search.py), choose ordinary monomials through degree eight. Every exponent of degree two through sixteen must split into two selected positive-degree factors. For a selected exponent through degree eight this enforces a triangular definition. For an unselected exponent it is necessary for pair coverage anyway. The constant and three coordinates are required. Homogenizing to degree eight with a fourth slack variable, every vertex and its edge neighbors are forced by the doubled vertices and their neighbors in degree sixteen. The pair indicators encode conjunction, and a sequential counter bounds the number of remaining selections. [pcc:unverified]

The size-57 instance has an independently checked [DRAT result](obstruction.txt). The time-limited [trials](trials.txt) at 58 through 64 were inconclusive. The obstruction is specific to this triangular monomial family and full ordinary pair coverage. [pcc:unverified]

The first low block contained 22 monomials. Even fourfold products of its members missed all ten degree-fifteen permutations of $(2,2,11),(2,5,8),(5,5,5)$. The [first trials](first.txt) reached rank at most 959. Adding $uvr$ permits these products. The [search](mixed.py) selects eight-term combinations from products of the 23 low slots. The second trial with eight terms reached rank 969. Each new slot has a triangular quadratic definition, checked term by term. Selection and checking may use point data. The [constructor](lift.py) takes only the frozen [block](block.txt) and coefficient rows, with no dimension or zero-set input. [pcc:unverified]

## From pair coefficients to equations

Let $P_d$ be the space of ordinary polynomials through degree $d$. The rows of $A$ are the 1,653 pair products expanded in the 969 monomials of $P_{16}$. Let $L$ consist of 969 independent rows selected in pair order, including the first 57 affine pairs. The section $C=L^{-1}$ lifts a plain row $r$ to the coefficients $rC$ on those pairs. For each remaining pair use its difference with the lift of its expansion. The 684 differences have an identity minor and vanish under substitution, so they span the kernel of $A$ on row vectors. Every triangular definition belongs to this kernel. Consequently the consistency ideal alone is the graph ideal of all the slots. [pcc:unverified]

Lift the selected plain rows and add the first consistency row to each. Its unique nonbasis term guarantees exact degree two. Row subtraction recovers each ordinary lift. The unshifted grid and quartic are included, and every extra row is a multiple of an input after substitution. The resulting ideal is exactly the graph over the original quotient. [pcc:unverified]

## Grid and quartic rank

For width $w$, let $N=\binom{w+2}{3}$ be the number of multisets of three nodes. Multiplying the cubic $T(X)=X^3-uX^2+vX-r$ evaluated at all grid nodes, with up to two Hasse derivative replacements as in [the input adapter](../s4_symbolic_20261213/algebra.rs), gives polynomials vanishing at all those multisets. A multiset supplies three roots counted with multiplicity, so some node has multiplicity greater than the derivative order used there. The grid heads cover degree $w$. The audit directly checks their rank and every shifted layer through degree sixteen. For each additional degree use the previous layer times $u$, then at $u=0$ the single replacement rows and unmodified product with powers of $v,r$ as in [the grid argument](../s4_pair_20261213/README.md#affine-rank-and-quadratic-heads). Thus the grid rows span the evaluation kernel in $P_{16}$. Independent evaluation on $P_{w-1}$ is invertible. [pcc:unverified]

In this grid algebra multiplication by $Q$ has rank $N-n$, since it acts diagonally on functions. All shifts through multiplier degree $w-1$ suffice. Shifts through $w-2$ number only 286 and 364 respectively, below $N-n$ throughout. Thus the ordinary uniterated grid-plus-quartic truncation needs degree at least $w+3$ for the complete image in the grid algebra. This bound is sharp. Width 12 still uses grid shifts through degree 16 to reduce every pair column. [pcc:unverified]

The [omitted indices](omit.txt) are zero-based in ascending total degree and lexicographic order. Each line gives width, search trial and ten indices. The [search](trim.py) verifies that the ten coefficient functionals restrict surjectively to the kernel of multiplication by $Q$. Indeed the inverse grid evaluation columns at the zeros span this kernel. Subtract a kernel vector to clear the ten coefficients without changing the product. Independently, the [audit](audit.py) ranks the actual retained shifted evaluations. The lifted rank is therefore $684+(969-N)+(N-n)=1653-n$. [pcc:unverified]

The 57 slots interpolate on the full zero set for each parameter and hence on every subset by restriction. Any quadratic head can be completed to a vanishing polynomial by an affine correction, and the computed rank gives every such polynomial. This proves regularity two. The audit also verifies the slot rank directly on each subset. [pcc:unverified]

## Why three rounds suffice

The [Rust reducer](main.rs) works in the grid quotient, with columns only through ordinary degree $w$. It uses the unshifted grid and the quartic multiples through degree $w$. All these multiples are retained. Write $H_d=QP_d$ in the grid quotient. Insert multipliers through degree $w-5$, then grid rows, then degree $w-4$ multipliers. The grid provides all top pivots, so the lower rows span $H_{w-4}$. A low representative times a coordinate still fits in degree $w$. [pcc:unverified]

Tag a seed by the least coordinate index in its multiplier, ordered $u,v,r$ as 0,1,2. Visit axes in descending order. At axis $j$ multiply only the previous round's pivots tagged at least $j$ and tag new pivots by $j$. To prove the rule, let $B_{d,j}$ be the span of degree-$d$ products of $Q$ with multipliers using only coordinates numbered at least $j$. After processing axis $j$ the span is $H_{d-1}+B_{d,j}$. This holds for the seeds by their insertion order. In the next layer use $B_{d,j}=B_{d,j+1}+x_j B_{d-1,j}$ with $B_{d,3}=0$. Previous pivots tagged at least $j$ span the latter parent space modulo $H_{d-2}$. Shifting that error puts it in $H_{d-1}$, already present. This proves the induction, even when a dependent candidate adds no pivot. Three rounds reach $H_{w-1}$. The omitted high shifts change neither this image nor the quotient. [pcc:unverified]

Back substitute through the largest coordinate product of a free column. Higher monomials follow by removing a coordinate, reducing the parent and applying the known coordinate products to that representative. This preserves the class by ideal closure. Apply the pair expansion to these ordinary normal forms. The audit checks free-column independence, every ordinary and pair representative, every materialized equation and every lifted row's ordinary expansion. [pcc:unverified]

## Cost boundaries

| [Ordered elimination](results.csv.xz) | Products | Signed additions | Inversions |
|---|---:|---:|---:|
| Setup through seeds, included in totals | 441,232,883 | 433,746,784 | 41,673 |
| Width 12 total | 1,334,760,971 | 1,324,619,752 | 63,053 |
| Width 13 total | 147,894,488 | 146,899,119 | 5,947 |
| Combined | 1,482,655,459 | 1,471,518,871 | 69,000 |

The solver uses 455 or 560 columns. Counts charge a product and signed addition per nonzero tail update, an inverse and one product per nonzero pivot tail entry for nonunit normalization, and all products and accumulations on nonzero factors during back substitution, reconstruction and application of pair coefficients. These are cold per-input solves from ordinary coefficients with the fixed expansion available. Input generation, discovery, copying, sign choices, indexing and checking are excluded. [pcc:unverified]

**Dense lifting is expensive.** Building the common template once, including pair expansion, costs 1,320,431,372 products, 1,318,147,610 additions and 871 inversions with the supplied dense Gauss–Jordan implementation. A literal $1643$ by $1653$ lift takes 2,715,879 entries per case. Forming it by the given dense dot products costs another 900,463,599 products and 901,119,555 additions per case including the fixed kernel correction. These are logical field counts, with 968 additions per length-969 dot product. The implementation uses exactly representable integer sums in binary64 before reduction. The 39,053,910 nonzero ordinary terms across the panel can instead remain factored. The solver never needs the dense lift. [pcc:unverified]

## Reproduction

After the checkpoint gate run `./replay.sh /tmp/wide-output` with a fresh directory. Within this research directory use `python3 lift.py /tmp/wide-output 8191 7 /tmp/wide-seven.npy` to materialize one input. Columns are the unordered slot pairs in lexicographic order, with constant slot 0. The first 684 rows are the shared kernel. The rest are grid and then selected quartic rows. [pcc:unverified]

The binary forms follow the [results](results.csv.xz) order. Each case stores a byte dimension, that many little-endian 16-bit free column indices, then row-major bytes for the 969 ordinary and 1,653 pair forms. [Digests](outputs.sha256) cover these outputs and a materialized example. The [discovery record](mixed.txt) reproduces with `exp compute -- python3 -B mixed.py /tmp/new-block.txt` using a fresh path. Check the negative result with `exp compute -- ./obstruction.sh` using CaDiCaL and drat-trim. The positive construction is independently checkable without SAT. [pcc:unverified]

[WidePair.lean](WidePair.lean) covers the span transfer given kernel and lift inclusion, interpolation by restriction, the ordered step given the prefix decomposition, the size inequalities and the two numerical degree gaps. The polynomial instantiation, rank computations, SAT encoding and induction on layers are outside Lean. See the [axiom report](lean-axioms.txt) and [CI invocation](../../../.github/workflows/s4-widepair.yml). No separate kernel replay was run. [pcc:unverified]

PCC-20261214-766023 awaits independent verification. [pcc:unverified]
