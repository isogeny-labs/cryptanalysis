# Characteristic polynomial and determinant of the weighted quotient

Let $K$ have order $Q\ge5$ and let a three-cycle $h$ be conjugate to
its inverse in $H\le S_4$. Write $n=Q-1$ and $k=3(n-1)$. For a subgroup
$D\le K^\times$ of order $d$ and index $L=n/d$, use $g=1$ for the
block family $A_D$ and $g=\gcd(L,3)$ for $B_D$. Put

$$
q=L/g,\qquad N=gq^2,\qquad r=3(q-1),\qquad s=N-1-r.
$$

The [weighted quotient](WeightedQuotient.md) $W$ acts on the rational
vector space of functions on the $N$ blocks. Its characteristic
polynomial and determinant are

$$
\chi_W(X)=(X-k)(X-(n-3))^r(X+3)^s,
\qquad \det W=k(n-3)^r3^s>0.
$$

**The determinant is always positive**, even when the negative
eigenvalue occurs. Its multiplicity $s$ is even.

## Proof

The [spectral decomposition](QuotientSpectrum.md) gives a unique
expression of every vector as the sum of its components in the spaces
for $k,n-3,-3$. The addition map from their product to the full space
is therefore a linear equivalence. It carries the three scalar actions
to $W$. The [dimensions](QuotientDimensions.md) are $1,r,s$.

[pcc:unverified] A scalar action $\lambda I$ in dimension $t$ has characteristic
polynomial $(X-\lambda)^t$ and determinant $\lambda^t$. Both
quantities multiply under direct products and are invariant under
conjugation. This proves the displayed polynomial and first gives the
signed determinant $k(n-3)^r(-3)^s$.

Both possible values of $g$ are odd. Reducing modulo two gives
$N=gq^2\equiv q$ and $r=3(q-1)\equiv q-1$. Thus $s\equiv0$.
Since $n\ge4$, both $k$ and $n-3$ are positive. The formula also
handles zero-dimensional factors, which contribute one to each
product. These are precisely the exceptions in the
[minimal polynomial](MinimalPolynomial.md).

| $q$ | $g$ | $r$ | $s$ | Determinant |
| ---: | ---: | ---: | ---: | --- |
| 1 | 1 | 0 | 0 | $k$ |
| 1 | 3 | 0 | 2 | $9k$ |
| 2 | 1 | 3 | 0 | $k(n-3)^3$ |

| Lean source | Results |
| --- | --- |
| [WalkEquivalence](WalkEquivalence.lean) | Bijectivity of addition and conjugacy of the scalar actions |
| [QuotientCharpoly](QuotientCharpoly.lean) | `quotient_charpoly` and `quotient_determinant` |
| [DeterminantParity](DeterminantParity.lean) | `minus_multiplicity_even` and `quotient_det_positive` |
| [CharpolyFamilies](CharpolyFamilies.lean) | `small_charpoly_law` and `large_charpoly_law` |

## Exact computation from matrix entries

The [Python verifier](characteristic_polynomial.py) builds a temporary
copy of the [graph verifier](weighted_quotient.rs) with a print statement added
to export its integer matrices. It leaves the original file unchanged.
The coefficient routine takes only the matrix. It receives no predicted
roots, multiplicities or degree of a minimal polynomial.

Starting with $I,W,W^2,\ldots$, flatten each power into a row and
use integer elimination. Whenever a pivot eliminates an entry,
apply the same row operation to the associated polynomial. The first
zero residual gives a relation $\sum_{j=0}^t b_j W^j=0$ with
$b_t\ne0$. The relation can be multiplied by any further power and
traced. Thus it supplies the remaining power sums $p_j=\operatorname{tr}(W^j)$
through $j=N$. For $\chi_W(X)=\sum_{i=0}^N c_i X^{N-i}$, Newton's
identities give

$$
c_0=1,\qquad
i c_i=-\sum_{j=0}^{i-1} c_j p_{i-j},\qquad
\det W=(-1)^N c_N.
$$

All divisions have an explicit zero-remainder check. Only after
computing the full coefficient list and determinant does the verifier
expand the proposed factorization and compare the results. Each
output digest hashes the descending coefficient list as a compact
JSON array of integers with no spaces or trailing newline.

[pcc:unverified] Python 3.12.14 with Rust 1.78.0 and 1.100.1 gave
identical output. All 116 determinants were positive. Field orders
8 and 19 use direct weight graphs. The other orders use basis-image
incidence. Each partition counts separately, and coefficient counts
include the leading one.

| Field order | Matrices | Coefficients |
| ---: | ---: | ---: |
| 5 | 24 | 192 |
| 7 | 48 | 568 |
| 8 | 2 | 52 |
| 9 | 32 | 712 |
| 19 | 10 | 615 |
| **Total** | **116** | **2139** |

<details>
<summary>Determinants and coefficient digests</summary>

```text
Q=19 d=1 g=1 N=324 det=291880896624870163357404040130333284041537932400625724925355034507713736650945277716694479343594981574092511361136147934433597581206552158138794276585193799622430788076599128544330596923828125 sha256=ac66665b2cb6ff45e623d6e8d8db7e26e8c169eace483cd6a198959a5ba89469
Q=19 d=1 g=3 N=108 det=1754262162166941767267265778523806759441374715619675811767578125 sha256=c1e1efd0aed2c8e625060d4702769705ee92a8cf17f133df7d753ed75d579c3f
Q=19 d=2 g=1 N=81 det=449314731367328291482939941914412270644366741180419921875 sha256=e821abdcdbebeeb97f8745deb3e717e264ec580d29e36f63976941d4257b8dde
Q=19 d=2 g=3 N=27 det=2025549331949671875 sha256=0f86569035225f7ab90b5ee57bca5b117bb440fa74d95ba134b5d0ca83a89350
Q=19 d=3 g=1 N=36 det=77868920899932405303955078125 sha256=42c9d18aed3fc16dc729a088ea90444157c81996f7c3dcb23a8ce3018f9ff5f2
Q=19 d=3 g=3 N=12 det=1129312125 sha256=ac55c3e90f765067356dc2cce7c08c2fa9e96785a1d68f2efd4a7076a457c945
Q=19 d=6 g=1 N=9 det=5228296875 sha256=b7fa704ce5d3f33a6001dfdc424f87a3e0ad20031fb5c573dde10c25cc21d772
Q=19 d=6 g=3 N=3 det=459 sha256=e84eaafc2484a96feb292d09b295be3781c25b8c2964f083eb71ef45816bd136
Q=19 d=9 g=1 N=4 det=172125 sha256=495b61f664cf3061311ca3510ed5912ee39b16be803af765dc61f129f0ecaadc
Q=19 d=18 g=1 N=1 det=51 sha256=2b8550ff501de47efc75ba182b7994561e7ec25348c63cfbd2d26aa126402f95
Q=8 d=1 g=1 N=49 det=254677155518284828300541952 sha256=a99373ccfeefef07b3ba5eb879425a8b0934bb1cacc87722f9867c71919a830c
Q=8 d=7 g=1 N=1 det=18 sha256=1e73af32a25b62222d1717e16649fb6d64009fc6d64c2a596c8dbac42764abbf
Q=5 d=1 g=1 N=16 det=6561 sha256=bb21ef77efb2b597a8cced3f09a6f647a50a4444a0e859aa331a25fc0073f2c4
Q=5 d=2 g=1 N=4 det=9 sha256=cfbffb1bf20bf8db3ebfc52f79f04a0aadd7b1bac4e5b2e8d5cf66a9978b9ad3
Q=5 d=4 g=1 N=1 det=9 sha256=bd33fde455daaca86b8be3860df6b06d9cfa712d3a56c497deaefab121d030aa
Q=5 d=1 g=1 N=16 det=6561 sha256=bb21ef77efb2b597a8cced3f09a6f647a50a4444a0e859aa331a25fc0073f2c4
Q=5 d=2 g=1 N=4 det=9 sha256=cfbffb1bf20bf8db3ebfc52f79f04a0aadd7b1bac4e5b2e8d5cf66a9978b9ad3
Q=5 d=4 g=1 N=1 det=9 sha256=bd33fde455daaca86b8be3860df6b06d9cfa712d3a56c497deaefab121d030aa
Q=5 d=1 g=1 N=16 det=6561 sha256=bb21ef77efb2b597a8cced3f09a6f647a50a4444a0e859aa331a25fc0073f2c4
Q=5 d=2 g=1 N=4 det=9 sha256=cfbffb1bf20bf8db3ebfc52f79f04a0aadd7b1bac4e5b2e8d5cf66a9978b9ad3
Q=5 d=4 g=1 N=1 det=9 sha256=bd33fde455daaca86b8be3860df6b06d9cfa712d3a56c497deaefab121d030aa
Q=5 d=1 g=1 N=16 det=6561 sha256=bb21ef77efb2b597a8cced3f09a6f647a50a4444a0e859aa331a25fc0073f2c4
Q=5 d=2 g=1 N=4 det=9 sha256=cfbffb1bf20bf8db3ebfc52f79f04a0aadd7b1bac4e5b2e8d5cf66a9978b9ad3
Q=5 d=4 g=1 N=1 det=9 sha256=bd33fde455daaca86b8be3860df6b06d9cfa712d3a56c497deaefab121d030aa
Q=5 d=1 g=1 N=16 det=6561 sha256=bb21ef77efb2b597a8cced3f09a6f647a50a4444a0e859aa331a25fc0073f2c4
Q=5 d=2 g=1 N=4 det=9 sha256=cfbffb1bf20bf8db3ebfc52f79f04a0aadd7b1bac4e5b2e8d5cf66a9978b9ad3
Q=5 d=4 g=1 N=1 det=9 sha256=bd33fde455daaca86b8be3860df6b06d9cfa712d3a56c497deaefab121d030aa
Q=5 d=1 g=1 N=16 det=6561 sha256=bb21ef77efb2b597a8cced3f09a6f647a50a4444a0e859aa331a25fc0073f2c4
Q=5 d=2 g=1 N=4 det=9 sha256=cfbffb1bf20bf8db3ebfc52f79f04a0aadd7b1bac4e5b2e8d5cf66a9978b9ad3
Q=5 d=4 g=1 N=1 det=9 sha256=bd33fde455daaca86b8be3860df6b06d9cfa712d3a56c497deaefab121d030aa
Q=5 d=1 g=1 N=16 det=6561 sha256=bb21ef77efb2b597a8cced3f09a6f647a50a4444a0e859aa331a25fc0073f2c4
Q=5 d=2 g=1 N=4 det=9 sha256=cfbffb1bf20bf8db3ebfc52f79f04a0aadd7b1bac4e5b2e8d5cf66a9978b9ad3
Q=5 d=4 g=1 N=1 det=9 sha256=bd33fde455daaca86b8be3860df6b06d9cfa712d3a56c497deaefab121d030aa
Q=5 d=1 g=1 N=16 det=6561 sha256=bb21ef77efb2b597a8cced3f09a6f647a50a4444a0e859aa331a25fc0073f2c4
Q=5 d=2 g=1 N=4 det=9 sha256=cfbffb1bf20bf8db3ebfc52f79f04a0aadd7b1bac4e5b2e8d5cf66a9978b9ad3
Q=5 d=4 g=1 N=1 det=9 sha256=bd33fde455daaca86b8be3860df6b06d9cfa712d3a56c497deaefab121d030aa
Q=7 d=1 g=1 N=36 det=750473176484995605 sha256=401436e433092396f75fb63d9e854d7412f26b4886bad40629cf91927e6d037b
Q=7 d=1 g=3 N=12 det=2657205 sha256=32021f54404322d05b9e6261e0607874a91846e6805ff83cbe883aa570656b04
Q=7 d=2 g=1 N=9 det=98415 sha256=0c236edd0af3756eb62c7d1d4f54b8428f7d21914bdb0ce7da93e0e93138a190
Q=7 d=2 g=3 N=3 det=135 sha256=4094a1c149231d4f19d86aaeb2daa2a9f00acdaf31200b6c914558a67c1f4f8b
Q=7 d=3 g=1 N=4 det=405 sha256=672aefe1777a9f8b7594e29075a45d625fef068d9ce99f8cdbc08a69c7441181
Q=7 d=6 g=1 N=1 det=15 sha256=984ce56a1dfd492d377ee9fd6c7caa87ee9a61d221fb46d14ed3defb4ba742ad
Q=7 d=1 g=1 N=36 det=750473176484995605 sha256=401436e433092396f75fb63d9e854d7412f26b4886bad40629cf91927e6d037b
Q=7 d=1 g=3 N=12 det=2657205 sha256=32021f54404322d05b9e6261e0607874a91846e6805ff83cbe883aa570656b04
Q=7 d=2 g=1 N=9 det=98415 sha256=0c236edd0af3756eb62c7d1d4f54b8428f7d21914bdb0ce7da93e0e93138a190
Q=7 d=2 g=3 N=3 det=135 sha256=4094a1c149231d4f19d86aaeb2daa2a9f00acdaf31200b6c914558a67c1f4f8b
Q=7 d=3 g=1 N=4 det=405 sha256=672aefe1777a9f8b7594e29075a45d625fef068d9ce99f8cdbc08a69c7441181
Q=7 d=6 g=1 N=1 det=15 sha256=984ce56a1dfd492d377ee9fd6c7caa87ee9a61d221fb46d14ed3defb4ba742ad
Q=7 d=1 g=1 N=36 det=750473176484995605 sha256=401436e433092396f75fb63d9e854d7412f26b4886bad40629cf91927e6d037b
Q=7 d=1 g=3 N=12 det=2657205 sha256=32021f54404322d05b9e6261e0607874a91846e6805ff83cbe883aa570656b04
Q=7 d=2 g=1 N=9 det=98415 sha256=0c236edd0af3756eb62c7d1d4f54b8428f7d21914bdb0ce7da93e0e93138a190
Q=7 d=2 g=3 N=3 det=135 sha256=4094a1c149231d4f19d86aaeb2daa2a9f00acdaf31200b6c914558a67c1f4f8b
Q=7 d=3 g=1 N=4 det=405 sha256=672aefe1777a9f8b7594e29075a45d625fef068d9ce99f8cdbc08a69c7441181
Q=7 d=6 g=1 N=1 det=15 sha256=984ce56a1dfd492d377ee9fd6c7caa87ee9a61d221fb46d14ed3defb4ba742ad
Q=7 d=1 g=1 N=36 det=750473176484995605 sha256=401436e433092396f75fb63d9e854d7412f26b4886bad40629cf91927e6d037b
Q=7 d=1 g=3 N=12 det=2657205 sha256=32021f54404322d05b9e6261e0607874a91846e6805ff83cbe883aa570656b04
Q=7 d=2 g=1 N=9 det=98415 sha256=0c236edd0af3756eb62c7d1d4f54b8428f7d21914bdb0ce7da93e0e93138a190
Q=7 d=2 g=3 N=3 det=135 sha256=4094a1c149231d4f19d86aaeb2daa2a9f00acdaf31200b6c914558a67c1f4f8b
Q=7 d=3 g=1 N=4 det=405 sha256=672aefe1777a9f8b7594e29075a45d625fef068d9ce99f8cdbc08a69c7441181
Q=7 d=6 g=1 N=1 det=15 sha256=984ce56a1dfd492d377ee9fd6c7caa87ee9a61d221fb46d14ed3defb4ba742ad
Q=7 d=1 g=1 N=36 det=750473176484995605 sha256=401436e433092396f75fb63d9e854d7412f26b4886bad40629cf91927e6d037b
Q=7 d=1 g=3 N=12 det=2657205 sha256=32021f54404322d05b9e6261e0607874a91846e6805ff83cbe883aa570656b04
Q=7 d=2 g=1 N=9 det=98415 sha256=0c236edd0af3756eb62c7d1d4f54b8428f7d21914bdb0ce7da93e0e93138a190
Q=7 d=2 g=3 N=3 det=135 sha256=4094a1c149231d4f19d86aaeb2daa2a9f00acdaf31200b6c914558a67c1f4f8b
Q=7 d=3 g=1 N=4 det=405 sha256=672aefe1777a9f8b7594e29075a45d625fef068d9ce99f8cdbc08a69c7441181
Q=7 d=6 g=1 N=1 det=15 sha256=984ce56a1dfd492d377ee9fd6c7caa87ee9a61d221fb46d14ed3defb4ba742ad
Q=7 d=1 g=1 N=36 det=750473176484995605 sha256=401436e433092396f75fb63d9e854d7412f26b4886bad40629cf91927e6d037b
Q=7 d=1 g=3 N=12 det=2657205 sha256=32021f54404322d05b9e6261e0607874a91846e6805ff83cbe883aa570656b04
Q=7 d=2 g=1 N=9 det=98415 sha256=0c236edd0af3756eb62c7d1d4f54b8428f7d21914bdb0ce7da93e0e93138a190
Q=7 d=2 g=3 N=3 det=135 sha256=4094a1c149231d4f19d86aaeb2daa2a9f00acdaf31200b6c914558a67c1f4f8b
Q=7 d=3 g=1 N=4 det=405 sha256=672aefe1777a9f8b7594e29075a45d625fef068d9ce99f8cdbc08a69c7441181
Q=7 d=6 g=1 N=1 det=15 sha256=984ce56a1dfd492d377ee9fd6c7caa87ee9a61d221fb46d14ed3defb4ba742ad
Q=7 d=1 g=1 N=36 det=750473176484995605 sha256=401436e433092396f75fb63d9e854d7412f26b4886bad40629cf91927e6d037b
Q=7 d=1 g=3 N=12 det=2657205 sha256=32021f54404322d05b9e6261e0607874a91846e6805ff83cbe883aa570656b04
Q=7 d=2 g=1 N=9 det=98415 sha256=0c236edd0af3756eb62c7d1d4f54b8428f7d21914bdb0ce7da93e0e93138a190
Q=7 d=2 g=3 N=3 det=135 sha256=4094a1c149231d4f19d86aaeb2daa2a9f00acdaf31200b6c914558a67c1f4f8b
Q=7 d=3 g=1 N=4 det=405 sha256=672aefe1777a9f8b7594e29075a45d625fef068d9ce99f8cdbc08a69c7441181
Q=7 d=6 g=1 N=1 det=15 sha256=984ce56a1dfd492d377ee9fd6c7caa87ee9a61d221fb46d14ed3defb4ba742ad
Q=7 d=1 g=1 N=36 det=750473176484995605 sha256=401436e433092396f75fb63d9e854d7412f26b4886bad40629cf91927e6d037b
Q=7 d=1 g=3 N=12 det=2657205 sha256=32021f54404322d05b9e6261e0607874a91846e6805ff83cbe883aa570656b04
Q=7 d=2 g=1 N=9 det=98415 sha256=0c236edd0af3756eb62c7d1d4f54b8428f7d21914bdb0ce7da93e0e93138a190
Q=7 d=2 g=3 N=3 det=135 sha256=4094a1c149231d4f19d86aaeb2daa2a9f00acdaf31200b6c914558a67c1f4f8b
Q=7 d=3 g=1 N=4 det=405 sha256=672aefe1777a9f8b7594e29075a45d625fef068d9ce99f8cdbc08a69c7441181
Q=7 d=6 g=1 N=1 det=15 sha256=984ce56a1dfd492d377ee9fd6c7caa87ee9a61d221fb46d14ed3defb4ba742ad
Q=9 d=1 g=1 N=64 det=1095675836449508449263095855712890625 sha256=aead92902d5cd3068bb6c4a5abbfd653f6ad032e81191bd52b8e442666f89994
Q=9 d=2 g=1 N=16 det=29900390625 sha256=a8219a5d37df89b23a25c6718ce0da98cdb8f5a7a11697294ce4e61f20314ff2
Q=9 d=4 g=1 N=4 det=2625 sha256=cf04347bbf96d7d2b9ef1ca649e662072bcbd1bd79324f151b46a3d1fdbb60ac
Q=9 d=8 g=1 N=1 det=21 sha256=13b74af08a7fae9cd825165987ae3d6c2bd2cf82925f29dc6a0fdb580a024c3b
Q=9 d=1 g=1 N=64 det=1095675836449508449263095855712890625 sha256=aead92902d5cd3068bb6c4a5abbfd653f6ad032e81191bd52b8e442666f89994
Q=9 d=2 g=1 N=16 det=29900390625 sha256=a8219a5d37df89b23a25c6718ce0da98cdb8f5a7a11697294ce4e61f20314ff2
Q=9 d=4 g=1 N=4 det=2625 sha256=cf04347bbf96d7d2b9ef1ca649e662072bcbd1bd79324f151b46a3d1fdbb60ac
Q=9 d=8 g=1 N=1 det=21 sha256=13b74af08a7fae9cd825165987ae3d6c2bd2cf82925f29dc6a0fdb580a024c3b
Q=9 d=1 g=1 N=64 det=1095675836449508449263095855712890625 sha256=aead92902d5cd3068bb6c4a5abbfd653f6ad032e81191bd52b8e442666f89994
Q=9 d=2 g=1 N=16 det=29900390625 sha256=a8219a5d37df89b23a25c6718ce0da98cdb8f5a7a11697294ce4e61f20314ff2
Q=9 d=4 g=1 N=4 det=2625 sha256=cf04347bbf96d7d2b9ef1ca649e662072bcbd1bd79324f151b46a3d1fdbb60ac
Q=9 d=8 g=1 N=1 det=21 sha256=13b74af08a7fae9cd825165987ae3d6c2bd2cf82925f29dc6a0fdb580a024c3b
Q=9 d=1 g=1 N=64 det=1095675836449508449263095855712890625 sha256=aead92902d5cd3068bb6c4a5abbfd653f6ad032e81191bd52b8e442666f89994
Q=9 d=2 g=1 N=16 det=29900390625 sha256=a8219a5d37df89b23a25c6718ce0da98cdb8f5a7a11697294ce4e61f20314ff2
Q=9 d=4 g=1 N=4 det=2625 sha256=cf04347bbf96d7d2b9ef1ca649e662072bcbd1bd79324f151b46a3d1fdbb60ac
Q=9 d=8 g=1 N=1 det=21 sha256=13b74af08a7fae9cd825165987ae3d6c2bd2cf82925f29dc6a0fdb580a024c3b
Q=9 d=1 g=1 N=64 det=1095675836449508449263095855712890625 sha256=aead92902d5cd3068bb6c4a5abbfd653f6ad032e81191bd52b8e442666f89994
Q=9 d=2 g=1 N=16 det=29900390625 sha256=a8219a5d37df89b23a25c6718ce0da98cdb8f5a7a11697294ce4e61f20314ff2
Q=9 d=4 g=1 N=4 det=2625 sha256=cf04347bbf96d7d2b9ef1ca649e662072bcbd1bd79324f151b46a3d1fdbb60ac
Q=9 d=8 g=1 N=1 det=21 sha256=13b74af08a7fae9cd825165987ae3d6c2bd2cf82925f29dc6a0fdb580a024c3b
Q=9 d=1 g=1 N=64 det=1095675836449508449263095855712890625 sha256=aead92902d5cd3068bb6c4a5abbfd653f6ad032e81191bd52b8e442666f89994
Q=9 d=2 g=1 N=16 det=29900390625 sha256=a8219a5d37df89b23a25c6718ce0da98cdb8f5a7a11697294ce4e61f20314ff2
Q=9 d=4 g=1 N=4 det=2625 sha256=cf04347bbf96d7d2b9ef1ca649e662072bcbd1bd79324f151b46a3d1fdbb60ac
Q=9 d=8 g=1 N=1 det=21 sha256=13b74af08a7fae9cd825165987ae3d6c2bd2cf82925f29dc6a0fdb580a024c3b
Q=9 d=1 g=1 N=64 det=1095675836449508449263095855712890625 sha256=aead92902d5cd3068bb6c4a5abbfd653f6ad032e81191bd52b8e442666f89994
Q=9 d=2 g=1 N=16 det=29900390625 sha256=a8219a5d37df89b23a25c6718ce0da98cdb8f5a7a11697294ce4e61f20314ff2
Q=9 d=4 g=1 N=4 det=2625 sha256=cf04347bbf96d7d2b9ef1ca649e662072bcbd1bd79324f151b46a3d1fdbb60ac
Q=9 d=8 g=1 N=1 det=21 sha256=13b74af08a7fae9cd825165987ae3d6c2bd2cf82925f29dc6a0fdb580a024c3b
Q=9 d=1 g=1 N=64 det=1095675836449508449263095855712890625 sha256=aead92902d5cd3068bb6c4a5abbfd653f6ad032e81191bd52b8e442666f89994
Q=9 d=2 g=1 N=16 det=29900390625 sha256=a8219a5d37df89b23a25c6718ce0da98cdb8f5a7a11697294ce4e61f20314ff2
Q=9 d=4 g=1 N=4 det=2625 sha256=cf04347bbf96d7d2b9ef1ca649e662072bcbd1bd79324f151b46a3d1fdbb60ac
Q=9 d=8 g=1 N=1 det=21 sha256=13b74af08a7fae9cd825165987ae3d6c2bd2cf82925f29dc6a0fdb580a024c3b
matrices=116 coefficients=2139 positive=116
```

</details>

## Reproduction

Use Python 3.10 or later with `rustc` on the search path. The Python
script uses only the standard library.

[pcc:unverified] Set `MATHLIB_PROJECT` to the absolute path of the
[pinned Lake project](README.md#reproduction) with Lean 4.35.0 and
Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`. The recorded run
used cached imports for earlier work and a fresh build directory for
all new modules. From the repository root, the following commands
rebuild the full local import chain and replay the new modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum WalkEquivalence.lean QuotientCharpoly.lean DeterminantParity.lean CharpolyFamilies.lean characteristic_polynomial.py weighted_quotient.rs WalkMultiplicities.lean QuotientEigenspaces.lean
python3 characteristic_polynomial.py
cd "$MATHLIB_PROJECT"
lake build Mathlib.GroupTheory.SemidirectProduct Mathlib.GroupTheory.SpecificGroups.Dihedral Mathlib.GroupTheory.IndexNormal Mathlib.LinearAlgebra.Trace Mathlib.LinearAlgebra.Charpoly.ToMatrix
export LEAN_PATH="$build"
for module in LocalDimension Sharpness DualModel Sparse Layers Higher MiddleRank Spectrum \
    PairCounts SingularCounts TriangleCounts RankCounts Couplings WeightCounts LocalTotals DimensionCounts \
    SquareOperator ThirdRoots PlaneCounts JointRanks ProductSwap SupportSwap SupportCounts \
    DiagonalAction DiagonalInvariants FullOrbits PairFibers OrbitSizes OrbitHistogram \
    VariablePerms LabelStabilizers CombinedClasses PermutationCounts \
    EdgeRelabel SupportGraphs InversionClasses TwoProducts GraphFibers AllOrbitCounts \
    JointStabilizers LabelledSupports OuterSizes ReciprocalSizes JointSizeLaw \
    TupleKernel SharpOrbits ExtremalDiamonds ExtremalCounts \
    CyclePositions WeightedSolutions WeightedCounts EdgeFixedCounts \
    CycleSupport ExactCycleCounts CycleEnumerator EdgeEnumerator \
    WeightedBurnside BurnsideCounts BurnsidePolynomial \
    DiagonalPermutations ScaleFibers ScalePolynomials \
    FixedFullLabels FixedFullCounts VertexCycleTable \
    StableMasks MaskRatios MaskPolynomial \
    MaskTerms CycleRows FivePolynomials \
    EvenClasses EvenBurnside EvenPolynomial \
    OddRelabelling OrbitSplitting SplitPolynomial \
    OddMatchings SplitProducts DirectSplit \
    SplitLabelCounts SplitMaskCounts SplitVectors \
    EvenVectorSizes ParityStabilizers EvenSizeLaw \
    EvenSharp EvenKernel EvenExtremeCounts \
    KleinGroup KleinBurnside KleinPolynomial KleinRotation KleinSplitting \
    KleinMasks KleinProducts DirectKlein KleinMaskCounts KleinVectors \
    KleinReflection DirectRefinement TwoKleinClasses RefinementCounts \
    KleinFixedPoints KleinLocalCounts JointMultiplicityCounts KleinFixedHistograms \
    MatchingGroup MatchingClasses MatchingFibers MatchingPolynomial \
    MatchingLifts DirectMatching MatchingMaskCounts MatchingVectors \
    KleinWidth MatchingSizes SubgroupStabilizers \
    SubgroupKernel MatchingSharp MatchingExtrema \
    DistributionMasks VectorDistributions ClassDistributions \
    SpectrumCodes SpectrumMass SpectrumOccupancy SpectrumCounts \
    SizeCoincidences SizeCounts SizeFixers SizeProjections \
    NormalizeTuples TransformFibers EffectiveStabilizers \
    EffectiveGroup EffectiveDiagonal EffectiveConjugation EffectiveSplit \
    EffectiveCenter CentralScales BinaryCenter CenterOrders \
    SquareFibers SquareParameters SquareCounts InvolutionCounts \
    DiagonalConjugacy FixedDiagonals DiagonalOrbitSizes DiagonalOrbitCounts DiagonalClassTotals InvolutionClasses \
    UnitSquareClasses LiftForms DoubleForms TransportForms FiberForms \
    CentralizerLabels CentralizerOrbits ProjectedConjugacy ConjugacyCriterion ProjectionFibers VertexTransversals ProjectionCounts \
    KernelSigns VertexWords KernelWords SignTransversals DiagonalClassCounts ClassDecomposition AllInvolutionClasses \
    ConjugacySizes ProjectedSizes VertexClassSizes WordClassSizes InvolutionCentralizers \
    InvolutionHistogram KernelHistogram ProjectionHistogram ProjectionRows HistogramFormulas HistogramCollisions \
    CubeCriterion CubeTransport CubeNormalForms CubeConjugacy CubeClassSizes CubeClassCounts CubeTotals CubeElements \
    CubeColors ColorCycles ColorOrbits ColorCounts ThreeDecomposition ThreeElementCounts ThreeProfiles \
    ThreeInversion CyclicGenerators GeneratorPairs AlternatingCycles InversionAverage RealThreeClasses InversionTotals \
    StrongInversion StrongCycles FourCycleWords StrongObstruction FourPatterns WeakNormalForm StrongTotals \
    VertexReversers ReverserSigns SectionInverters SectionOrbits LiftInverters InverterOrbits InverterCounts \
    DihedralLift SixStructure SixReflections SixExhaustion SixFusion SixCounts \
    SubgroupConjugation SixFamily SixIntersections SixNormalizers SixGlobalCounts SixFullGroup \
    SixCentralizer InnerSixAction SixDirectProduct SixCenterStructure SixCenterCounts \
    RotationNormalizer RotationCommutators NormalizerTower NormalizerClasses NormalizerMultiplicities \
    CentralTwos CentralTwists TwistFiber CentralJoin PairJoin WholeFiberJoin \
    JoinQuotient IntervalFactors IntervalProducts IntervalLines IntervalSix IntervalPairs IntervalTwelve FiberInterval \
    FanoLayers FanoMeets FanoJoins FanoLines FanoPencils FanoDirections FanoPlane \
    FanoPairAction FanoExtensions FanoAutomorphisms FanoRestriction FanoKernel FanoKlein FanoAmbient \
    IntervalSquares IntervalCentralizers IntervalCentralProduct IntervalOrbits IntervalTotals \
    JoinMeetSquares JoinMeetInverters JoinMeetCoset SharedDiagonals JoinMeetSigns JoinMeetOrders \
    LiftPairs LiftRatios LiftSwaps LiftAdjacency LiftNeighbors LiftDegrees LiftJoins \
    TripleAxes TripleInverters TripleOrders NeighborCrossings NeighborLines NeighborCounts SmallJoinGraphs \
    TriangleLines TriangleFrames TriangleRatios TriangleCriterion TriangleSigns TriangleThree ExtensionCounts SmallExtensions \
    JoinCliques MaximalJoins MaximalLines SignCliques CliqueNumbers MaximumJoins \
    FrameOrdering TriangleLabels RigidCounts SignBlockCounts CoordinateLineCounts CliqueTotals CliqueTies \
    LineIntersections LineSigns IntrinsicLines JoinGraphMaps DirectionMaps WeightActions \
    ProductTriples CompatibleLines JoinParameters JoinAutomorphisms \
    TripleAction SplitAction JoinComplements JoinStabilizer \
    TripleBlocks BlockBounds BlockResidue VertexBlocks InvariantPartitions \
    BlockOrders BlockDivisibility PartitionSizes SizeSpectrum PrimitiveJoins \
    JoinRelations SizeArithmetic SizeClosure LatticeSizes \
    FiniteRefinements ClassCompatibility ClassIntersections \
    QuotientTuples TupleFibers TupleImageCount TupleSurjection \
    PrimeAllocations CoprimeSquares BinaryProjection ComplementPairs \
    CoordinatePowers AllocationCriteria CartesianFamilies CartesianCounts \
    LabelKernels RelabelFamilies FamilyStabilizers UnlabeledFamilies \
    LabelAction LabelFixedPoints LabelBurnside \
    BlockSlices BlockNeighbors BlockDegrees ExternalCounts EquitableBlocks \
    BlockRowSums CoarseTargets RowIndicators BlockHistograms \
    ResidueTriples QuotientCopies ResidueMatching QuotientSupport \
    QuotientWalks TwoStepPaths QuotientSquare WalkRecurrence \
    ScalarWalkFormula WalkEntries TraceSizes WalkTraces \
    RationalQuotient SpectralProjectors ProjectorProducts QuotientEigenspaces QuotientDecomposition \
    WalkSpaceDimension ProjectorTraces WalkMultiplicities QuotientDimensions \
    QuotientInverse ExternalWeights InverseSigns QuotientSignLaw \
    DiagonalArithmetic InverseDiagonal PositiveTargets InverseRowCounts \
    QuotientAnnihilator ActiveWalkModes QuotientMinpoly MinpolyFamilies \
    WalkEquivalence QuotientCharpoly DeterminantParity CharpolyFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v WalkEquivalence QuotientCharpoly DeterminantParity CharpolyFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
579504fcaae1e98ba3f2f96803584789ee6a53b84ba3b9d11a545a56f7207af5  WalkEquivalence.lean
cc8f4a0eec63eccc1a516fec4458af5d4434cf8021421196589f7e485311c7c3  QuotientCharpoly.lean
5834f38a6aa136294960fd18011c48578682a0a46585867c5c1674cce1780097  DeterminantParity.lean
8a63251c7ef5f66d6e790751f3263a6d61a5a8f6412e23f5a39b850bc6b05062  CharpolyFamilies.lean
2326ad9041e70531c42d681d784ac7e884a8184a9c71bf0dbec42dc9d3f4e754  characteristic_polynomial.py
dfd3b7df3a3dfd5563da4176b95f504d08b5fbfac1452d765b0ff6324da68967  weighted_quotient.rs
e1df0ef369fe08826cb235cc7f33ce6e53390a9d43828f3387e034b9ebe76b2e  WalkMultiplicities.lean
7fe595661ba307502689e67f84c2e9da544be0fe5487e01c734a58f3b2898a99  QuotientEigenspaces.lean

'ChebyshevLocal.Effective.assemble_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.assemble_action' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_conjugate' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.mode_charpoly' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.mode_determinant' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_charpoly' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_determinant' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.minus_multiplicity_even' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.determinant_unsigned' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_det_positive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_charpoly_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_charpoly_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_charpoly_law' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying CharpolyFamilies
replaying DeterminantParity
replaying QuotientCharpoly
replaying WalkEquivalence
```

</details>
