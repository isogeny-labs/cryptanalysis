import SixCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G]

def subConj (a : G) (S : Subgroup G) := S.map (MulAut.conj a).toMonoidHom

theorem sub_conj_mem (a y : G) (S : Subgroup G) :
    y ∈ subConj a S ↔ a⁻¹*y*a ∈ S := by
  rw [subConj,Subgroup.mem_map_equiv]
  rfl

theorem sub_conj_apply (a y : G) (S : Subgroup G) :
    a*y*a⁻¹ ∈ subConj a S ↔ y ∈ S := by
  rw [sub_conj_mem]
  simp [mul_assoc]

theorem sub_conj_one (S : Subgroup G) : subConj 1 S = S := by
  ext y
  simp [sub_conj_mem]

theorem sub_conj_mul (a b : G) (S : Subgroup G) :
    subConj (a*b) S = subConj a (subConj b S) := by
  ext y
  simp only [sub_conj_mem,mul_inv_rev,mul_assoc]

theorem sub_conj_cancel (a : G) (S : Subgroup G) : subConj a⁻¹ (subConj a S) = S := by
  rw [← sub_conj_mul,inv_mul_cancel,sub_conj_one]

theorem sub_class_move (a : G) (S : Subgroup G) :
    subgroupClass (subConj a S) = subgroupClass S := by
  ext T
  constructor
  · rintro ⟨b,rfl⟩
    exact ⟨b*a,sub_conj_mul b a S⟩
  · rintro ⟨b,rfl⟩
    exact ⟨b*a⁻¹,(sub_conj_mul b a⁻¹ _).trans (by rw [sub_conj_cancel]; rfl)⟩

theorem sub_class_eq (S T : Subgroup G) :
    subgroupClass S = subgroupClass T ↔ T ∈ subgroupClass S := by
  constructor
  · intro h
    rw [h]
    exact subgroup_mem_class _
  · rintro ⟨a,rfl⟩
    exact (sub_class_move a S).symm

theorem sub_normalizes (S : Subgroup G) (a : G) :
    a ∈ Subgroup.normalizer (S : Set G) ↔ subConj a S = S := by
  rw [Subgroup.mem_normalizer_iff'',SetLike.ext_iff]
  exact forall_congr' fun y => (iff_comm.trans (by rw [sub_conj_mem]))

def toSubConjugate (S : Subgroup G) (a : G) : ↥(subgroupClass S) :=
  ⟨subConj a S,a,rfl⟩

theorem sub_conjugator_count (S : Subgroup G) (T : ↥(subgroupClass S)) :
    Nat.card {a // toSubConjugate S a = T} = Nat.card (Subgroup.normalizer (S : Set G)) := by
  obtain ⟨_,b,rfl⟩ := T
  symm
  apply Nat.card_congr
  apply Equiv.subtypeEquiv (Equiv.mulLeft b)
  intro a
  rw [sub_normalizes,Subtype.ext_iff]
  change subConj a S = S ↔ subConj (b*a) S = subConj b S
  rw [sub_conj_mul]
  exact (Subgroup.map_injective (MulAut.conj b).injective).eq_iff.symm

theorem sub_class_product [Finite G] (S : Subgroup G) :
    Nat.card (subgroupClass S) * Nat.card (Subgroup.normalizer (S : Set G)) = Nat.card G :=
  (card_fibers (toSubConjugate S) _ (sub_conjugator_count S)).symm

#print axioms sub_conj_mem
#print axioms sub_conj_apply
#print axioms sub_conj_one
#print axioms sub_conj_mul
#print axioms sub_conj_cancel
#print axioms sub_class_move
#print axioms sub_class_eq
#print axioms sub_normalizes
#print axioms sub_conjugator_count
#print axioms sub_class_product

end Effective
end ChebyshevLocal
