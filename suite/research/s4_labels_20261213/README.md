# One more coordinate suffices for the two-thirds exponent

Fix $n=h+3$ variables with $h\ge1$. Retain the three cubic coefficients of the [shared multiset grid](../s4_shared_grid_20261212/README.md). The optimal worst-case order of ordinary top-form regularity over equivalent presentations is

$$
\Theta_n(w^{2/(n-1)}).
$$

This closes the even-variable gap in the [dimension bound](../s4_lower_20261213/README.md), including $n=4$. It is a representation theorem. The direct construction uses the solution list. A second, potentially exponential route uses quotient arithmetic alone. Neither gives a runtime improvement. [pcc:unverified]

## Selecting independent blocks

Work over any field containing the $w\ge5$ distinct grid elements. Let $S$ be the $s$ surviving coefficient triples after imposing a total quartic monic in $r$ on the cubic grid. Its algebra is $K^S$. If empty, use the equation $1=0$. Otherwise evaluation on the following monomials spans $K^S$ by grid reduction followed by monic division, which does not increase total degree.

$$
u^i v^j r^k,\qquad i+j+k<w,\quad k<4.
$$

Choose the smallest positive integer $b$ with $a^2\le b^h$, where $a=\lceil w/b\rceil$. It exists since $b=w$ works. Take any $s$ independent columns from the evaluation matrix. Group the selected columns by $(I,J)=(\lfloor i/b\rfloor,\lfloor j/b\rfloor)$. At a triple $P$, the row is

$$
\sum_{I,J} u(P)^{bI}v(P)^{bJ} R_{P,I,J},
$$

where $R$ is zero outside the group and has entries $u(P)^{i\bmod b}v(P)^{j\bmod b}r(P)^k$ inside it.

Replace one row by a candidate $R$ preserving nonzero determinant. Such a choice exists by linearity in this row since the current determinant is nonzero. Continue through all rows. This also works at zero coordinates and in small characteristic. Rows assigned to each group now have independent restrictions to its columns, since a dependence would extend by zero. Thus on each group all functions interpolate using **low monomials** with exponents below $b,b,4$. Any subdivision retains this property. [pcc:unverified]

## From groups to a presentation

Give each group a distinct label in $E^h$ with $E$ any $b$ field elements. There are at most $a^2\le b^h$ groups. Append these labels to the corresponding triples. On the lifted set, interpolate within groups and multiply by the product of the $h$ univariate Lagrange indicators for each label. Summing represents every function in degree at most

$$
D=2(b-1)+3+h(b-1).
$$

For clarity, turn this interpolation statement into actual equations. Include a basis of the evaluation kernel through degree $D$. For **each** degree-$(D+1)$ monomial $M$, add $M-p_M$ with $p_M$ any degree-at-most-$D$ interpolant of its values. Every higher monomial reduces in degree by the latter equations. The lower kernel then gives the entire vanishing ideal. This proves that projection preserves the coefficient algebra and yields a bijection. The supplied top forms fill degree $D+1$. The original equations can also be retained. [pcc:unverified]

Taking $b=\min(w,\lceil 2w^{2/(h+2)}\rceil)$ already suffices, since for $b\le w$ we have $a\le 2w/b$ and the uncapped choice satisfies $b^{h+2}\ge4w^2$. Thus the degree is $O_n(w^{2/(n-1)})$. The lower-bound family forces $s=\Omega(w^2)$ and the retained quartic implies $s\le4\binom{n+d-2}{n-1}$ at regularity $d$. This proves matching worst-case order for every fixed $n\ge4$. [pcc:unverified]

The interpolation box has $4b^{h+2}=O_n(w^2)$ columns. The full dense set through $D+1$ has $\binom{n+D+1}n=O_n(w^{2+2/(n-1)})$ columns. Neither count includes computing the relations. A naive determinant selection uses at most $sa^2$ rank checks of size $s$. The [tower](../s4_tower_20261213/README.md) remains an explicit construction for odd counts without this grouping step. [pcc:unverified]

## What can be done from equations alone?

A finite, impractical alternative avoids listing the solutions. Construct the grid quotient using monomials below degree $w$ and reduce products by the grid heads. Mod out by the span of products of the quartic with that basis. This is exactly its principal ideal in the finite grid algebra, so linear algebra gives the dimension $s$, a basis and multiplication in the resulting algebra $A$. This preprocessing can already be as hard as solving the system.

Seek $h$ elements of $A$ as label functions. Test whether the box monomials evaluated **in the algebra** span $A$. A successful test suffices to build the same kernel and interpolants by linear algebra. Projection is preserved since $u,v,r$ generate $A$ and the new variables map to elements of $A$.

Over a finite field of size $q$, exhaustive search takes at most $q^{hs}$ tuples. The determinant construction proves existence over the base field. Over an infinite field, a successful $s$-column minor is a nonzero polynomial in the $hs$ basis coefficients of total degree at most $sh(b-1)$. Testing all tuples from any $sh(b-1)+1$ distinct scalars per coefficient suffices by repeated univariate interpolation. This search uses no point oracle. It offers no efficient preprocessing guarantee. The tests below exercise the list-based construction only. [pcc:unverified]

## Finite checks and the effect of unused labels

Use the [full-grid family](../s4_lower_20261213/README.md). Pick the first pivot columns in increasing lexicographic exponent order. Process triples lexicographically and choose the first working block in row-major order. Encode the block index by base-$b$ digits, least significant first. The initial assignment often leaves labels unused. As an exploratory second pass, number occupied groups from zero and distribute codes by residue modulo the number of groups. Within each group cycle through its codes. No two groups share a code. [pcc:unverified]

The last three columns give **one plus the first degree of surjective evaluation**, for the original triples, initial labels and subdivided labels. This equals the best regularity for each fixed embedding when one may supply the full kernel construction above. Indeed degree-$d$ top-form coverage forces interpolation through $d-1$ by reduction. These are not degrees reached by a solver. The first assignment ties all six four-variable baselines. The subdivision lowers five. It was chosen after observing the ties. [pcc:unverified]

| Width | Variables | Triples | b | Initial groups | Upper bound | Original | Initial | Subdivided |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 5 | 4 | 7 | 4 | 1 | 13 | 3 | 3 | 3 |
| 5 | 6 | 7 | 3 | 1 | 14 | 3 | 3 | 3 |
| 7 | 4 | 13 | 4 | 1 | 13 | 5 | 5 | 4 |
| 7 | 6 | 13 | 3 | 2 | 14 | 5 | 5 | 3 |
| 11 | 4 | 29 | 6 | 1 | 19 | 6 | 6 | 4 |
| 11 | 6 | 29 | 3 | 3 | 14 | 6 | 5 | 4 |
| 13 | 4 | 43 | 7 | 1 | 22 | 7 | 7 | 5 |
| 13 | 6 | 43 | 3 | 4 | 14 | 7 | 5 | 4 |
| 17 | 4 | 61 | 9 | 1 | 28 | 10 | 10 | 6 |
| 17 | 6 | 61 | 4 | 4 | 19 | 10 | 6 | 4 |
| 19 | 4 | 75 | 9 | 2 | 28 | 10 | 10 | 6 |
| 19 | 6 | 75 | 4 | 4 | 19 | 10 | 7 | 4 |

[labels.rs](labels.rs) checks invertibility after each choice and rebuilds the ordinary label-monomial matrix independently. Cutoffs use the recurrence $V_{j+1}=V_j+\sum_i x_i V_j$ on evaluated column spaces starting with constants. The Rust test covers finite matrix ranks only (PCC-20261213-98e7a0). [pcc:unverified]

```sh
exp build -- rustc -O --edition=2021 --test labels.rs -o /tmp/labels-test
/tmp/labels-test
exp build -- rustc -O --edition=2021 labels.rs -o /tmp/labels-report
/tmp/labels-report
exp build -- lean Labels.lean > /tmp/labels-audit.txt
diff -u lean-axioms.txt /tmp/labels-audit.txt
```

[Labels.lean](Labels.lean) uses Std. GridLabels.pick proves the nonzero choice for one combination. GridLabels.selectRows proves simultaneous selection assuming zero-row vanishing and linearity at each position. For the determinant application define the functional as zero on lists of the wrong length. The [audit](lean-axioms.txt) reports propext, Classical.choice and Quot.sound. The determinant properties, support argument, interpolation and ideal construction remain written proofs. No separate lean4checker executable was available. [pcc:unverified]

## Sources checked

The linked local grid, lower-bound and tower notes supply the comparison. The following internal records concern genericity and quasi-subfields and are background only. The local atlas script was encrypted.

- source:c033f44cf64a84845a5911cf527c9c6b — crypto-autoresearcher:ledger/proposals/IDEA-20260901-2fb77b.yaml
- source:6bb3c6480fd2f9069035edc8bc23b09e — crypto-autoresearcher:knowledge/leads/ecdlp/ic-binary/LEAD-ICB-quasi-subfield-polynomials.yaml
