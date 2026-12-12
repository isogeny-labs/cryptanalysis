import TransformFibers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def onlyIdentity (H : Subgroup FourPerm) (q : Six K) :=
  ∀ F : TransformMaps H K, F.val q = q → F.val = id

theorem only_identity_kernel (H : Subgroup FourPerm) (q : Six K) :
    onlyIdentity H q ↔
      ∀ p : GroupTuples H K, applyTuple (liftTuple p) q = q ↔ subgroupKernel p := by
  constructor
  · intro h p
    refine ⟨fun hp => ?_, fun hp => hp q⟩
    have he : tupleAction p = id := h ⟨tupleAction p,p,rfl⟩ hp
    exact fun r => congrFun he r
  · rintro h ⟨_,p,rfl⟩ hp
    exact funext ((h p).mp hp)

variable [Fintype K]

theorem effective_one (H : Subgroup FourPerm) (q : Six K) :
    effectiveFixers H q = 1 ↔ onlyIdentity H q := by
  have ht : 0 < Fintype.card K-1 := Nat.sub_pos_of_lt Fintype.one_lt_card
  rw [only_identity_kernel,← (subgroup_fixers_bound H q).2,effective_factor]
  exact ⟨fun h => by rw [h,one_mul],
    fun h => Nat.eq_of_mul_eq_mul_right ht (h.trans (one_mul _).symm)⟩

theorem effective_product (H : Subgroup FourPerm) (q : Six K) (n b : ℕ)
    (h : n * groupFixers H q = b * (Fintype.card K-1)^5) :
    n * effectiveFixers H q = b * (Fintype.card K-1)^4 := by
  have ht : 0 < Fintype.card K-1 := Nat.sub_pos_of_lt Fintype.one_lt_card
  apply Nat.eq_of_mul_eq_mul_right ht
  rw [mul_assoc,← effective_factor,h]
  ring

theorem klein_effective_product (q : Six K) :
    kleinSize q * effectiveFixers kleinSubgroup q = 4*(Fintype.card K-1)^4 :=
  effective_product _ q _ _ (klein_stabilizer q)

theorem matching_effective_product (q : Six K) :
    matchingSize q * effectiveFixers matchingSubgroup q = 8*(Fintype.card K-1)^4 :=
  effective_product _ q _ _ (matching_stabilizer q)

theorem klein_only_identity (q : Six K) :
    onlyIdentity kleinSubgroup q ↔ kleinPeak (Fintype.card K) (positions q) :=
  (only_identity_kernel _ q).trans ((klein_extreme_kernel q).symm.trans (klein_peak q))

theorem matching_only_identity (q : Six K) :
    onlyIdentity matchingSubgroup q ↔ matchingPeak (Fintype.card K) (positions q) :=
  (only_identity_kernel _ q).trans ((matching_extreme_kernel q).symm.trans (matching_peak q))

theorem klein_effective_count (q : Six K) :
    effectiveFixers kleinSubgroup q =
      4*(Fintype.card K-1)^4 / kleinSizeAt (Fintype.card K-1) (positions q) := by
  rw [← klein_size,← klein_effective_product q,Nat.mul_div_cancel_left _ (klein_size_pos q)]

theorem matching_effective_count [DecidableEq K] (q : Six K) :
    effectiveFixers matchingSubgroup q =
      8*(Fintype.card K-1)^4 /
        (kleinSizeAt (Fintype.card K-1) (positions q) * directMatching q) := by
  rw [← matching_size_direct,← matching_effective_product q,
    Nat.mul_div_cancel_left _ (matching_size_pos q)]

#print axioms only_identity_kernel
#print axioms effective_one
#print axioms effective_product
#print axioms klein_effective_product
#print axioms matching_effective_product
#print axioms klein_only_identity
#print axioms matching_only_identity
#print axioms klein_effective_count
#print axioms matching_effective_count

end ChebyshevLocal
