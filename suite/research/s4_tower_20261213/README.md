# Two terminal equations for the cubic multiset grid

The [one-level construction](../s4_radix_20261213/README.md) adds a relation per boundary monomial. Here **two** redundant equations suffice for a square-root bound. A tower gives logarithmic ordinary top-form regularity with logarithmically many variables. Dense matrices can get much larger. All results concern presentations, with no runtime or solving-degree claim. [pcc:unverified]

## The presentation

Use the [shared grid](../s4_shared_grid_20261212/README.md) over a field on $w\ge5$ distinct elements. Its generators $G$ have degree $w$ and their top forms span the degree-$w$ piece in $u,v,r$. Take any total quartic $Q$ monic in $r$, in particular the fixed-coordinate S₄ there. The original regularity is $w$ since only the quartic head contributes below that degree. Regularity here is the first degree filled by the ideal of the individual highest homogeneous parts of the supplied equations, grading every variable by one.

Choose integers $b\ge2$, $\ell\ge1$. Write

$$
B=b^\ell,\quad S=2\ell(b-1),\quad
L=S+4+\lfloor(w-1)/B\rfloor,\quad d=S+2L+2.
$$

Use $r$ and two chains $U_0=u, V_0=v$ through $U_\ell,V_\ell$. Include $Q$ and the $2\ell$ equations $X_i^b-X_{i+1}$ for $X=U,V$ and $0\le i<\ell$.

To compress, first divide by $Q$ in $r$, keeping only the remainder. Replace each $u^a$ by the product with the lower $\ell$ base-$b$ digits of $a$ as exponents on $U_0,\ldots,U_{\ell-1}$ and exponent $\lfloor a/B\rfloor$ on $U_\ell$. Do the same for $v$. Include every nonzero compressed $G$.

Finally, for each $X=U,V$ include

$$
X_\ell^L-\operatorname{compress}\left(\operatorname{rem}_{G}(X_0^{BL})\right).
$$

Here $\operatorname{rem}_G$ reduces to degree below $w$ by the original grid alone. Cancel each highest term by a monomial multiple of a linear combination of the $G$ with the required degree-$w$ head. Each cancellation introduces only lower degrees. This can be expensive. The construction needs no list of solutions. [pcc:unverified]

Eliminating graph variables by substitution gives the original polynomial ring. The compressed generators there differ from $G$ by multiples of $Q$. Both terminal equations reduce to zero modulo the grid and $Q$. This gives an isomorphism of quotient algebras, including the empty case. The two equations are additional consequences, separate from the graph definitions. [pcc:unverified]

## Proof of the bound

Division by $Q$ preserves the total degree bound since every replacement of $r^4$ has degree at most four and smaller $r$ exponent. For a terminal remainder term $u^i v^j r^k$ we have $i+j+k<w$ and $k<4$. Its compressed degree is at most

$$
S+\lfloor i/B\rfloor+\lfloor j/B\rfloor+k\le L-1.
$$

Thus the terminal heads are pure powers. Already the graph heads, the two terminal heads and the quartic head give the Hilbert series

$$
(1+\cdots+t^{b-1})^{2\ell}
(1+\cdots+t^{L-1})^2 (1+t+t^2+t^3).
$$

Indeed the power heads truncate all variables except $r$, then division by the monic quartic head over this truncated ring is unique. The last nonzero degree is $S+2(L-1)+3=d-1$. Adding the remaining heads can only decrease the first vanishing degree. Hence $d_{\rm reg}\le d$. Equality for the smaller head ideal does not imply equality for the supplied system. [pcc:unverified]

- With one level, $d=6b+4+2\lfloor(w-1)/b\rfloor$. Choosing $b$ near $\sqrt{w/3}$ gives $4\sqrt{3w}+O(1)$. At width 256 this trades the previous 16,698 boundary rows and bound 45 for two terminal rows and bound 114 using $b=9$.
- At fixed depth, $b=\lceil w^{1/(\ell+1)}\rceil$ gives $O_\ell(w^{1/(\ell+1)})$ and $n=2\ell+3$ variables. The dense count through $d$ is $\binom{n+d}n=O_\ell(w^{2+1/(\ell+1)})$.
- With $b=2$ and $\ell=\lceil\log_2 w\rceil$, $d=6\ell+10$. The dense count is $\binom{8\ell+13}{2\ell+3}$, polynomial in $w$ but already enormous on the examples below. [pcc:unverified]

## What survives structural reduction?

The displayed Hilbert series sums to $4B^2L^2$. In the affine system, graph and terminal replacements strictly lower degree. Quartic replacements of equal degree decrease the exponent of $r$. Hence the same box spans after reduction. More precisely, under graded lex with $r$ first the leading monomials of these equations are pairwise coprime. They form a Gröbner basis for this subsystem, so the box size is exact before imposing compressed grid generators. [pcc:unverified]

For the binary choice above this size is $O(w^2\log^2 w)$. A better balance takes $m=\lceil\log_2 w\rceil$, $\ell=\lceil\log_2(w/m)\rceil$ and $b=2$. Then $w/m\le B<2w/m$, $L\le3m+4$ and $d\le8m+10$. The box now has **$\Theta(w^2)$** slots since $BL\ge w$ for every choice. The dense column counts below are before this reduction. Constructing terminal tails, applying the grid equations and eliminating dependencies still cost work. This is no improvement in order over the [quadratic candidate count](../s4_rank_profile_20261212/README.md) of the specialized method. [pcc:unverified]

| Width | Base | Depth | Variables | Terminal exponent | Degree bound | Dense columns |
|---:|---:|---:|---:|---:|---:|---:|
| 64 | 5 | 1 | 5 | 24 | 58 | 7028847 |
| 64 | 2 | 6 | 15 | 16 | 46 | 70539987842520 |
| 256 | 9 | 1 | 5 | 48 | 114 | 182637273 |
| 256 | 4 | 2 | 7 | 31 | 76 | 4151918628 |
| 256 | 2 | 8 | 19 | 20 | 58 | 507749884105448600 |
| 1024 | 18 | 1 | 5 | 94 | 224 | 5022337545 |
| 1024 | 6 | 2 | 7 | 52 | 126 | 124397910208 |
| 1024 | 2 | 10 | 23 | 24 | 70 | 3735497878529723371260 |
| 65536 | 148 | 1 | 5 | 740 | 1776 | 148490205488261 |
| 65536 | 2 | 16 | 35 | 36 | 106 | 1602527623556390737509847883878440 |

## Reproduction and proof scope

Run locally from this directory with the pinned Lean and Rust 2021 edition.

```sh
exp build -- lean Tower.lean > /tmp/tower-audit.txt
diff -u lean-axioms.txt /tmp/tower-audit.txt
exp build -- rustc --edition=2021 --test counts.rs -o /tmp/tower-tests
/tmp/tower-tests
exp build -- rustc --edition=2021 counts.rs -o /tmp/tower-counts
/tmp/tower-counts
```

[Tower.lean](Tower.lean) uses Std. Tower.digits bounds the recursive digit cost and Tower.tail proves the strict terminal inequality. Tower.capped bounds a list sum. Tower.cover proves membership at and above the cutoff given graph divisibility, terminal divisibility and the homogeneous quartic reduction implication for a predicate on exponent lists. The [audit](lean-axioms.txt) reports propext and Quot.sound. The polynomial interpretation, grid equivalence, Hilbert series and asymptotic estimates remain written proofs. No separate lean4checker executable was available. [pcc:unverified]

[The integer test](counts.rs) checks the largest admissible quartic exponent for every pair of input exponents and multiplies the Hilbert factors for widths 5–48, bases 2–9 and depths 1–6. PCC-20261213-7a3537 covers that finite test only. It does not check polynomial coefficients or solver performance. [pcc:unverified]

## Sources checked

The merged radix note and its shared grid reference supply the starting construction. The same two internal catalog records on genericity and quasi-subfields provide context only. The local atlas script was encrypted.

- source:c033f44cf64a84845a5911cf527c9c6b — crypto-autoresearcher:ledger/proposals/IDEA-20260901-2fb77b.yaml
- source:6bb3c6480fd2f9069035edc8bc23b09e — crypto-autoresearcher:knowledge/leads/ecdlp/ic-binary/LEAD-ICB-quasi-subfield-polynomials.yaml
