# Harmonic measure and reachable boundary values

Let $K$ be a finite field, $D\le K^\times$ a subgroup and $h$ a
three-cycle conjugate to its inverse in $H\le S_4$. Take either
weighted quotient family $A_D$ or $B_D$. Write $V$ for its vertices
and join vertices with positive weight. Let $S$ be a nonempty
boundary and $M_S$ the [harmonic measure matrix](HarmonicMeasure.md).

For an interior vertex $i$, let $R_i$ consist of the vertices
$j\in S$ reachable from $i$ by a positive-weight walk with every
internal vertex outside $S$. The walk must stop at the first
boundary vertex it visits.

**Only the values on $R_i$ influence the harmonic extension at
$i$, and each of those values has strictly positive weight.**
In particular, $R_i$ is nonempty and is the same for every vertex
of a given interior component.

## Identifying the support

Set $T=S\cup\{i\}$ and let $\Lambda_T$ be its
[boundary response](BoundaryFlux.md). For $j\in S$ the
[single-vertex formula](SinglePivot.md) gives

$$
(M_S)_{ij}=-\frac{(\Lambda_T)_{ij}}{(\Lambda_T)_{ii}}.
$$

The denominator is positive. By the [walk criterion](GraphSeparation.md),
the numerator before negation is negative precisely when $i$ and $j$
are joined by a walk avoiding $T$ internally. A walk from $i$ to
$j$ avoiding $S$ internally can always be shortened to its suffix
starting at the last visit to $i$. Thus both walk conditions are
equivalent. All columns outside $S$ vanish, so for every $j\in V$,

$$
(M_S)_{ij}>0\iff j\in R_i,\qquad
(M_S)_{ij}=0\iff j\notin R_i.
$$

The row sum is one, ruling out empty support. If $i,k$ lie in the
same interior component, concatenate a walk from $k$ to $i$ with
any walk from $i$ to its first boundary vertex. This gives
$R_i\subseteq R_k$. Symmetry of the weights allows reversal of
the first walk and gives the opposite inclusion.

## Local extrema

For arbitrary rational data $f$, the extension $u=M_S f$ satisfies

$$
u_i=\sum_{j\in R_i}(M_S)_{ij} f_j,\qquad
\sum_{j\in R_i}(M_S)_{ij}=1.
$$

Write $l=\min_{j\in R_i} f_j$ and $r=\max_{j\in R_i} f_j$.
Both $u_i-l$ and $r-u_i$ are sums of nonnegative terms with
strictly positive weights. The first vanishes exactly when every
$f_j$ on $R_i$ equals $l$, and the second exactly when every such
value equals $r$. Therefore

$$
l\le u_i\le r,\qquad
u_i=l\iff f|_{R_i}\text{ is constant}\iff u_i=r.
$$

If two reachable values differ, both bounds are strict. In the
constant case the entire interior component takes that common
value, regardless of boundary data elsewhere.

[pcc:unverified] For example, on the path $0,1,2,3,4$ with unit
edge weights and $S=\{0,2,4\}$, prescribe $f_0=f_2=1$ and $f_4=7$.
Vertex 1 reaches only 0 and 2 and takes value 1. Vertex 3 reaches
2 and 4 and takes value 4. The first vertex attains its local
maximum even though the data vary on the full boundary.

| Lean source | Results |
| --- | --- |
| [MeasureSupport](MeasureSupport.lean) | Reachable set, positive entries and zero entries |
| [ReachableBoundary](ReachableBoundary.lean) | Walk reversal, component consistency and nonempty support |
| [WeightedExtrema](WeightedExtrema.lean) | Extrema and equality for a finite positive weighted average |
| [HarmonicExtrema](HarmonicExtrema.lean) | Restricted mass, averaging and extrema for the harmonic lift |
| [SupportFamilies](SupportFamilies.lean) | `small_support` and `large_support` |

## Independent exact checks

The [verifier](harmonic_support.py) computes $sM_S$ with a common
positive integer denominator $s$ by [interior elimination](harmonic_measure.py).
It checks the original harmonic equations and boundary conditions.
Independently it [traverses positive edges](graph_separation.py)
from each interior vertex, recording reached boundary vertices
without expanding them. Searches from vertices in the same
component must find identical interior and boundary sets. Every
entry of each interior row is checked for positivity and vanishing
against this traversal.

[pcc:unverified] The three rational inputs have denominator 7
and respective numerators $3$, $(-1)^i(2i+1)$ and $i\bmod 3$,
with indices starting at zero. The last input allows repeated
values on only part of the boundary. For each input and interior
row, the code compares the integer weighted sum against $s$ times
the extreme reachable numerators. The result must equal the common
value when the extremes agree and lie strictly between them otherwise.

[pcc:unverified] Python 3.12.14 with Rust 1.78.0 and 1.100.1 gave
identical output. The [enumeration](principal_complements.py) covers
every nonempty boundary through order 12 and four fixed samples
per larger matrix. Field orders 8 and 19 use direct weight graphs
and the others use basis-image incidence. Counts include each
partition separately. There were 42,089 interior components and
246,599 interior rows. The last two columns classify the 739,797
row and input combinations by constancy on the reachable set.

| Field order | Matrices | Boundaries | Entries | Positive | Constant | Strict |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 24 | 160 | 5632 | 1240 | 1080 | 480 |
| 7 | 48 | 37064 | 2549552 | 1158680 | 223136 | 424456 |
| 8 | 2 | 5 | 5831 | 742 | 262 | 95 |
| 9 | 32 | 192 | 86016 | 10928 | 3840 | 1488 |
| 19 | 10 | 4649 | 626845 | 177417 | 30301 | 54659 |
| **Total** | **116** | **42070** | **3273876** | **1349007** | **258619** | **481178** |

<details>
<summary>Harmonic support and extrema checks by partition</summary>

```text
Q=19 d=1 g=1 N=324 sets=4 components=3 interior=807 entries=261468 positive=27211 constant=1453 strict=968
Q=19 d=1 g=3 N=108 sets=4 components=3 interior=267 entries=28836 positive=3235 constant=481 strict=320
Q=19 d=2 g=1 N=81 sets=4 components=3 interior=199 entries=16119 positive=1878 constant=359 strict=238
Q=19 d=2 g=3 N=27 sets=4 components=3 interior=64 entries=1728 positive=258 constant=116 strict=76
Q=19 d=3 g=1 N=36 sets=4 components=3 interior=87 entries=3132 positive=427 constant=157 strict=104
Q=19 d=3 g=3 N=12 sets=4095 components=4094 interior=24564 entries=294768 positive=135168 constant=25140 strict=48552
Q=19 d=6 g=1 N=9 sets=511 components=525 interior=2295 entries=20655 positive=9180 constant=2520 strict=4365
Q=19 d=6 g=3 N=3 sets=7 components=6 interior=9 entries=27 positive=12 constant=21 strict=6
Q=19 d=9 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=19 d=18 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=8 d=1 g=1 N=49 sets=4 components=3 interior=119 entries=5831 positive=742 constant=262 strict=95
Q=8 d=7 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=5 d=1 g=1 N=16 sets=4 components=3 interior=37 entries=592 positive=107 constant=81 strict=30
Q=5 d=2 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=5 d=4 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=5 d=1 g=1 N=16 sets=4 components=3 interior=37 entries=592 positive=107 constant=81 strict=30
Q=5 d=2 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=5 d=4 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=5 d=1 g=1 N=16 sets=4 components=3 interior=37 entries=592 positive=107 constant=81 strict=30
Q=5 d=2 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=5 d=4 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=5 d=1 g=1 N=16 sets=4 components=3 interior=37 entries=592 positive=107 constant=81 strict=30
Q=5 d=2 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=5 d=4 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=5 d=1 g=1 N=16 sets=4 components=3 interior=37 entries=592 positive=107 constant=81 strict=30
Q=5 d=2 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=5 d=4 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=5 d=1 g=1 N=16 sets=4 components=3 interior=37 entries=592 positive=107 constant=81 strict=30
Q=5 d=2 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=5 d=4 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=5 d=1 g=1 N=16 sets=4 components=3 interior=37 entries=592 positive=107 constant=81 strict=30
Q=5 d=2 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=5 d=4 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=5 d=1 g=1 N=16 sets=4 components=3 interior=37 entries=592 positive=107 constant=81 strict=30
Q=5 d=2 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=5 d=4 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=7 d=1 g=1 N=36 sets=4 components=3 interior=87 entries=3132 positive=427 constant=157 strict=104
Q=7 d=1 g=3 N=12 sets=4095 components=4094 interior=24564 entries=294768 positive=135168 constant=25140 strict=48552
Q=7 d=2 g=1 N=9 sets=511 components=525 interior=2295 entries=20655 positive=9180 constant=2520 strict=4365
Q=7 d=2 g=3 N=3 sets=7 components=6 interior=9 entries=27 positive=12 constant=21 strict=6
Q=7 d=3 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=7 d=6 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=7 d=1 g=1 N=36 sets=4 components=3 interior=87 entries=3132 positive=427 constant=157 strict=104
Q=7 d=1 g=3 N=12 sets=4095 components=4094 interior=24564 entries=294768 positive=135168 constant=25140 strict=48552
Q=7 d=2 g=1 N=9 sets=511 components=525 interior=2295 entries=20655 positive=9180 constant=2520 strict=4365
Q=7 d=2 g=3 N=3 sets=7 components=6 interior=9 entries=27 positive=12 constant=21 strict=6
Q=7 d=3 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=7 d=6 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=7 d=1 g=1 N=36 sets=4 components=3 interior=87 entries=3132 positive=427 constant=157 strict=104
Q=7 d=1 g=3 N=12 sets=4095 components=4094 interior=24564 entries=294768 positive=135168 constant=25140 strict=48552
Q=7 d=2 g=1 N=9 sets=511 components=525 interior=2295 entries=20655 positive=9180 constant=2520 strict=4365
Q=7 d=2 g=3 N=3 sets=7 components=6 interior=9 entries=27 positive=12 constant=21 strict=6
Q=7 d=3 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=7 d=6 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=7 d=1 g=1 N=36 sets=4 components=3 interior=87 entries=3132 positive=427 constant=157 strict=104
Q=7 d=1 g=3 N=12 sets=4095 components=4094 interior=24564 entries=294768 positive=135168 constant=25140 strict=48552
Q=7 d=2 g=1 N=9 sets=511 components=525 interior=2295 entries=20655 positive=9180 constant=2520 strict=4365
Q=7 d=2 g=3 N=3 sets=7 components=6 interior=9 entries=27 positive=12 constant=21 strict=6
Q=7 d=3 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=7 d=6 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=7 d=1 g=1 N=36 sets=4 components=3 interior=87 entries=3132 positive=427 constant=157 strict=104
Q=7 d=1 g=3 N=12 sets=4095 components=4094 interior=24564 entries=294768 positive=135168 constant=25140 strict=48552
Q=7 d=2 g=1 N=9 sets=511 components=525 interior=2295 entries=20655 positive=9180 constant=2520 strict=4365
Q=7 d=2 g=3 N=3 sets=7 components=6 interior=9 entries=27 positive=12 constant=21 strict=6
Q=7 d=3 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=7 d=6 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=7 d=1 g=1 N=36 sets=4 components=3 interior=87 entries=3132 positive=427 constant=157 strict=104
Q=7 d=1 g=3 N=12 sets=4095 components=4094 interior=24564 entries=294768 positive=135168 constant=25140 strict=48552
Q=7 d=2 g=1 N=9 sets=511 components=525 interior=2295 entries=20655 positive=9180 constant=2520 strict=4365
Q=7 d=2 g=3 N=3 sets=7 components=6 interior=9 entries=27 positive=12 constant=21 strict=6
Q=7 d=3 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=7 d=6 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=7 d=1 g=1 N=36 sets=4 components=3 interior=87 entries=3132 positive=427 constant=157 strict=104
Q=7 d=1 g=3 N=12 sets=4095 components=4094 interior=24564 entries=294768 positive=135168 constant=25140 strict=48552
Q=7 d=2 g=1 N=9 sets=511 components=525 interior=2295 entries=20655 positive=9180 constant=2520 strict=4365
Q=7 d=2 g=3 N=3 sets=7 components=6 interior=9 entries=27 positive=12 constant=21 strict=6
Q=7 d=3 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=7 d=6 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=7 d=1 g=1 N=36 sets=4 components=3 interior=87 entries=3132 positive=427 constant=157 strict=104
Q=7 d=1 g=3 N=12 sets=4095 components=4094 interior=24564 entries=294768 positive=135168 constant=25140 strict=48552
Q=7 d=2 g=1 N=9 sets=511 components=525 interior=2295 entries=20655 positive=9180 constant=2520 strict=4365
Q=7 d=2 g=3 N=3 sets=7 components=6 interior=9 entries=27 positive=12 constant=21 strict=6
Q=7 d=3 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=7 d=6 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=9 d=1 g=1 N=64 sets=4 components=3 interior=157 entries=10048 positive=1211 constant=345 strict=126
Q=9 d=2 g=1 N=16 sets=4 components=3 interior=37 entries=592 positive=107 constant=81 strict=30
Q=9 d=4 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=9 d=8 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=9 d=1 g=1 N=64 sets=4 components=3 interior=157 entries=10048 positive=1211 constant=345 strict=126
Q=9 d=2 g=1 N=16 sets=4 components=3 interior=37 entries=592 positive=107 constant=81 strict=30
Q=9 d=4 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=9 d=8 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=9 d=1 g=1 N=64 sets=4 components=3 interior=157 entries=10048 positive=1211 constant=345 strict=126
Q=9 d=2 g=1 N=16 sets=4 components=3 interior=37 entries=592 positive=107 constant=81 strict=30
Q=9 d=4 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=9 d=8 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=9 d=1 g=1 N=64 sets=4 components=3 interior=157 entries=10048 positive=1211 constant=345 strict=126
Q=9 d=2 g=1 N=16 sets=4 components=3 interior=37 entries=592 positive=107 constant=81 strict=30
Q=9 d=4 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=9 d=8 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=9 d=1 g=1 N=64 sets=4 components=3 interior=157 entries=10048 positive=1211 constant=345 strict=126
Q=9 d=2 g=1 N=16 sets=4 components=3 interior=37 entries=592 positive=107 constant=81 strict=30
Q=9 d=4 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=9 d=8 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=9 d=1 g=1 N=64 sets=4 components=3 interior=157 entries=10048 positive=1211 constant=345 strict=126
Q=9 d=2 g=1 N=16 sets=4 components=3 interior=37 entries=592 positive=107 constant=81 strict=30
Q=9 d=4 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=9 d=8 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=9 d=1 g=1 N=64 sets=4 components=3 interior=157 entries=10048 positive=1211 constant=345 strict=126
Q=9 d=2 g=1 N=16 sets=4 components=3 interior=37 entries=592 positive=107 constant=81 strict=30
Q=9 d=4 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=9 d=8 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
Q=9 d=1 g=1 N=64 sets=4 components=3 interior=157 entries=10048 positive=1211 constant=345 strict=126
Q=9 d=2 g=1 N=16 sets=4 components=3 interior=37 entries=592 positive=107 constant=81 strict=30
Q=9 d=4 g=1 N=4 sets=15 components=14 interior=28 entries=112 positive=48 constant=54 strict=30
Q=9 d=8 g=1 N=1 sets=1 components=0 interior=0 entries=0 positive=0 constant=0 strict=0
matrices=116 sets=42070 components=42089 interior=246599 entries=3273876 positive=1349007 constant=258619 strict=481178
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
sha256sum MeasureSupport.lean ReachableBoundary.lean WeightedExtrema.lean HarmonicExtrema.lean SupportFamilies.lean harmonic_support.py graph_separation.py deletion_equality.py boundary_flux.py harmonic_measure.py principal_complements.py green_matrix.py laplacian_cofactors.py characteristic_polynomial.py weighted_quotient.rs GraphFamilies.lean
python3 -B harmonic_support.py
cd "$MATHLIB_PROJECT"
lake build Mathlib.GroupTheory.SemidirectProduct Mathlib.GroupTheory.SpecificGroups.Dihedral Mathlib.GroupTheory.IndexNormal Mathlib.LinearAlgebra.Trace Mathlib.LinearAlgebra.Charpoly.ToMatrix Mathlib.LinearAlgebra.Matrix.PosDef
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
    WalkEquivalence QuotientCharpoly DeterminantParity CharpolyFamilies \
    AdjugateSpecialization LaplacianKernel LaplacianAdjugate CofactorFamilies \
    GreenAction GreenUniqueness UnitCurrent PairResistance GreenFamilies \
    GroundedVoltage PrincipalDeletion TransferMinors TransferFamilies \
    TwoResponseDet TripleResistance TriplePositivity TripleFamilies \
    ComplementaryPins GroundedResponse GroundIndependence ComplementFamilies \
    LaplacianEnergy EnergyKernel ZeroBoundary DirichletPositivity EnergyFamilies \
    HarmonicExtension DirichletMinimum HarmonicBounds HarmonicFamilies \
    HarmonicMeasure NestedMeasures MeasureDimensions MeasureFamilies \
    BoundaryFlux FluxEnergy FluxSigns FluxFamilies \
    NestedFlux NestedEnergy StrictFlux NestedFluxFamilies \
    SinglePivot SingleUpdate SingleRank SingleEnergy SingleFamilies \
    PivotDeterminant PivotInverse PivotChains PivotFamilies \
    PivotMonotone PivotSquare DeletionInequality InequalityFamilies \
    PivotEquality EqualityStep DeletionEquality EqualityFamilies \
    InteriorWalk BoundarySeparation ResponseEdges ResponseWalk GraphFamilies \
    MeasureSupport ReachableBoundary WeightedExtrema HarmonicExtrema SupportFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v MeasureSupport ReachableBoundary WeightedExtrema HarmonicExtrema SupportFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
78fc24baa85574936e7986a3ee46a31273ea2a2ef20ecb91133c1c6b6416bd4e  MeasureSupport.lean
3a1875bd9d680fb6443efe572ac529bd7927c9eb301f2eb38f81ba474bd58cbc  ReachableBoundary.lean
a80151df70978f999e1443e8052567d4efbc8b8afdbb899af20b25fed919ea50  WeightedExtrema.lean
76799bb0c02879ac18a21b5c154b72c751d94255108184882ae53ac37f84fb30  HarmonicExtrema.lean
36ad34fc1fc7b89a658a7e24c32be28627a1c6980842c67151a744d88ce3d923  SupportFamilies.lean
68a21de89aad94e9bec5db812ec8eea266c15b6844f8eca3bc8dcbe910993143  harmonic_support.py
f53884a73270499b6ddcf634de0b6d98bdeb9ced5311dee2cef8887762b6226b  graph_separation.py
7c50d01603415802837d7f177e271a18b45e110fdc3868fc450827475fd7eab5  deletion_equality.py
5bd97cb38138b36ad62e8dd75c9495c4240bf3217dcc2ba00fcf4554dddf2bec  boundary_flux.py
0e9e6d6a40096b85658dba60db948a605f77507558c116932f84976549fdb1f0  harmonic_measure.py
39eb02956e4368ae014fa2ab27801f296eb46af706747545fbbd702afc3b6551  principal_complements.py
e6734ec13b3dad4e0afaaa29ba1372876b4bd488cb65c9a6eddf3cbe974de66f  green_matrix.py
29547fbd554f583b4adf6ccd6c5b21207425482e540367dbd301716af57a1cd4  laplacian_cofactors.py
2326ad9041e70531c42d681d784ac7e884a8184a9c71bf0dbec42dc9d3f4e754  characteristic_polynomial.py
dfd3b7df3a3dfd5563da4176b95f504d08b5fbfac1452d765b0ff6324da68967  weighted_quotient.rs
cd6b394a0f8a9f4eeec010e18d5e8061da95dfa34c6c05596be7e547bd86de4b  GraphFamilies.lean

'ChebyshevLocal.Effective.measure_positive_at_boundary' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.measure_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.measure_support_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.walk_reverse' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.reachable_component' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.reachable_nonempty' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.weighted_extrema' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.reachable_mass' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.reachable_average' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.harmonic_extrema' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.extension_extrema' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_support' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying SupportFamilies
replaying HarmonicExtrema
replaying WeightedExtrema
replaying ReachableBoundary
replaying MeasureSupport
```

</details>
