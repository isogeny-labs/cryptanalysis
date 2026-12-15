# Complementary cubic cover over F7

Fixed deterministic suite correctness test for crypto #3904, cryptanalysis #2933. No randomized inputs, solver, timing campaign, PCC claim or performance admission. Source reference is isogeny-labs/crypto at dbe5280f038e00574179594cfd299f105bd84492, research/chained_cubic_coordinate_20261127, especially ACTUAL_CUBIC_MAP_PROOF_E.md and the queue. The suite port uses that study's rational.rs, cubic.rs balanced_pair, inputs/crypto5114 field and polynomial routines and inputs/cryptanalysis1964 divisor, elliptic and quadratic field routines with module-relative imports. The inert infinity divisor requires different arithmetic from the suite's split balanced model.

Test K = 3p2 + Frobenius(H3) + H3 by function-field addition. Reject the prediction on any denominator other than F and F squared, target polynomial residual, common pole factor, vanishing differential or acceptance of either unit constant mutation. Use existing FpPoly as an independent polynomial backend for the target equation. Keep the first failure. Require the actual images at infinity to be on E. The fixed curve is EC1P3Ccm19hf49aa6b9d975.

For every coordinate Q including O, compare the direct fibre with 3 times the second pullback minus Gamma(3Q). Require p2 to return Q, p1 to return minus 3Q, H3 to annihilate the new image and K to annihilate the prior image. Require all 121 ordered pairs to produce distinct reduced classes, both cubic pushes to return the corresponding triples, the two degree-two projections to recompose to twice the class, and pullback to commute with addition. Reject invalid input controls. This does not qualify geometric torsion, descent or cost.

From suite, after scripts/checkpoint.sh gate at the repository root, use the locked release build for ca-icx, the cm19 library filter, the cm19 integration filter in icx and release Clippy for lib, ca-icx and icx with warnings denied. Run ca-icx cm19-complement --json only after checks. Keep raw status and diagnostics. Limit the fixed CLI to one worker, 120 seconds and 2 GiB. No paid infrastructure.

## Additional independent controls before the first CLI call

Predict ascending N = (5,0,0,6), R = (1,6,1,2), differential numerator (6,3), from the pole and interpolation argument, independently of the Rust normalization. Require these exact values and require the old #1964 classes.csv to agree on each reduced class, both elliptic pushes and root type. Compare sets with multiplicity by consuming every independent row.

Exhaust E[3] over F7[i,z] with i² = −1 and z² = 2+i. Enumerate all 2401 abscissas against the 3-division polynomial, all ordinates at its roots and check tripling and squared Frobenius. Test all 81 ordered pairs including O. Determine principality without using the predicted graph as input. Solve the two fibre congruences for a cubic A by elimination, require rank four and distinct monic fibre polynomials. For a solution require A²−H to equal a nonzero constant times the product of the two monic cubics. Save every witness or negative and compare against P = πQ+2Q. Reject any discrepancy, or agreement of the π=1 shortcut at a nonzero Q. This test uses the actual split field and no inert class reduction. Keep the rational and extension outputs separate. No timing or attack claim.

## Follow-up H after inspecting the recorded quartic witnesses

This is a post hoc certificate check. The recorded ordinates and each witness coefficient have zero components on 1 and i. Use only the nine input points for the solve. Strip z from ordinates, and rebuild the two congruences from the published map coefficients. Over F7 solve twelve equations for eight digits, with full column rank required. Test (2+i)A₀²−H = λ U_B U_C with λ nonzero. Recover A = zA₀.

Act on the input pair by seventh powers simultaneously. Expect one fixed pair and twenty length-four orbits. Solve once per orbit, propagate every positive and negative and require exact equality with all 81 ordered prior outputs. Reject a changed coefficient, failure to scale by z² and conjugation without the z multiplier. Count systems separately from field operations. This is a correctness check of compressed certificates. No scalar descent or cost claim. [pcc:unverified]

## I. Source operation counts for the certificate table

Compare the same H systems exhaustively and by orbits. Evaluate both from the same fixed coordinate list using a fresh cache of 18 normalized fibres per arm. Include input equation checks, both congruence matrices for each point, elimination, norm tests and any Frobenius transport including closure. Charge the orbit lookup arithmetic only to the orbit arm. Cache one leading inverse per fibre. Compare all 81 output slots against each other and the archived record. No witness is an input.

Count calls to the shared F7 arithmetic at source level with one counter per thread. Subtraction uses one multiply by six and one addition. Inversion uses five multiplications. Separately report inversion calls for information only. Verify these costs against the dependency code and a small known-operation control. Validate identical counts and outputs for a second exhaustive run. Require the expected system count in each arm and retain regressions. Record setup and total counts separately. Constants and zero operands count even if compiled away.

This fixed diagnostic starts with the kernel point list. It excludes quartic point enumeration, general field implementation self-tests, I/O, indexing, memory, comparisons, negative-control mutations and post-run record checks. No timing, stochastic inference, solver ranking, new benchmark admission or comparison with the quartic solver. The paired baseline is exhaustive H with identical arithmetic and shared-fibre optimization.

## J. A polynomial certificate over F7

Construct a certificate in the coordinate algebra of nonzero three-torsion. Use the monic 3-division polynomial m and B = F7[X]/m. Require m squarefree. Work with the generic point (X,Y), Y² = X³+2X+6. Use πQ−Q to obtain P = (L(X),Y M(X)). Require all inversions to be units in B, including X⁷−X. Use A = Y T(X,W) and both fibre congruences divided by Y. Find the four coefficients in B by linear elimination using only unit pivots, check both full congruences and the exact scaled norm, and check that the scale is a unit. Reject a changed T constant and a changed graph ordinate. Record any failed unit or pivot. No interpolation from the observed witness rows.

Only after constructing this certificate, specialize at the eight nonzero recorded points and check every output digit. Check the origin separately. The symbolic certificate treats the predicted graph, so preserve the independent negative evidence. No new timing or cost claim.

## K. Mixed degree-three and degree-two basis

Let l,r,h,k denote the p1,p2,H3,K pushes. Test the prediction that D(P,Q)=dP+cQ has inverse (l,k) over F7 with no scalar division. For each of 121 pairs form reduced divisors by Cantor composition of the older gamma and p2 pullbacks, match the recorded divisor by u,v, then check all four stored pushes. Predict (P,bP+2Q,3P+wQ,Q) with b=−2 and w=3 on rational points. Compare the independent degree-two recomposition with twice the divisor. Require all recorded classes to be consumed once. Check the group law on every ordered pair of the resulting classes. A projection swap must fail outside the diagonal. Test the triangular transition for the earlier cubic pair on each recorded input. Preserve any mismatch.

Prove the left inverse from the established pairings before using equal dimension for the geometric conclusion. Separate the unpolarized product from its polarization. This change of coordinates is an obstruction to claiming a cost improvement from a change of presentation alone. [pcc:unverified]

## L. Iterate the actual two-cubic map in mixed coordinates

Use T = R S where S(P,Q) = dP + δQ. Build the finite transition by reading exactly the archived input, p₁ push and K push columns. Require all 121 keys and unique outputs. For every input iterate five steps with the archived rows and compare after each step to (P−aₙwQ,3ⁿQ), with a₀=0 and aₙ₊₁=1+3aₙ. Check the invariant 2P+wQ. Predict 11 fixed rational pairs, 110 of exact period five and no shorter nontrivial cycles. Test every scalar 0 through 10 against each recorded transition. Report the number of times a nonzero pair loses its first coordinate at each depth and on how many distinct inputs. Distinguish a vanishing first coordinate from loss of the whole pair.

On geometric points derive the full kernel for every depth without division by two. Geometric degree and rational cycle lengths answer different questions. Do not treat an order-eleven cycle as a complexity advantage.

## M. When do the iterated kernels become rational?

For level n and extension degree e the candidate rational kernel consists of the fixed points of πᵉ on E[3ⁿ], by the graph formula. Work independently with the companion matrix of π²+3π+7. Predict only the identity when four does not divide e and exactly 9^min(n,1+v₃(e/4)) points otherwise. For levels one through four and e from one through 108 enumerate every vector modulo 3ⁿ and count fixed vectors by repeated application of the matrix. Compare all 432 cells, including the first degree at which each entire level is fixed. Check the archived level-one coordinates by explicit Frobenius permutation. Reject replacing π by 1 on the prime field. No search for a scalar, timing comparison or new parameter admission.

## N. Primitive integer lines through every depth

For coprime integers a,c encode Q as (aQ,cQ). Predict an integral left inverse after every depth n over any extension field. For output (X,Y), the invariant 2X+wY is (2a+cw)Q. Compose with 2a+cb to get NQ for N=4a²+2ac+5c². Also reconstruct 3ⁿQ via a Bézout pair for a,c and triangular elimination. Require gcd(N,3ⁿ)=1. Prove the inverse before testing. Compare with the endomorphism slope (wQ,Q) which dies on nonzero three-torsion after one step. [pcc:unverified]

Test all coprime ordered pairs in [−3,3]² at depths 1 through 4 on every vector modulo 81 in the companion model, and on the actual rational transition table at depths 1 through 5. Require integral recovery, including negative coefficients and axes. Check the contrasting slope on all nine geometric level-one points using the recorded permutation. No operation or solver comparison.

## O. Primitive endomorphism slopes

Let A = Z[π]. For an A-primitive pair α,γ predict an integral left inverse iff 2α+wγ is nonzero modulo 3, at every positive depth. Predict the geometric kernel on the line is E[3ʰ], h=min(n,v₃(2α+wγ)), taking infinite valuation at zero. This predicts exactly one exceptional slope on the ten-element projective line over A/3.

At precision 81 exhaust the two disjoint charts (α,1) for all α and (1,γ) for γ divisible by three. At depths 1 through 4 enumerate the 6561 input vectors independently of the valuation and record the histogram of kernel sizes. Verify each kernel vector is in the predicted subgroup and compare cardinalities. Require 7290 lines, including the chart at infinity. Retain the full residue-slope classification and the histograms. Check that the fixed level-one graph slope does not keep losing higher torsion at every step. Derive the exception before running. No solver timing.

## P. Quartic trace projection on actual points

The relation π²+3π+7=0 predicts Tr₄=1+π+π²+π³=15. Thus π⁴−1=15(π−1), so E[15] is rational over F2401. Since 4 is inverted by 3 modulo 11, 3Tr₄=[45] should project onto the original rational curve with kernel E[15].

Enumerate both eigenspaces of π² using F49 points of E and its twist (2+i)y²=x³+2x+6. Expect 55 and 45 points, trivial intersection and 2475 unique sums. Compare with the extension point count from the trace equation. Use chord and tangent coordinates on both components. Check the predicted action and projector, all fibres of the projection and the complement, and recover every input by recomposition. Compare the nine actual three-torsion coordinates with the archived list. Check each of ten projective residue lines on these coordinates, including the single collapsing line. Confirm that the unscaled trace is not a retraction on nonzero prime-field inputs. This is a trace calculation, no timing or smaller scalar problem.

## Q. Alternate the two mixed projections

Keep the two-cubic pullback S. The second mixed pair R′=(h,r) should invert the pullback (p1*,δ) by the same dimension argument. On product points T′=R′S=(3P,bP+Q). Form the actual alternating step B=T′T from archived columns. Predict trace one, determinant nine and B²−B+9I=0. Check every rational input through ten steps, including scalar compatibility and the periods predicted by eigenvalues 2 and −1 modulo eleven. Reject replacing this ordered product with the reverse one if any noncommutation is found.

On E[81]² compare the kernel of Bⁿ with the graph obtained from its second row for n=1,2. Exhaust every input pair for both depths by companion action. Require both diagonal projections of that row used as divisors to be invertible modulo three, or record the failure. Compare with S followed by its own adjoint, which is tripling in both coordinates. Equal degree need not give equal kernel exponent. No timing or complexity claim.

## R. When do two projection histories have the same kernel?

On 3-power torsion write P=wZ. As w has norm five this is a coordinate change. In (Z,Q), T₀=(Z−Q,3Q) and T₁=(3Z,5Z+Q). Read words in chronological order, with the first step acting first. For every word of length n≥1 predict a graph Z=sQ over E[3ⁿ]. The last two choices should be invisible to the kernel for n≥2. Predict 2^max(n−2,0) distinct kernels. Predict the intersection of two graphs to have size 9^min(n,j+2) if the first differing choice is after j shared steps. Equal words have the full graph.

Before execution derive the two slope recursions. Multiply exact signed integer matrices in forward order independently of that recursion at every depth 1 through 12. Check determinant, primitive row, graph slope and both equations for all words. Compare every unordered pair at each level using divisibility of graph differences. Through depth five exhaust the full scalar module (Z/3ⁿ)² to check the graph in one coordinate of the torsion basis. Use both original push tables over F7 to count distinct actual maps and kernel counts separately through depth 12. Preserve the first disagreement, including a word-order error. No operation comparison.

## S. Exhaust the rational action and isolate the first collision

From the archived columns generate the semigroup of permutations on all 121 rational pairs. Compare independently with 2 by 2 matrices modulo eleven. Each step has determinant 3, of order five. Thus each fixed depth has at most 1320 distinct maps and the entire image has at most 6600. Test whether both bounds are achieved. Explore exact-length frontiers through the first full determinant slice or a repeated frontier, with a limit of 100 levels. Retain each count and the first two distinct words of equal length with identical permutation. Check that they differ geometrically by exact signed integer matrices and compare their kernel residues. No exhaustive word expansion after collisions. Verify each represented matrix on every input. No solver claim.

## T. Agreement locus for the first collision

Predict that 01010 minus 10101 is [11] times N=((2,w),(b,−2)), with N²=[9]I in original elliptic coordinates. Check the formula and agreement counts on all pairs in each quartic eigenspace by direct addition-table replay. Their product gives the quartic locus because the maps respect the eigenspace split. Predict exactly 121 agreeing pairs over F49 and 1089 over F2401. Require a concrete disagreement over F49. Check injectivity of N on eleven-torsion in the companion representation and the fixed-vector count over all extension degrees through 60. Derive the full geometric kernel before execution. No solver comparison.

## U. Sharp detection by full 3-power torsion

At precision 3ᵐ compare matrices on the entire torsion module. Predict first same-length collisions at depth two for m=1 and at depth 2m−1 for m≥2. Prove separation using the prefix from R and cancellation of the last step modulo three. For sharpness use C=A₀−A₁, A₀ C A₁=3C, and A₀² C divisible by nine. Check exact-length matrix counts and the constructed colliding words at m=1 through 9. Require the candidate pair to separate at the next precision. Use a literal matrix product and a separate action on the two basis inputs. Compare an actual level-one collision with all archived three-torsion points. No randomized sampling, wall-clock or solver comparison. [pcc:unverified]

## V. Classify every pair at the first collision depth

Post hoc model suggested by U. At m≥2 let k=m−2. Predict every collision at length 2m−1 has the form prefix, one differing bit, reversed complemented prefix, two identical terminal bits. The last two bits mean a common two-bit word, allowing 00,01,10,11. There should be 2ᵐ unordered pairs and no larger classes. At m=1 both one-bit suffixes should collide on changing the first bit.

Group two-column actions by their full modular matrix independently of the predicted label. Require equality of the actual and predicted sets of unordered pairs. Use m=1 through 10, with level ten held out from U. Check a one-bit perturbation for every matched interior when m≥3. Test direct divisibility and separation at the next precision. Preserve every mismatch.

## W. Distinguish histories on both rational and torsion inputs

Combine S and V. Predict the first simultaneous collision at length six for m=1 and 2m+3 otherwise. The two possible central blocks are 00000 versus 11111 and 01010 versus 10101. Predict four pairs at m=1 and 2^(m+1) otherwise. Each should separate at the next ternary level. Raising the eleven-adic precision by one should separate exactly the alternating half. [pcc:unverified]

Enumerate all words at the boundary for m=1 through 8. Compare the product modulus against separate evaluations on the two basis vectors. Require every equal pair to agree with the predicted labels and no larger classes. Check the preceding level by testing for a common last bit of a colliding pair with equal prefixes after deletion. Any earlier equality would persist by appending identical steps. Preserve mismatches.

## X. Full agreement kernels without division by w

For W with m≥2 predict the difference is [c·3ᵐ] times an integral automorphism in original coordinates, where c is 121 or −11. Hence the agreement kernel should be exactly E[|c|·3ᵐ]², including away from the normalized chart. Exclude m=1 because a single terminal letter gives a different determinant. [pcc:unverified]

Test both families at m=2,3,4 over both quartic summands. Check the entire difference vector on every ordered input for every predicted word pair, with all four terminal words. Require determinant −1, 121 agreements in the plus part and 81 in the minus part, hence 9,801 quartic agreements per pair. Test both directions of the kernel criterion and preserve failures. [pcc:unverified]

## Y. One terminal letter

For the four W pairs with m=1, predict the residual determinant is −3 and its kernel is P=wQ on E[3]. On each of the two quartic summands require equality of the actual difference with the proposed integral formula on all inputs. Independently check the enlarged three-primary kernel on scalar pairs modulo nine by direct word action. Expect 27 scalar pairs and 729 geometric pairs there. [pcc:unverified]

## Z. Does any homomorphic retraction exist?

For E(F7) inside E(F7ᵉ), predict a homomorphic retraction exists exactly when eleven does not divide e. Positive controls use scaled trace. Negative control at degree eleven must exhibit a point of exact order 121 with nonzero rational elevenfold multiple. Verify the field modulus by Frobenius, the curve equation at each operation, the order by repeated addition and the trace independently of the scalar formula. Check all 121 points of that cyclic subgroup. No large field search. Try the first 128 polynomial-basis abscissas in increasing base-seven order, applying the prime-to-eleven cofactor after lifting. Fail if none gives a witness. [pcc:unverified]

## AA. Minimum exponent of a faithful target

For e=11ᵛu with u prime to eleven, predict every full-domain homomorphism faithful on E(F7) needs a target containing an element of order 11^(v+1). Predict equality is possible by tracing to degree 11ᵛ then projecting onto the eleven-primary part. For the elliptic product expect two independent copies. [pcc:unverified]

Check the companion matrix for v=0 through 6 and u=1,2,5,10,13. At one extra digit, require the determinant of π^(11ᵛ)−1 to have valuation exactly v+1. Verify on a primitive lifted eigenvector that the stated power fixes it at the predicted precision but fails one higher. Check relative trace and its scaling on that vector even when a second eigenspace becomes rational. Retain the actual degree-eleven witness as the coordinate control. [pcc:unverified]

## AB. Retractions on intermediate domains

At degree 110 test every subgroup of E[121] containing the rational line R. In the two lifted eigenbasis coordinates R is generated by (11,0). Predict 26 domains, 13 admitting a retraction. Six should be stable under Frobenius, three of them admitting a retraction. Of the 11 retractable domains of maximum size 1,331 only one should be stable. [pcc:unverified]

Enumerate quotient subgroups independently from cyclic spans and adjoining the first factor. For each preimage, test divisibility of the rational generator by eleven within that domain. Separately require an explicit additive formula fixing the rational line for each positive and a division witness for each negative. Verify stability directly. These are module controls only. [pcc:unverified]
