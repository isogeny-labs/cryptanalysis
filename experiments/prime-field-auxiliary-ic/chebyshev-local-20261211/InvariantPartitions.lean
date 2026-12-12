import VertexBlocks

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {R : OrientedLift K h → OrientedLift K h → Prop}
variable {U V : Subgroup ↥(productTriples K)}

variable (hc : IsConj h.val h.val⁻¹) [Fintype K] (hq : 5 ≤ Fintype.card K)

def originBlock (hr : InvariantRelation R) : Subgroup ↥(productTriples K) where
  carrier := {a | chartRelation hc R a 1}
  one_mem' := hr.1.refl _
  mul_mem' := by
    intro a b ha hb
    have ht := chart_translate hc hq hr a b 1 hb
    rw [mul_one] at ht
    exact hr.1.trans ht ha
  inv_mem' := by
    intro a ha
    have ht := chart_translate hc hq hr a⁻¹ a 1 ha
    rw [mul_one,inv_mul_cancel] at ht
    exact hr.1.symm ht

theorem origin_stable (hr : InvariantRelation R) : StableBlock (originBlock hc hq hr) := by
  intro g a ha
  have ht := chart_invariant hc hq hr g 1 a 1 ha
  rw [map_one,one_mul,one_mul] at ht
  exact ht

theorem recover_relation (hr : InvariantRelation R) :
    R = blockRelation h (originBlock hc hq hr) := by
  funext x y
  apply propext
  let w := weightChart K hc
  have ht : chartRelation hc R (w x) (w y) ↔ R x y := by
    simp only [chartRelation,w,Equiv.symm_apply_apply]
  rw [← ht]
  change _ ↔ chartRelation hc R (w x / w y) 1
  constructor
  · intro hxy
    have hm := chart_translate hc hq hr (w y)⁻¹ _ _ hxy
    rwa [inv_mul_cancel,mul_comm,← div_eq_mul_inv] at hm
  · intro hxy
    have hm := chart_translate hc hq hr (w y) _ _ hxy
    rwa [mul_one,mul_comm,div_mul_cancel] at hm

include hc hq in
theorem invariant_iff :
    InvariantRelation R ↔ ∃ D : Subgroup Kˣ,
      R = blockRelation h (smallBlock D) ∨ R = blockRelation h (largeBlock D) := by
  constructor
  · intro hr
    refine ⟨blockUnits (originBlock hc hq hr),?_⟩
    rcases stable_classification (origin_stable hc hq hr) with he | he
    · exact Or.inl ((recover_relation hc hq hr).trans (congrArg (blockRelation h) he))
    · exact Or.inr ((recover_relation hc hq hr).trans (congrArg (blockRelation h) he))
  · rintro ⟨D,rfl|rfl⟩
    · exact stable_relation hc hq (small_stable D)
    · exact stable_relation hc hq (large_stable D)

omit [Fintype K] in
theorem recover_units {D : Subgroup Kˣ}
    (hr : R = blockRelation h (smallBlock D) ∨ R = blockRelation h (largeBlock D))
    (d : Kˣ) :
    R ((weightChart K hc).symm (elementaryTriple K d)) (joinOrigin hc K) ↔ d ∈ D := by
  rcases hr with rfl|rfl
  · rw [test_at_origin]
    change d ∈ blockUnits (smallBlock D) ↔ _
    rw [small_units]
  · rw [test_at_origin]
    change d ∈ blockUnits (largeBlock D) ↔ _
    rw [large_units]

include hc hq in
theorem unique_partition_units :
    InvariantRelation R ↔ ∃! D : Subgroup Kˣ,
      R = blockRelation h (smallBlock D) ∨ R = blockRelation h (largeBlock D) := by
  rw [invariant_iff hc hq]
  refine ⟨?_,ExistsUnique.exists⟩
  rintro ⟨D,hd⟩
  refine ⟨D,hd,fun E he => SetLike.ext fun d => ?_⟩
  exact (recover_units hc he d).symm.trans (recover_units hc hd d)

include hc in
theorem partitions_equal_iff (D : Subgroup Kˣ) :
    blockRelation h (smallBlock D) = blockRelation h (largeBlock D) ↔
      ∀ c : Kˣ ⧸ D, c ^ 3 = 1 → c = 1 := by
  rw [← blocks_equal_iff]
  exact ⟨relation_injective hc,congrArg (blockRelation h)⟩

#print axioms origin_stable
#print axioms recover_relation
#print axioms invariant_iff
#print axioms recover_units
#print axioms unique_partition_units
#print axioms partitions_equal_iff

end Effective
end ChebyshevLocal
