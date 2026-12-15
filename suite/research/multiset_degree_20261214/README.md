# How low can the auxiliary degrees go?

On the thirteen full summation grids over $\mathbb F_{13}$, one shared polynomial suffices at regularity budget six. In the elementary coordinates $u,v,r$, use
$$
 y=uv+6r^2+3v^2.
$$
This uses one auxiliary, the certified minimum, and degree two is necessary. More generally four [ordered lists](formulas.json) supply the definitions by prefix across the whole panel. The [direct constructor](fixed.py) applies them in coefficient coordinates without a label search or surviving tuples. [pcc:unverified]

## Which degree is optimized?

Keep the original elementary coordinates and the minimum auxiliary count $a$ for each budget $D$ from [#2852](../multiset_actions_20261214/README.md). We minimize the largest **ordinary total degree in the original elementary variables** needed to represent any auxiliary. We track the regularity of the resulting graph rows separately. When $a=0$ we record degree zero by convention. [pcc:unverified]

Let $A$ be the finite split algebra over $K=\mathbb F_q$ of dimension $n$. The filtration $F_i$ is the image of the original polynomials of degree at most $i$, with $F_i=0$ for negative $i$. Write $h_i=\dim F_i$. In a filtered monomial basis, $h_i$ is the number of basis words of length at most $i$. Multiplication gives $F_i F_j\subseteq F_{i+j}$ for nonnegative indices. [pcc:unverified]

Set $L=D-1$. The full highest-part layer at degree $D$ implies that the lifted monomials through degree $L$ must span $A$, by canceling the highest degree of every higher polynomial. Conversely a full span suffices for a graph presentation of regularity at most $D$ by the ordered reductions of [#2851](../multiset_budget_20261214/README.md). Thus only the filtered span is needed to bound the definition degree. [pcc:unverified]

## A lower bound with two cutoffs

Suppose every definition $y_i$ lies in $F_e$. Put $c_j=[z^j](1+z+\cdots+z^{q-1})^a$. For each $s\ge L$ it is necessary that
$$
 n\ \le\ h_s + \sum_{j=1}^L c_j
 \left[h_{L-j}-h_{\max(s-ej,\ L-j+1-e)}\right]_+ ,
$$
where $[x]_+=\max(0,x)$. The [search](search.py) uses the smallest right side over these cuts. Beyond the first saturated filtration level, $h_s=n$ already. [pcc:unverified]

To prove it, reduce all auxiliary exponents below $q$ using $Y_i^q=Y_i$. The resulting blocks are $y^\beta F_{L-j}$ for $|\beta|=j$, and there are $c_j$ blocks at weight $j$. Start with $F_s$, which already contains $F_L$, and add blocks by increasing weight. For any block of positive weight consider the coefficient space mapped into the quotient by the span so far. Two subspaces map to zero. [pcc:unverified]

1. If a coefficient $v$ has degree at most $s-ej$, its entire product $v y^\beta$ belongs to $F_s$. [pcc:unverified]
2. If $v$ has degree at most $L-j+1-e$, choose any factor $y_i$ of $y^\beta$. Then $v y_i\in F_{L-j+1}$, so the product already belongs to the block for $\beta-\mathbf e_i$, processed one weight earlier. [pcc:unverified]

The two subspaces are nested. Their sum within $F_{L-j}$ therefore has dimension $h_{\min(L-j,\max(s-ej,L-j+1-e))}$. Subtract from $h_{L-j}$, sum the incremental rank bounds and use the necessary full span. This proves the displayed inequality. It is necessary only. A successful formula with degree equal to the lower bound certifies optimality without relying on any unsuccessful search. [pcc:unverified]

For example, at $t=0$, $D=5$, one auxiliary is optimal. If it were quadratic, the cut $s=4$ would allow at most $34+10+6+3+1=54$ dimensions, short of 57. A cubic does work. At $t=7$, $D=3$, five auxiliaries are necessary. Cubic definitions would give at most $25+15=40$ dimensions at $s=4$, short of 42. A quartic list works. [pcc:unverified]

## Shared definitions and construction

Use the following lookup for the [published lists](formulas.json). Take the first $a$ entries of the indicated list. A word such as 002 denotes $u^2r$ with indices 0, 1, 2 standing for $u,v,r$. Coefficients are reduced modulo 13. The list called linear is for attaining linear span at budget two and contains monomials of degrees two through six. [pcc:unverified]

| Budget | Parameters | List | Minimum maximum degree |
|---:|---|---|---:|
| 2 | All | linear | 6 |
| 3 | All except 7 | deg3 | 3 |
| 3 | 7 | deg4 | 4 |
| 4 | 0 | deg2 | 2 |
| 4 | 2, 3, 6, 7, 9 | deg3 | 3 |
| 4 | 1, 4, 5, 8, 10, 11, 12 | deg4 | 4 |
| 5 | 2, 3, 6, 9 | deg2 | 2 |
| 5 | All other parameters | deg3 | 3 |
| 6 | All | deg2 | 2 |
| 7 | All | empty | 0 |

In particular, the one-auxiliary cases at budget five use either the opening quadratic or $u^2r+8uv^2+7v^3$. The four nonempty lists together contain 68 polynomials with 93 nonzero terms. The same formulas apply before reduction in each parameter's quotient. [pcc:unverified]

The [frozen protocol](protocol.txt) starts from the filtered monomial bases and multiplication matrices of [#2852](../multiset_actions_20261214/README.md). It checks their hashes and the prior tables before comparison. For budget two, extend all active affine spans by the same monomial whenever it increases rank in every active quotient. Retire each quotient when it reaches full rank. This greedy scan succeeds with a 53-monomial list. [pcc:unverified]

At budgets three through six group by degree bound, including different budgets in the same group. Generate ordered lists by SHAKE256 with deterministic term sampling, increasing the number of terms and normalizing the first coefficient. Each candidate has a term of the requested degree in every polynomial. Test the required prefix in each group member. Move a failed case to the front for the next trial. The degree-two, three and four groups succeeded on attempts 26, 33 and 11 respectively. No group split, degree increase or fallback was needed. This discovery process gives no proof of sparsity optimality. [pcc:unverified]

For each formula compute its full coefficient vector from elementary multiplication actions applied to 1, retaining affine components. The search passes full vectors to the parent emitter by setting its affine padding length to zero on a separate copy. This leaves the original filtered basis and matrices unchanged. Propagate the multiplication rows through basis predecessors. Reduce dependent monomials by degree and lexicographic order, using duplicated quadratic heads for affine relations as in #2852. Since every relation holds under substitution and only $n$ independent terms remain, this presents the graph ideal. The exact top-form degree is the first degree after full filtered span, with a floor of two. [pcc:unverified]

## Matched results

Every observed maximum degree equals its certified lower bound. All 52 cases at budgets three through six improve on the prior definition degree. The other 26 tie. Across the 78 outputs the nonzero definition terms per use fall from 5,484 to 880. Seventeen systems have actual regularity one higher than the prior system, four at budget five and thirteen at budget six. None exceeds its budget. Minimizing the definition degree can therefore cost a degree of regularity. [pcc:unverified]

| Budget | Terms | Prior terms | Rows | Prior rows | RHS bytes | Prior RHS bytes |
|---|---:|---:|---:|---:|---:|---:|
| 2 | 542 | 542 | 14,424 | 14,424 | 752,973 | 752,973 |
| 3 | 205 | 2,965 | 1,547 | 1,546 | 79,115 | 79,073 |
| 4 | 55 | 988 | 644 | 667 | 33,067 | 34,136 |
| 5 | 39 | 497 | 355 | 397 | 17,313 | 19,264 |
| 6 | 39 | 492 | 376 | 400 | 18,481 | 19,401 |
| 7 | 0 | 0 | 238 | 238 | 11,619 | 11,619 |
| Total | 880 | 5,484 | 17,584 | 17,672 | 912,568 | 916,466 |

The [per-case results](costs.csv) compare all thirteen parameters at each budget. The columns lower, cut and cap give the degree certificate. For positive $a$, cap is the rank upper bound at one degree below lower using $s=$ cut, and is strictly below $n$. The columns raw and e are the maximum written degree and the least degree representing these same functions. Both meet lower. The prior filtered basis gives the least representing degree of its saved coefficients by uniqueness and filtration. [pcc:unverified]

RHS bytes charge the dense right side of each monic row. The definition arrays are separate. At one byte per nonzero coefficient, sparse storage per use needs 880 versus 5,484 bytes before indices. Sharing the new lists takes 93 coefficient bytes in this format. Dense storage per use across all old monomials of degrees two through $e$ costs $a(\binom{e+3}{3}-4)$ bytes per case, totaling 45,349. The parent stores dense filtered quotient coordinates at $a(n-h_1)$ bytes, totaling 30,234. The dense raw layout is particularly expensive for the budget-two monomial prefixes. These counts exclude indices, list boundaries, serialization and workspace. [pcc:unverified]

### Setup and verification

The [work counts](work.csv) separate finding the lists from using them. Discovery used 3,276 prefix independence tests, 193 calls to the parent emitter, 724 raw monomial actions, 54,160 actions building auxiliary operators and 30,659 product actions. With the published lists, direct application used 78 calls, 606 raw actions, 32,217 operator-building actions and 21,070 product actions. The [prior search](../multiset_actions_20261214/costs.csv) used 131 calls, 37,935 operator-building actions and 23,771 product actions. Raw actions are additional because the prior coefficients were already in quotient coordinates. These are variable-size matrix applications, excluding rank arithmetic and the shared cost of building the full quotient. No runtime comparison follows. [pcc:unverified]

The [replay](replay.sh) checks that direct application reproduces all emitted tables byte for byte. Only then does the [independent verifier](test_degree.py) enumerate the tuples, check the counts and rank certificates using separate arithmetic and explicit degree increments, evaluate the formulas, and find the least old degree that spans all the resulting labels. It checks row evaluations, both boundary homogeneous ranks and the truncated relation space. It also compares the convolution and word-count implementations on small field orders. The first byte comparison exposed reordered JSON keys in the saved receipt. Restoring exporter order reproduced the original digest with unchanged coefficients. [pcc:unverified]

[Degree.lean](Degree.lean) proves product filtration under a multiplicative filtration law, the two absorption alternatives under that law and monotonicity, and telescoping of incremental bounds. The [axiom receipt](lean-axioms.txt) records the standard foundations used. The rank-nullity step, polynomial identifications, graph argument and implementation are outside the formalization. [pcc:unverified]

### Reproduce

From this directory with Python 3, Rust, Lean and the lab exp wrapper, run the following with a fresh optional CSV and JSON destination. [pcc:unverified]

~~~sh
./replay.sh /tmp/T755-results
lean Degree.lean
~~~

To apply the published lists without the discovery step or the evaluation oracle, run

~~~sh
tmp=$(mktemp -d)
exp build -- rustc --edition 2021 -O -C overflow-checks=yes ../multiset_actions_20261214/export.rs -o "$tmp/export"
exp compute -- "$tmp/export" >"$tmp/actions.jsonl"
exp compute -- python3 -B fixed.py "$tmp/actions.jsonl" "$tmp"
~~~

Read fixed.json in parameter then budget order. Each bank key names a list in formulas.json. The first a entries are the original polynomial definitions. Each row is its monic head word and the coefficients on tails, with original variables first, followed by the selected auxiliaries. The empty word denotes 1. The code targets the pinned size-13 family. The formulas are not certified on other parameter families. The method still requires the full coefficient quotient and establishes no speed or original solving-degree bound. [pcc:unverified]

PCC-20261214-b73992 awaits independent verification. [pcc:unverified]
