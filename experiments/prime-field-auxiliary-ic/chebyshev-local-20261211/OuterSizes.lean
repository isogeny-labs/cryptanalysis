import LabelledSupports

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

variable [DecidableEq K] [Fintype K]

theorem small_joint_iff (q r : Six K) (hn : (vectorShape q).val < 8) :
    jointOrbit q r ↔ vectorShape q = vectorShape r := by
  refine ⟨fun h => class_shape_eq ((joint_eq _ _).mpr h),?_⟩
  intro he
  have hs := (Nat.card_eq_one_iff_unique.mp (small_count (K := K) _ hn)).1
  let x : GraphFiber K (vectorShape q) := ⟨jointClass q,rfl⟩
  let y : GraphFiber K (vectorShape q) := ⟨jointClass r,he.symm⟩
  exact (joint_eq _ _).mp (congrArg Subtype.val (hs.elim x y))

theorem small_joint_size (q : Six K) (hn : (vectorShape q).val < 8) :
    jointSize q = labellings (vectorShape q) * (Fintype.card K-1)^(positions q).card := by
  rw [split_support]
  congr 1
  let w := graphBits (vectorShape q)
  have hc : (bitSet w).card = (positions q).card := by
    rw [shape_weight,shape_graph,← weight_mk]
    rfl
  rw [← hc,← vectors_on (K := K)]
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro r
  change jointOrbit q r ∧ vectorBits r = w ↔ positions r = bitSet w
  rw [← bits_iff,small_joint_iff _ _ hn]
  refine ⟨And.right,fun h => ⟨?_,h⟩⟩
  exact (shape_of_bits h).symm

omit [DecidableEq K] in
theorem full_joint_size (q : AllEdges K) :
    jointSize q.val = width (Quotient.mk (combinedSetoid K) q) * (Fintype.card K-1)^4 := by
  rw [← combined_size]
  have he (r : Six K) (h : jointOrbit q.val r) : ∀ i, r i ≠ 0 := by
    obtain ⟨s,hr⟩ := h
    intro i hi
    exact q.property (edgeIndex s i) ((((orbit_iff _ _).mp hr).1 i).mp hi)
  apply Nat.card_congr
  refine (Equiv.subtypeEquivRight ?_).trans
    (Equiv.subtypeSubtypeEquivSubtypeInter (fun r : Six K => ∀ i, r i ≠ 0)
      (jointOrbit q.val)).symm
  intro r
  exact ⟨fun h => ⟨he r h,h⟩,And.right⟩

#print axioms small_joint_iff
#print axioms small_joint_size
#print axioms full_joint_size

end ChebyshevLocal
