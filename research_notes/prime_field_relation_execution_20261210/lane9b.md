# Lane 9b: global elliptic-surface, function-field, height/lattice, generalized-Jacobian and p-adic lifting interfaces (July–December 2026)

## Is there a uniform surface and sections from arbitrary public curve coordinates?

### Takeaway
Yes at the elementary interpolation level: for distinct target/generator abscissas, one quadratic-coefficient family carries two explicit sections and specializes exactly to the input points. This is not yet scalar recovery; the split constant family also exists for every input but has zero free Mordell–Weil rank.

### Cited Findings
- For $E:y^2=x^3+ax+b$, $G=(x_1,y_1)$, $Q=(x_2,y_2)$ with $x_1\ne x_2$, put $c=(x_1-x_2)^{-1}$, $f(u)=u(u+2y_1)$, $A(u)=a+cf(u)$ and $B(u)=b-x_2cf(u)$. Then $S(u)=(x_1,y_1+u)$ and $T(u)=(x_2,y_2)$ are sections of $\mathcal E:y^2=x^3+A(u)x+B(u)$, and $u=0$ returns $(E,G,Q)$. The identities and the $\mathbb F_{43}$ coordinate/inverse checks are kernel-checked in [Construction.lean](../../research/prime_field_relation_execution_20261210/lanes/lane9b/Construction.lean) and [construction-build.txt](../../research/prime_field_relation_execution_20261210/lanes/lane9b/construction-build.txt); `leanchecker --fresh Construction` also exited 0 with empty output ([receipt](../../research/prime_field_relation_execution_20261210/lanes/lane9b/leanchecker-construction.txt)).
- The archived $\mathbb F_{43}$ instance is exactly this construction with $a=0,b=7,c=4$: $A=4u^2+10u$, $B=36u^2+4u+136$, $S=(2,12+u)$, $T=(34,40)$. Its published exhaustive diagnostic found seven $(u,n)$ hits for $1\le n\le8$ over six non-target fibres and none on the target fibre; the grading scalar $14$ is outside that bound. [Internal NOTE, lines 5–23](https://github.com/isogeny-labs/crypto/blob/d33e4fdc5a65ef81f94fcd8dca4a8664931109c6/research/elliptic_surface_relations_20261208/NOTE.md).
- The constant surface $\mathcal E=E\times\mathbb P^1$ with constant sections $G,Q$ is a uniform coordinate-only construction. A nonconstant rational map $\mathbb P^1\to E$ cannot exist, so its function-field points are just $E(\mathbb F_p)$; it supplies no free height lattice. For the general section/Mordell–Weil framework see [Schütt–Shioda, *Elliptic Surfaces*](https://arxiv.org/abs/0907.0298).
- Recent explicit families can be much richer: Elkies publishes a K3 fibration with 17 independent sections over $\mathbb Q(t)$, explicit height formulas, and quadratic base changes of ranks 18 and 19. [Elkies, arXiv:2608.25406, Theorems 1–4 and Lemmas 5–6](https://arxiv.org/html/2608.25406v1).
- Park constructs finite-type section moduli and analytically dense rank jumps, but the constructed sequences have least nonzero section height tending to infinity. [Park, arXiv:2601.15543v8, Main Theorem 1.2](https://arxiv.org/html/2601.15543v8).
- Bao gives rank formulas and finite-index generators for the special family $y^2=x^3+At^6+Bt^3+C$, not a construction from arbitrary finite-field target coordinates. [Bao, arXiv:2609.16349, Theorems 1.3–1.4](https://arxiv.org/html/2609.16349v1).

### Inferences
- Coordinate-to-section interpolation is not the main bottleneck. A uniform pair of sections is cheap and explicit; the missing object is a global relation whose specialization reveals the target scalar.
- High rank or many sections does not imply a short target link. Park's height growth and Elkies's special high-rank fibration do not supply a target-dependent relation selector.

### Gaps
- The interpolation assumes $x_1\ne x_2$. Equal abscissas on a short Weierstrass curve give $Q=\pm G$, so the scalar is already $\pm1$; this trivial case is not an algorithmic extension.
- No general formula was found for a nontrivial global integer relation $[m]S+[n]T=O$ with $n\not\equiv0\pmod r$. The construction alone leaves its existence and coefficient size open.

## Can specialization recover a modular scalar with bounded heights, lattice dimension and candidate lifts?

### Takeaway
Not from the bounded input sections alone. The interpolated rational surface has one candidate section pair, Shioda height at most $2$ for these integral sections, and arithmetic Mordell–Weil rank at most $8$; the unbounded quantity is the target-kernel relation, especially the coefficient of $T$.

### Cited Findings
- For a rational elliptic surface ($\chi=1$), Shioda's height formula has $\langle S,S\rangle=2\chi+2(S.O)-\sum_v\operatorname{contr}_v(S)$, so an integral section has height at most $2$; Shioda–Tate bounds the free rank by $8$ for a rational elliptic surface. [Schütt–Shioda, sections on Shioda–Tate and height pairing](https://arxiv.org/abs/0907.0298); the explicit section formulas are in [Construction.lean](../../research/prime_field_relation_execution_20261210/lanes/lane9b/Construction.lean).
- If a global relation $[m]S+[n]T=O$ exists, specialization gives $[m]G+[n]Q=O$, hence $d\equiv-mn^{-1}\pmod r$ when $n$ is invertible. More generally, consistent specialized equations $A x+k b=c$ determine $k$ exactly when $b\notin\operatorname{range}(A)$; both directions are proved in [Interface.lean](../../research/prime_field_relation_execution_20261210/lanes/lane9b/Interface.lean) and [lean-build.txt](../../research/prime_field_relation_execution_20261210/lanes/lane9b/lean-build.txt); `leanchecker --fresh Interface` exited 0 with empty output ([receipt](../../research/prime_field_relation_execution_20261210/lanes/lane9b/leanchecker-interface.txt)).
- The existing marked-pencil recovery study found target-bearing rows for 23,898 admitted toy instances but determined 1,096 scalars; on the largest fibres, a target row rarely survived elimination of auxiliary logarithms. Its BSGS control used 31–90 setup additions and 14.76–44.38 mean online giant additions per target, versus 158,111–158,223 nontrivial additions for the recovery lookup's class constants. [Internal RECOVERY, lines 28–58](https://github.com/isogeny-labs/crypto/blob/d1c287b2315040f10d56f1c50891deb2d1b2c5c9/research/elliptic_surface_relations_20261208/RECOVERY.md).
- The archived rational-surface rank study reached full fibre coverage at heights 6–8 on some examples, but a materialized lookup needs one entry per represented point and the open problem is constructing the target link. [Internal FOLLOWUP, lines 14–38 and 90–98](https://github.com/isogeny-labs/crypto/blob/1cd7c3ccb28c4e613e5171dd66b30db0f304ada9/research/elliptic_surface_relations_20261208/FOLLOWUP.md).
- The atlas records an exact frozen-family lift probability $(1-2/p+p^{-3})/(2p^3)$, exponent $\alpha=3$, far above the $\alpha<1/2$ viability threshold, and revisits only for a dimension-surplus family with exponent below $1/2$. [LEAD-ICP-xedni-function-field-sections, KB source `18b2daced88bd39fa73dad115aae2da4`](https://github.com/isogeny-labs/crypto-autoresearcher/blob/504a02a599dc8deca84b6fdc96f597bbf3c844af/knowledge/leads/ecdlp/ic-prime/LEAD-ICP-xedni-function-field-sections.yaml); the parallel transfer lead records the same obstruction. [LEAD-TRF-function-field-xedni-lift, KB source `5a3a2e140e250eb92609c06f89f572d2`](https://github.com/isogeny-labs/crypto-autoresearcher/blob/504a02a599dc8deca84b6fdc96f597bbf3c844af/knowledge/leads/ecdlp/transfer/LEAD-TRF-function-field-xedni-lift.yaml).

### Inferences
- The required bound is on the *shortest target-bearing kernel vector*, not merely on $S,T$ or the ambient lattice rank. One candidate pair of height at most $2$ still leaves arbitrarily large possible scalar coefficients.
- The rank criterion separates a genuine relation selector from a target-bearing row that is absorbed by auxiliary unknowns. Certified rank alone cannot recover a modular scalar.

### Gaps
- No bound was obtained on $|m|,|n|$, the height of $[m]S+[n]T$, or the number of candidate kernel vectors needed to hit an arbitrary $d\bmod r$.
- The internal recovery figures are fixed toy-panel counts, not scaling laws or wall-time speedups. No new timing or sampling experiment was run in this lane.

## Do recent certified-lattice or generalized-Jacobian methods supply a new relation selector rather than only a count?

### Takeaway
No new selector was found. Certified Néron–Severi methods certify the ambient lattice; generalized-Jacobian censuses count divisor splitting types; prime-order extension DLPs reduce to the elliptic quotient or the linear kernel, with the multiplicative case reproducing MOV/Frey–Rück and a finite-field DLP.

### Cited Findings
- Doran–Jones–Pichon-Pharabod–Thompson certify Néron–Severi lattices for very general family members using saturation in the torsion case and rank sandwiches plus irreducible monodromy in Propositions 2.6 and 2.8. Their output is $NS=V^\perp\cap H^2$, not a target-dependent specialized relation. [DJPT, arXiv:2611.41585, Propositions 2.3, 2.6 and 2.8](https://arxiv.org/html/2611.41585v1).
- The internal DJPT lead assessment reaches the same boundary: the forcing methodology needs a numerical candidate, rank sandwich and large invariant group, none of which a generic prime-field instance currently supplies. [Internal DJPT lead note, S1](https://github.com/isogeny-labs/cryptanalysis/blob/a85b64866bfbad5896bdf7b8f66ccb885864a49e/research/djpt2611-leads-20261209/README.md).
- The degree-two generalized-Jacobian census reports 18/30 split divisors over all rigidifications of six nonidentity classes and distinguishes that population from the selected torsion section; the degree-three census gives whole-fiber counts and explicitly leaves the selected section's frequency open. [Degree-two RESULTS](https://github.com/isogeny-labs/crypto/blob/3dfd44b89cfcac67a550b9b9d8681acd373bd847/research/generalized_jacobian_degree_two_census_20261208/RESULTS.md); [degree-three RESULTS](https://github.com/isogeny-labs/crypto/blob/048e72d1029e9e72df1a440a9fe8d907343ccc64/research/generalized_jacobian_degree_three_census_20261209/RESULTS.md); [selected-section parity bound](https://github.com/isogeny-labs/crypto/blob/048e72d1029e9e72df1a440a9fe8d907343ccc64/research/generalized_jacobian_degree_three_census_20261209/SECTION_SYMMETRY.md).
- Galbraith–Smith prove that a prime-order subgroup of an explicit extension either lies in the kernel, reducing to the kernel DLP, or projects faithfully to the quotient, reducing to the elliptic DLP. Their Remark 3.4 identifies the generalized-Jacobian group law with Tate-pairing arithmetic and MOV/Frey–Rück. [Galbraith–Smith, Proposition 2.1 and Remark 3.4](https://arxiv.org/html/math/0610073v1).
- Ulmer's marked Legendre trace does supply a coordinate-driven target representation, but the internal record states that generic section identities supply no scalar readout. [Internal ULMER, lines 35–50](https://github.com/isogeny-labs/crypto/blob/387dc59aab6e39a27e2ae90a4e6bf4177be2189e/research/elliptic_surface_relations_20261208/ULMER.md).
- For the Ulmer panel $r\mid p^2+1$, $p^2\equiv-1\pmod r$ and $\operatorname{ord}_r(p)=4$. The correct reference is MOV/Frey–Rück into $\mu_r\subset\mathbb F_{p^4}^{\times}$ followed by the finite-field DLP in $\mathbb F_{p^4}^{\times}$, not Pollard rho alone. [Internal ULMER, lines 795–799](https://github.com/isogeny-labs/crypto/blob/387dc59aab6e39a27e2ae90a4e6bf4177be2189e/research/elliptic_surface_relations_20261208/ULMER.md); [MOV primary reference](https://doi.org/10.1109/18.259647); [Frey–Rück primary reference](https://doi.org/10.2307/2153546).

### Inferences
- Certified Néron–Severi computation can certify the auxiliary matrix $A$, but scalar recovery needs the independent target column $b$. These are different deliverables.
- Generalized-Jacobian smoothness fractions describe a sampling population. They neither choose an independent row nor avoid the extension DLP reduction.
- A pairing-friendly surface panel must be compared against the pairing transfer and its finite-field DLP cost; reporting only a rho gap would hide the relevant reference.

### Gaps
- No July–December 2026 primary source was found that turns certified NS/MW data into a coordinate-only target-link selector. This is a bounded search result, not a proof of absence.
- The KB negative queries `"no scalar readout"`, `"no algorithmic lift"` and `"not a relation selector"` returned no hits; the KB catalog revision is `d47bbc4827ae4884b5df841f6110b2f2` (last refresh 2026-11-20), so December literature required direct web/primary-source checks. [KB catalog metadata](https://github.com/isogeny-labs/crypto-autoresearcher).

## What is the next proof obligation if no algorithmic lift exists?

### Takeaway
Construct a coordinate-only, bounded-height target-link certificate with nonzero residual target coefficient modulo $r$, or prove that every relation in the frozen family has its target column in the auxiliary span. For the $p$-adic branch, the corresponding obligation is a target-dependent non-torsion point lift with a compact jointly decodable defect family.

### Cited Findings
- The exact linear next obligation is formalized: independence of $b$ from $\operatorname{range}(A)$ is equivalent to scalar uniqueness in a consistent system. [Interface.lean](../../research/prime_field_relation_execution_20261210/lanes/lane9b/Interface.lean); [successful build and axiom audit](../../research/prime_field_relation_execution_20261210/lanes/lane9b/lean-build.txt).
- The repository's canonical-lift implementation explicitly states that points on the canonical ordinary-curve lift do not generally have canonical lifts, and that the non-anomalous formal-log identity has a lift correction. [canonical_lift.rs, lines 39–58](../../suite/src/cryptanalysis/canonical_lift.rs).
- The atlas's canonical-lift analysis distinguishes the homomorphic prime-to-$p$ torsion lift (zero height, original DLP retained) from target-dependent non-torsion sections, and leaves a compact joint defect decoder open. This is an internal proposal, not an independently verified theorem. [IDEA-20260807-cfe576, KB source `c4e984a150396aba58c8515974a82238`](https://github.com/isogeny-labs/crypto-autoresearcher/blob/504a02a599dc8deca84b6fdc96f597bbf3c844af/ledger/proposals/IDEA-20260807-cfe576.yaml).
- The reduction-kernel atlas lead names the same specialization-kernel height floor and short-vector issue. [LEAD-TRF-kernel-of-reduction-lemma, KB source `da99937d4894869e02fe3bbe52342be0`](https://github.com/isogeny-labs/crypto-autoresearcher/blob/504a02a599dc8deca84b6fdc96f597bbf3c844af/knowledge/leads/ecdlp/transfer/LEAD-TRF-kernel-of-reduction-lemma.yaml).
- The December ePrint 2026/3187 algorithm uses hashed factor bases and Boolean tensor networks, with crossover estimated far beyond deployed curves; it does not supply an elliptic-surface, generalized-Jacobian, or canonical-lift interface. [ePrint 2026/3187 abstract](https://eprint.iacr.org/2026/3187).

### Inferences
- The next discriminating experiment is not another rank census. Freeze the interpolated family, enumerate/certify its low-height MW relations, and test whether any relation has nonzero residual target coefficient after quotienting by target-independent rows. A positive result must recover and verify an arbitrary coordinate target; a negative result must cover the declared height bound without claiming impossibility outside it.
- For the $p$-adic route, a zero-height torsion lift is a negative control, not a lattice relation source. A useful candidate must preserve a non-torsion target-dependent relation or make its defect decodable jointly with the finite relation.

### Gaps
- The Lean files prove interpolation and linear algebra only. They do not formalize elliptic-surface specialization, Shioda–Tate, height bounds, generalized Jacobians, or canonical lifts.
- No algorithmic scalar lift was established, and no general impossibility theorem is claimed. The precise open certificate is $[m]S+[n]T=O$ (or a larger relation matrix) with $n\not\equiv0\pmod r$, bounded coefficients/height, and a coordinate-only construction cost.
- The local atlas CLI could not be executed because `tools/lead_atlas.py` is a corrupt `VLT1` blob on this host; the two requested atlas entries were read through their KB-indexed primary YAML copies instead. [DJPT record of the same tooling limitation](https://github.com/isogeny-labs/cryptanalysis/blob/a85b64866bfbad5896bdf7b8f66ccb885864a49e/research/djpt2611-leads-20261209/README.md).
