# Optimal regularity under constant row operations

**No invertible constant row transformation lowers regularity on any of the twelve tested systems.** For the [three-variable and four-variable inputs](../s4_bucket_check_20261213/README.md), respectively, the optima are 5 and 15 at width 5, 7 and 15 at width 7, and 9 and 18 at width 9. These are exact finite results for both tested fourth coordinates. The theorem below explains why a single echelon calculation suffices to minimize over all row choices. [pcc:unverified]

[Exact profiles and costs](results.csv) · [One-page report](report.pdf) · [Rust](main.rs) · [Partial Lean proof](Filtered.lean) · [Protocol](protocol.txt)

![Remaining dimensions before and after elimination one degree below regularity](report.svg)

## The degree filtration gives the optimal heads

Let $F$ be a list of $m$ polynomials over a field $K$, $V$ their **linear** span and $R_d$ the homogeneous polynomials of degree $d$. Allow $AF$ for any $A\in\mathrm{GL}_m(K)$. Ignore zero rows when collecting heads. For $d\ge0$ set

$$
V_{\le d}=V\cap R_{\le d},\quad H_d=\pi_d(V_{\le d}),\quad J_*=(H_d:d\ge0),
$$

where $\pi_d$ takes the degree-$d$ component. The restriction to $V_{\le d}$ matters. Reading the degree-$d$ components of higher rows without first canceling the higher terms could add invalid heads.

**Claim.** The minimum ordinary top-form regularity over all allowed inputs equals the first $d$ with $(J_*)_d=R_d$, using infinity if no such degree exists. One echelon basis achieves this optimum simultaneously in every graded dimension. [pcc:unverified]

Every nonzero transformed equation belongs to $V$, so its highest homogeneous part belongs to the corresponding $H_d$. Hence its list's head ideal is contained in $J_*$. Conversely, order columns with highest total degree first, use any fixed tie order, and perform Gaussian elimination on the full affine coefficient matrix. Row additions, swaps and nonzero rescalings are invertible. Keep any trailing zero rows conceptually.

In a nonzero combination of echelon rows, the earliest participating pivot cannot cancel. All later participating rows vanish in that column. Its degree therefore equals the maximum participating row degree. Consequently $V_{\le d}$ is spanned by exactly the echelon rows of degree at most $d$. Projecting onto degree $d$ shows that the degree-$d$ pivot rows' heads span $H_d$. These heads are independent by their distinct pivots. In particular $\dim H_d=\dim V_{\le d}-\dim V_{\le d-1}$, taking $V_{\le-1}=0$. This attains $J_*$ and proves the claim. It also explains why the **maximum input degree** cannot decrease under an invertible row transformation. [pcc:unverified]

The restriction to field coefficients is essential. Adding a variable multiple of an equation can enlarge $V$ even though it preserves the generated polynomial ideal. Any gain beyond the displayed optima needs a change outside this class.

## Computation and checks

[main.rs](main.rs) includes the pinned generator unchanged. It checks the published row counts, terms, dense slots, maximum degrees and original regularities. Each normalized echelon row has a recorded expression using its input and earlier pivots. Reconstructing the input from the expression checks each elimination, including dependencies. Every input is then reduced to zero against the final basis. Reversing input order must reproduce the pivot columns and the full optimized deficit vector. No additional solution data is used. [pcc:unverified]

For the original and echelon lists separately, compute $J_d$ by adjoining the degree-$d$ heads to the sum of $X_iJ_{d-1}$ over variables, starting with zero in degree $-1$. This recurrence accounts for all homogeneous multiples by induction. Echelon rank gives the dimension. The colon-separated profiles in the CSV are $\dim R_d-\dim J_d$ from degree zero through the first zero deficit. The implementation asserts completion within the published degree bound on these inputs. It is not a general infinity test.

For a strict control take $x^2,x^2+y,y^3$. The original head ideal is $(x^2,y^3)$ with deficits $(1,2,2,1,0)$. Cancellation exposes $y$ and gives $(x^2,y)$ with deficits $(1,1,0)$. Both vectors are checked. On the actual three-variable inputs the grid heads are already independent in degree $w$ and the quartic lies below them. Their profiles cannot improve. The bucket profiles do improve before the cutoff, but at width 9 the degree-17 deficit only falls from 240 to 198. [pcc:unverified]

## Preprocessing and storage

The CSV records field operations for the forward pass in generator order only. Each nonzero pivot normalization costs one inversion and one multiplication per nonzero entry. Each cancellation charges a multiplication and subtraction per nonzero pivot entry, including the leading entry. Modular reductions, memory traffic, generator work, trace checks, reverse replay and homogeneous rank calculations are excluded. Inversions count as primitive operations even though the code finds them by trial in the field of 13 elements.

For width 9 and fourth coordinate 3, the bucket pass uses 2,791,622 multiplications, 2,470,414 subtractions and 436 inversions. It takes 493 rows to 436 nonzero rows and 342,226 terms to 321,208. The corresponding three-variable pass grows from 8,115 to 8,279 terms. The two dense counts use nonzero rows times the number of columns through maximum degree. They describe coefficient slots, not peak memory. Savings in nonzero counts need not offset elimination work. No runtime comparison is implied. [pcc:unverified]

## Replay and scope

From this directory run `./verify.sh` on the lab host after the repository checkpoint gate. It checks [input hashes](inputs.sha256), compares the [Lean audit](lean-axioms.txt), compiles with Rust 2021 edition and overflow checks, selects only the new test and diffs all CSV rows. Test selection avoids rerunning the imported affine quotient test. The paired run used commit fb1d4e9d3 and Rust 1.100.1. Use `python3 report.py` and `rsvg-convert -f pdf -o report.pdf report.svg` to rebuild the figure. PCC-20261213-f91339 covers finite checks only. [pcc:unverified]

Filtered.above proves vanishing above the selected pivots. Filtered.leading establishes noncancellation at the largest column index. Filtered.bounded proves the degree cutoff for selected nonzero scaled rows with distinct pivots and nondecreasing column weights. The list representation indexes columns from low to high, eliminating the greatest first. The projection and ideal argument and the identification with Rust remain written. The pinned Lean module uses Std. The audit lists propext, Classical.choice and Quot.sound. No separate lean4checker executable was available. [pcc:unverified]

## Sources checked

The linked paired note supplies the inputs and the definition of regularity. The internal catalog records below concern genericity and quasi-subfields and provide background only.

- source:c033f44cf64a84845a5911cf527c9c6b — crypto-autoresearcher:ledger/proposals/IDEA-20260901-2fb77b.yaml
- source:6bb3c6480fd2f9069035edc8bc23b09e — crypto-autoresearcher:knowledge/leads/ecdlp/ic-binary/LEAD-ICB-quasi-subfield-polynomials.yaml
