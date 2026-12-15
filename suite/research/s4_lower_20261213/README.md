# When the S₄ regularity bounds are sharp

For the [shared cubic grid](../s4_shared_grid_20261212/README.md), the [five-variable square-root bound](../s4_radix_20261213/README.md) has optimal worst-case order if the original cubic coefficients remain coordinates. The [tower](https://github.com/isogeny-labs/cryptanalysis/pull/2766) also attains the optimal order for any fixed odd variable count at least five in that model. With a logarithmic variable budget the logarithmic order is optimal even for arbitrary relabelings. These are dimension bounds. They give no solver time lower bound. [pcc:unverified]

## A family with many distinct coefficient triples

Take $K=\mathbb F_q$ of characteristic greater than three, the full grid $D=K$, the smooth cubic $Y^2=X^3-X$, and fixed fourth coordinate $t=0$. Here width $w=q$. The quadratic coefficients for the last pair in the parent resultant are $(z^2,2z,1)$. Substituting gives

$$
S_4(x,y,z,0)=H^2,\qquad H=(u+r)^2-4v
=(xy+1)^2 z^2+2(x+y)(xy-1)z+(x-y)^2,
$$

where $(u,v,r)=(x+y+z,xy+xz+yz,xyz)$. This is a special fixed coordinate. It suffices for a worst-case bound. Count all polynomial zeros on the field grid, with no requirement of rational lifts to the cubic. [pcc:unverified]

Write $f(x)=x^3-x$, let $\chi$ be the quadratic character extended by zero, and put $A=\sum_x\chi(f(x))$. The discriminant in $z$ is $16 f(x)f(y)$. When $xy\ne-1$, completing the square gives $1+\chi(f(x))\chi(f(y))$ distinct roots. When $xy=-1$, subtract one from that expression. Indeed the linear case has one root and nonzero square discriminant. If the linear coefficient also vanishes, $x+y=0$ and $x=\pm1$, so the constant is $4$ and there are no roots. Exactly $q-1$ ordered pairs need the correction. Thus the ordered count and the number $s$ of distinct coefficient triples satisfy

$$
N=q^2+A^2-q+1,\qquad s\ge N/6\ge q^2/12.
$$

A monic cubic determines its multiset including repetitions, so each fiber has at most six orderings. The square in the resultant does not double the count. The grid algebra is a product of copies of $K$ and imposing $H^2$ simply retains the factors where $H=0$. For arbitrary widths $w\ge5$, choose the largest power $q$ of five at most $w$ and pad the subfield grid inside $\mathbb F_{q^2}$ to size $w$. The same triples survive, giving $s\ge w^2/300$. [pcc:unverified]

Conversely $s\le4\binom{w+1}2$ for any shared grid with a monic quartic in $r$. Grid reduction spans in degree below $w$, then monic division leaves $r$ exponent below four without increasing degree. There are at most four choices for that exponent per $u,v$ monomial of degree below $w$. [pcc:unverified]

## Dimension obstruction

Let $n$ be the number of variables and $d$ the first degree filled by the ideal of the individual highest homogeneous parts of the supplied equations, all variables of degree one. Assume finite $d$ and that the presentation admits at least $s$ distinct rational solutions, one for each required multiset. Extra fibers are allowed. Evaluation onto these $s$ solutions is surjective by interpolation. Every monomial of degree at least $d$ can be reduced to smaller degree by lifting a homogeneous expression in the top forms. Iteration shows

$$
s\le {n+d-1\choose n}.
$$

If a nonzero polynomial of degree $k$ in the presentation variables vanishes on the selected solutions, multiples of it by all polynomials of degree below $d-k$ lie in the evaluation kernel. Multiplication is injective in the polynomial ring. Thus

$$
s\le {n+d-1\choose n}-{n+d-1-k\choose n}
\le k{n+d-2\choose n-1},
$$

using zero for insufficient upper indices and telescoping. The relation need not be supplied. For original coefficient coordinates one may always use $k=4$, and on the displayed family even $k=2$. Simply dropping the quartic equation while keeping those coordinates cannot avoid this obstruction. [pcc:unverified]

### Consequences for variable budgets

- **Original coordinates or a bounded-degree relation.** At fixed $n\ge3$ the worst-case degree is $\Omega_n(w^{2/(n-1)})$ for fixed $k$. For $n=2\ell+3$, the tower uses $\ell$ levels and gives $O_\ell(w^{1/(\ell+1)})$, the same exponent. The original three-variable system has degree $w$. At $n=5$ this settles the square-root order. This comparison leaves even fixed counts open for coefficient-preserving lifts.
- **Arbitrary labels.** At fixed $n\ge3$ the unrestricted lower bound is $\Omega_n(w^{2/n})$. If given the complete solution list it is sharp. For nonempty output label the $s$ solutions by distinct elements of an $n$-dimensional Cartesian box of side $m=\lceil s^{1/n}\rceil\le w$ (there are at most $w^3$ original triples). Supply each coordinate's monic degree-$m$ vanishing polynomial and the product Lagrange indicator of every unused label, set to zero. The resulting quotient is $K^s$ and the pure power heads give $d\le n(m-1)+1$. An empty output uses the equation $1=0$. This is an existence result with a lookup table. It offers no method for finding the list.
- **Logarithmic budget.** For $n\le C\log w$ with fixed $C>0$ and natural logs, choose a fixed $0<t<1$ with $C\log(1/(1-t))\le1$. Weight monomials by $t$ to the power of their degree. The geometric series gives $s t^{d-1}\le(1-t)^{-n}\le w$. Hence $d\ge 1+\log(w/300)/\log(1/t)$. This matches the order of the binary tower. For any smaller fixed positive budget constant, take a sufficiently large **constant** base $b$ with $2/\log b<C$ and depth $\lceil\log_b w\rceil$. Then $n=2\ell+3\le C\log w$ eventually and the tower bound remains logarithmic. [pcc:unverified]

## Finite checks

The final two columns are the first degrees allowed by the five-variable dimension inequality for $k=4$ and $k=2$. They are lower bounds, not measured regularities. [pcc:unverified]

| Width | Character sum | Ordered zeros | Distinct triples | Quartic bound | Quadratic bound |
|---:|---:|---:|---:|---:|---:|
| 5 | 2 | 25 | 7 | 3 | 3 |
| 7 | 0 | 43 | 13 | 3 | 3 |
| 11 | 0 | 111 | 29 | 4 | 4 |
| 13 | -6 | 193 | 43 | 4 | 4 |
| 17 | -2 | 277 | 61 | 5 | 5 |
| 19 | 0 | 343 | 75 | 5 | 5 |
| 23 | 0 | 507 | 107 | 5 | 6 |
| 29 | 10 | 913 | 179 | 6 | 6 |
| 31 | 0 | 931 | 185 | 6 | 6 |
| 37 | 2 | 1337 | 259 | 7 | 7 |
| 41 | -10 | 1741 | 329 | 7 | 7 |
| 43 | 0 | 1807 | 343 | 7 | 8 |
| 47 | 0 | 2163 | 407 | 7 | 8 |
| 53 | -14 | 2953 | 543 | 8 | 9 |
| 59 | 0 | 3423 | 629 | 8 | 9 |

[The Rust test](counts.rs) evaluates the original resultant on each ordered triple, checks the identity and the count for each pair, collects coefficient triples in a set and checks $6s=N+3N_{x=y}+2N_{x=y=z}$ by the permutation action. The finite test is recorded as PCC-20261213-9ae45c. [pcc:unverified]

```sh
exp build -- rustc --edition=2021 --test counts.rs -o /tmp/lower-tests
/tmp/lower-tests
exp build -- rustc --edition=2021 counts.rs -o /tmp/lower-counts
/tmp/lower-counts
exp build -- lean Lower.lean > /tmp/lower-audit.txt
diff -u lean-axioms.txt /tmp/lower-audit.txt
```

[Lower.lean](Lower.lean) uses Std with the pinned toolchain. GridLower.specialize, expand, discriminant and completeSquare check the displayed polynomial identities over a commutative ring. GridLower.size proves the natural number inequality conditional on the ordered count and fiber bound. The character count, fiber argument, interpolation, Hilbert estimates and asymptotics remain written proofs. [The axiom audit](lean-axioms.txt) lists propext, Classical.choice and Quot.sound. No separate lean4checker executable was available. [pcc:unverified]

## Sources checked

The shared-grid note supplies the resultant and grid algebra. The linked radix and tower results supply the upper bounds. The two internal catalog records below concern genericity and quasi-subfields and are background only. The local atlas script was encrypted.

- source:c033f44cf64a84845a5911cf527c9c6b — crypto-autoresearcher:ledger/proposals/IDEA-20260901-2fb77b.yaml
- source:6bb3c6480fd2f9069035edc8bc23b09e — crypto-autoresearcher:knowledge/leads/ecdlp/ic-binary/LEAD-ICB-quasi-subfield-polynomials.yaml
