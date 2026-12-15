# One round of variable multiples on the shared S₄ grid

**Regularity stayed unchanged in all twelve cases.** Eight systems gained independent top forms below the cutoff. For the width-9 four-variable input with fourth coordinate 3, the missing dimension in degree 17 fell from 198 to 136. Preprocessing rose from 2,791,622 to 208,320,090 field multiplications, and the cutoff stayed at 18. This panel gives no reason to pay for a full round solely to reduce regularity. [pcc:unverified]

[Paired counts and degree profiles](results.csv) · [One-page report](report.pdf) · [Protocol](protocol.txt) · [Driver](main.rs) · [Conditional Lean proof](Round.lean)

![Degree deficits and preprocessing counts before and after adding variable multiples](report.svg)

## What changed

Use exactly the [twelve original systems](../s4_bucket_check_20261213/README.md) and [constant row baselines](../s4_row_span_20261213/README.md). The field has 13 elements. Each of the three widths 5, 7 and 9 has two fixed fourth coordinates, 0 and 3. The original and constant-row regularities coincide at 5, 7 and 9 for the cubic coefficients and 15, 15 and 18 with the bucket label. The comparison uses only the supplied equations.

For input span $V$, form $W=V+\sum_i X_i V$ once. The polynomial ideal stays fixed because the list retains every input and each extra row is already in the ideal. Compute a degree-compatible echelon basis of $W$ and generate the homogeneous ideal of its individual highest parts. Its first full degree is the optimal ordinary top-form regularity for this enlarged row span by the [filtered basis argument](../s4_row_span_20261213/README.md). Multiplications in the subsequent homogeneous rank calculation are solely to test coverage. They do not feed new affine rows back into $W$. [pcc:unverified]

Let $H_d(V)$ be the degree-$d$ components of combinations of degree at most $d$. Before allowing cancellations between shifted rows, their heads span

$$
T_d=H_d(V)+\sum_i X_i H_{d-1}(V)\subseteq H_d(W).
$$

These naive heads generate exactly the previous top ideal. The CSV's excess by degree is $\dim H_d(W)-\dim T_d$. The total counts additional independent heads relative to that vector space. Some are already in the previous **ideal** by higher multiples. The deficit vector separately gives the codimension after ideal generation. Its first zero is the cutoff. A positive deficit at the preceding degree rules out any earlier zero since a filled degree fills every higher one. [pcc:unverified]

A control makes the distinction visible. In $x^2+y,xy,y^3$, multiplying by variables leaves the head ideal unchanged until cancellation. Then $y(x^2+y)-x(xy)=y^2$ fills the missing degree-two direction, moving the cutoff from 3 to 2. The test checks both profiles and the new head count. [pcc:unverified]

## Why the three-variable panel stalls

There is a shortcut for **any** multiplier bound $k$ on the original cubic-coefficient equations. Let $G$ be the [degree-$w$ shared grid generators](../s4_shared_grid_20261212/README.md), $Q$ the quartic, $R$ the polynomial ring and $N$ the unique remainder of degree below $w$ modulo the grid. Write

$$
W_k=\sum_{g\in G}R_{\le k}g+R_{\le k}Q.
$$

Then

$$
W_k\cap R_{<w}=N(R_{\le k}Q).
$$

Indeed a low-degree member of the left side is its own remainder, so the grid summands disappear. Conversely, reducing $pQ$ for $\deg p\le k$ uses grid multipliers of degree at most $k+4-w$ whenever reduction is necessary. The grid heads span degree $w$, so canceling each homogeneous layer introduces only lower layers. Since $w\ge5$, all these multipliers are allowed. This proves the reverse inclusion. [pcc:unverified]

If $k+4<w$, no reduction occurs. All new heads below $w$ are multiples of the quartic head, and grid heads already fill degree $w$. Thus regularity remains exactly $w$ throughout that range. At $k=1$ this covers widths 7 and 9. Width 5 is the first possible collision. Reducing $uQ,vQ,rQ$ gives at most three additional directions, and both inputs attain three in degree four. Eleven dimensions remain missing. [pcc:unverified]

For the four-variable inputs the same grid argument does not apply. Cancellation first reduces a deficit in degree 2, 6 or 3 for widths 5, 7 or 9 respectively. The last positive deficits shrink from 114 to 54, 120 to 58 and 198 to 136. These rank witnesses explain the finite obstruction without extrapolating it to additional rounds. [pcc:unverified]

## Costs and verification

The driver regenerates the original equations, checks all prior counts and profiles, then appends each variable times each original row. Multiplication by a variable shifts indices. The forward pass charges one inversion per pivot, scaling of nonzero entries, and one multiplication and subtraction per nonzero pivot entry used in a cancellation. Counts exclude index shifts, generator work, trace replay, profile evaluation and cross-checks. The original list requires zero row preprocessing. The constant and one-round passes are alternatives starting from that list. Terms count nonzero coefficients. Dense slots count rows times all monomials through the corresponding maximum degree, which rises by one in the expanded input. Neither measure is peak memory.

Both expansions, starting from the raw list and from its constant basis, undergo trace replay and reduction. Their bases must reduce mutually to zero and give identical graded deficits. The profile of the shifted constant basis before cancellation must equal the old optimum. The fresh computation uses no solution counts. The evidence is finite and producer-reported (PCC-20261213-bccb4d). [pcc:unverified]

Run `./verify.sh` here on the lab host after the checkpoint gate. It checks the [source pins](inputs.sha256), compares the Lean audit, and diffs all rows. The selected Rust test uses edition 2021 with overflow checks and skips both imported suites. The original run used commit 17404f4c4. Rebuild the plot with `python3 report.py` and `rsvg-convert -f pdf -o report.pdf report.svg`.

Round.image checks the abstract remainder identity assuming additivity, grid annihilation, identity on low elements and the bounded reduction lift. Round.below proves the low-degree special case. The polynomial interpretation, grid reduction degree bound and rank arguments remain written proofs. Lean uses Std. The [audit](lean-axioms.txt) lists propext, Classical.choice and Quot.sound. No separate lean4checker executable was available. [pcc:unverified]

## Sources checked

The linked shared-grid, paired and filtered notes define the inputs and comparisons. The internal records below concern genericity and quasi-subfields and supply background only.

- source:c033f44cf64a84845a5911cf527c9c6b — crypto-autoresearcher:ledger/proposals/IDEA-20260901-2fb77b.yaml
- source:6bb3c6480fd2f9069035edc8bc23b09e — crypto-autoresearcher:knowledge/leads/ecdlp/ic-binary/LEAD-ICB-quasi-subfield-polynomials.yaml
