# Five variables for the shared S₄ grid

The [three-variable presentation](../s4_shared_grid_20261212/README.md) has ordinary top-form regularity $w$. Adding two powers gives **an upper bound of order $\sqrt w$** with the same quotient algebra. The construction needs explicit redundant equations. Computing their coefficients can be expensive. This is a mathematical comparison only. [pcc:unverified]

## Construction and proof

Work over a field with $w\ge5$ distinct grid elements. Take the parent note's multiset grid generators $G$ of degree $w$, whose top forms span all degree-$w$ forms in $u,v,r$. Take any total quartic $Q$ monic in $r$ (including the parent's fixed-coordinate S₄). Below degree $w$ the baseline top ideal has only multiples of the quartic head and cannot fill a whole homogeneous piece. At degree $w$ it does. Throughout, regularity means the first degree filled by the ideal of the individual highest homogeneous parts of the supplied equations. All variables have degree one. [pcc:unverified]

Choose an integer $b\ge2$ with $T=2b+1\le w$. Set

$$
D=T+\lfloor(w-T)/b\rfloor,\qquad d=D+1.
$$

Use variables $u,v,r,A,B$. Supply the following polynomials.

1. Include $u^b-A,v^b-B,Q$.
2. For each $G$, divide by $Q$ in $r$ and retain the remainder. Replace every $u^{ba+i}v^{bc+j}$ by $A^a B^c u^i v^j$ with $0\le i,j<b$. Include this compressed remainder if nonzero.
3. For every degree-$d$ monomial $M=u^iv^jr^k A^a B^c$ with $i,j<b$ and $k<4$, include $M-C(M)$. To form $C$, substitute the powers for $A,B$. Reduce modulo the **grid alone** to degree below $w$, then divide by $Q$ and compress as in step 2. Grid reduction simply cancels each highest term by a multiple of a degree-$w$ linear combination of the grid generators, descending in degree. It requires no solution list.

Substitution induces an isomorphism after imposing the two graph equations. Modulo $Q$, step 2 then recovers every original grid generator. Every difference in step 3 belongs to the resulting ideal by construction. This proves equality of quotient algebras, including for the zero algebra. [pcc:unverified]

Division by $Q$ never increases total degree since every replacement for $r^4$ has degree at most four and smaller $r$ exponent. After compression let $s=i+j+k\le T$ and $h=a+c$. For an input of degree at most $w$, $s+bh\le w$, hence

$$
s+h\le \lfloor(w+(b-1)s)/b\rfloor\le D.
$$

Thus each step 3 head is precisely $M$. In degree $d$, all monomials with $i\ge b$ or $j\ge b$ belong to the top ideal by the graph heads. For $k\ge4$ reduce by the homogeneous quartic head, preserving degree and strictly decreasing $k$. Every remaining monomial is covered by step 3. Therefore $d_{\rm reg}\le d$. Taking $b$ near $\sqrt{w/2}$ gives $d\le 2\sqrt{2w}+O(1)$. This is an upper bound, with no assertion of sharpness. [pcc:unverified]

## Size and limitations

For each low triple there are $d+1-i-j-k$ choices of $(a,c)$. Summing gives $2b^2(2d+1-2b)$ extra rows, beyond the three fixed equations and at most $\binom{w+2}2$ compressed grid equations. With the suggested scaling this adds $O(w^{3/2})$ rows. Each reduced tail has at most $4b^2\binom{D+2}2=O(w^2)$ terms, so even storing the extra tails densely can cost $O(w^{7/2})$ field slots. [pcc:unverified]

The last columns count **all** monomials through the indicated degree, $\binom{w+3}3$ and $\binom{d+5}5$. The latter grows as $O(w^{5/2})$. Neither count models sparse elimination, precomputation, degree falls or pruning by the quartic. The parent project's [specialized method](../s4_rank_profile_20261212/README.md) already uses only quadratically many candidate columns. [pcc:unverified]

| Width | Radix | Degree bound | Extra rows | Original columns | Lifted columns |
|---:|---:|---:|---:|---:|---:|
| 16 | 3 | 11 | 306 | 969 | 4368 |
| 32 | 4 | 15 | 736 | 6545 | 15504 |
| 64 | 6 | 22 | 2376 | 47905 | 80730 |
| 128 | 8 | 31 | 6016 | 366145 | 376992 |
| 256 | 11 | 45 | 16698 | 2862209 | 2118760 |
| 1024 | 23 | 90 | 142830 | 180007425 | 57940519 |

## Replay and proof map

Run in this directory with Rust and the pinned Lean toolchain.

```sh
exp build -- lean Radix.lean > /tmp/radix-audit.txt
diff -u lean-axioms.txt /tmp/radix-audit.txt
exp build -- rustc --test counts.rs -o /tmp/radix-test
/tmp/radix-test
exp build -- rustc counts.rs -o /tmp/radix-counts
/tmp/radix-counts
```

[Radix.compress](Radix.lean) proves the integer inequality with the bounds above. Radix.cover proves degree coverage for any monomial predicate satisfying graph divisibility, boundary inclusion and the homogeneous monic reduction implication. The Lean proof is partial. The polynomial ideal interpretation, substitution isomorphism, reductions and asymptotic counts are written arguments. The [axiom audit](lean-axioms.txt) reports propext and Quot.sound. The module imports only Std. The project pins the parent corpus version. No external proof library is used. The separate lean4checker executable was unavailable. [pcc:unverified]

[The Rust test](counts.rs) enumerates compressed exponents and boundary monomials for every allowed radix at widths 5 through 48 (PCC-20261213-0d534d, integer counts only). It does not check polynomial coefficients. [pcc:unverified]

## Sources checked

The linked shared grid and rank profile notes supply the baseline. Two internal catalog leads concerned genericity and quasi-subfields. Neither supplies the proof above. Only catalog text was available for these records.

- source:c033f44cf64a84845a5911cf527c9c6b — crypto-autoresearcher:ledger/proposals/IDEA-20260901-2fb77b.yaml
- source:6bb3c6480fd2f9069035edc8bc23b09e — crypto-autoresearcher:knowledge/leads/ecdlp/ic-binary/LEAD-ICB-quasi-subfield-polynomials.yaml
