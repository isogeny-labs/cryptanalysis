# Research review of MOV-immune, walk-free ECDLP

The review supports three precise claims. Signed combinations can be counted exactly in coefficient space. Their distinct-coordinate coverage is controlled by collisions in the representation map. Hasse–Taylor evaluation can be combined with exact CRT reconstruction once the integer range and packed width are justified. These facts leave the claimed ECDLP exponents and optimality open.

This audit uses the claims in the supplied review and publisher or author abstracts for the three cited works. The seven-page PDF, exact displayed formulas that dropped out of the review text, C implementations, and raw benchmark data were unavailable. The statements below are independently derived and use their own notation.

## 1. Count distinct coordinates in Sections 2–3

Let $G$ be an elliptic-curve subgroup of odd prime order $r$. For fixed points $P_1,\dots,P_m\in G$, write $\phi(a)=\sum_i a_iP_i$ for the homomorphism from $\mathbb Z^m$ to $G$. For any finite coefficient shell $S$, the exact condition for injectivity on $S$ is

$$
\ker\phi\cap(S-S)=\{0\}\qquad(S\ne\varnothing).
$$

Indeed, $\phi(a)=\phi(b)$ exactly when $a-b\in\ker\phi$. On the full box $[-B,B]^m\cap\mathbb Z^m$, the difference set is $[-2B,2B]^m\cap\mathbb Z^m$, and injectivity requires $(2B+1)^m\le r$. If the hypothesis only excludes nonzero relations with coefficients bounded by $B$, it already gives injectivity on $[0,B]^m\cap\mathbb Z^m$, with necessary condition $(B+1)^m\le r$. Justifying injectivity on the larger signed box requires the doubled bound on relation coefficients. For a particular shell, use its actual difference set.

For example, for an unrestricted integer shell $\{a:\|a\|_1=h\}$ with $h\ge1$, the coefficient count is $\sum_{j=1}^{\min(m,h)}2^j\binom mj\binom{h-1}{j-1}$, by choosing the support, signs, and a positive composition of $h$. For a coefficient cap, the composition must also obey the cap. This counts vectors before mapping into $G$.

On an elliptic curve in Weierstrass form, affine points with the same $x$-coordinate form a pair $\{P,-P\}$ in the odd-order subgroup. For a sign-symmetric shell $S=-S$, put $A=\phi(S)$, and let $X$ be the set of its affine $x$-coordinates. Then

$$
|X|=\frac{|A|-\mathbf 1_{\{\mathcal O\in A\}}}{2}\le\frac{r-1}{2}.
$$

Thus a symmetric shell of $|S|$ vectors with injective point images and no identity image gives $|S|/2$ coordinates. For a nonsymmetric shell, coordinate equality still means that either $a-b$ or $a+b$ belongs to $\ker\phi$, after excluding identity images.

The multiplicities give a coverage bound even when injectivity fails. Exclude the vectors that map to $\mathcal O$. Let $N$ be the remaining vector count, $m_z$ the number that map to affine coordinate $z$, and $E_X=\sum_z m_z^2$ the number of ordered pairs with the same affine coordinate. Cauchy–Schwarz gives, for $N>0$,

$$
\frac{N^2}{E_X}\le |X|\le\min\!\left(N,\frac{r-1}{2}\right).
$$

A product with one linear factor per representation, $\prod_z (T-z)^{m_z}$, has degree $N$ and $|X|$ distinct roots. If the construction uses a different elimination polynomial, its factorization or root set needs a separate argument. A uniform query point in $G$, treating the identity as a miss, has affine-coordinate hit probability $2|X|/r$. Any extension to adaptive queries needs the corresponding conditional query distribution.

Here is an exhaustive check in the abstract cyclic group $\mathbb Z/101\mathbb Z$, using sign orbits to represent the coordinate equivalence. Both rows use the same 27 vectors in $\{-1,0,1\}^3$.

| Generator weights | Vectors mapping to zero | Distinct point images, including zero | Distinct nonzero sign orbits | $E_X$ |
|---|---:|---:|---:|---:|
| $(1,2,3)$ | 3 | 13 | 6 | 112 |
| $(1,3,9)$ | 1 | 27 | 13 | 52 |

There is also a family with a growing gap. Taking $P_i=iP$ in a cyclic group puts all $3^m$ images of the signed unit box in the integer interval of multiples of $P$ from $-m(m+1)/2$ to $m(m+1)/2$, before reduction modulo the order. The image has at most $m(m+1)+1$ points even as the coefficient count grows exponentially. A dynamic-arity coverage claim therefore needs both per-arity coverage and the size of the newly covered set relative to earlier arities.

## 2. Replace the reconstruction bound in Section 4

For an integer polynomial $f(x)=\sum_\alpha c_\alpha x^\alpha$ and a query region $|x_i|\le R_i$, a valid absolute bound is

$$
B_f=\sum_\alpha |c_\alpha|\prod_i R_i^{\alpha_i},\qquad |f(x)|\le B_f.
$$

This follows term by term. For total degree at most $d$ and a common $R\ge1$, $\|c\|_1 R^d$ suffices. When lifting from a finite field, fix the integer representatives for coefficients and inputs before computing the bound. Even at unit radius, $f(t)=1+t+t^2$ has evaluation $f(1)=3$ with maximum coefficient magnitude one.

Let $M$ be the product of the pairwise coprime CRT moduli. An integer known to lie in $[L,U]\cap\mathbb Z$ has a unique representative consistent with its residues whenever $M>U-L$. If two such representatives existed, their difference would be a nonzero multiple of $M$ of magnitude at most $U-L$. For a signed bound use $M>2B_f$. At equality the endpoints $-B_f$ and $B_f$ coincide modulo $M$ for $B_f>0$. If only the answer modulo a field prime $p$ is needed, reduction from an unrestricted residue class modulo $M$ is well defined exactly when $p\mid M$. Other cases require the integer interval guarantee or separate information about the lift.

The Hasse–Taylor step has its own proof. Define $D^{(\alpha)}f(u)$ as the coefficient of $Y^\alpha$ in $f(u+Y)$. If each coordinate of $h$ is divisible by $q\ge2$, the binomial expansion yields

$$
f(u+h)\equiv\sum_{|\alpha|<s}D^{(\alpha)}f(u)h^\alpha\pmod{q^s}.
$$

Every omitted term contains at least $s$ factors divisible by $q$. This proves the truncation for every integer $q\ge 2$, including composite $q$. A dense table of orders below $s$ has $\binom{m+s-1}{m}$ entries per center before zero entries or degree cutoffs are omitted. Storage and access costs depend on how many centers and entries are actually retained and on their precision.

For $k$ packed integer values $v_j\in[-B,B]$, one explicit range-safe encoding is

$$
P=\sum_{j=0}^{k-1}(v_j+B)\beta^j,\qquad \beta\ge\max(2,2B+1).
$$

The shifted digits are in $[0,\beta-1]$, so quotient and remainder recover each digit. If CRT reconstructs the whole packed word, its modulus must distinguish all allowable packed values. The condition $M\ge\beta^k$ suffices. With the minimum radix for $B\ge1$, independent full-range values fill all $(2B+1)^k$ codewords and require $\lceil k\log_2(2B+1)\rceil$ bits in the worst case. For example, packing 32 independent values in $[-500,500]$ uses 319 bits at radix 1001, versus 320 bits for separate fixed-width fields. A substantially smaller representation needs an additional property, such as shared coefficients, restricted value distributions, or recomputation. Counts of packed words alone omit their bit widths.

I checked this independently against direct integer evaluation. The deterministic trial used Python’s `Random(24719)`, 40 polynomials in each of one, two, and three variables, individual exponents from 0 through 3, and integer coefficients from −9 through 9. Centers were sampled coordinatewise from −4 through 4. For each sample the increment was $q$ times a vector with entries in −3 through 3, with $q$ drawn from $\{2,3,4,5,7\}$ and $s$ from 1 through 5. All 120 truncation congruences and signed CRT reconstructions matched direct evaluation. All 30 four-value packed CRT round trips recovered the original signed values. These checks concern the arithmetic lemmas on synthetic inputs.

## 3. Match each complexity claim to its model

- **Batch evaluation and data structures.** Bhargava, Ghosh, Guo, Kumar, and Umans give deterministic multipoint evaluation for a supplied coefficient vector and a supplied batch of $N$ points over a finite field. The published bound is $(d^m+N)^{1+o(1)}\operatorname{poly}(m,d,\log|\mathbb F|)$ for individual degree below $d$, for all $m$ and sufficiently large $d$. An online data-structure claim needs its own preprocessing algorithm, representation, query domain, and per-query bound, including whether points can depend on earlier answers. [BGGKU, journal version](https://doi.org/10.1145/3652025)
- **Non-adaptive lower bound.** The Dinur–Keller–Marmor result concerns a generic-group model in which the online oracle queries may depend on the preprocessing advice but are selected independently of the challenge group element. If peeling chooses a next oracle query based on an earlier reply, the oracle transcript is adaptive. If all oracle replies were computed beforehand, access to them may be adaptive while the oracle transcript is fixed. To apply the theorem, specify the oracle and both dependence conditions. [Dinur, Keller, and Marmor](https://arxiv.org/abs/2505.00894)
- **Structured generic groups.** Corrigan-Gibbs, Henzinger, and Wu give an $\Omega(\min\{\sqrt r,1/\delta\})$ lower bound for prime-order groups when structure is exploited on at most a $\delta$ fraction of elements in their model. A square-root conclusion from that bound requires $\delta=O(r^{-1/2})$ and a model correspondence for the representation and membership operations. The fraction of distinct shell coordinates gives no identified value of $\delta$ until that correspondence has been proved. [Corrigan-Gibbs, Henzinger, and Wu](https://doi.org/10.1007/978-3-032-25330-9_4)
- **Cold working memory.** If the cold algorithm retains $\Theta(\sqrt r)$ explicit evaluation outputs at once, these alone occupy $\Omega(\sqrt r)$ field words. A streaming implementation can have a smaller working set if it can generate, consume, and discard outputs with bounded intervening state. To substantiate the claimed space exponent, account for the input batch, outputs, evaluation workspace, and any buffers used by reconstruction.
- **Circuit and bit complexity.** Report the cost to construct the representation, the arithmetic circuit size and depth, and the maximum live storage when evaluating it. Distinguish base-field operations from integer arithmetic on CRT moduli and packed values. For example, $X^{2^k}$ has degree $2^k$ and a circuit of $k$ squarings. Degree alone leaves circuit cost undetermined. Any compact representation of the vanishing polynomials needs a construction and size bound under the stated parameter scaling.
- **Scope of MOV resistance.** For a prime-order subgroup with $r\nmid p$, report the embedding degree $\operatorname{ord}_r(p)$ and the meaning of MOV resistance for the stated parameter family. The field modulus by itself supplies neither the subgroup order nor the embedding degree.

## 4. Reassess the experimental claims

At $p=4{,}194{,}319$, the reported means give $775.2/69.9=11.0901$ as the ratio of fixed-arity to dynamic-arity online query counts. A runtime comparison requires the costs and distribution of those queries, plus the time to prepare each representation and to reconstruct the result. The reported 73.2× bivariate and 394.6× trivariate grid compression factors need the baseline representation, exact encoded size, metadata, and peak workspace to be interpretable. The reported 7,664 recoveries and 100% exact pass rate need the trial generator, denominator, and raw outcomes for independent verification.

For the phase diagrams, define the size parameter and the counted resource on every axis. Report cold end-to-end time, warm online time, one-time preprocessing, persistent bytes, peak working bytes, and success probability for identical instance sets. For $Q$ queries sharing one representation, the amortized time is $T_{\mathrm{pre}}/Q+\overline{T}_{\mathrm{online}}$, with reconstruction included in the online term. Raw per-instance results would permit paired comparisons under a common time or memory budget.

## Research priority

The first standalone research result would be an exact polynomial-evaluation note, with the signed range theorem, the packed representation bound, and a benchmark comparing direct evaluation against a specified preprocessing and query interface. For the monograph, the priority is to replace the point-count claim with coverage or collision estimates and to revise Section 4 around a valid reconstruction interval. A revised end-to-end exponent would then require a cost analysis under explicit assumptions on coverage, query dependence, representation size, and peak memory. The novelty of the constructions remains open pending the PDF and a broader literature comparison.
