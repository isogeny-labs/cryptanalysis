import EdgeEnumerator

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

variable [Fintype K]

def tupleNumber (K : Type*) [Fintype K] := 24 * (Fintype.card K-1)^5

theorem count_tuples : Nat.card (Transforms K) = tupleNumber K := by
  rw [Nat.card_eq_fintype_card]
  simp [Transforms,FourPerm,Scales,Four,Idx,Fintype.card_perm,Fintype.card_units,tupleNumber]
  norm_num [Nat.factorial]
  ring

omit [Fintype K] in
theorem joint_fiber (q : Six K) :
    Nat.card {r : Six K // jointClass r = jointClass q} = jointSize q := by
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro r
  rw [eq_comm,joint_eq]

theorem same_fixing {q r : Six K} (h : jointClass q = jointClass r) :
    fixingTuples q = fixingTuples r := by
  rw [fixing_count,fixing_count,joint_size_congr h]

variable {M : Type*} [AddCommMonoid M]

theorem incidence_swap (f : JointClasses K → M) :
    ∑ p : Transforms K, ∑ v : TupleFixed p, f (jointClass v.val) =
      ∑ q : Six K, fixingTuples q • f (jointClass q) := by
  have h (p : Transforms K) :
      ∑ v : TupleFixed p, f (jointClass v.val) =
      ∑ q : Six K, if applyTuple p q = q then f (jointClass q) else 0 := by
    rw [← sum_filter]
    exact (sum_subtype _ (by simp) (fun q => f (jointClass q))).symm
  simp_rw [h]
  rw [sum_comm]
  apply sum_congr rfl
  intro q _
  rw [← sum_filter,sum_const,fixingTuples,Nat.card_eq_fintype_card,Fintype.card_subtype]

theorem one_orbit_sum (f : JointClasses K → M) (z : JointClasses K) :
    ∑ q : {q : Six K // jointClass q = z}, fixingTuples q.val • f (jointClass q.val) =
      tupleNumber K • f z := by
  induction z using Quotient.inductionOn with
  | _ q =>
    change ∑ r : {r : Six K // jointClass r = jointClass q},
      fixingTuples r.val • f (jointClass r.val) = tupleNumber K • f (jointClass q)
    have h (r : {r : Six K // jointClass r = jointClass q}) :
        fixingTuples r.val • f (jointClass r.val) = fixingTuples q • f (jointClass q) := by
      rw [same_fixing r.property,r.property]
    simp only [h,sum_const,card_univ,← Nat.card_eq_fintype_card,joint_fiber,
      smul_smul,joint_stabilizer,tupleNumber]

theorem weighted_burnside (f : JointClasses K → M) :
    ∑ p : Transforms K, ∑ q : TupleFixed p, f (jointClass q.val) =
      tupleNumber K • ∑ z : JointClasses K, f z := by
  rw [incidence_swap,← Fintype.sum_fiberwise (jointClass (K := K)),smul_sum]
  exact sum_congr rfl (fun z _ => one_orbit_sum f z)

theorem nat_burnside (f : JointClasses K → ℕ) :
    ∑ p : Transforms K, ∑ q : TupleFixed p, f (jointClass q.val) =
      24 * (Fintype.card K-1)^5 * ∑ z, f z := by
  rw [weighted_burnside,smul_eq_mul,tupleNumber]

#print axioms count_tuples
#print axioms joint_fiber
#print axioms same_fixing
#print axioms incidence_swap
#print axioms one_orbit_sum
#print axioms weighted_burnside
#print axioms nat_burnside

end ChebyshevLocal
