# Excluding characteristic seven for periods 3 and 5

[pcc:unverified] This closes the two characteristic-seven rows of
[the tame and wild bounds](TAME.md) subject to independent review.
For smooth projective geometrically connected curves over odd finite
fields, a smaller example than genus eight would now have to occur in
characteristic three or five. The earlier tame calculation is still
needed, including for groups with no wild point stabilizers.

## The Sylow subgroup

Work over the algebraic closure. Let G be the full automorphism group,
N its order and g the genus. The period hypothesis forces 15 to divide
N by [GGHZ, Theorem 8.1](https://arxiv.org/abs/0801.4614). A wild
point in characteristic seven therefore forces 105 to divide N.
For any order-seven subgroup P the quotient data from Riemann–Hurwitz
are as follows. An unramified action would require 7 dividing 2g−2,
impossible in these two genera.

| g | quotient genus | number f of fixed points | lower jump j at each |
|---|---|---|---|
| 6 | 0 | 1 | 3 |
| 6 | 0 | 2 | 1 |
| 7 | 1 | 1 | 1 |

Indeed each fixed point contributes 6(j+1), with j positive. If a
subgroup of order 49 existed, take P of order seven inside it. The
group of order 49 is abelian, so its quotient by P acts faithfully
on the quotient curve and fixes each branch point. An elliptic curve
in characteristic seven has no automorphism of order seven fixing
the origin. On the line a nonidentity order-seven transformation has
just one fixed point. This leaves only the single jump-three case.

Put the pole at infinity. The Artin–Schreier equation is y⁷−y=F(x)
with F a cubic by reduced pole form. The quotient transformation
must be x ↦ x+b for b nonzero. A commuting lift sends y to y+H(x)
since the difference is invariant under y ↦ y+1. But H⁷−H would
equal F(x+b)−F(x), of degree two. Every pole of H⁷−H has order
divisible by seven, excluding this possibility. Thus P is Sylow.
All its conjugates have the same row of the table.

## Normalizer and branch orbits

Let n be the number of Sylow subgroups. A wild point stabilizer
has a unique Sylow subgroup P (the kernel of the tangent character)
and order 7m. A generator of its cyclic tame complement acts on a
parameter with primitive multiplier of order m. Conjugation on P
raises that multiplier to the jth power or its inverse, by comparing
the first nonlinear term of a wild generator in degree j+1.
As Aut(P) has order six, m divides 6j.

The normalizer of P permutes its f fixed points with stabilizer
the full point stabilizer. Hence its order is 7m times 1 or 2,
prime to five. Thus 5 divides n and n ≡ 1 modulo 7. In particular
n = 15 or n ≥ 50.

In Riemann–Hurwitz for the full group divide by N. The left side
is positive and at most 12/105. A wild orbit contributes

    (7m−1+6j)/(7m) = 1 + (6j−1)/(7m)

by the lower ramification groups. The excess is at least 5/42,
strictly greater than 12/105. A tame branch orbit contributes at
least 1/2. Thus the full quotient is rational, there is just one
wild orbit, and there is at most one tame orbit. With no tame orbit
the left side would be (6j−1)/(7m)−1. This is negative for j=1.
For j=3 positivity forces m ≤ 2 and gives at least 3/14, too large.
So there is exactly one tame orbit, of inertia order e ≥ 2.

Each wild point belongs to exactly one Sylow subgroup's fixed set.
Counting points of the single orbit gives N=7mfn. The budget becomes

    (2g−2)e = fn ((6j−1)e − 7m).

## The four numerical possibilities

For j=3 and m dividing 18, every positive 17e−7m satisfies
15(17e−7m)>10e, impossible. For j=1 and m dividing 6, every positive
5e−7m satisfies 50(5e−7m)>12e. These inequalities follow by checking
the smallest eligible e for each m, since the differences increase.
Thus n=15. Substitution leaves the following rows.

| g | f | m | e | N |
|---|---|---|---|---|
| 6 | 2 | 2 | 3 | 420 |
| 6 | 2 | 6 | 9 | 1260 |
| 7 | 1 | 3 | 5 | 315 |
| 7 | 1 | 6 | 10 | 630 |

In genus six the two simple poles give y⁷−y=ax+b/x after moving
them to zero and infinity and absorbing the constant, with ab nonzero.
The map to the y-line has degree two by the quadratic in x and positive
genus. Quotient G by the central hyperelliptic involution. The number
of Sylow-seven subgroups is preserved since the preimage of each
order-seven subgroup has order 14 and a unique Sylow-seven subgroup.
Keep G unchanged in genus seven.

We now have a group of order 210, 315 or 630 with 15 Sylow-seven
subgroups. For either even order the regular sign character is onto
(an involution permutes an odd number of pairs). Its index-two kernel
contains every seven-subgroup. In the resulting odd group of order
105 or 315 a Sylow-five subgroup is central in its normalizer since
its automorphism group has order four. Burnside's normal complement
theorem gives a normal subgroup of order 21 or 63. Its Sylow-seven
subgroup is unique by Sylow's congruence and is the only one in the
odd group since the index is five. This contradicts n=15.

## Checks and limits

[Ambiguity.lean](Ambiguity.lean) uses only Init. Run the pinned
[replay script](check-ambiguity.sh). The four new declarations check
the congruences for n (sevenOrbit), the two positive-deficit inequalities
(sevenHighJump and sevenLowJump), and the union of possible pairs
(m,e) for n=15 (sevenFinal). The table assigns those pairs by direct
substitution. The geometric and group-theoretic reductions are written
arguments outside Lean.

[The optional GAP cross-check](seven-wild.g) enumerates the three
reduced orders, independent of the normal complement argument. Run
`gap -q -b -T seven-wild.g` with GAP 4.14.0 and SmallGrp 1.5.4.
Expect 12, 4 and 32 groups respectively and zero matches for each.
The installed library did not supply order 1260. The reduction above
avoids relying on its availability.
