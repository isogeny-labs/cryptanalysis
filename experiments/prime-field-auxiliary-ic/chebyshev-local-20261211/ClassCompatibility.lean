import FiniteRefinements

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {ι : Type*} {s : Finset ι}
variable {F : ι → OrientedLift K h → OrientedLift K h → Prop}
variable {x : ι → OrientedLift K h} {a b : OrientedLift K h}
variable {R S : OrientedLift K h → OrientedLift K h → Prop}

theorem common_implies_compatible (hf : ∀ i ∈ s, InvariantRelation (F i))
    (ha : inAllClasses F x s a) : classesCompatible F x s :=
  (pairwise_test hf).mpr fun i hi j hj => ⟨a,ha i hi,ha j hj⟩

theorem intersection_class (hf : ∀ i ∈ s, InvariantRelation (F i))
    (ha : inAllClasses F x s a) :
    inAllClasses F x s = fun b => commonRefinement F s b a := by
  funext b
  apply propext
  constructor
  · intro hb i hi
    exact (hf i hi).1.trans ((hf i hi).1.symm (hb i hi)) (ha i hi)
  · intro hb i hi
    exact (hf i hi).1.trans (ha i hi) ((hf i hi).1.symm (hb i hi))

theorem compatible_subset {t : Finset ι} (ht : t ⊆ s) (hp : classesCompatible F x s) :
    classesCompatible F x t :=
  fun i hi j hj => hp i (ht hi) j (ht hj)

variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

include hc hq in
theorem extend_classes (hf : ∀ i ∈ s, InvariantRelation (F i))
    (hr : InvariantRelation R) (hb : inAllClasses F x s b)
    (hp : ∀ i ∈ s, partitionComp R (F i) a (x i)) :
    ∃ z, R a z ∧ inAllClasses F x s z := by
  have ht : partitionComp R (commonRefinement F s) a b := by
    apply (comp_common hc hq hr hf).mpr
    intro i hi
    obtain ⟨z,hz,hi'⟩ := hp i hi
    exact ⟨z,hz,(hf i hi).1.trans hi' (hb i hi)⟩
  rw [intersection_class hf hb]
  exact ht

include hc hq in
theorem compatible_implies_common (hf : ∀ i ∈ s, InvariantRelation (F i))
    (hp : classesCompatible F x s) : ∃ z, inAllClasses F x s z := by
  induction s using Finset.induction_on with
  | empty => exact ⟨joinOrigin hc K,fun i hi => (Finset.notMem_empty i hi).elim⟩
  | @insert i t _ ih =>
    rw [Finset.forall_mem_insert] at hf
    obtain ⟨hi,ht⟩ := hf
    obtain ⟨b,hb⟩ := ih ht (compatible_subset (Finset.subset_insert i t) hp)
    have hpair (j : ι) (hj : j ∈ t) :=
      hp i (Finset.mem_insert_self i t) j (Finset.mem_insert_of_mem hj)
    obtain ⟨z,hz,hzt⟩ := extend_classes hc hq ht hi hb hpair
    refine ⟨z,?_⟩
    rw [inAllClasses,Finset.forall_mem_insert]
    exact ⟨hz,hzt⟩

include hc hq in
theorem common_iff_compatible (hf : ∀ i ∈ s, InvariantRelation (F i)) :
    (∃ z, inAllClasses F x s z) ↔ classesCompatible F x s :=
  ⟨fun ⟨_,ha⟩ => common_implies_compatible hf ha,compatible_implies_common hc hq hf⟩

include hc hq in
theorem common_iff_pairwise (hf : ∀ i ∈ s, InvariantRelation (F i)) :
    (∃ z, inAllClasses F x s z) ↔ ∀ i ∈ s, ∀ j ∈ s, ∃ z, F i (x i) z ∧ F j (x j) z :=
  (common_iff_compatible hc hq hf).trans (pairwise_test hf)

#print axioms common_implies_compatible
#print axioms intersection_class
#print axioms compatible_subset
#print axioms extend_classes
#print axioms compatible_implies_common
#print axioms common_iff_compatible
#print axioms common_iff_pairwise

end Effective
end ChebyshevLocal
