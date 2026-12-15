# Multiplier thresholds for the three-variable S₄ presentation

**All six examples require multiplier degree $w-1$ to attain their best cutoff.** The first improvement occurs sooner. Width 9 first drops at multiplier degree 6, then skips from regularity 8 to 6 at degree 7. These are finite results for two fourth coordinates at each width. They do not imply that every grid requires the last degree. [pcc:unverified]

[Thresholds](thresholds.csv) · [All 42 profiles and costs](results.csv) · [One-page report](report.pdf) · [Rust](main.rs) · [Protocol](protocol.txt)

![Regularity as the maximum multiplier degree increases, with first drop costs](report.svg)

## What is minimized?

Use the [original three-variable presentation](../s4_shared_grid_20261212/README.md) with the Hasse product grid generators $G$ and the quartic $Q$. The [fixed panel](../s4_bucket_check_20261213/README.md) has $a=b=1$ over the field of 13 elements, fourth coordinate 0 or 3 and shared list $0,\ldots,w-1$.

At each $k$ retain **all** monomial multiples through multiplier degree $k$ of every original equation. Call their linear span $W_k$. The [degree filtration](../s4_row_span_20261213/README.md) produces a basis attaining the smallest ordinary top-form regularity over all invertible scalar row operations on this list. Write $d_k$ for that first full homogeneous degree. These nested spans make $d_k$ nonincreasing. The multiplier cap differs from both the maximum input degree $w+k$ and $d_k$. No adaptive multiplication after degree falls is included. [pcc:unverified]

| Width | Solution counts at t = 0, 3 | First k with a drop | First k at optimum | Regularity from k = 0 onward |
|---:|---:|---:|---:|---|
| 5 | 7, 5 | 3 | 4 | 5, 5, 5, 4, 3 |
| 7 | 13, 10 | 4 | 6 | 7, 7, 7, 7, 6, 5, 4 |
| 9 | 21, 15 | 6 | 8 | 9, 9, 9, 9, 9, 9, 8, 6, 5 |

The sequences agree within each pair. The dimensions at smaller degrees need not agree. For example at width 9 and $k=8$, the two top-ideal quotient profiles through the cutoff are $(1,3,6,9,2,0)$ and $(1,3,6,3,2,0)$. At the first possible collision $k=w-4$, the degree-$(w-1)$ deficits are 11, 12 and 9 for widths 5, 7 and 9 respectively. In each case their decreases from the original deficit are 3, 10 and 21, exactly the number of degree-$(w-4)$ monomials. These directions alone did not fill that degree. [pcc:unverified]

## How the checks work

The [grid remainder identity](../s4_one_round_20261213/README.md) states that the part of $W_k$ below degree $w$ is exactly the normal forms of $pQ$ with $\deg p\le k$. The grid heads already fill degree $w$. The main path therefore eliminates the grid once, then constructs each new remainder from a previous one by a variable shift and degree-$w$ cancellation. It filters the remainders incrementally. For each degree below $w$ it forms the homogeneous matrix of all monomial multiples of the current heads in that degree. Columns minus rank gives the deficit. The CSV profiles run from degree zero through the first zero.

The direct verifier instead expands raw multiples of every equation through $k$, uses a sparse echelon matrix with the opposite tie order and computes each homogeneous piece by multiplying a basis of the previous piece by the three variables and adding the new heads. It compares **every deficit** to the remainder method. Both paths use the same original equations. The $k=0,1$ profiles also have to match the two preceding studies. [pcc:unverified]

For the endpoint check, enumerate sorted triples separately. Reconstruct the S₃ quadratics from values at $0,1,-1$ using the symmetric identity $(xy+xz+yz-1)^2-4(x+y+z)(xyz+1)$, then test the resultant. On the surviving coefficient triples, record rank gains per degree for monomial evaluations. This check uses the sparse rank primitive but no grid normal forms.

Why stop at $w-1$? Every grid function has a representative of degree below $w$. Multiplication by $Q$ in the split grid algebra therefore spans all functions vanishing on survivors by that cap. The remainder rank then equals the full grid size minus the survivor count, which the test checks. Below $w$ all vanishing relations are now available. Their degree-filtered heads have codimensions equal to the successive evaluation rank gains by rank-nullity. The test requires the entire endpoint profile to agree with those gains. One plus the first surjective evaluation degree is also a lower bound for any equivalent presentation in these same coordinates, since top coverage reduces all higher monomials. Thus no larger multiplier degree can improve on this endpoint. The observed minimum $k$ attaining it comes from checking every earlier degree. [pcc:unverified]

## Costs and scope

At width 9, fourth coordinate 3 and $k=8$, the remainder matrix has 165 rows and 165 columns versus 9,240 rows and 1,140 columns for the raw expansion. The remainder route uses 131,096 field multiplications for grid setup, 660,148 for normal forms, 774,770 for filtration and 2,687 for the final rank profile. That totals 1,568,701 for this single target cap or 1,602,112 including profiles for every preceding cap. Direct affine elimination alone uses 385,507,749 multiplications under the specified ordering. The comparison concerns these implementations. It is not a timing or end-to-end solver result. [pcc:unverified]

The CSV records multiplications, subtractions and inversions separately. Grid setup is charged once per case, normal forms and filtration cumulatively through $k$, and homogeneous ranks separately at each $k$. Direct affine counts are cumulative and exclude the direct homogeneous check. Normalizing a pivot charges one inversion plus one multiplication per nonzero entry. Cancellation charges a multiplication and subtraction per nonzero pivot entry. Index shifts, copying, generating the common inputs, modular reductions, and solution verification are excluded. Logical matrix sizes do not measure peak memory. The generator wrapper also constructs an unused bucket input, outside the accounting boundary.

Run `./verify.sh` from this directory after the lab checkpoint gate. The script checks [file pins](inputs.sha256), runs only the new Rust test with overflow checks, and compares the full results and the [derived summary](summary.py) byte for byte. The initial run used 755047dbe. Rebuild the figure with `python3 report.py` and `rsvg-convert -f pdf -o report.pdf report.svg`. The finite checks are recorded as PCC-20261213-12690b without independent signed verification. [pcc:unverified]

## Sources checked

The linked local studies supply the generator, previous profiles, grid identity and interpolation bound. The internal records below concern genericity and quasi-subfields and supply background only.

- source:c033f44cf64a84845a5911cf527c9c6b — crypto-autoresearcher:ledger/proposals/IDEA-20260901-2fb77b.yaml
- source:6bb3c6480fd2f9069035edc8bc23b09e — crypto-autoresearcher:knowledge/leads/ecdlp/ic-binary/LEAD-ICB-quasi-subfield-polynomials.yaml
