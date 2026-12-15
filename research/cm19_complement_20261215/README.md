# A complementary cubic and its geometric kernel

[Intermediate domains](reports/run-20261215T0720Z/domains.pdf) · [Prime-field retractions](reports/run-20261215T0717Z/descent.pdf) · [Joint checks](reports/run-20261215T0717Z/joint-action.pdf)

[First collisions](reports/run-20261215T0700Z/detection.pdf) · [Geometric histories](reports/run-20261215T0700Z/paths.pdf) · [Rational image](reports/run-20261215T0700Z/rational.pdf) · [Quartic trace](reports/run-20261215T0700Z/trace-map.pdf)

[Slope classification](reports/run-20261215T0642Z/classification.pdf) · [Kernel fields](reports/run-20261215T0634Z/extensions.pdf) · [Five-step chain](reports/run-20261215T0630Z/iteration.pdf) · [Operation counts](reports/run-20261215T0620Z/operations.pdf) · [Two-page result](reports/report.pdf) · [Build history](reports/preparation.pdf) · [Qualification](reports/run-20261215T0608Z/qualification.pdf) · [Live queue](https://github.com/isogeny-labs/crypto/issues/3904)

On EC1P3Ccm19hf49aa6b9d975 over F7 the pullback δ along the complementary cubic has left inverse p₂ push. Applying these two maps to an input pair preserves and reflects the scalar relation. Pushing instead along the original cubic kills both images. The direct left inverse also means that this construction alone supplies no reason to expect a cheaper discrete logarithm. [pcc:unverified]

The [pre-execution derivation](DERIVATION.md) gives the formulas and the geometric argument. The [fixed controls](PROTOCOL.md) and [suite evaluator](../../suite/src/cryptanalysis/cm19/mod.rs) produced the following evidence.

| Check | Result | Record |
|---|---|---|
| Rational fibres and class sums | 11 inputs and 121 historical rows matched | [Six release tests](test-f/tests.stdout) |
| Split geometric kernel | Nine principal pairs and 72 negatives, including all witness coefficients for positives | [Complete CLI output](qualification/cli.stdout) |
| Existing split-model regression controls | Five passed separately | [Balanced tests](balanced/cm19-balanced.stdout) |
| Merged release | Four library, two CLI and eight earlier certificates passed. All 21 certificates passed together. | [Merged run](merged-release/tests.stdout) · [Identical CLI bytes](merged-cli/output.sha256) · [Expanded suite](combined-ab/tests.stdout) |
| Core Lean | 82 explicit theorems including the mixed inverse, generic certificate, iterates and lifting | [Scope and assumptions](formal/PROOF_MAP.md) |

These are unsigned fixed-instance checks. The proof of properness and the Jacobian interpretation remain written mathematics. The formal statements require explicit hypotheses. No new PCC claim, solver timing, paid storage or independent certification. [pcc:unverified]

## Reproduction

From a hydrated checkout with a current task handoff, gate execution at the repository root. Use Rust 1.99.1 for the recorded release filters and Lean 4.34.1 for the focused proof gate.

```sh
export CHECKPOINT_TRANSPORT=git
scripts/checkpoint.sh gate
cd suite
cargo test --release --locked --lib --test icx --test cm19_certificates cm19 -- --test-threads=1
cargo test --release --locked --lib prime_hyperelliptic::balanced -- --test-threads=1
cargo build --release --locked --bin ca-icx
timeout 120s prlimit --as=2147483648:2147483648 -- "${CARGO_TARGET_DIR:-target}/release/ca-icx" cm19-complement --json
cd ..
d=research/cm19_complement_20261215
bash tools/lean/proof-gate.sh --out "$(mktemp -d)" "$d/formal"
bash "$d/compare-lint.sh"
bash "$d/merged-lint/compare-lint.sh"
```

The [original invocation](qualification/cli.argv) used a separately hashed read-only copy of the release executable. The [digests](qualification/elf.sha256) identify local binaries. The [test](test-f/) and [CLI](qualification/) records retain their own source revisions. The figures use only recorded fields. In reports run `python3 figures.py`, `python3 counts.py`, `python3 cycle.py`, `python3 fields.py`, `python3 slopes.py`, `python3 histories.py` and `sh build.sh /tmp/cm19-new` with an unused output path.

## Failures and next checks

Builds [A](build-a/) and [B](build-b/) lacked tracked native dependencies. [C](build-c/) compiled and remained unexecuted. [D](strict-d/) failed strict lint and [E](test-e/) lacked a newly merged fixture. Rust 1.100.1 Clippy with warnings denied exited 101 on [base](stable-base/) and [feature](stable-head/). All 41 diagnostics match from the first error through EOF. Later targets remain unqualified. The comparison script checks this failure without suppressing warnings.

1. Resolve the inherited lint blocker. The [merged comparison](merged-lint/) reproduces the same 41 errors on ee8d0bdfb and f1be30b0e.
2. Instantiate the formal hypotheses for the proper Jacobian maps. Keep the rational table separate from geometric torsion.
3. Evaluate complete same-target costs only with a controlled baseline and full construction charges. The original prime-field scalar problem remains open.

## Descent of the certificate equations

The [follow-up Rust integration test](../../suite/tests/cm19_certificates.rs) reproduced all 81 recorded cells from 21 prime-field systems. Two length-four orbits contain the eight nonzero witnesses. The identity pair gives the zero polynomial. The remaining 18 orbits are negative. This was a post hoc test on the same inputs. [Direct release-mode receipt](certificates-h/tests.stdout) and [source and input hashes](certificates-h/inputs.sha256). The test compiled directly with rustc and the existing release dependency. Its Cargo target is `cargo test --release --locked --test cm19_certificates -- --nocapture`. [pcc:unverified]

Write σ for seventh powers and put t = 2+i. Since i² = −1, t has norm 5, a nonsquare in F7. For z² = t one has σ(z) = t³z and σ²(z) = 5³z = −z. Each nonidentity point has x in F49 and y in z F49 because σ² acts as negation on the three-torsion. These assertions also hold directly in the recorded coordinates. [pcc:unverified]

Apply σ² to both fibre congruences. Their left-hand matrices are fixed and both right sides change sign, including the zero right side at O. Rank four implies uniqueness whenever the system is consistent. Thus σ²(A) = −A. In the decomposition A = B + zC over F49 the fixed part satisfies 2B = 0, so B vanishes. Conversely solve for C using y/z and check t C² − H = λ U₁ U₂ with λ nonzero. Multiplying the congruences by z and substituting A = zC recovers the original certificate. Splitting each coefficient on 1 and i gives twelve scalar equations in eight unknowns over F7. [pcc:unverified]

All map coefficients are in F7. Seventh powers permute the systems, preserve inconsistency and transport C to t³ times its coefficientwise conjugate. Every pair except (O,O) has period four because squared Frobenius negates both entries. The implementation checks disjointness, closure, full rank and every output digit. A changed constant, an omitted t in the norm and plain conjugation of C all failed on both nonzero representative witnesses. [pcc:unverified]

The reduction concerns the auxiliary geometric kernel. It does not move the original scalar problem to a smaller field. The number of systems excludes matrix construction, expansion, normalization, transport and verification. Comparing 21 larger systems with 81 quartic systems by count alone would be misleading.

## Matched source operation counts

The [predeclared comparison](PROTOCOL.md) uses the [same test source](../../suite/tests/cm19_certificates.rs) for both arms at 0614c60e. The input is the nine-point list, including O. Both arms constructed fresh arrays of 18 fibres. The solver works over F7 with two digits per quadratic coefficient. The baseline solves every pair. The second arm includes the permutation, transport and cycle closure. The [raw output](counts-i/tests.stdout) records the repeat and the [manifest](counts-i/inputs.sha256) pins both field dependencies, the test, input and JSON library. [pcc:unverified]

| Work | Systems | F7 adds | F7 multiplies | Inversions included |
|---|---:|---:|---:|---:|
| Setup in each arm | 0 | 23,852 | 43,306 | 18 |
| Exhaustive total | 81 | 69,806 | 143,818 | 666 |
| Orbit total | 21 | 36,510 | 71,222 | 186 |
| Exhaustive repeat | 81 | 69,806 | 143,818 | 666 |

Here is a separate check on the difference. Count pairs of additions and multiplications. The field primitives expand subtraction as (1,1), inversion as (0,5) and quadratic multiplication as (3,8). Eight pivots charge eight inverses and eight scalings of nine entries. Elimination below them touches 60 rows of nine entries at (1,2) per entry. Each system thus costs (540,1192) before back substitution. A consistent system adds 28 substitution steps and a norm check with 46 quadratic products, 32 quadratic additions and eight quadratic subtractions, for (246,440) extra. All nine positives including the origin pass the entire norm check. The exhaustive arm pays for 60 more systems and six more solutions. [pcc:unverified]

One conjugation costs (1,3). Transport of one coefficient costs (13,35), including the three products to construct the multiplier. The eight affine input points each take one conjugation and one transport. Cycle closure transports 36 coefficients including the origin. Thus the orbit overhead is (580,1564). Subtraction gives (33296,72596) fewer operations in this model, agreeing with the two total rows. [pcc:unverified]

Counts are deterministic source calls including trivial operands. The [test command](counts-i/run.sh) used one worker and [Rust 1.99.1](counts-i/rustc.txt) on a [shared CPU](counts-i/cpu.json). The host was also compiling Rust. No elapsed-time comparison or confidence interval applies. Both tables matched each other and every archived slot. The repeated baseline matched in both output and counts. Outside the boundary are field self-tests, point generation, general curve checks beyond the input equations, storage, lookups, allocation, control flow, mutation checks and the final reference comparison. This measures one certificate procedure only. It cannot establish a solver cost or compare against rho.

## One formula over the prime field for all nonzero graph points

[Symbolic Rust test](../../suite/tests/cm19/symbolic.rs) · [Exact coefficients](generic-j/tests.stdout) · [Input digests](generic-j/inputs.sha256) · [Direct build](generic-j/run.sh)

Let m = X⁴+4X²+3X+1 and f = X³+2X+6. Work in the finite algebra B = F7[X]/m. It is reduced because m and its derivative are coprime. The three-division polynomial is 3m. Adjoin Y with Y² = f. The coordinate Y is a unit here. For Q = (X,Y), the graph image is P = πQ−Q since 2Q = −Q. The slope through πQ and −Q equals Y s with s = (f³+1)/(X⁷−X). Elliptic addition gives L = fs²−X⁷−X and M = 1+s(X−L). Reduction gives P = (L,Y M) with [pcc:unverified]

    L = 3 + X + 5X²
    M = 6 + X + 5X² + X³.

Write A = Y T and T = T₀ + T₁ W + T₂ W² + T₃ W³. The two congruences for T are linear over B. For the first use T R_H ≡ M G² modulo N_H−L G. For the other use T R ≡ F² modulo N−X F. Monic normalization and elimination use only units witnessed by polynomial Bézout identities. All six equations hold for [pcc:unverified]

    T₀ =     4X      + 5X³
    T₁ = 3 + 3X + 6X² + 4X³
    T₂ = 5 +  X + 2X²
    T₃ = 2 + 2X + 3X² + 4X³.

With U₁,U₂ the two monic moduli, the exact norm is f T² − H = (3+X+X²+3X³) U₁ U₂. The multiplier is a unit. The earlier multiplicity argument therefore applies in every geometric component. The symbolic construction at 4cfcd345 takes no witness or point list as input. Changing the constant in T or the ordinate multiplier in the first congruence invalidated the equations. Specialization then recovered the eight nonzero witnesses. The origin was supplied separately. The negative cells still rely on the prior complete solve. This is a prime-field description of the kernel certificates. No reduction of the order-eleven scalar problem follows. [pcc:unverified]

The [Lean certificate](formal/CM19/Generic.lean) also gives a check independent of finite enumeration. For the tangent slope a at Q with 2Y a unit, (2Y)²(a²−3X) = −3m(X). The equality of the doubled and original abscissas therefore cuts out m = 0. A finite nonidentity point cannot equal its double, so this means 2Q = −Q. The derivative m′ = 4f is a unit on these roots. The [auxiliary Rust record](generic-j2/tests.stdout) prints the six inverses, slope factor and both quotient polynomials. The formal identities check the corresponding values in every characteristic-seven commutative ring subject to the stated hypotheses. [pcc:unverified]

## A mixed basis with an explicit inverse

There is a useful distinction between the two-cubic map and a mixed map. Write l, r, h, k for the pushes along p₁, p₂, H₃, K, respectively. Use d and c for the pullbacks along H₃ and p₂. Then the morphisms over F7 [pcc:unverified]

    D(P,Q) = dP + cQ                 R(A) = (lA, kA)

are inverse isomorphisms of unpolarized abelian varieties, given the earlier geometric pairing identities. Indeed k = 3r − b h, and [pcc:unverified]

    lD(P,Q) = P
    kD(P,Q) = 3(bP + 2Q) − b(3P + wQ) = Q

by bw = 5. This is an identity of homomorphisms. The kernel of D is therefore trivial as a group scheme. Its image is closed by properness and has dimension two by the fibre dimension theorem. The target is an irreducible surface, so the image is all of it. Consequently D R equals the identity after precomposition by a surjection, hence everywhere since the source is reduced and the target separated. This argument uses the proper maps, independently of the finite table. [pcc:unverified]

The pulled-back principal polarization has matrix D†D = ((3,w),(b,2)) in these coordinates. Its off-diagonal entries preclude treating D as a polarized product identification. The two-cubic map factors as [pcc:unverified]

    dP + δQ = D(P − wQ, 3Q).

Thus the degree-nine step is a triangular change followed by tripling one coordinate and the mixed isomorphism. Its kernel is exactly the graph already checked. In particular the mixed inverse needs no division, even on three-torsion. This also exposes a limitation. For a rational input on any cyclic line, applying the mixed inverse yields two elliptic coordinate problems with the same scalar. Multiple coordinates alone provide no demonstrated reduction in scalar recovery cost. [pcc:unverified]

The [suite control](../../suite/tests/cm19/mixed.rs) used Cantor composition of the older pullbacks, consumed each saved class by its reduced u,v, and compared all four pushes. It also verified the transition above, recomposition through p₁ and p₂, all 121 inverses and all 14,641 ordered additions. Swapping the coordinates failed on every one of the 110 off-diagonal pairs. The historical gamma routine uses a scalar inverse on the odd-order rational subgroup to construct d. The division-free assertion pertains to the inverse R on the actual Jacobian. [First compile failure](mixed-k/compile.stderr) · [Successful receipt](mixed-k2/tests.stdout) · [Formal hypotheses](formal/CM19/Mixed.lean). [pcc:unverified]

## Iterated Jacobian chain

Let S(P,Q) = dP + δQ. The actual Jacobian self-map S R is conjugate by D to T = R S on the elliptic product. Its mixed coordinates satisfy [pcc:unverified]

    T(P,Q) = (P−wQ, 3Q)
    Tⁿ(P,Q) = (P−aₙ wQ, 3ⁿQ),      a₀=0, aₙ₊₁=aₙ+3ⁿ.

Induction gives 2aₙ+1 = 3ⁿ. Equivalently aₙ₊₁=1+3aₙ as used in the replay. No division by two on points is involved. The quantity 2P+wQ is invariant because the change in its first term cancels the change in its second. The kernel of Tⁿ is the graph (aₙ wQ,Q) on E[3ⁿ]. As a geometric isogeny this has degree 9ⁿ and is separable since the characteristic is seven. On any finite subgroup where multiplication by three is bijective, the full pair survives every depth. [pcc:unverified]

On F7 points, w acts by three and the group has order eleven. The first five powers of three modulo eleven are 3,9,5,4,1. Thus Q ≠ O forces exact period five and Q = O gives a fixed point. At depth n, first-coordinate loss for a nonzero pair occurs precisely at P = 3aₙ Q with Q ≠ O. The five residues 3aₙ are 3,1,6,10,0. They are distinct. This predicts ten such inputs per step and fifty in total. [pcc:unverified]

The [replay](../../suite/tests/cm19/mixed.rs) builds its transition table directly from the saved P,Q,p₁,K columns. It checked the formula and invariant at every depth for all 121 inputs. The [raw receipt](chain-l/tests.stdout) confirms 11 fixed pairs and 110 of exact period five, 50 distinct losses of the first coordinate and all 1,331 checks of scalar compatibility. The full step is a permutation here. Repeating it five times returns the input, a negative result for any proposed benefit based solely on accumulating these transitions. [pcc:unverified]

## Field of definition of the iterated kernels

For depth n ≥ 1 over F(7ᵉ), the rational kernel is trivial if 4 does not divide e. Otherwise it has 9^min(n,1+v₃(e/4)) points. In particular the full geometric kernel first becomes rational at degree 4·3^(n−1). This describes when information can disappear from the whole pair, separately from the first-coordinate losses at level L. [pcc:unverified]

Indeed the graph commutes with Frobenius, so its rational points correspond to fixed vectors of πᵉ on E[3ⁿ]. This module is free of rank two over Z/3ⁿ by prime-to-characteristic torsion theory. Modulo three, π satisfies the irreducible polynomial X²+1. A vector nonzero modulo three and its image therefore form a basis modulo three and lift to a basis at every level by the determinant criterion. In this basis the columns of π are (0,1) and (−7,−3). Modulo three this action has order four on every nonzero vector. Thus πᵉ−1 is invertible when 4 does not divide e. [pcc:unverified]

For e = 4·3ʳ·m with 3 not dividing m, work in the commutative subring generated by π. The trace equation gives π⁴ = 1+3U₀ with U₀=5(π−1) and U₀(−4−π)=55. Thus U₀ is invertible modulo three. Cubing 1+3sU gives 1+9s(U+3sU²+3s²U³). By induction π^(4·3ʳ) = 1+3^(r+1)Uᵣ with Uᵣ congruent to U₀ modulo three. Taking the residual m-th power multiplies the leading coefficient by m modulo three, still a unit. The fixed vectors are therefore precisely those killed by 3^(r+1). Counting on the rank-two module gives the formula. [pcc:unverified]

The [native check](../../suite/tests/cm19/mixed.rs) enumerates all vectors separately at levels one through four and applies the companion matrix successively to degree 108. Every one of the [432 recorded counts](fields-m/tests.stdout) agreed. The saved quartic coordinates provided a second first-level check for every degree. Higher levels are matrix checks. They do not construct extension-field divisors. The [Lean proof](formal/CM19/Lift.lean) verifies the factorization and unit calculation in the generated ring. Torsion theory and the identification of this representation remain external. [pcc:unverified]

## Primitive integer inputs survive every depth

Let a,c be coprime integers. Encode Q as (aQ,cQ) and take n steps. Put t=3ⁿ, k=aₙ and write (X,Y) for the two outputs. Then [pcc:unverified]

    X = (a−kcw)Q,   Y = tcQ,   2X+wY = (2a+cw)Q.
    (2a+cb)(2X+wY) = N Q,      N = 4a²+2ac+5c².

Here b is the dual of w, so b+w=1 and bw=5. Modulo three, N is (a+c)²+c². The only way for both squares to sum to zero in F3 is for both to vanish. That would make a and c divisible by three, contrary to coprimality. Choose integers u,v with ua+vc=1 and r,s with rN+st=1. Then [pcc:unverified]

    U = u(tX + kwY) + vY = tQ,
    r(2a+cb)(2X+wY) + sU = Q.

This integral homomorphism is a left inverse on the encoded curve, even when three divides the point order. It recovers the input point without dividing by three or knowing its order. Consequently the full two-coordinate chain preserves and reflects scalar relations on each primitive integer line. The argument also covers the axes, including c=0. It does not apply to arbitrary endomorphism slopes. For (wQ,Q) with Q in E[3], the first step returns (O,O). [pcc:unverified]

[Combined target](lines-n/tests.stdout) at 9cacea6b verified all 32 coprime integer pairs in the box. It recovered 1,760 rational outputs and 839,808 companion-module outputs, including signs and axes. The eight nonidentity geometric graph inputs all died as predicted. Cargo recorded exit zero, but the outer command transport returned 1 after printing the success summary. The cause is unknown. A [bounded replay](lines-n-check/tests.stdout) of the same hashed binary passed all seven tests and matched every stdout line except the timing summary. The [isolated Clippy check](lint-n/command) passed with warnings denied. The inherited suite lint failure remains open. [pcc:unverified]

## One exceptional Frobenius slope

The preceding criterion extends to primitive pairs α,γ in A = Z[π], meaning uα+vγ=1 for some u,v in A. Set z=2α+wγ. For any n≥1 the input line (αQ,γQ) has kernel exactly E[3ʰ] after n steps, where h=min(n,v₃(z)). Here v₃ measures divisibility of both coefficients in the basis 1,π and v₃(0)=∞. [pcc:unverified]

Indeed X=(α−kwγ)Q and Y=tγQ still give zQ=2X+wY and tQ=u(tX+kwY)+vY. Conversely, if zQ=tQ=0, then Y=0 and 2X=0. Also tX=0. Since t is odd this forces X=0. Thus the kernel is the simultaneous kernel of t and z. The algebra A/3 is the field with nine elements. After removing the common power of three from z, its residue is a unit and so is its action on each 3-power level. This gives the stated kernel as a group scheme because t is prime to seven. If h=0 the conjugate norm of z is prime to t. Bézout applied to that norm and t supplies a left inverse just as above. A nontrivial kernel precludes a left inverse. [pcc:unverified]

The unique exceptional projective residue is (w:1), since 2=−1 modulo three. The fixed slope (w,1) has z=3w and loses exactly E[3] at every positive depth. In contrast (−w,2) is primitive since bw=5 and 5−2·2=1. It has z=0 and loses all E[3ⁿ]. The depth-dependent growth therefore depends on the lift of a residue slope. Over the prime field even the exceptional slopes retain the order-eleven input. Over extension fields intersect the displayed geometric kernel with the fixed subgroup computed in M. [pcc:unverified]

There is also a short ideal proof. Use lower-case x,y for the output endomorphisms X=xQ and Y=yQ. The identities z=2x+wy and t=u(tx+kwy)+vy give one inclusion. The reverse follows directly from x=αt−kz and y=γt. Thus (x,y)=(z,t) as ideals even before applying them to points. [pcc:unverified]

The [precision-81 replay](slopes-o/tests.stdout) used all 6,561 affine lines (α,1) and 729 remaining lines (1,γ) with γ divisible by three. A primitive local pair has a unit in one coordinate, so these disjoint charts exhaust the projective line. The code applies the companion action directly at each step and checks containment and cardinality against the valuation. The counts below are numbers of lines. [pcc:unverified]

| Depth | Kernel size 1 | 9 | 81 | 729 | 6,561 |
|---:|---:|---:|---:|---:|---:|
| 1 | 6,561 | 729 | 0 | 0 | 0 |
| 2 | 6,561 | 648 | 81 | 0 | 0 |
| 3 | 6,561 | 648 | 72 | 9 | 0 |
| 4 | 6,561 | 648 | 72 | 8 | 1 |

For a separate count at precision 3ᵐ, the second chart never contributes a loss. In the first chart the condition for height at least j, with 1≤j≤min(m,n), fixes α modulo 3ʲ because 2 is invertible. This leaves 9^(m−j) lifts. Taking adjacent differences gives the exact smaller height counts. In particular exactly one tenth of the lines lose some geometric input at every positive depth. This fraction describes uniform projective residues, with no inference about a distribution of real algorithms or their costs. [pcc:unverified]

## A prime-field projection and its exact cost in lost points

The trace to F7 on E(F2401) simplifies to a scalar. Indeed π²+3π+7=0 gives 1+π+π²+π³=15 in the endomorphism ring. The trace on E(F7) is multiplication by four. Its inverse there is three because 3·4 = 1 modulo eleven. Thus the actual retraction is [45], with complementary projection [−44]. [pcc:unverified]

The equation π⁴−1=15(π−1) makes every geometric 15-torsion point rational over F2401. Since gcd(11,15)=1, the two projections split E(F2401) as E(F7) plus E[15]. The characteristic polynomial gives trace −5 for π² and −73 for π⁴, hence 55 and 2,475 points over the quadratic and quartic fields. The 11·225 sums already account for the quartic group. Every fibre of [45] has 225 elements. In particular this is a descent to the prime field for coordinates, with a precise kernel. On an input already in the prime-field subgroup its effect is the identity. It does not recover the scalar. [pcc:unverified]

The [native test](../../suite/tests/cm19/trace.rs) uses a different decomposition for the check. The π²-fixed points and the π²-negated points are E(F49) and the twist (2+i)y²=x³+2x+6 over F49. They intersect trivially since the first has odd order. The 55 and 45 points found on them therefore give all 2,475 quartic points without duplicates. The code forms group tables in the two components, checks associativity and Frobenius compatibility, and replays the projection on every pair of components. For the twist the chord slope has been divided by z, so its square needs the factor z²=2+i in the addition formula. The twist contains all nine archived three-torsion points. On these coordinates exactly the line (w:1) killed the eight nonzero inputs among the ten residue lines. [Raw receipt](trace-p/tests.stdout) · [Ring identities](formal/CM19/Trace.lean). [pcc:unverified]

## Alternating two different Jacobian projections

The second mixed projection R′=(h,r) inverts the pullbacks (p₁*,δ). Indeed h p₁* = 1 by duality from l d = 1, r p₁* = 0 by the two degree-two factors, and hδ=0, rδ=1. Equal dimension gives the other direction as in K. So T′=R′S takes (P,Q) to (3P,bP+Q). Combining actual maps in the order B=T′T gives [pcc:unverified]

    B = ((3,−3w),(b,−2)),      B² = B−9I.

On rational points the eigenvalues modulo eleven are 2 and −1. They are distinct. The first has order ten, the second order two. Thus the origin is fixed, the ten nonzero vectors in the second eigenspace have period two and all other 110 have period ten. The difference B−TT′ has rows (5,−2w),(−2b,−5) and determinant −45, a unit modulo eleven. Therefore reversing the order changes every nonzero rational output. At depth two the second row (b,−11) erases the second output for every input (O,Q), though the first output retains the input scalar. [pcc:unverified]

Write Bⁿ=uB+vI. Start at (0,1) and update to (u+v,−9u). The determinant 9u²+uv+v² equals 9ⁿ, and after any positive number of steps (u,v) is (1,0) modulo three. The bottom row is (ub,v−2u), with second entry a unit modulo three. The adjugate shows every kernel pair lies in E[9ⁿ]². Conversely, given P in E[9ⁿ], there is a unique Q there satisfying the bottom equation. The determinant identity then annihilates the top row after multiplication by v−2u, which is invertible on that torsion. This proves the kernel is a graph over E[9ⁿ]. All of this torsion is étale. [pcc:unverified]

Compare (S†S)ⁿ=[3ⁿ]I. Its kernel E[3ⁿ]² has the same size 81ⁿ but exponent 3ⁿ, whereas the alternating kernel has exponent 9ⁿ. The latter is fully rational first at extension degree 4·3^(2n−1). Equal degrees conceal a genuine difference in the transferred subgroups. [pcc:unverified]

The [direct test](../../suite/tests/cm19/lines.rs) read the two transitions from the archived pushes and checked all rational periods, scalar relations and both orders. It also compared every pair in the companion model of E[81]² with the graph equations for n=1,2. Of 81 and 6,561 kernel pairs, respectively 72 and 6,480 lay outside the corresponding adjoint kernels. [Native output](alternating-q/tests.stdout) · [Lean identities](formal/CM19/Alternate.lean). This changes the intermediate kernels but still yields a finite rational cycle. [pcc:unverified]

## How much of the history does a kernel remember?

For any nonempty word of n steps from T and T′, the geometric kernel is a graph P=w sQ on E[3ⁿ]. Two length-n words have the same kernel exactly when their first max(n−2,0) choices agree. In particular distinct kernels first appear at depth three. [pcc:unverified]

To see this, the product has determinant 3ⁿ and the adjugate forces any kernel point to be killed by 3ⁿ. On that torsion w is invertible because bw=5. In coordinates P=wZ the two matrices have rows ((1,−1),(0,3)) and ((3,0),(5,1)). Each one-step kernel is the graph Z=Q on E[3]. Prepending a step to a suffix with slope s gives [pcc:unverified]

    f₀(s) = 1+3s,          f₁(s) = s/(3−5s).

For the first step this follows by setting Z−Q=s(3Q). For the other, 3Z=s(5Z+Q). The denominator is a unit at three since s≡1 modulo three. The output second coordinate in the latter case is 3Q/(3−5s), which is killed by the required power of three. In both cases the graph condition is sufficient and necessary. Each recursion raises the precision by one digit. In fact f₀(s)−f₀(t)=3(s−t), and f₁(s)−f₁(t)=3(s−t)/((3−5s)(3−5t)). [pcc:unverified]

At depth two both slopes equal 4 modulo 9. All subsequent slopes stay in that residue class. On this ball f₀ gives 13 modulo 27 and f₁ gives 22 modulo 27. Thus when two histories first differ after j common initial steps and have at least three steps left, their slopes differ at valuation exactly j+2. With fewer steps left the kernels coincide. Their intersection is the graph restricted to E[3^min(n,j+2)], because w remains invertible there. In particular there are 2^max(n−2,0) distinct kernels and every kernel at depth at least two comes from exactly four histories. This identifies redundancy in the kernel description alone. The outputs can differ, as Q demonstrates. [pcc:unverified]

The [Rust test](../../suite/tests/cm19/lines.rs) constructed the normalized products as signed integer matrices in chronological order. It independently evaluated the slope recursion from the end of the word, checked both matrix rows, and compared pairwise overlaps by a gcd. Every word through depth twelve agreed, including 8,386,560 pair comparisons at depth twelve alone. The test also exhausted the two scalar coordinates at each depth through five. At depth twelve there were 4,096 words, 1,024 geometric kernels and 1,059 different actions on the 121 rational inputs. [Full records](history-r/tests.stdout) · [Formal polynomial checks](formal/CM19/History.lean). [pcc:unverified]

**The geometric maps themselves form a free monoid.** Equal maps have equal degrees and hence equal lengths, because both steps have degree nine. Their kernels force their initial n−2 choices to agree for n≥2. Precomposition with this common prefix is cancellable by surjectivity of isogenies. The four suffixes of length two are distinct already on the 121 rational pairs, as are the two of length one. Thus no two different words represent the same geometric map. This applies also on the Jacobian by conjugation with D. The rational action already has collisions at depth five. Therefore rational agreement alone cannot prove equality of these geometric maps. [pcc:unverified]

## Exact rational image and a collision invisible over F7

Every step on the 121 rational inputs has determinant three modulo eleven. Its multiplicative order is five. A fixed nonzero determinant admits 120 possible nonzero first columns and eleven second columns for each first column. Thus at most 1,320 matrices occur at a single depth and at most 6,600 in the union. [pcc:unverified]

The [finite closure](closure-s/tests.stdout) reaches 1,320 for the first time at depth 17. Left multiplication by either invertible generator maps a full determinant slice bijectively to the next one. Thus all later depths are full in their slice. The union has 6,597 elements at depth 20 and reaches 6,600 at depth 21. Consequently the rational image consists exactly of the invertible matrices of square determinant. The search kept one representative per permutation at a fixed depth. Equal permutations have equal continuations, so this loses no reachable action. At each step an independent modulo-eleven matrix was checked on all 121 inputs. The finite label table is local to this control. It does not enter the coordinate evaluator. [pcc:unverified]

One first-depth collision is 01010 versus 10101 in chronological order. In original rational coordinates both actions are ((0,2),(5,0)). In normalized integral coordinates their matrices are ((−11,8),(15,−33)) and ((−33,−3),(−40,−11)). The kernel slopes 67 and 103 modulo 243 differ by 36 and hence agree exactly through the second ternary digit. Their geometric kernels intersect in 81 points. This pair is a concrete obstruction to inferring equality of geometric chains by exhaustive rational tests. [pcc:unverified]

## Where the colliding maps agree

For the two histories in S, multiply the original step matrices using bw=5. Their difference on the elliptic product is [pcc:unverified]

    Δ = [11] N,       N = ((2,w),(b,−2)),       N² = [9] I.

The off-diagonal terms cancel upon squaring N. Thus Δ kills all pairs of eleven-torsion points and its kernel lies in E[99]², since NΔ=[99]I. Decompose this torsion by coprimality of 9 and 11. On E[9]², eleven is a unit and the first row of N forces P=−(w/2)Q, where 2 is invertible modulo nine. This suffices for the second row by bw=5. Hence the full agreement locus is the direct sum of E[11]² and this graph over E[9]. It is étale in characteristic seven. [pcc:unverified]

On E[11] the characteristic polynomial has the distinct roots 1 and 7 modulo eleven. The order of 7 modulo eleven is ten. The rational size of E[11] is thus 121 in degrees divisible by ten and eleven otherwise. Square this quantity and multiply by the level-two fixed count from M to obtain the number of agreeing pairs. Agreement on the full group first fails in extension degree two, where E(F49) has 55 points and only 121 pairs agree. Over the quartic extension the predicted agreement count is 1,089. Full geometric agreement torsion becomes rational first at degree lcm(10,12)=60. [pcc:unverified]

A [quadratic disagreement](collision-t/tests.stdout) is already visible at (O,(0,i)) with i²=−1. The history 01010 gives ((6,2i),(6,5i)), whereas 10101 gives ((6,5i),(0,6i)). The two eigenspaces had 121 and nine agreeing pairs. Their product gives 1,089 over the quartic field. The test also found all 14,641 distinct images of N on the eleven-torsion pair module and verified each of the 60 fixed counts. [Lean factors](formal/CM19/Collision.lean). [pcc:unverified]

## Sharp torsion precision for distinguishing histories

Suppose the length n is given. Viewing the entire chain on E[3ᵐ]² distinguishes all length-n projection histories exactly up to depth one for m=1, and up to depth 2m−2 for m≥2. This concerns full actions at a prescribed torsion level. It is stronger than comparing kernels and different from testing the group of rational points. [pcc:unverified]

Use the integer matrices A₀=((1,−1),(0,3)) and A₁=((3,0),(5,1)) in normalized coordinates. They act on the two scalar components of any torsion basis identically. Equality on the entire module is equivalent to equality of the two matrices modulo 3ᵐ. Modulo three their images are the two distinct coordinate axes and their kernels are the same diagonal. Neither image is contained in this kernel. Thus every nonempty product is nonzero modulo three and its image identifies the last step. If the last steps agree, multiplying on the left by that step's adjugate and cancelling three recovers equality of the shorter matrices modulo 3^(m−1). This identifies the last min(m,n) choices. [pcc:unverified]

If n>m, the kernel on E[3ᵐ]² is the earlier graph reduced to that level. By R it determines the first max(m−2,0) choices. The two intervals cover every choice if n≤2m−2. For m=1 the last choice alone covers n=1. [pcc:unverified]

For sharpness put C=A₀−A₁. Direct multiplication gives A₀ C A₁=3C and A₀² C = 9((2,−1),(−5,2)). For m≥2 take a prefix of m−2 ones, a single differing bit, and a suffix of m zeroes, in chronological order. The matrix difference is [pcc:unverified]

    A₀ᵐ C A₁^(m−2) = 3ᵐ ((2,−1),(−5,2)).

This vanishes at precision m and survives at m+1. At m=1 use 00 versus 10, with difference A₀ C divisible by three but not nine. Appending the same steps gives collisions at every longer length. Thus for n≥2 the least sufficient exponent is ceil((n+2)/2). This shows exactly how much geometric information a prescribed torsion test can certify in this family. It gives no scalar solver. [pcc:unverified]

The [boundary enumeration](precision-u/tests.stdout) tested every word through the first collision for m=1,…,9. At m=9 the first sixteen levels were injective. The 131,072 length-17 words gave 130,560 distinct actions. Both basis columns matched a separate modular recurrence. For m=1 all 81 pairs of archived quartic torsion inputs gave equal results under 00 and 10. These are exact geometric torsion controls. They do not imply any reduction in scalar recovery cost. [pcc:unverified]

## Which words collide at the boundary?

For m≥2 put k=m−2. At length 2m−1, the common prefix of k letters and the common suffix of m letters leave only one possible differing bit. For a prefix p, write p* for its reversal with every bit toggled. Then all boundary collisions are precisely [pcc:unverified]

    p 0 p* h     versus     p 1 p* h,     length(h)=2.

To see sufficiency, write P for the prefix matrix and P* for that of p*. The two identities A₀ C A₁=A₁ C A₀=3C give P* C P = 3ᵏ C by successively removing the innermost complementary pair. Each column of C satisfies Z=4Q modulo nine. By R every two-letter matrix H therefore kills these columns modulo nine. Hence H P* C P vanishes modulo 3ᵐ. [pcc:unverified]

For necessity take an arbitrary suffix matrix S of length m with S C P zero modulo 3ᵐ. The image of C P contains a primitive vector because C modulo three has kernel the diagonal and P modulo three has image an axis, or P is the identity for k=0. A primitive vector belongs to only one graph line Z=sQ at this precision, since its second coordinate must be a unit. The kernel of S therefore coincides with the kernel of H P* for either choice of each final bit. By R this forces its first k letters to be p*. There are 2ᵏ choices of p and four of h. Each collision class has exactly two words and there are 2ᵐ such pairs. For m=1 the last bit alone distinguishes the two actions, again giving two pairs. [pcc:unverified]

The [pair control](boundary-v/tests.stdout) grouped equal matrix actions before generating predicted labels. Every observed pair agreed with the rule at each of ten precisions. At the new precision m=10, all 524,288 histories of length 19 gave 523,264 distinct matrices, with 1,024 doubletons and no larger class. Flipping the same interior suffix bit on both sides broke the collision for each of 8,192 tested positions. Every pair separated at the next precision. The [formal construction](formal/CM19/Boundary.lean) proves the equality for any prefix and any two final bits in every commutative ring annihilated by the indicated power of three. The necessity argument and classification of image lines remain written mathematics. [pcc:unverified]

## Combining rational and torsion tests

For histories of a given length, adding the entire rational action extends the separation threshold by exactly four steps. The first collision moves from two to six for m=1 and from 2m−1 to 2m+3 for m≥2. Here m denotes the precision on E[3ᵐ]². This is a statement about distinguishing maps. It gives no scalar recovery algorithm. [pcc:unverified]

Indeed, two histories that agree on the torsion have a common prefix of length k=max(0,m−2) and a common suffix of length m whenever their length allows a collision, by U. On the rational group the common factors are invertible, so the middle blocks must agree modulo eleven. The [rational enumeration](closure-s/tests.stdout) is injective through length four and gives 30 distinct actions at length five. Direct multiplication gives two disjoint relations, accounting for the entire deficit of two. In the normalized coordinates with C=A₀−A₁, the differences in chronological order are [pcc:unverified]

    00000 − 11111   →   121 C
    01010 − 10101   →   −11 C

Both factors are units modulo three. Therefore replacing the middle bit in V by either block pair preserves the exact ternary condition in both directions. This proves minimality and gives precisely 2^(m+1) pairs, including four at m=1. The common factors and C are invertible modulo eleven, so the two families have exact eleven-adic valuations two and one respectively. At modulus 121 only the constant blocks still collide. [pcc:unverified]

The [joint check](joint-w/tests.stdout) used reverse matrix products modulo 11·3ᵐ and separate forward evaluations modulo eleven and 3ᵐ. All predicted sets matched for m=1 through 8. At m=8, 524,288 histories gave 523,776 actions. All 512 pairs separated at the next ternary precision, and 256 separated modulo 121. The latter is a geometric matrix control, since E(F7) itself has only eleven points. [pcc:unverified]

## Exact agreement in original coordinates

When m≥2, the difference for each joint collision is multiplication by c·3ᵐ followed by an automorphism of E², with c=121 for constant blocks and c=−11 for alternating blocks. In particular the full geometric agreement kernel is E[|c|·3ᵐ]². This conclusion needs no assumption that w acts invertibly. [pcc:unverified]

Use the two original letters and C′=((−2,−w),(−b,2)). Direct multiplication using wb=5 gives the same five-letter differences c C′. Each complementary pair contributes a factor three by the original-coordinate identity. The last two letters h contribute nine times the following matrix U(h), obtained by multiplying their product into C′. [pcc:unverified]

| h | First row | Second row |
|---|---|---|
| 00 | (2,−w) | (−b,2) |
| 01 | (1,−w) | (0,−1) |
| 10 | (1,0) | (−b,−1) |
| 11 | (−2,−w) | (−b,−2) |

All four determinants are −1. Reversing h and toggling both bits gives the inverse. Thus the only kernel is that of the scalar, even on the five-primary part where cancellation by w would be invalid. The case m=1 has only one final letter and is outside this statement. [pcc:unverified]

The [integrated test](combined-x/tests.stdout) checked both components of the actual difference for 56 word pairs across m=2 through 4. Each pair agreed on 121 of 3,025 inputs in the plus summand and 81 of 2,025 in the minus summand. By direct sum this is 9,801 quartic agreements per pair. [pcc:unverified]

## One final letter leaves an extra graph

For m=1 the difference factors as [3c] times V, with rows (1,−w),(−b,2) for a final zero and (−2,−w),(−b,−1) for a final one. Each determinant is −3. Its adjugate forces the kernel of V into E[3]², where either two-row condition reduces to P=wQ. Hence agreement on the three-primary part is the inverse image of this graph under [3]. There are nine graph points and each has 81 preimages. On the eleven-primary part V is invertible and agreement is exactly E[|c|]². No other primes occur. All four word pairs passed the [coordinate and modulus-nine checks](combined-z/tests.stdout), including 27 scalar solutions per torsion basis component. [pcc:unverified]

## When can an extension retract onto the prime field?

**For this curve a group homomorphism from E(F7ᵉ) to E(F7) fixing all rational points exists exactly when 11 does not divide e.** If 11 divides e, every such homomorphism into the rational group is zero on the rational subgroup, even without a Frobenius-equivariance condition. This excludes any composition of homomorphisms defined on the entire extension group and ending in a group of exponent eleven as a faithful transfer of these rational inputs. It leaves open maps defined on smaller domains. [pcc:unverified]

For positive e the sum of the first e Frobenius powers lands in the rational group and acts there as multiplication by e. If e is prime to eleven, multiplying the trace by its inverse scalar modulo eleven gives a retraction. Conversely the [explicit witness](combined-z/tests.stdout) over degree eleven satisfies [11]S=(1,3), which generates the rational group. This field embeds in every extension of degree divisible by eleven. Any homomorphism to a group killed by eleven sends [11]S to zero. The same obstruction applies to both coordinates of the elliptic product and, under the mixed isomorphism, to the Jacobian. [pcc:unverified]

An independent derivation starts from any geometric R with [11]R=Q for a nonzero rational Q. Such a lift exists by surjectivity of multiplication. Put S=9(π−7)R. Then [11]S=−54Q=Q. The characteristic polynomial gives (π−1)(π−7)=−11π, so πS−S=−9Q. Iterating eleven times fixes S, as required. [pcc:unverified]

The [Rust witness](../../suite/tests/cm19/eleven.rs) works modulo X¹¹−X−1. The polynomial divides X^(7¹¹)−X and has no linear factor, which proves irreducibility since eleven is prime. The order recurrence gave 1,977,296,453 points. The first successful abscissa was X+2. Multiplication by 16,341,293 produced S. Repeated addition and binary multiplication agreed throughout its order-121 subgroup. On that subgroup π acted by 23 and the unscaled trace by 11. Thus the trace is onto even in this example where no retraction exists. [pcc:unverified]

## Minimum exponent when the whole extension is the domain

Write e=du with d=11ᵛ and u prime to eleven. For this curve the smallest possible exponent of a finite abelian target admitting a homomorphism from E(F7ᵉ) injective on the rational subgroup is exactly 11d. For two copies, faithfulness on the whole rational product forces a subgroup isomorphic to two copies of the cyclic group of order 11d. These are structural bounds, independent of the cost of evaluating a map. [pcc:unverified]

First consider degree d alone. The two roots of the Frobenius polynomial lift uniquely from 1 and 7 modulo eleven by Hensel's lemma. Call them λ and μ respectively. Since the polynomial takes value 11 at one and 1−μ is a unit, λ−1 has valuation one. For x congruent to one modulo eleven, the binomial expansion gives v₁₁(x¹¹−1)=1+v₁₁(x−1) for x≠1. Thus λᵈ−1 has valuation v+1. Meanwhile μᵈ is still 7 modulo eleven since d is one modulo ten. The point count (1−λᵈ)(1−μᵈ) therefore has eleven-part 11d. The two distinct eigenvalues modulo eleven imply a one-dimensional fixed space on E[11], so the eleven-primary subgroup H at degree d is cyclic. [pcc:unverified]

Every nontrivial subgroup of H contains its order-eleven subgroup, which is E(F7). Hence any map faithful on rational inputs is injective on H. The same kernel argument works on H² since any nonzero subgroup contains a point of order eleven. To attain the bound, take relative trace from degree e to d. It acts by u on H. If the degree-d group has order 11d·a, follow trace by the scalar a·(au)⁻¹, with the inverse taken modulo 11d. This kills the prime-to-eleven part and fixes H. It works coordinatewise and transports across the mixed isomorphism under the earlier hypotheses. The image need not consist of rational points when d>1. [pcc:unverified]

The [35 companion checks](combined-aa/tests.stdout) used v=0 through 6 with u=1,2,5,10,13. All seven determinant valuations matched exactly. The lifted vector separated one digit higher and relative trace scaled by the inverse of u fixed it at the predicted precision. At u=10 the independent order-eleven direction was rational over the extension and mapped to zero. These are module checks. Z supplies the separate degree-eleven point calculation. [pcc:unverified]

## Smaller domains and the role of Frobenius stability

Let R=E(F7) and let D be any subgroup of E(F7ᵉ) containing R. A retraction D→R exists if and only if R intersects [11]D trivially. Necessity follows because every map into R kills [11]D. Conversely R then injects into the vector space D/[11]D over F11. Extend a basis of its image to a basis of the quotient and project onto that line. This proves existence without requiring Frobenius stability or giving a cost bound. [pcc:unverified]

If D is stable under π, the criterion takes a stronger form. Split off the prime-to-eleven part by the primary decomposition. On the eleven-primary part the two lifted eigenvalues differ by a unit, so the projector (π−μ)/(λ−μ) is an integral polynomial modulo the group exponent and preserves D. Its image lies in the cyclic λ-component, whose subgroup of order eleven is R. Therefore D admits a retraction exactly when this projection has image R. The unique largest stable domain is R plus the entire μ-component and the prime-to-eleven part. Projection onto R there commutes with π. This uses only the distinct roots modulo eleven and rank one of each lifted eigenspace. [pcc:unverified]

At degree 110 the two eigenvalues raised to 110 are one modulo 121. Work inside E[121] with coordinates (x,y) in the lifted basis, taking R generated by (11,0). In the quotient by R the first factor has order eleven. A subgroup either contains this factor or projects injectively to the cyclic second factor. The latter case gives a graph into the first factor. This exhausts all domains. Divisibility of (11,0) by eleven requires some representative with x=1 modulo eleven and y=0 modulo eleven. In its absence, x modulo eleven factors through y modulo eleven, hence x−ky lands in 11 times the coefficient ring for some k. This gives the explicit retraction (x,y)↦(x−ky,0). [pcc:unverified]

The [exhaustive module check](combined-ab/tests.stdout) found 26 domains. Of these, 13 retract, including three of the six stable domains. Eleven retractable domains each have 1,331 elements, the maximum size. Their defining congruences are x=ky modulo eleven for the eleven choices of k. Only k=0 is stable, since Frobenius scales the two coordinates differently modulo eleven. Every negative has an explicit division witness. This is a test inside E[121], independent of any assertion about higher torsion in the extension. [pcc:unverified]
