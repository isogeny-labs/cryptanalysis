import TripleAction

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} [Fintype K]
variable (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

def splitBijection : JoinSplit K ≃ ↥(joinAutomorphisms K h) :=
  (splitParameters K).trans (joinAutEquiv hc hq)

theorem split_weights (z : JoinSplit K) (x : OrientedLift K h) :
    vertexWeights ((splitBijection hc hq z).val x) =
      z.left * tripleAction K z.right (vertexWeights x) := by
  apply Subtype.ext
  funext j
  have ht := parameter_vertex_weight hc (splitParameters K z) x (z.right.1.symm j)
  change weightAt ((splitBijection hc hq z).val x) (z.right.1 (z.right.1.symm j)) =
    z.left.val (z.right.1 (z.right.1.symm j)) * z.right.2 (weightAt x (z.right.1.symm j)) at ht
  rw [Equiv.apply_symm_apply] at ht
  exact ht

theorem split_mul (z u : JoinSplit K) :
    splitBijection hc hq (z * u) = splitBijection hc hq z * splitBijection hc hq u := by
  apply Subtype.ext
  apply Equiv.ext
  intro x
  apply (vertex_weights_bijective K hc).1
  change vertexWeights ((splitBijection hc hq (z * u)).val x) =
    vertexWeights ((splitBijection hc hq z).val ((splitBijection hc hq u).val x))
  rw [split_weights,split_weights,split_weights,SemidirectProduct.mul_left,
    SemidirectProduct.mul_right,map_mul,map_mul,mul_assoc]
  rfl

def joinSplitEquiv : JoinSplit K ≃* ↥(joinAutomorphisms K h) :=
  { splitBijection hc hq with map_mul' := split_mul hc hq }

theorem join_split_weights (z : JoinSplit K) (x : OrientedLift K h) :
    vertexWeights ((joinSplitEquiv hc hq z).val x) =
      z.left * tripleAction K z.right (vertexWeights x) :=
  split_weights hc hq z x

def joinShift : ↥(productTriples K) →* ↥(joinAutomorphisms K h) :=
  (joinSplitEquiv hc hq).toMonoidHom.comp SemidirectProduct.inl

def joinFix : JoinLinear K →* ↥(joinAutomorphisms K h) :=
  (joinSplitEquiv hc hq).toMonoidHom.comp SemidirectProduct.inr

theorem join_shift_injective : Function.Injective (joinShift hc hq) :=
  (joinSplitEquiv hc hq).injective.comp SemidirectProduct.inl_injective

theorem join_fix_injective : Function.Injective (joinFix hc hq) :=
  (joinSplitEquiv hc hq).injective.comp SemidirectProduct.inr_injective

theorem join_shift_normal : (joinShift hc hq).range.Normal := by
  rw [joinShift,MonoidHom.range_comp,SemidirectProduct.range_inl_eq_ker_rightHom]
  exact Subgroup.Normal.map (by infer_instance) _ (joinSplitEquiv hc hq).surjective

theorem join_conjugation (g : JoinLinear K) (t : ↥(productTriples K)) :
    joinFix hc hq g * joinShift hc hq t * (joinFix hc hq g)⁻¹ =
      joinShift hc hq (tripleAction K g t) := by
  have ht := congrArg (joinSplitEquiv hc hq) (SemidirectProduct.inl_aut g t)
  rw [map_mul,map_mul,map_inv,map_inv] at ht
  exact ht.symm

#print axioms split_weights
#print axioms split_mul
#print axioms join_split_weights
#print axioms join_shift_injective
#print axioms join_fix_injective
#print axioms join_shift_normal
#print axioms join_conjugation

end Effective
end ChebyshevLocal
