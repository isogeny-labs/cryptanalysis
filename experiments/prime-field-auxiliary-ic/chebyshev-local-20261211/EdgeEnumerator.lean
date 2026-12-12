import CycleEnumerator

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Polynomial
variable (p : Transforms K)

abbrev TupleFixed := {q : Six K // applyTuple p q = q}

def tupleFixedEquiv : TupleFixed p ≃ FixedVectors (edgePerm p.1) (edgeWeights p.2) :=
  Equiv.subtypeEquivRight (tuple_fixed_iff p)

variable [Fintype K]

theorem tuple_exact_support (S : Finset (GoodCycle (edgePerm p.1) (edgeWeights p.2))) :
    Nat.card {q : TupleFixed p //
      positions q.val = occupied (edgePerm p.1) (edgeWeights p.2) S} =
    (Fintype.card K-1)^S.card := by
  rw [← exact_support_count (edgePerm p.1) (edgeWeights p.2) S]
  apply Nat.card_congr
  exact Equiv.subtypeEquiv (tupleFixedEquiv p) (fun _ => Iff.rfl)

theorem tuple_enumerator :
    ∑ q : TupleFixed p, (X : ℕ[X])^(positions q.val).card =
      ∏ c : GoodCycle (edgePerm p.1) (edgeWeights p.2),
        (1 + C (Fintype.card K-1) * X^cycleLength (edgePerm p.1) c.val) := by
  change _ = cyclePolynomial (edgePerm p.1) (edgeWeights p.2)
  rw [← fixed_enumerator_product,fixedEnumerator]
  convert Equiv.sum_comp (tupleFixedEquiv p) (fun v => (X : ℕ[X])^(nonzeroSet v.val).card) using 1
  · rfl
  · congr 2
    apply Subsingleton.elim

theorem tuple_coefficient (n : ℕ) :
    (cyclePolynomial (edgePerm p.1) (edgeWeights p.2)).coeff n =
      Nat.card {q : TupleFixed p // (positions q.val).card = n} := by
  rw [product_coeff]
  symm
  apply Nat.card_congr
  exact Equiv.subtypeEquiv (tupleFixedEquiv p) (fun _ => Iff.rfl)

#print axioms tuple_exact_support
#print axioms tuple_enumerator
#print axioms tuple_coefficient

end ChebyshevLocal
