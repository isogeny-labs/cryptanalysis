# One quadratic coordinate for S₄

**Choose $z=uv+r^2$ for the most frequent cutoff reduction among the nine choices tested.** It lowers the attainable degree of regularity on 887 of 891 inputs, by two degrees in 405 cases. The four ties already have cutoff 2. It also costs more field products to construct in 890 cases. All constructions here use known survivors. [pcc:unverified]

![Cutoff changes and cumulative counts by coordinate](report.svg)

## What changes

Use the [#2803 panel](../s4_floor_20261213/README.md) with $a=b=1$ over $\mathbb F_{13}$. For each mask take its eleven set bits as nodes. Of the 286 unordered triples with repetition, retain those satisfying the original resultant at fourth coordinate $t$. Let $S$ be their elementary symmetric triples $(u,v,r)$. The grid algebra splits as functions on the grid, so imposing the resultant leaves the function algebra on $S$. Adjoining $z-q(u,v,r)$ gives a unique lift of each survivor and projection inverts the lift. All four variables have degree one. [pcc:unverified]

Write $V_j$ for functions on $S$ represented through degree $j$ in three variables. Expanding by powers of $z$ gives the graph filtration

$$W_j=\sum_{k=0}^j q^k V_{j-k},\qquad V_j\subseteq W_j\subseteq V_{2j}.$$

Use zero spaces at negative indices. For either filtration the cutoff is one plus the least degree interpolating every function. Indeed, degree-$j$ homogeneous polynomials map onto the new functions modulo the previous space. Highest forms of vanishing equations and all their degree-$j$ multiples lie in the kernel, so filling degree $j$ requires zero gain. Once a gain vanishes, multiplying the stabilized space by any coordinate stays inside it. Since polynomials separate a finite set and interpolate its indicator functions, the space is then full. [pcc:unverified]

Let $D,G$ be the plain and graph cutoffs. The inclusions bound $G$ from both sides. Moreover, with $B(j)=\binom{j+4}{4}$ for nonnegative $j$ and zero otherwise, multiples of the graph equation through degree $j$ take exactly $B(j-2)$ dimensions for nonzero homogeneous quadratic $q$, by injectivity of multiplication. Thus

$$1+\max\left(\lfloor D/2\rfloor,\min\{j\ge0:B(j)-B(j-2)\ge |S|\}\right)\le G\le D.$$

Affine terms in $q$ can be absorbed by a filtered change of $z$. A purely affine coordinate gives no gain. The lower bound therefore applies to every single quadratic lift. Form 7 reaches it on 873 inputs and misses by one on 18. Taking the best choice per input reaches it on 888. The three remaining masks 6142, 7934 and 8174 all have $t=10$ and 30 survivors. Form 7 has gains 1, 4, 9, 15, 1, 0 there. Whether any other quadratic reaches 4 on those three remains open here. [pcc:unverified]

## Attaining the cutoff

Simply appending the graph equation leaves all individual highest forms independent of $z$, so their ideal misses every pure power of $z$. To attain $G$, order monomials by increasing total degree then lexicographically in $(u,v,r,z)$. Evaluate on the graph and use identity tags in elimination. Keep independent monomials. For each dependence emit the current monomial minus its expression in earlier independent ones. Skip multiples of previous leading monomials. [pcc:unverified]

Each skipped monomial reduces strictly in this order, preserving the span through each degree. At the first zero gain every monomial of that degree is divisible by a recorded lead. Taking the corresponding multiples of the highest forms gives a triangular spanning matrix with unit diagonal. Higher degrees are covered too. Division therefore leaves only the independent monomials, whose evaluations form a basis of all functions. Every vanishing polynomial reduces to zero, proving equality with the graph ideal and attainment of the lower limit for these coordinates. The graph equation may be retained explicitly. [pcc:unverified]

## Cost and exceptions

The table gives counts by drop from $D$, summed monomial counts **through** the cutoff including degree zero, and field products. The quotient removes multiples of the graph head only. Dense means $u^2+2v^2+3r^2+uv+2ur+3vr$. [pcc:unverified]

| ID | Coordinate | Tie | Down 1 | Down 2 | Raw | Quotient | Products |
|---:|---|---:|---:|---:|---:|---:|---:|
| 0 | Plain | 891 | 0 | 0 | 72584 | 72584 | 31870489 |
| 1 | u² | 719 | 168 | 4 | 168606 | 113377 | 34045456 |
| 2 | v² | 15 | 478 | 398 | 85607 | 63848 | 39217370 |
| 3 | r² | 81 | 453 | 357 | 94882 | 69238 | 32302313 |
| 4 | uv | 15 | 828 | 48 | 105207 | 76448 | 39502472 |
| 5 | ur | 81 | 800 | 10 | 114314 | 81730 | 32141459 |
| 6 | vr | 92 | 460 | 339 | 96275 | 70161 | 33006325 |
| 7 | uv + r² | 4 | 482 | 405 | 84830 | 63321 | 40161028 |
| 8 | ur − v² | 7 | 482 | 402 | 85194 | 63550 | 40381793 |
| 9 | Dense | 7 | 478 | 406 | 84942 | 63393 | 40463744 |

For form 7 raw cumulative counts fall on 360 inputs, tie on 36 and rise on 495. Quotient cumulative counts fall on 502 and rise on 389. At the cutoff degree alone even quotient counts rise on 486, tie on 45 and fall on 360. Every form-7 basis has more relations than its plain counterpart. [pcc:unverified]

* Mask 2047 with $t=1$ has 30 survivors. Cutoff 6 falls to 4. Raw cumulative counts fall from 84 to 70 while the last layer grows from 28 to 35. The graph quotient counts are 55 and 25 respectively. The [26 generators](example.txt) each equal zero modulo 13 and cost 38,542 products to construct. [pcc:unverified]
* Keep the mask and take $t=0$. Cutoff 6 falls to 5, yet 84 columns become 126 raw and 91 after the graph quotient. Here $v^2$ reaches 4. [pcc:unverified]

[All 8,910 rows](results.csv.xz) include tested monomials, relations, multiplications, signed additions and inversions. Costs cover graph evaluation, dense evaluation of tested monomials and tagged elimination, counting nonunit coefficient magnitudes separately. They exclude survivor discovery, indexing, modular reductions and audits. These counts give no end-to-end speedup guarantee. [pcc:unverified]

## Replay

After the lab checkpoint gate run `./verify.sh` for the [pinned inputs](inputs.sha256), [protocol](protocol.txt), example, CSV and [axiom log](lean-axioms.txt). Rust checks vanishing, leading coverage, previous profiles and unpruned ranks in reverse order within degrees using separate coordinate formulas. Run `python3 report.py` for panel checks and the figure, then `rsvg-convert -f pdf -o report.pdf report.svg` for the [PDF](report.pdf). PCC-20261214-6e581f awaits independent verification. [pcc:unverified]

The [Lean run](https://github.com/isogeny-labs/cryptanalysis/actions/runs/49203769440/job/151367124730) checked [weight, cutoff and fibers](Graph.lean). These cover the substitution degree arithmetic, cutoff comparison assuming both inclusions and threshold characterizations, and graph uniqueness. The polynomial arguments and finite computations remain outside Lean. The axiom log includes propext, Classical.choice and Quot.sound. No fresh external kernel replay was run. [pcc:unverified]
