# Lane 9a: classical and recent Xedni/characteristic-zero lifting as a relation source

## What genuinely changed recently in lifting methods or formal arguments?

### Takeaway
I found no July–December 2026 primary paper that changes the classical prescribed-rational-lift mechanism or forces useful dependence from arbitrary public targets. The visible recent advance is instead a finite-field, plane-curve/zero-minor relation search: Mahalanobis's July/August 2026 guess-and-determine work uses hyperplane arrangements and explicitly says that it is no better than exhaustive search and poses no current security risk. Internally, December 9–10 work added exact supplied-lift relation plumbing and rank controls, not a natural-yield result.

### Cited Findings
- Silverman's original Xedni proposal lifts finite-field points to a rational curve and hopes for a Mordell–Weil dependence; the 2000 JKSST analysis concludes asymptotic failure from relation-coefficient bounds and prohibitively rare suitable lifts in experiments. [Silverman](https://link.springer.com/article/10.1023/A:1008319518035); [JKSST](https://link.springer.com/article/10.1023/A:1008312401197)
- The internal JKSST audit narrows the often-overquoted obstruction: the `C0/p` bound and linear waiting-time conclusion require selected-lift height/discriminant and Lang premises, a sampling model, good-reduction/useful-relation bridges, bounded cofactor, and a history-uniform adaptive-hazard statement. It is not an unconditional theorem against every characteristic-zero lift. [JKSST audit summary](https://github.com/aburan28/crypto/blob/main/docs/ecdlp-hardness-corpus/REPORT.md); [lead atlas record](https://github.com/aburan28/crypto-autoresearcher/blob/main/knowledge/leads/ecdlp/ic-prime/LEAD-ICP-char0-lifting-xedni-smoothness.yaml)
- Cheon–Hahn–Kim introduced the elliptic-curve lifting problem and prescribed-lift applications in 1999. The internal atlas says the `p=353` example was reproduced, but both historical prescribed pairs were certified independent modulo torsion; bounded Xedni V2 fitting found zero dependencies among 20 pairs. These are finite results, not a universal exclusion. [Primary publication record](https://projecteuclid.org/journals/proceedings-of-the-japan-academy-series-a-mathematical-sciences/volume-75/issue-9/Elliptic-Curve-Lifting-Problem-and-Its-Applications/10.3792/pjaa.75.166.full); [atlas](https://github.com/aburan28/crypto-autoresearcher/blob/main/knowledge/leads/ecdlp/ic-prime/LEAD-ICP-char0-lifting-xedni-smoothness.yaml)
- Sadek's 2013 preprint proposes detecting Mordell–Weil linear dependence through finitely many reductions (a Hasse-principle approach). The atlas still marks its explicit supplied-data cutoff bridge as unproved; it is not a 2026 construction. [Sadek, ePrint 2013/660](https://eprint.iacr.org/2013/660); [atlas](https://github.com/aburan28/crypto-autoresearcher/blob/main/knowledge/leads/ecdlp/ic-prime/LEAD-ICP-char0-lifting-xedni-smoothness.yaml)
- Mahalanobis and Mallick's plane-curve theorem says that `3n'` points on a smooth plane elliptic curve sum to the identity exactly when a degree-`n'` curve passes through them with multiplicities; their algorithm searches left kernels and reports overall success `0.6(log p)^2/p`. This is relation detection over the finite field, not characteristic-zero lifting. [arXiv:1703.07544, Theorem 2.1 and §5](https://arxiv.org/html/1703.07544v3)
- The July 10/August 6 2026 continuation finds zero minors using recursion, signatures and intersection posets of hyperplane arrangements. The author states up front that the attack poses no current security risk and, after probability is included, is no better than exhaustive search. [arXiv:2607.09814v2](https://arxiv.org/html/2607.09814v2); [submission record](https://arxiv.org/abs/2607.09814)
- The December 9 supplied-lift interface verifies global incidence/reduction, source linear forms, chord-origin reduction, exact rational relations and source-group equations. It explicitly remains a decoder for supplied direct Weierstrass lifts, not a lift sampler or natural-yield claim. [xedni_lift_relations_20261209](../../research/xedni_lift_relations_20261209/README.md)
- The December 10 rank panel compares ranks 0–3 and finds box counts 3, 6, 8, 11; it certifies four relations on selected rank-1 multiples and zero bounded-search relations on the rank-2/rank-3 displayed independent generators. The authors explicitly decline a causal or asymptotic rank claim. [xedni_rank_controlled_relations_20261210](../../research/xedni_rank_controlled_relations_20261210/README.md)
- The shared KB used for prior-art search was revision `d47bbc4827ae`, last refreshed 2026-11-20, so the December records above were read directly from the checkout rather than assumed absent from the KB. [KB status and lead source IDs in REPORT](../../research/prime_field_relation_execution_20261210/lanes/lane9a/REPORT.md)

### Inferences
- The recent zero-minor work strengthens the relevance of exact degree-classified alias controls: it searches for the same finite-field divisor relations that a lift might otherwise be claimed to have discovered. [arXiv:2607.09814v2](https://arxiv.org/html/2607.09814v2)
- A claim of novelty therefore has to separate a new global-lift construction from a new way to enumerate or decode relations already present modulo `p`. [JKSST](https://link.springer.com/article/10.1023/A:1008312401197); [Theorem X′](../../research/relation_leads_20261202/l2_lift_harvest/THEOREM_X_PRIME.md)

### Gaps
- Searches of ePrint, arXiv and author/publication pages did not locate another July–December 2026 primary Xedni-lifting paper. This is a bounded search result, not proof of absence.
- The Cheon full PDF and Sadek full PDF were not retrievable through the available fetch path; their publication records and the internal certificate/audit are used, with that limitation stated.
- The KB predates the December 9–10 internal work and cannot answer what changed after November 20 by itself.

## Can any construction produce non-line, rank-useful source relations from public coordinates rather than decode existing short relations?

### Takeaway
The executed rank-three construction did not produce any independent non-alias relation. Across six cells it produced 432 exact global/source relations, but every relation was already in the direct mod-`p` line span; consequently none added rank beyond line/conic or degree-three aliases. It therefore provides no evidence of manufacturing new source relations rather than decoding existing ones.

### Cited Findings
- The frozen construction uses LMFDB `5077.a1`, published as the smallest-conductor rank-3 elliptic curve over `Q`, with simplified model `Y^2=X^3-112X+400`, trivial torsion and displayed generators `(4,4)`, `(8,4)`, `(0,20)`. [LMFDB 5077.a1](https://www.lmfdb.org/EllipticCurve/Q/5077/a/1)
- Twelve seeded nine-point lifts were materialized from the 14 public integral points: two development cells at `p=1009,1049` on `dev14`, and four held-out cells at `p=2039,2281` on `heldout10` and `heldout12`. All twelve used the existing Rust modular-kernel/LLL extractor and exact rational replay. [Frozen protocol](../../research/prime_field_relation_execution_20261210/lanes/lane9a/PROTOCOL.md); [compact evidence](../../research/prime_field_relation_execution_20261210/lanes/lane9a/summary.json)
- Every cell returned 72 certified relations, for 432 total. Every global chord/flex replay and every source-group/scalar replay passed, and all mutation controls passed. [compact evidence](../../research/prime_field_relation_execution_20261210/lanes/lane9a/summary.json)
- In every cell, all 72 relations were line aliases. Rank beyond line/conic was 0 and rank beyond degree-through-three aliases was 0. Source relation ranks were 10, 10, 6, 8, 6, 8 in cell order. [compact evidence](../../research/prime_field_relation_execution_20261210/lanes/lane9a/summary.json)
- The direct controls exhausted 680/286/455 line multisets and 38,760/8,008/18,564 conic multisets for `dev14`/`heldout10`/`heldout12`, including multiplicities and infinity. Degree-three controls exhausted 817,190/92,378/293,930 nine-multisets. [compact evidence](../../research/prime_field_relation_execution_20261210/lanes/lane9a/summary.json)
- The two full outputs are byte-identical with SHA-256 `b094700b35e19a413107e3b025a1e946a2c435e10be58799c8fe15ce1883263f`. S3 upload failed with `NoCredentials`; both raw files are retained in the Git resume checkpoint, while the 20-KiB summary is committed. [Evidence/storage note](../../research/prime_field_relation_execution_20261210/lanes/lane9a/REPORT.md)
- Theorem X′ states that under its torsion and `(S,rho_0)` height-ratio hypotheses, all relations from bounded lifts lie in the span of short relations already holding in the source group. It leaves the realization rate for `S>=3` open rather than declaring every construction impossible. [Theorem X′](../../research/relation_leads_20261202/l2_lift_harvest/THEOREM_X_PRIME.md); [obstruction record](../../problems/lifts-only-decode-existing-short-relations.md)

### Inferences
- Public coordinates are sufficient to certify the supplied global points and their source rows, but the experiment does not turn those certificates into an arbitrary-target selector. [Protocol custody rule](../../research/prime_field_relation_execution_20261210/lanes/lane9a/PROTOCOL.md)
- A lower lift API-operation total cannot be promoted when the independent non-alias numerator is zero. [compact evidence](../../research/prime_field_relation_execution_20261210/lanes/lane9a/summary.json)

### Gaps
- This is one global rank-3 curve, 12 point-subset lifts and four small source fields. It is a bounded negative result, not an impossibility theorem for other curves, larger primes, number fields, isogeny routes or different samplers.
- No fresh arbitrary-target coordinate-only selector was implemented or claimed.

## Does higher rank help availability without destroying selected-point dependence?

### Takeaway
Higher rank increased the supply of dependent public points in this supplied example, but it did not create useful independent source relations. The December 10 controls and this experiment point the same way: rank is not a substitute for a mechanism that forces the selected points to depend in a non-alias way.

### Cited Findings
- The December 10 rank-3 control used three displayed independent generators and found no relations in its bounded extractor, whereas its rank-1 selected multiples supplied a positive dependence control. It explicitly warns that high rank is not itself a Xedni advantage. [Rank-controlled report](../../research/xedni_rank_controlled_relations_20261210/README.md)
- The lane's rank-3 curve supplied enough dependent points for 72 certified relations per cell, including 66–71 globally non-collinear relations per cell, yet all reduced to direct line aliases. [compact evidence](../../research/prime_field_relation_execution_20261210/lanes/lane9a/summary.json)
- The direct line/conic ranks were 11 for `dev14`, 7 for `heldout10`, and 9 for `heldout12`. Degree-three enumeration increased only the `dev14` reference rank, from 11 to 12; it did not increase the held-out reference ranks. [compact evidence](../../research/prime_field_relation_execution_20261210/lanes/lane9a/summary.json)
- The earlier fixed small-abscissa two-point harvest found only collinear relations and no non-collinear relation at bit sizes at least 16; its problem record explicitly leaves rank `>=3` as the next discriminating case. [Obstruction record](../../problems/lifts-only-decode-existing-short-relations.md)

### Inferences
- Availability has two separate requirements: rational points must exist, and their dependence must survive reduction outside the aliases already cheap to enumerate. The first was abundant here; the second was absent. [compact evidence](../../research/prime_field_relation_execution_20261210/lanes/lane9a/summary.json)
- Isogenous auxiliary curves do not create a higher-rank shortcut because isogeny preserves Mordell–Weil rank; any auxiliary relation still needs explicit verified transport to the source DLP. [Rank-controlled report](../../research/xedni_rank_controlled_relations_20261210/README.md)

### Gaps
- The experiment was not a matched causal rank sweep: it used one rank-3 model and dependent integral points, not the same point law at several ranks.
- No saturation or independent Mordell–Weil basis computation was performed by the lane; rank and generator identity come from LMFDB. [LMFDB](https://www.lmfdb.org/EllipticCurve/Q/5077/a/1)

## What exact height/yield/scalar-compatibility obstruction remains?

### Takeaway
Three obstructions remain distinct: the classical conditional height/coefficient bound, the realization rate of useful relations outside existing alias spans, and exact scalar/source compatibility. This experiment clears the compatibility checks but finds zero useful non-alias yield; its lower charged API totals do not remove that obstruction.

### Cited Findings
- JKSST's coefficient bound depends on canonical-height/discriminant and sampling premises; the internal audit keeps good-reduction, useful-denominator, cofactor and adaptive-hazard bridges explicit rather than treating the bound as universal. [JKSST](https://link.springer.com/article/10.1023/A:1008312401197); [audit summary](https://github.com/aburan28/crypto/blob/main/docs/ecdlp-hardness-corpus/REPORT.md)
- Theorem X′ sets `C=(gamma_S rho_0)^{S/2}<q` and bounds expected lifted-relation dimension by `|M_r(C,S)|/q`. For rank at most 2 its counting excludes a sub-rho small-base index calculus; for `S>=3`, the remaining question is how often lifts realize existing short relations. [Theorem X′](../../research/relation_leads_20261202/l2_lift_harvest/THEOREM_X_PRIME.md)
- The lane's lift charged totals were below direct line/conic enumeration in every cell (direct/lift ratios 23.40, 23.44, 4.37, 10.16, 4.27, 9.92), but every per-independent-relation comparison was undefined/false because non-alias rank was zero, so `held_out_promotion=false`. [compact evidence](../../research/prime_field_relation_execution_20261210/lanes/lane9a/summary.json)
- Exact scalar compatibility required prime `ord(G)>256`, every base point in `<G>`, coordinate-only `G` and `Q`, `[q]G=[q]Q=O`, global chord/flex replay, source-group replay and scalar-certificate replay. All four selected fields happened to have cofactor 1: `(p,q)=(1009,1033),(1049,1019),(2039,2069),(2281,2293)`. [Protocol](../../research/prime_field_relation_execution_20261210/lanes/lane9a/PROTOCOL.md); [compact evidence](../../research/prime_field_relation_execution_20261210/lanes/lane9a/summary.json)
- The December 9 interface explains why a nonzero target coefficient must be invertible modulo the prime subgroup order and why a recovered candidate is accepted only after `[x]G=Q`; target-free rows are checked directly. [Supplied-lift interface](../../research/xedni_lift_relations_20261209/README.md)
- The atlas records that naive integer-`x` lifting lacks a compositional identity because the `x`-line addition law is two-valued; smoothness alone is therefore not a scalar-compatible relation rule. [Atlas](../../research/prime_field_relation_execution_20261210/lanes/lane9a/REPORT.md)
- The frozen function-field family has exact lift probability `(1-2/p+p^{-3})/(2p^3)`, exponent `alpha=3`, far above the `<1/2` route requirement; its norm-1 relation coefficients were later recognized as forced by the lattice and non-discriminating. [Function-field lead](https://github.com/aburan28/crypto-autoresearcher/blob/main/knowledge/leads/ecdlp/transfer/LEAD-TRF-function-field-xedni-lift.yaml)
- Lean proof map: this lane introduces no new mathematical theorem and no new Lean declaration. It reuses the existing chord-origin/source-shift algebra mapped to `ChordOrigin.lean`; the concrete geometric good-reduction bridge identified by the December 9 work remains open. [December 9 proof map](../../research/xedni_lift_relations_20261209/README.md); [ChordOrigin.lean](../../research/xedni_plane_group_20261117/formal/ChordOrigin.lean)

### Inferences
- The next discriminating construction must change useful realization per charged cost, not merely rank, point count, coefficient height or extractor speed. [Theorem X′](../../research/relation_leads_20261202/l2_lift_harvest/THEOREM_X_PRIME.md); [compact evidence](../../research/prime_field_relation_execution_20261210/lanes/lane9a/summary.json)
- A credible successor must predeclare fresh targets and bases, prove source transport, and compare only independent non-alias rows against direct enumeration. [Protocol](../../research/prime_field_relation_execution_20261210/lanes/lane9a/PROTOCOL.md)

### Gaps
- No height-ratio or natural asymptotic realization rate was measured for this fixed global curve; the panel cannot distinguish a height-driven failure from an alias-driven one.
- No new theorem was proved about all rank-3 lifts, and no arbitrary-target scalar recovery was attempted.
- The initial selection failures were reducer defects (requiring `Z=1` after projective sign normalization), not mathematical zero-yield evidence; they are retained separately from the completed negative panel. [A6](../../research/prime_field_relation_execution_20261210/lanes/lane9a/AMENDMENT-20261210-A6.md)
