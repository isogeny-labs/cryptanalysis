import JoinComplements

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} [Fintype K]
variable (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

theorem shift_weights (t : ↥(productTriples K)) (x : OrientedLift K h) :
    vertexWeights ((joinShift hc hq t).val x) = t * vertexWeights x := by
  have ht := join_split_weights hc hq (SemidirectProduct.inl t) x
  rw [SemidirectProduct.left_inl,SemidirectProduct.right_inl,map_one] at ht
  exact ht

theorem shift_sharply_transitive (x y : OrientedLift K h) :
    ∃! s : ↥(joinShift hc hq).range, s.val.val x = y := by
  let t := vertexWeights y * (vertexWeights x)⁻¹
  have ht : (joinShift hc hq t).val x = y := by
    apply (vertex_weights_bijective K hc).1
    rw [shift_weights]
    exact inv_mul_cancel_right _ _
  refine ⟨(shiftRangeEquiv hc hq) t,ht,?_⟩
  intro s hs
  obtain ⟨u,rfl⟩ := (shiftRangeEquiv hc hq).surjective s
  change (joinShift hc hq u).val x = y at hs
  apply congrArg (shiftRangeEquiv hc hq)
  have hu := congrArg vertexWeights (hs.trans ht.symm)
  rw [shift_weights,shift_weights] at hu
  exact mul_right_cancel hu

def joinOrigin (K : Type*) [Field K] : OrientedLift K h :=
  (weightChart K hc).symm 1

omit [Fintype K] in
theorem origin_weights : vertexWeights (joinOrigin hc K) = 1 :=
  (weightChart K hc).apply_symm_apply 1

theorem origin_image (z : JoinSplit K) :
    vertexWeights ((joinSplitEquiv hc hq z).val (joinOrigin hc K)) = z.left := by
  rw [join_split_weights,origin_weights,map_one,mul_one]

theorem join_fix_iff (d : ↥(joinAutomorphisms K h)) :
    d ∈ (joinFix hc hq).range ↔ d.val (joinOrigin hc K) = joinOrigin hc K := by
  constructor
  · rintro ⟨g,rfl⟩
    apply (vertex_weights_bijective K hc).1
    rw [origin_weights]
    exact origin_image hc hq (SemidirectProduct.inr g)
  · obtain ⟨z,rfl⟩ := (joinSplitEquiv hc hq).surjective d
    intro he
    have hz := origin_image hc hq z
    rw [he,origin_weights] at hz
    refine ⟨z.right,?_⟩
    exact congrArg (joinSplitEquiv hc hq)
      (show (SemidirectProduct.inr z.right : JoinSplit K) = z from
        SemidirectProduct.ext hz rfl)

#print axioms shift_weights
#print axioms shift_sharply_transitive
#print axioms origin_weights
#print axioms origin_image
#print axioms join_fix_iff

end Effective
end ChebyshevLocal
