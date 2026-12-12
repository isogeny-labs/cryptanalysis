import WeightedCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def edgePerm (s : FourPerm) : Equiv.Perm (Fin 6) where
  toFun := edgeIndex s
  invFun := edgeIndex s⁻¹
  left_inv i := by rw [← edgeIndex_mul,inv_mul_cancel]; fin_cases i <;> rfl
  right_inv i := by rw [← edgeIndex_mul,mul_inv_cancel]; fin_cases i <;> rfl

variable (p : Transforms K)

theorem tuple_fixed_iff (q : Six K) :
    applyTuple p q = q ↔ weightedFixed (edgePerm p.1) (edgeWeights p.2) q := by
  rw [eq_comm,funext_iff]
  rfl

theorem tuple_zero {q : Six K} (h : applyTuple p q = q) (i : Fin 6)
    (hi : cycleWeight (edgePerm p.1) (edgeWeights p.2) (cycleId (edgePerm p.1) i) ≠ 1) :
    q i = 0 :=
  bad_cycle_zero _ _ ((tuple_fixed_iff p q).mp h) i hi

variable [Fintype K]

theorem tuple_fixed_count :
    Nat.card {q : Six K // applyTuple p q = q} =
      (Fintype.card K)^goodCount (edgePerm p.1) (edgeWeights p.2) := by
  rw [Nat.card_congr (Equiv.subtypeEquivRight (tuple_fixed_iff p))]
  exact weighted_count _ _

theorem tuple_full_fixed_count :
    Nat.card {q : AllEdges K // applyTuple p q.val = q.val} =
      if allGood (edgePerm p.1) (edgeWeights p.2)
      then (Fintype.card K-1)^goodCount (edgePerm p.1) (edgeWeights p.2) else 0 := by
  rw [← weighted_full_count]
  apply Nat.card_congr
  refine (Equiv.subtypeSubtypeEquivSubtypeInter
    (fun q : Six K => ∀ i, q i ≠ 0) (fun q => applyTuple p q = q)).trans ?_
  apply Equiv.subtypeEquivRight
  intro q
  rw [tuple_fixed_iff,and_comm]

#print axioms tuple_fixed_iff
#print axioms tuple_zero
#print axioms tuple_fixed_count
#print axioms tuple_full_fixed_count

end ChebyshevLocal
