# One extra polynomial lowers S₄ regularity on 35 fixed inputs

Start with the [filtered presentation](../s4_collision_20261213/README.md) at multiplier cap $w-4$. Keep its rows and append just

$$
F=N(u^{w-3} Q),
$$

where $N$ reduces by the multiset grid and $Q$ is the quartic in elementary symmetric coordinates $u,v,r$. This preserves the affine ideal since $F$ differs from the product by grid multiples. In all 35 S₄ cases where degree $w-1$ lacked one dimension, the new cutoff is $w-1$ instead of $w$. This row was the first candidate in the [fixed search](protocol.txt). Only the codimension-one cases underwent the search. [pcc:unverified]

![The 35 one-row drops and two rank-three exceptions](report.svg)

## How to decide whether the gap is evaluation

Use the first degree filled by the ideal of highest forms after filtered echelon reduction as the regularity measure. Let $d=w-1$, and let $H$ contain all degree-$d$ multiples of the filtered heads, including heads from lower-degree cancellations. When the span has codimension one, solve for its nonzero annihilator $h$ by triangular substitution. The top degree-$d$ part of a candidate pairs nontrivially with $h$ exactly when it supplies the missing direction directly. Then the degree fills. A zero pairing leaves open what further cancellations could do. [pcc:unverified]

Over any field, form the three-column matrix $C$ with entries $C_{a,i}=h(X^a X_i)$ for $|a|=d-1$ and $X=(u,v,r)$. For $d\ge1$, the functional is proportional to evaluation at a projective point over that field **if and only if** $C$ has rank one. Indeed evaluation factors every entry as $c x^a x_i$. Conversely choose a nonzero column $b$ and write each column as $x_i$ times that column, with $x_b=1$. Replace one letter of any monomial at a time by $X_b$. Commutativity lets us move each replacement to the end. After all replacements,

$$
h(X^e)=x^e h(X_b^d).
$$

The last factor cannot vanish because $h$ is nonzero. This argument uses no factorials and also applies in small characteristic. The ratios recover the unique normalized direction. [pcc:unverified]

## The quadratic restriction behind 33 cases

The following explanation came **after** inspecting the [first replay](https://github.com/isogeny-labs/cryptanalysis/actions/runs/49197446778/job/151346718477). For $t\ne7$ in $\mathbb F_{13}$ put $y=7+5/(t-7)$. With $a=(7-y)^2$, substitution into the [input quadratic](../s4_bucket_check_20261213/main.rs) gives $S_3(7,y,Z)=a(Z-t)^2$. Also $S_3(t,t,z)=bz+c$ with $b=-4(t^3+t+1)\ne0$ for those twelve values. Hence the resultant restricts to

$$
S_4(7,y,z,t)=a^2(bz+c)^2.
$$

The [test](main.rs) checks the quadratic coefficients and all thirteen values of $z$ for each such $t$. The exceptional value 7 satisfies $7^3+7+1=0$ in this field. [pcc:unverified]

When $y<w$, the grid contains the $w$ samples of the line

$$
(u,v,r)=(7+y,7y,0)+z(1,7+y,7y).
$$

For any multiplier $p$ of degree at most $w-4$, $N(pQ)$ and $pQ$ coincide on these samples. Their restrictions have degrees at most $w-1$ and $w-2$ respectively. They are equal as univariate polynomials by interpolation. Thus every degree-$w-1$ head from the affine row span vanishes at the line direction. This argument alone leaves the heads of lower-degree rows open. The full homogeneous block checks their multiples as well. For the extra multiplier $u^{w-3}$ the same interpolation gives leading coefficient $a^2 b^2\ne0$ at degree $w-1$. Whenever the gap is one and this direction survives, that proves the extra row fills it. [pcc:unverified]

For all 60 tested S₄ cases with $t\ne7$, enumeration found precisely this direction when $y<w$, and none when $y\ge w$. Of the 35 one-dimensional S₄ gaps, 33 are evaluations. At width 11 the cases $t=5,8$ have $y=11,12$ respectively and flattening rank three. They refute a universal evaluation explanation. Both still have a nonzero pairing with the chosen row. At $t=7$ the five grids have 3 through 7 rational directions respectively and larger gaps. [pcc:unverified]

## Transient and persistent deficits

The [75 rows](results.csv) use all fourth coordinates and two controls at each width from 9 through 13. The colon-separated gaps and regularities run from cap $w-4$ through $w-1$. Every initial profile matches #2781. Every final profile agrees with independent evaluation on surviving triples as in the [threshold study](../s4_threshold_20261213/README.md). At that cap the multipliers span every grid function. Multiplication by $Q$ spans exactly the functions vanishing on survivors. Thus the last gap equals the gain in interpolation rank in degree $w-1$. A positive gain forces that cutoff for every equivalent presentation in these coordinates, since full head coverage would reduce all monomials of that degree and higher. [pcc:unverified]

- All 65 S₄ cases fill degree $w-1$ by cap $w-3$. In the 35 selected cases the full next layer reaches $w-2$, one degree better than the single row.
- For $r^4+u$, the direction $[0:1:0]$ survives even through cap $w-2$. Every next-layer direct pairing fails. Only the final cap removes the gap.
- For $r^4$, the missing dimension stays $w$ at every cap. Here the survivors have $r=0$ and are the width-$w$ multiset grid of pairs. Already their count $\binom{w+1}2$ exceeds the number $\binom{w}2$ of two-variable monomials through degree $w-2$. This is an interpolation obstruction. [pcc:unverified]

## Costs and checks

The 35 successful extensions used 1,868,044 incremental field multiplications together, versus 65,699,279 for the entire next layer. Both start with the filtered basis and cached remainders at cap $w-4$. The first counts the shifts and grid reductions tried, one dense dot product per attempt given the annihilator, insertion and recomputing the profile. The second counts all further shifts, reductions and insertions through the next cap and its profile. These totals exclude obtaining the annihilator, direction classification, setup, inversions and verification. They compare different final cutoffs and do not measure end-to-end speed. Zero in one_reg or one_mul means no row selected. Trials distinguish misses from untested cases. Flat is zero when the rank test was inapplicable. [pcc:unverified]

After the lab checkpoint gate, run `./verify.sh` to check the pins, Rust output and Lean log. Rebuild the [figure](report.pdf) with `python3 report.py` and `rsvg-convert -f pdf -o report.pdf report.svg`. The finite claim PCC-20261214-66ec0c awaits independent verification. [pcc:unverified]

The [pinned Lean replay](https://github.com/isogeny-labs/cryptanalysis/actions/runs/49197639721/job/151347356861) checked [Direction.factor and Direction.converse](Direction.lean). The former proves the replacement argument for words given normalized column ratios and rotation invariance. The latter gives the ratio identity for a product with unit pivot. The [axiom audit](lean-axioms.txt) reports propext and Quot.sound for the former and propext for the latter. Formalization is partial. Matrix rank, identification with monomials, interpolation, the resultant identity and the computations remain outside Lean. No external kernel replay was run. [pcc:unverified]

## Next question

Can a small selection of further rows match the full next layer at $w-2$? Compare the rank of lower heads generated by cancellations with the number of rows added, including instances where the direct pairing vanishes.
