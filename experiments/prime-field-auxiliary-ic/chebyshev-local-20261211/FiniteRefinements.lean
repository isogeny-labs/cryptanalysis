import LatticeSizes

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

def commonRefinement (F : ι → OrientedLift K h → OrientedLift K h → Prop)
    (s : Finset ι) (a b : OrientedLift K h) := ∀ i ∈ s, F i a b

def inAllClasses (F : ι → OrientedLift K h → OrientedLift K h → Prop)
    (x : ι → OrientedLift K h) (s : Finset ι) (a : OrientedLift K h) :=
  ∀ i ∈ s, F i (x i) a

def classesCompatible (F : ι → OrientedLift K h → OrientedLift K h → Prop)
    (x : ι → OrientedLift K h) (s : Finset ι) :=
  ∀ i ∈ s, ∀ j ∈ s, partitionComp (F i) (F j) (x i) (x j)

theorem common_invariant (hf : ∀ i ∈ s, InvariantRelation (F i)) :
    InvariantRelation (commonRefinement F s) := by
  refine ⟨⟨?_,?_,?_⟩,?_⟩
  · exact fun a i hi => (hf i hi).1.refl a
  · exact fun h i hi => (hf i hi).1.symm (h i hi)
  · exact fun u v i hi => (hf i hi).1.trans (u i hi) (v i hi)
  · exact fun e a b u i hi => (hf i hi).2 e a b (u i hi)

theorem common_greatest :
    RefinesJoin R (commonRefinement F s) ↔ ∀ i ∈ s, RefinesJoin R (F i) :=
  ⟨fun hr i hi a b h => hr a b h i hi,fun hr a b h i hi => hr i hi a b h⟩

theorem common_insert [DecidableEq ι] (i : ι) :
    commonRefinement F (insert i s) = partitionMeet (F i) (commonRefinement F s) := by
  funext a b
  simp only [commonRefinement,partitionMeet,Finset.forall_mem_insert]

theorem common_singleton (i : ι) : commonRefinement F {i} = F i := by
  funext a b
  simp [commonRefinement]

theorem pair_test (hs : InvariantRelation S) :
    partitionComp R S a b ↔ ∃ z, R a z ∧ S b z := by
  constructor <;> rintro ⟨z,hr,hz⟩ <;> exact ⟨z,hr,hs.1.symm hz⟩

theorem pairwise_test (hf : ∀ i ∈ s, InvariantRelation (F i)) :
    classesCompatible F x s ↔ ∀ i ∈ s, ∀ j ∈ s, ∃ z, F i (x i) z ∧ F j (x j) z :=
  ⟨fun ht i hi j hj => (pair_test (hf j hj)).mp (ht i hi j hj),
   fun ht i hi j hj => (pair_test (hf j hj)).mpr (ht i hi j hj)⟩

variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

include hc hq in
theorem comp_common (hr : InvariantRelation R) (hf : ∀ i ∈ s, InvariantRelation (F i)) :
    partitionComp R (commonRefinement F s) a b ↔ ∀ i ∈ s, partitionComp R (F i) a b := by
  induction s using Finset.induction_on with
  | empty =>
    exact ⟨fun _ i hi => (Finset.notMem_empty i hi).elim,
      fun _ => ⟨a,hr.1.refl a,fun i hi => (Finset.notMem_empty i hi).elim⟩⟩
  | @insert i t _ ih =>
    rw [Finset.forall_mem_insert] at hf
    obtain ⟨hi,ht⟩ := hf
    rw [common_insert,comp_distributes hc hq hr hi (common_invariant ht),
      partitionMeet,ih ht,Finset.forall_mem_insert]

#print axioms common_invariant
#print axioms common_greatest
#print axioms common_insert
#print axioms common_singleton
#print axioms pair_test
#print axioms pairwise_test
#print axioms comp_common

end Effective
end ChebyshevLocal
