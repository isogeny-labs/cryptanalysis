# Positive-genus quotients in characteristic three

[pcc:unverified] This is a proposed exclusion of the last rows of
[the wild calculation](SMALL-WILD.md#characteristic-three). Combined
with the preceding notes it gives a candidate minimum of eight for
exact isomorphism periods 3 and 5 over varying odd finite fields.
Independent review is pending. No claim of priority is made.

Let G be the geometric automorphism group, N its order and 4 ≤ g ≤ 7.
By [the earlier bounds](TAME.md), assume 15 divides N, N ≥ 45, and
Aut(G) contains an element of order 15. The tame case is already
treated, so some point has wild inertia. Every order-three subgroup
has positive quotient genus by [the pencil argument](SMALL-WILD.md#no-rational-quotient-by-an-order-three-subgroup).
We allow free subgroups alongside ramified ones.

## Point stabilizers

Write q for the order of the wild subgroup at a point, m for the
order of its cyclic tame complement. For an order-three subgroup
through that point the possible lists of lower jumps are

| g | quotient genus one | quotient genus two |
|---|---|---|
| 4 | [2] | — |
| 5 | [1,1] | — |
| 6 | [1,2] or [4] | [1] |
| 7 | [1,1,1], [2,2] or [5] | [2] |

This uses only the ramified rows. If q=3 then m divides 2j at a
jump j by the tangent calculation in [the seven note](SEVEN-WILD.md).
Also 5 cannot divide m. Otherwise the jump must be five, and the
element of order five would descend faithfully to the elliptic
quotient fixing a point. This is impossible since an elliptic origin
stabilizer in characteristic three has order dividing 12.

No point admits a cyclic stabilizer of order nine. For a cyclic
degree-nine local extension the upper jumps satisfy u₂ ≥ 3u₁ by
Artin–Schreier–Witt ramification theory (e.g. [Obus and Pries,
Theorem 1.1](https://arxiv.org/abs/0807.4790), cyclic case).
The second lower jump is u₁+3(u₂−u₁) ≥ 7. This is the jump of
the order-three subgroup, impossible in the table.

Consider an elementary abelian group B of order nine fixing a point.
Each of its four order-three subgroups fixes at most three points.
An orbit of length three on such a fixed set is impossible since
it already contains the common fixed point. Thus these four fixed
sets coincide. The different degree for B is the sum of the four
different degrees by partitioning its nonidentity elements. If a
lines have quotient genus one and b genus two, then

    a+b=4,    a(2g−2)+b(2g−8) = 2g+16−18h

where h is the genus of the B-quotient. The possibilities are

* g=4, four jumps 2 at one point.
* g=6, two lines of each type. The genus-two lines have one fixed
  point so the other two have jump 4 there. This is impossible since
  the higher ramification subgroup would have order 1+2·2=5.
* g=7, one elliptic line and three genus-two lines. The common fixed
  point is unique and the jumps are 5,2,2,2.

Genus five would give 32 > 26. In both viable rows B has just one
fixed point. A larger wild point group would contain a subgroup of
order 27. Its different degree is at least 2·26, with at least 26
more since each element has jump at least two (no element of order
nine, and every line lies in an order-nine subgroup by the normalizer
condition for finite 3-groups). This exceeds 2g−2+54. Hence q=3 or 9.

For g=4 and q=9 the four lines have jump two. The leading coefficients
in degree three identify B additively with a two-dimensional space
over F₃. A generator of the complement acts by its tangent multiplier
squared or the inverse square. Such a scalar has order dividing eight
(its orbit on nonzero coefficients is free). Thus m divides 16.
For g=7 the unique jump-five line is invariant, giving m dividing
10. The degree-three coefficient image has order three since the
kernel has order three, giving m dividing 4 as well. Hence m divides 2.

## Counting branch orbits

A wild orbit of length L=N/(qm) contributes 1+d/(qm) to the
normalized different, with d=2j−1 for q=3 and d=15 or 21 for
q=9 in genera four or seven (sum the eight jump contributions
and subtract one). The excess is at least 5/48 for genus four and
at least 1/6 otherwise. Two such orbits exceed the budget after
subtracting two since 6/45 < 10/48 and 12/45 < 2/6. A positive-genus
full quotient is likewise impossible. So the quotient is rational
with exactly one wild orbit. Every L is divisible by five.

With q=3 all ramified order-three subgroups are conjugate, as each
is the unique wild subgroup at one of these points. They all have
the same jump at every fixed point. This discards [1,2]. If f is
the number of fixed points per subgroup, L is f times their number.
For two or more tame branch orbits one needs Ld ≤ 2g−2. For j≥2
or q=9 this fails. For j=1 in genera five and seven, L is a multiple
of both five and f=2 or 3 respectively, again too large. In genus
six f=1 and L=5 gives N≤30. Thus only equality at L=10 remains,
with m=2, N=60 and two tame inertia orders 2.

Otherwise let e be the single tame inertia order, or 1 if absent.
Then

    (2g−2)e = L(de−qm).

The positive integer denominator in e=qmL/(dL−(2g−2)) gives
e ≤ qm(2g−1), since d≥1. For q=9 in genus seven, m≤2 gives
L ≤ 12/(21−18)=4, impossible. The [replay](positive.g) lists all
remaining numerical possibilities as (g,q,d,m,e,L,N), allowing even
some redundant cases. Its 18 rows include the equality case above.

## From point stabilizers to Sylow counts

Write k for the number of Sylow-three subgroups. For q=3 and 9
not dividing N, the ramified subgroups are Sylow and k=L/f. Thus
five divides k. This also treats the boundary case. For q=3 with
9 dividing N, the only rows have N=90 or 180 and L=30, f=3. There
are ten ramified lines. The normalizer of each has order 9 or 18,
with a unique Sylow-three subgroup. Assigning this Sylow subgroup to
the line is equivariant and surjects onto all Sylow subgroups. So k
divides ten and is one modulo three. A single group of order nine
has at most four lines, hence k=10. This reasoning allows unramified
lines in the same Sylow subgroup.

For q=9 the two rows have g=4 and N=720 or 1440. Each Sylow subgroup
fixes exactly one point and these ten points correspond bijectively
to the Sylow subgroups. The permutation kernel K on these ten points
is the core of the Sylow normalizer. No element of order three can
fix ten points. Thus K embeds in the cyclic tame complement via the
tangent character. The ten fixed points give

    6 ≥ −2|K| + 10(|K|−1),

so |K| ≤ 2. In the order-1440 row the complement of order 16 acts
on B through a scalar of order eight. Its involution centralizes B,
hence descends to an involution on the rational B-quotient (the
different degree is 24). One fixed value is the wild branch point,
the other is unramified because every nonidentity element of B
fixes just the common point. Over the second value the involution
commutes with the regular B-action, so fixes the nine points individually.
It has ten fixed points and is therefore the unique hyperelliptic
involution. Being central it belongs to K. Thus |K|=2 and K is
characteristic as the kernel of the action on Sylow subgroups.

Pass in this row to G/K of order 720. Its Sylow subgroups correspond
bijectively to the original ones since each preimage has order 18
and a unique Sylow-three subgroup. Its action is faithful. The
kernel of Aut(G) → Aut(G/K) has exponent dividing two, since an
element can only acquire a central sign and the sign itself is fixed.
Thus the order-15 condition persists. This reduction accounts for
the missing order 1440 in the library loop.

## Finite check and conclusion

Run from this directory with GAP 4.14.0 and SmallGrp 1.5.4.

    gap -q -b -T positive.g > result.txt 2>&1
    diff -u positive-output.txt result.txt

Require the final line `check complete`. The [transcript](positive-output.txt)
records every numerical row, library sizes and counts reaching the
automorphism test. The code allows extra groups by testing only
divisibility of k by five when
9 ∤ N. It uses k=10 for the other orders, plus the core bound for
720. The two hits are [240,190] and [420,13]. Both split as the
characteristic direct product of their center and derived subgroup.
The code checks the orders multiply correctly and the latter has
SmallGroups ID [60,5], i.e. A₅, so has trivial center.

Any distinguishing pair of descent classes would differ in at least
one factor, with agreement after both degrees three and five. The
center has order four or seven, excluded by GGHZ Theorem 6.1.
The A₅ factor is impossible by the [order-15 argument](TAME.md#why-autg-must-contain-an-element-of-order-15)
applied to that factor, since Aut(A₅) ≅ S₅ has no element of order 15.
Thus neither hit works. Together with the earlier tame, wild and
[genus-eight construction](AMBIGUITY.md#7-lowering-the-genus-from-28-to-8)
arguments, this yields the proposed sharp bound.

### Verification scope

The [pinned replay](check-ambiguity.sh) adds three Lean lemmas in
[Ambiguity.lean](Ambiguity.lean). For the order-nine quotient budget
with h=0, threeLines and threeSeven give the multiplicities in genera
six and seven. For g=4 and q=9, threeLarge checks the two possible
(m,e) pairs assuming L≥10, which follows from the Sylow bijection
and 5 dividing L. The GAP enumeration independently allows L≥5.
Neither the geometry nor the group enumeration is formalized.
The result depends on the prior exclusions, the SmallGroups library
and the written reductions above.
