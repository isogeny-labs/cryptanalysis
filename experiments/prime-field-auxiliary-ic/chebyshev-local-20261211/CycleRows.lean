import MaskTerms

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Polynomial

-- Identity, transposition, two disjoint transpositions, three-cycle, four-cycle.
def cycleRep : Fin 5 → FourPerm :=
  let b : FourPerm := Equiv.swap 1 2
  ![1,b,b * Equiv.swap 0 3,liftsList 4,Equiv.swap 0 1 * b * Equiv.swap 2 3]

def repMatching (n : Fin 5) : ThreePerm := permList (![0,1,0,4,3] n)

theorem rep_realizes (n : Fin 5) :
    realizes (edgeIndex (cycleRep n)) (repMatching n) := by
  fin_cases n <;> decide +kernel

def transpositionPolynomial (t : ℕ) : ℕ[X] :=
  let h := Nat.gcd 2 t
  1 + 2*X + 3*X^2 + 4*X^3 + C (2+h)*X^4 + C (2*h)*X^5 + C t*X^6

def doubleSwapPolynomial (t : ℕ) : ℕ[X] :=
  1 + 2*X + 3*X^2 + 4*X^3 + C (3*t)*X^4 + C (2*t)*X^5 + C (t^2)*X^6

def threeCyclePolynomial (t : ℕ) : ℕ[X] :=
  1 + 2*X^3 + C (Nat.gcd 3 t)*X^6

def fourCyclePolynomial (t : ℕ) : ℕ[X] :=
  1 + X^2 + C (Nat.gcd 2 t)*X^4 + C t*X^6

def polynomialRow (t : ℕ) : Fin 5 → ℕ[X] :=
  ![diagonalPolynomial t, transpositionPolynomial t, doubleSwapPolynomial t,
    threeCyclePolynomial t, fourCyclePolynomial t]

set_option maxHeartbeats 2400000 in
theorem transposition_terms :
    collectMasks (cycleRep 1) (repMatching 1) =
      [(.unit,6), (.one,4), (.square,5), (.one,3),
       (.square,5), (.one,3), (.square,4), (.one,2),
       (.one,4), (.one,2), (.one,3), (.one,1),
       (.one,3), (.one,1), (.one,2), (.one,0)] := by
  decide +kernel

theorem transposition_row [Fintype K] :
    invariantPolynomial K (cycleRep 1) = transpositionPolynomial (Fintype.card K-1) := by
  rw [collected_polynomial (rep_realizes 1),transposition_terms]
  simp [termValue,factorValue,transpositionPolynomial]
  ring

set_option maxHeartbeats 2400000 in
theorem doubleSwap_terms :
    collectMasks (cycleRep 2) (repMatching 2) =
      [(.plane,6), (.unit,5), (.unit,5), (.unit,4),
       (.unit,4), (.one,3), (.one,3), (.one,2),
       (.unit,4), (.one,3), (.one,3), (.one,2),
       (.one,2), (.one,1), (.one,1), (.one,0)] := by
  decide +kernel

theorem doubleSwap_row [Fintype K] :
    invariantPolynomial K (cycleRep 2) = doubleSwapPolynomial (Fintype.card K-1) := by
  rw [collected_polynomial (rep_realizes 2),doubleSwap_terms]
  simp [termValue,factorValue,doubleSwapPolynomial]
  ring

set_option maxHeartbeats 2400000 in
theorem threeCycle_terms :
    collectMasks (cycleRep 3) (repMatching 3) =
      [(.cube,6), (.one,3), (.one,3), (.one,0)] := by
  decide +kernel

theorem threeCycle_row [Fintype K] :
    invariantPolynomial K (cycleRep 3) = threeCyclePolynomial (Fintype.card K-1) := by
  rw [collected_polynomial (rep_realizes 3),threeCycle_terms]
  simp [termValue,factorValue,threeCyclePolynomial]
  ring

set_option maxHeartbeats 2400000 in
theorem fourCycle_terms :
    collectMasks (cycleRep 4) (repMatching 4) =
      [(.unit,6), (.square,4), (.one,2), (.one,0)] := by
  decide +kernel

theorem fourCycle_row [Fintype K] :
    invariantPolynomial K (cycleRep 4) = fourCyclePolynomial (Fintype.card K-1) := by
  rw [collected_polynomial (rep_realizes 4),fourCycle_terms]
  simp [termValue,factorValue,fourCyclePolynomial]
  ring

theorem representative_row [Fintype K] (n : Fin 5) :
    invariantPolynomial K (cycleRep n) = polynomialRow (Fintype.card K-1) n := by
  fin_cases n
  · exact identity_polynomial
  · exact transposition_row
  · exact doubleSwap_row
  · exact threeCycle_row
  · exact fourCycle_row

#print axioms rep_realizes
#print axioms transposition_terms
#print axioms transposition_row
#print axioms doubleSwap_terms
#print axioms doubleSwap_row
#print axioms threeCycle_terms
#print axioms threeCycle_row
#print axioms fourCycle_terms
#print axioms fourCycle_row
#print axioms representative_row

end ChebyshevLocal
