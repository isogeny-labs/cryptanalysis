# The lowest attainable S₄ regularity on 891 width-11 inputs

All **76 exceptions** from [#2802](../s4_eight_20261213/README.md) reach degree 7 or below at multiplier cap 10. Of these, 31 reach 6 and 45 stop at 7. Independent interpolation proves that the latter 45 cannot improve further in the same coordinates. In all 891 cases the full cap-10 profile matches the interpolation bound, and no smaller cap attains that bound. [pcc:unverified]

![Distribution of optimal cutoffs by first multiplier cap reaching at most 7](report.svg)

| First cap reaching at most 7 | Cases | Optimal cutoff | Surviving triples |
|---:|---:|---:|---:|
| 9 | 4 | 2 | 3–4 |
| 9 | 36 | 4 | 4–10 |
| 9 | 65 | 5 | 8–30 |
| 9 | 710 | 6 | 12–43 |
| 10 | 31 | 6 | 45–46 |
| 10 | 45 | 7 | 51–54 |

## Scope and meaning of the bound

Use the same 891 masks and fourth coordinates as [the previous run](../s4_eight_20261213/results.csv.gz). A mask records the included field elements by bit index. Each grid has $\binom{13}{3}=286$ multisets of three nodes from eleven values in $\mathbb F_{13}$. Write $u,v,r$ for their elementary symmetric coordinates and $Q$ for the fixed $a=b=1$ resultant. The regularity statistic is the first degree filled by the ideal of individual highest forms, using a filtered echelon basis of the available affine relations. A cap $k$ makes available $N(Qp)$ for all monomials $p$ through degree $k$, where $N$ is grid normal form. Keep the grid equations. The cap comparisons concern that expansion model. [pcc:unverified]

Let $S$ be the surviving triples and $V_j$ the functions on $S$ obtained by evaluating polynomials of total degree at most $j$, with $V_{-1}=0$. Put $h_j=\dim V_j-\dim V_{j-1}$. If $V_j=V_{j-1}$, multiplication by each coordinate sends $V_{j-1}$ into itself. Thus the spaces stabilize and exhaust all functions, by finite interpolation. For these nonempty inputs the first zero of $h$ equals one plus the least interpolation degree.

Every degree-$j$ highest form of a relation vanishing on $S$ maps to zero in $V_j/V_{j-1}$. So does every degree-$j$ multiple of such a head. The full homogeneous space maps onto this quotient. Its dimension $h_j$ is therefore a lower bound on the missing dimension for **any** presentation preserving these solutions in the same coordinates and degree convention. Conversely, a homogeneous polynomial in this kernel agrees on $S$ with a lower-degree polynomial. Their difference supplies the required vanishing relation. With all vanishing relations the missing dimension is exactly $h_j$. This argument does not constrain other embeddings or weighted degrees. [pcc:unverified]

## Why the bound is attained

The [split grid algebra](../s4_shared_grid_20261212/README.md) identifies polynomials below degree 11 with all functions on the 286 grid entries. Every function vanishing on $S$ is a multiple of $Q$ there. Divide by $Q$ away from its zeros and assign zero on the zeros. A degree-at-most-10 polynomial represents this multiplier. Consequently the full cap-10 affine span contains all normal forms vanishing on $S$. Its rank must be $286-|S|$. The [test](main.rs) checks this rank and equality of every deficit through the first zero with a separately computed evaluation profile. [pcc:unverified]

For the direct cap comparison, start from the common cap-7 basis and multiply previous grid normal forms by the last dividing variable. Cap 8 gives regularity 9 on all inputs. Cap 9 reproduces each earlier profile exactly, including the 76 failures to fill degree 7. Cap 10 strictly improves every cutoff. The spans are nested, so these adjacent failures and successes establish the minimum caps in the table. For instance, mask 7671 with fourth coordinate 3 has four survivors and profile $1,3,0$ at cap 10, compared with cutoff 7 at cap 9. [pcc:unverified]

## Two constructions

The [protocol](protocol.txt) compares replacement presentations over the common cap-7 base. It does not require retaining the special extra rows of #2802. Adding those earlier valid relations as well cannot lower the cutoff below the interpolation bound.

* **Filtered remainders.** Insert the full cap in the old basis. Visit new echelon pivots in increasing degree. Keep a row if products of its head raise the rank at the target degree. Reinsert only the kept rows over the base and recompute the profile. Targeting 7 at the first sufficient cap uses 6–26 extra rows. Targeting the optimum at cap 10 uses 3–15.
* **Evaluation dependencies.** Independently enumerate sorted triples by recovering the two $S_3$ quadratics from values at $0,1,-1$ and testing their resultant. Compute evaluation gains by sparse elimination. Then, in a separate dense pass, evaluate monomials through the optimum in ascending degree with an identity block recording polynomial coefficients. Eliminate evaluation entries first. Every dependency gives a polynomial vanishing on $S$. Check each against the full grid remainder span, verify that the dependency basis reproduces the evaluation gains, and apply the same rank-selection procedure. [pcc:unverified]

After the first run, a further check removed the cap-7 base from the evaluation construction and retained only $Q$ and the grid. The same optimum was reached in every case. The three optimum constructions selected equal numbers of rows per input, 7,087 total per construction. This does not prove their sizes minimal or their rows identical. Interpolation requires knowing the survivors. Enumerating them already solves that part of the original problem. [pcc:unverified]

## Arithmetic and limitations

| Computation across 891 inputs | Multiplications | Subtractions | Inversions |
|---|---:|---:|---:|
| Direct cap 9 | 2,476,193,953 | 2,464,096,456 | 135,256 |
| Direct cap 10 | 4,637,283,680 | 4,623,909,417 | 167,486 |
| Cap 10 plus reduced selection | 4,644,191,163 | 4,629,968,627 | 241,258 |
| Evaluation construction with cap-7 base | 73,914,795 | 59,960,257 | 183,833 |
| Evaluation construction with only quartic and grid | 68,705,776 | 54,488,336 | 192,443 |

Direct counts start with the cap-7 basis and cached remainders. Each cap charges cumulative grid reductions and insertions plus its final profile. Reduced selection adds target-block updates, reinsertions and a fresh profile. The evaluation columns charge dense monomial evaluation, tagged elimination, insertions, selection and the reduced profile given the survivors and target degree. The last row includes inserting the quartic. These are matrix costs. They exclude input generation, checking against the reference, the independent sparse evaluation audit, discovery of the target degree, indexing, copying and modular reductions. [pcc:unverified]

For scale, a separate source-level count for finding the survivors gives 17,852,718 products. Each input calls the quadratic routine 66 times for pairs and 286 times for the second quadratic. Each call has six evaluations of eight products and two further products. Each triple costs eight products for the resultant and each survivor five more for coordinates. This count includes products by constants, counts squaring once and assumes no compiler simplification. It excludes additions and bookkeeping. The table and this enumeration estimate do not establish an end-to-end speedup. [pcc:unverified]

## Replay and proofs

After the lab checkpoint gate run `./verify.sh`. It checks the [input pins](inputs.sha256), [all rows](results.csv.gz) and [axiom log](lean-axioms.txt). The workflow also compares the first 26 columns with the [initial run](initial.csv.gz). Run `python3 report.py` to check panel membership and prior costs, and `rsvg-convert -f pdf -o report.pdf report.svg` to regenerate the [PDF](report.pdf). The finite claim PCC-20261214-8189e9 awaits independent verification. [pcc:unverified]

The [Lean replay](https://github.com/isogeny-labs/cryptanalysis/actions/runs/49202814600/job/151364090470) checked [GridFloor.image and GridFloor.saturation](Floor.lean). The first proves the pointwise image statement given zero multiplication and division cancellation. The second propagates stabilization given monotonicity, a one-step propagation hypothesis and exhaustion. The audit records propext, Classical.choice and Quot.sound. Formalization is partial. The grid identification, evaluation-space hypotheses, highest-form argument and finite results remain outside Lean. No fresh external kernel replay was run. [pcc:unverified]

The next question is whether a small subset of the final multiplier layer can reproduce the interpolation optimum without using survivor coordinates during construction.
