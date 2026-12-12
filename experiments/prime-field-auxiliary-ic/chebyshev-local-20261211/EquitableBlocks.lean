import ExternalCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {R : OrientedLift K h → OrientedLift K h → Prop}
variable {D S : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable {x x' y y' : OrientedLift K h} {i : Fin 3}
variable (hc : IsConj h.val h.val⁻¹)

def Equitable (R : OrientedLift K h → OrientedLift K h → Prop) :=
  ∀ ⦃x x' y y'⦄, R x x' → R y y' → blockDegree R x y = blockDegree R x' y'

theorem hit_invariant (hr : CoordinateRule U D S)
    (hx : blockRelation h U x x') (hy : blockRelation h U y y') :
    hitCount S (vertexWeights x / vertexWeights y) =
      hitCount S (vertexWeights x' / vertexWeights y') := by
  apply sum_congr rfl
  intro j _
  have ex : QuotientGroup.mk' S (weightAt x j) = QuotientGroup.mk' S (weightAt x' j) :=
    QuotientGroup.eq_iff_div_mem.mpr (rule_entry hr
      (show vertexWeights x / vertexWeights x' ∈ U from hx) j)
  have ey : QuotientGroup.mk' S (weightAt y j) = QuotientGroup.mk' S (weightAt y' j) :=
    QuotientGroup.eq_iff_div_mem.mpr (rule_entry hr
      (show vertexWeights y / vertexWeights y' ∈ U from hy) j)
  have hm : weightAt x j / weightAt y j ∈ S ↔ weightAt x' j / weightAt y' j ∈ S := by
    rw [← QuotientGroup.eq_iff_div_mem,← QuotientGroup.eq_iff_div_mem]
    exact ⟨fun e => ex.symm.trans (e.trans ey),fun e => ex.trans (e.trans ey.symm)⟩
  exact if_congr hm rfl rfl

variable [Fintype K]

include hc in
theorem equitable_rule (hr : CoordinateRule U D S) : Equitable (blockRelation h U) := by
  intro x x' y y' hx hy
  have e := block_equivalence h U
  have ht : blockRelation h U x y ↔ blockRelation h U x' y' :=
    ⟨fun p => e.trans (e.symm hx) (e.trans p hy),
     fun p => e.trans hx (e.trans p (e.symm hy))⟩
  by_cases he : blockRelation h U x y
  · rw [internal_degree hc hr he,internal_degree hc hr (ht.mp he)]
  · rw [external_degree hc hr he,external_degree hc hr (mt ht.mpr he),hit_invariant hr hx hy]

variable (hq : 5 ≤ Fintype.card K)

include hc hq in
theorem invariant_equitable (hr : InvariantRelation R) : Equitable R := by
  obtain ⟨D,rfl|rfl⟩ := (invariant_iff hc hq).mp hr
  · exact equitable_rule hc (small_rule D)
  · exact equitable_rule hc (large_rule D)

include hc hq in
theorem invariant_internal (hr : InvariantRelation R) :
    ∃ D : Subgroup Kˣ, (R = blockRelation h (smallBlock D) ∨ R = blockRelation h (largeBlock D)) ∧
      ∀ ⦃x y⦄, R x y → blockDegree R x y = 3 * (Nat.card D - 1) := by
  obtain ⟨D,hD⟩ := (invariant_iff hc hq).mp hr
  refine ⟨D,hD,?_⟩
  rcases hD with rfl|rfl
  · exact fun _ _ he => internal_degree hc (small_rule D) he
  · exact fun _ _ he => internal_degree hc (large_rule D) he

#print axioms hit_invariant
#print axioms equitable_rule
#print axioms invariant_equitable
#print axioms invariant_internal

end Effective
end ChebyshevLocal
