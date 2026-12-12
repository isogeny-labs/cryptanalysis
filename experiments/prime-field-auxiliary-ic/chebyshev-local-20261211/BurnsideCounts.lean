import WeightedBurnside

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

variable [Fintype K]

theorem filtered_burnside (P : JointClasses K → Prop) [DecidablePred P] :
    ∑ p : Transforms K, Nat.card {q : TupleFixed p // P (jointClass q.val)} =
      tupleNumber K * Nat.card {z : JointClasses K // P z} := by
  have h := nat_burnside (fun z : JointClasses K => if P z then 1 else 0)
  simp only [Nat.card_eq_fintype_card,Fintype.card_subtype,card_filter]
  exact h

theorem graph_burnside (n : Fin 11) :
    ∑ p : Transforms K, Nat.card {q : TupleFixed p // vectorShape q.val = n} =
      tupleNumber K * graphNumber (Fintype.card K-1) n := by
  rw [← graph_count (K := K)]
  exact filtered_burnside (fun z : JointClasses K => classShape z = n)

theorem weight_burnside (m : ℕ) :
    ∑ p : Transforms K, Nat.card {q : TupleFixed p // (positions q.val).card = m} =
      tupleNumber K * jointCount K m := by
  have h := filtered_burnside (fun z : JointClasses K => classWeight z = m)
  simp only [weight_mk] at h
  exact h

theorem total_burnside :
    let t := Fintype.card K-1
    ∑ p : Transforms K, Nat.card (TupleFixed p) =
      tupleNumber K * (8+t+Nat.gcd 2 t+fullNumber t) := by
  have h := nat_burnside (fun _ : JointClasses K => 1)
  simp only [sum_const,card_univ,smul_eq_mul,mul_one,← Nat.card_eq_fintype_card] at h
  rw [all_total,Nat.card_eq_fintype_card (α := K)] at h
  exact h

theorem zero_burnside :
    ∑ p : Transforms K, Nat.card {q : TupleFixed p // (positions q.val).card = 0} =
      tupleNumber K := by
  rw [weight_burnside,(all_histogram (K := K)).1,mul_one]

theorem full_weight_burnside :
    ∑ p : Transforms K, Nat.card {q : TupleFixed p // (positions q.val).card = 6} =
      tupleNumber K * fullNumber (Fintype.card K-1) := by
  rw [weight_burnside,(all_histogram (K := K)).2.2.2.2.2.2]
  rfl

omit [Fintype K] in
theorem six_iff_full (q : Six K) : (positions q).card = 6 ↔ ∀ i, q i ≠ 0 := by
  have h : (positions q).card = 6 ↔ positions q = univ := by
    constructor
    · intro he
      exact eq_of_subset_of_card_le (subset_univ _) (by simp [he])
    · intro he; simp [he]
  rw [h,eq_univ_iff_forall]
  simp [positions]

theorem full_burnside :
    ∑ p : Transforms K, Nat.card {q : AllEdges K // applyTuple p q.val = q.val} =
      tupleNumber K * fullNumber (Fintype.card K-1) := by
  rw [← full_weight_burnside]
  apply sum_congr rfl
  intro p _
  apply Nat.card_congr
  refine (Equiv.subtypeSubtypeEquivSubtypeInter
    (fun q : Six K => ∀ i, q i ≠ 0) (fun q => applyTuple p q = q)).trans ?_
  refine (Equiv.subtypeEquivRight ?_).trans
    (Equiv.subtypeSubtypeEquivSubtypeInter
      (fun q : Six K => applyTuple p q = q) (fun q => (positions q).card = 6)).symm
  intro q
  rw [six_iff_full,and_comm]

#print axioms filtered_burnside
#print axioms graph_burnside
#print axioms weight_burnside
#print axioms total_burnside
#print axioms zero_burnside
#print axioms full_weight_burnside
#print axioms six_iff_full
#print axioms full_burnside

end ChebyshevLocal
