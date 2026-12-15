# Input-only bucket labels for the shared S₄ grid

One extra coordinate gives an $O(w^{2/3})$ ordinary top-form regularity bound. For any fixed $h\ge1$ extra coordinates the bound is $O_h(w^{2/(h+2)})$, matching the [worst-case lower bound](../s4_lower_20261213/README.md). The [determinant construction](../s4_labels_20261213/README.md) needed the survivors or a potentially exponential search. Here the labels depend only on the ordered input grid. The equations use polynomial arithmetic without root finding or rank search. This is a degree bound. Dense coefficient work can still be large. [pcc:unverified]

## Setting and labels

Use the [shared-grid presentation](../s4_shared_grid_20261212/README.md) over a field of characteristic greater than three, a smooth short Weierstrass cubic with parameters $a,b$, a fixed finite fourth coordinate $t$ and a list of $w\ge5$ distinct field elements. Write $u=x+y+z$, $v=xy+xz+yz$, $r=xyz$. The parent note supplies the degree-$w$ multiset equations $G$, their split reduced quotient and the total quartic $Q(u,v,r)=S_4(x,y,z,t)$ monic in $r$. The argument below needs the pair fibers to be nonzero polynomials. An arbitrary monic quartic in $r$ need not satisfy this.

Take the least integer $B\ge1$ with $A=\lceil w/B\rceil$ and $A^2\le B^h$. Split the input list into $A$ consecutive buckets of at most $B$ entries each. Sort each multiset of three by list index with repetitions. Its label is the pair of bucket indices of its first two entries. Encode the pair in $h$ base-$B$ digits, mapping digits to the first $B$ distinct list elements. This works in extension fields as well. The labels make sense on **every** multiset before $Q$ is provided.

For each label let $U$ be the union of its two buckets, $m=|U|\le2B$, and $g(Z)=\prod_{c\in U}(Z-c)$. At least two entries counted with multiplicity belong to $U$. No uniqueness of a pair inside $U$ is needed. [pcc:unverified]

## Why no pair produces a zero polynomial

For any finite $x,y$, $S_3(x,y,Z)$ has coefficients

$$
(x-y)^2,\quad -2((x+y)(xy+a)+2b),\quad (xy-a)^2-4b(x+y).
$$

If the first two vanish, $x=y$ and $F(x)=x^3+ax+b=0$. The constant is $(3x^2+a)^2-8xF(x)$, nonzero by smoothness. Over an algebraic closure factor this nonzero binary quadratic as $(iX+jY)(kX+lY)$. For the other quadratic $S_3(z,t,Z)$ write its coefficients as $d,e,f$. The resultant equals

$$
(dj^2-eij+fi^2)(dl^2-ekl+fk^2).
$$

If $i=0$, the first factor is $j^2(z-t)^2$, a nonzero polynomial in $z$. Otherwise it is $i^2 S_3(t,-j/i,z)$ by symmetry, again nonzero. The second factor has the same argument. Hence $f_{xy}(Z)=S_4(x,y,Z,t)$ is nonzero of degree at most four, including when either binary form has a repeated root. Nonzero constants are allowed. [pcc:unverified]

## A symmetric compression operator

For any polynomial $P$ in the three coefficients, substitute their elementary symmetric expressions to get $p(X,Y,Z)$. Work separately for each label.

1. Reduce $p$ modulo $g$ in each variable to get $R$. This is the symmetric tensor interpolant on $U^3$ of individual degree below $m$.
2. For each ordered pair $x,y\in U$, compute
   $q_{xy}=\operatorname{quo}(p(x,y,Z),g(Z))$ and
   $e_{xy}=q_{xy}\bmod f_{xy}$. Use ordinary polynomial division with the actual degree of $f_{xy}$. A constant divisor gives zero remainder. Always $\deg e_{xy}\le3$ with the zero polynomial allowed.
3. With the Lagrange indicators $L_x$ on $U$, set
   $T(X,Y,Z)=\sum_{x,y\in U}L_x(X)L_y(Y)e_{xy}(Z)$. Return the local polynomial

$$
R(X,Y,Z)+g(Z)T(X,Y,Z)+g(X)T(Y,Z,X)+g(Y)T(Z,X,Y).
$$

This is symmetric because $T$ is symmetric in its first two entries. With $x,y\in U$, only the term with $g(Z)$ can contribute to the correction. Also $R(x,y,Z)$ is the remainder of $p(x,y,Z)$ modulo $g$. Thus the local error on that line is $g(Z)(q_{xy}-e_{xy})$, divisible by $f_{xy}$. This works even when $x=y$, when all three entries belong to $U$, and when $g$ and $f_{xy}$ share a factor. No inverse of $g$ modulo the fiber is used. [pcc:unverified]

Individual degrees are at most $m+3$, so symmetric conversion gives ordinary degree at most $m+3$ in $u,v,r$. Indeed cancel the largest lexicographic term $X^iY^jZ^k$, where $i\ge j\ge k$, with the matching multiple of $u^{i-j}v^{j-k}r^k$. It has individual degrees at most $i$ and total coefficient degree $i$. Continue to zero. Reduce in $r$ by $Q$ to keep exponent below four without increasing total degree. Multiply each local answer by the product Lagrange indicator of its label and sum. For a polynomial also involving label variables, first specialize those variables at each local code. The resulting linear operator $C$ agrees with its input on the lifted solutions and has degree at most

$$
D=2B+3+h(B-1).
$$

Unused codes contribute zero. [pcc:unverified]

## Equations and ideal equality

Write $Y_1,\ldots,Y_h$ for the label variables. Form the graph polynomials $Y_j-L_j(u,v,r)$ by tensor interpolation of the label rule on the **whole** ordered grid followed by symmetric conversion. Each $L_j$ has degree below $w$. This step may visit $w^3$ triples but never tests whether $Q$ vanishes. Together with $G,Q$ these graph equations define an ideal $I$ with quotient the original product of fields on survivors. In particular agreement on those lifted triples is equality modulo $I$, even for empty output.

The following version also keeps the maximum equation degree small. First take remainders of $G,L_j$ in $r$ modulo $Q$. All their terms now belong to

$$
\mathcal M=\{u^iv^jr^k:i+j+k\le w,\ k<4\}.
$$

For each $M\in\mathcal M$ put $P_M=C(M)$. Supply these rows, omitting zero polynomials.

1. Include $Q$ and the monic degree-$B$ node polynomial on the digit alphabet for each $Y_j$.
2. Include $P_1-1$. For each nonconstant $M$ choose one variable divisor $X$ and include $P_M-XP_{M/X}$.
3. In each reduced $G,L_j$ replace every $M$ by $P_M$ linearly. Include the resulting grid equations and the graph equations with these substituted right sides.
4. For each degree-$(D+1)$ monomial $N$ in **all** variables with $r$ exponent below four and each $Y_j$ exponent below $B$, include $N-C(N)$.

All rows lie in $I$ by the compression identity. Conversely, in the quotient by the supplied equations, step 2 gives $P_M=M$ by induction on degree. Step 3 then recovers the reduced generators, and step 1 restores the originals. Therefore the two ideals are equal. No auxiliary variables are needed to represent the $P_M$. They are explicit polynomials. [pcc:unverified]

Give each variable degree one. In the ideal of individual highest homogeneous parts, degree $D+1$ is filled. The digit heads kill high label exponents. The homogeneous quartic head is monic in $r$, so reduction preserves degree and strictly decreases the $r$ exponent. Step 4 kills each remaining monomial since $\deg C(N)\le D$. All supplied equations also have degree at most $D+1$. Thus

$$
d_{\rm reg}\le 2B+4+h(B-1).
$$

The choice $B=\min(w,\lceil 2w^{2/(h+2)}\rceil)$ suffices since $A\le2w/B$. This gives the stated asymptotic bound for the least admissible choice. It need not improve small widths. [pcc:unverified]

## Costs and checks

For fixed $h$, steps 1–3 use $O_h(w^2)$ rows since $|\mathcal M|\le4\binom{w+2}2$ and the parent grid has $\binom{w+2}2$ equations. Step 4 adds at most $4B^h(D+2)$ rows by fixing the label and $r$ exponents and distributing the residual degree between $u,v$. Each compressed polynomial has at most $4B^h\binom{D+2}2=O_h(w^2)$ coefficient slots, hence dense row storage may take $O_h(w^4)$ field elements. The dense ambient space through degree $D+1$ has $\binom{D+h+4}{h+3}$ columns. These bounds describe sizes, not arithmetic time. The direct algorithm uses polynomially many field operations for fixed $h$ since all interpolation tables, polynomial degrees, numbers of variables and loops above have polynomial size with fixed dimension. [pcc:unverified]

[check.rs](check.rs) exhausts the smooth parameter pairs and finite $t,x,y$ over the field of seven elements. The counts of nonzero fibers in degrees zero through four are 30, 0, 558, 1464 and 12354. The second check builds the three local operators on buckets of sizes four and three for $a=b=1$. It uses $P=u^5v^2+r^6+v$, tests all seven $t$ and every ordered triple, and checks the unused code. All 461 ordered zeros matched, including 135 with the last sorted entry outside the union and 251 with repetitions. These categories can overlap. PCC-20261213-48ae2f covers the local test. The executable does not assemble the global coefficient ideal or measure solver time. [pcc:unverified]

```sh
exp build -- rustc --edition=2021 -O -C overflow-checks=yes --test check.rs -o /tmp/bucket-test
/tmp/bucket-test --nocapture
exp build -- lean Buckets.lean > /tmp/bucket-audit.txt
diff -u lean-axioms.txt /tmp/bucket-audit.txt
```

[Buckets.lean](Buckets.lean) uses Std. Buckets.exchange and diagonal check the S₃ identities, factor checks the projective factorization, correction proves the evaluation implication assuming division and interpolation, and recover proves the abstract product induction. The [axiom audit](lean-axioms.txt) reports only propext, Classical.choice and Quot.sound, with no axioms for recover. The nonvanishing argument over the algebraic closure, polynomial interpolation, conversion, ideal equality and size bounds remain written proofs. No separate lean4checker executable was available. [pcc:unverified]

## Sources checked

The linked local shared-grid, dimension and label notes supply the starting equations and comparisons. The following background records concern genericity and quasi-subfields. The local atlas script was encrypted.

- source:c033f44cf64a84845a5911cf527c9c6b — crypto-autoresearcher:ledger/proposals/IDEA-20260901-2fb77b.yaml
- source:6bb3c6480fd2f9069035edc8bc23b09e — crypto-autoresearcher:knowledge/leads/ecdlp/ic-binary/LEAD-ICB-quasi-subfield-polynomials.yaml
