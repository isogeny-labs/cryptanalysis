import BlockResidue

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {R : OrientedLift K h → OrientedLift K h → Prop}
variable {U V : Subgroup ↥(productTriples K)}

def InvariantRelation (R : OrientedLift K h → OrientedLift K h → Prop) :=
  Equivalence R ∧ ∀ (e : ↥(joinAutomorphisms K h)) x y, R x y → R (e.val x) (e.val y)

def blockRelation (h : ThreeVertex H) (U : Subgroup ↥(productTriples K))
    (x y : OrientedLift K h) :=
  vertexWeights x / vertexWeights y ∈ U

theorem block_equivalence (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    Equivalence (blockRelation h U) := by
  constructor
  · intro x
    rw [blockRelation,div_eq_mul_inv,mul_inv_cancel]
    exact U.one_mem
  · intro x y hxy
    simpa only [blockRelation,inv_div] using U.inv_mem (show vertexWeights x / vertexWeights y ∈ U from hxy)
  · intro x y z hxy hyz
    have ht := U.mul_mem (show vertexWeights x / vertexWeights y ∈ U from hxy)
      (show vertexWeights y / vertexWeights z ∈ U from hyz)
    rw [div_mul_div_cancel] at ht
    exact ht

variable (hc : IsConj h.val h.val⁻¹)

theorem vertex_chart_symm (a : ↥(productTriples K)) :
    vertexWeights ((weightChart K hc).symm a) = a :=
  (weightChart K hc).apply_symm_apply _

theorem test_at_origin (a : ↥(productTriples K)) :
    blockRelation h U ((weightChart K hc).symm a) (joinOrigin hc K) ↔ a ∈ U := by
  rw [blockRelation,vertex_chart_symm,origin_weights,div_one]

include hc in
theorem relation_injective (he : blockRelation h U = blockRelation h V) : U = V := by
  apply SetLike.ext
  intro a
  rw [← test_at_origin hc,← test_at_origin hc (U := V),he]

variable [Fintype K] (hq : 5 ≤ Fintype.card K)

include hc hq in
theorem stable_relation (hu : StableBlock U) : InvariantRelation (blockRelation h U) := by
  refine ⟨block_equivalence _ _,?_⟩
  intro e x y hxy
  obtain ⟨z,rfl⟩ := (joinSplitEquiv hc hq).surjective e
  rw [blockRelation,join_split_weights,join_split_weights,mul_div_mul_left_eq_div,← map_div]
  exact hu _ _ hxy

def chartRelation (hc : IsConj h.val h.val⁻¹)
    (R : OrientedLift K h → OrientedLift K h → Prop) (a b : ↥(productTriples K)) :=
  R ((weightChart K hc).symm a) ((weightChart K hc).symm b)

include hq in
theorem chart_invariant (hr : InvariantRelation R) (g : JoinLinear K)
    (t a b : ↥(productTriples K)) (hab : chartRelation hc R a b) :
    chartRelation hc R (t * tripleAction K g a) (t * tripleAction K g b) := by
  let e := joinSplitEquiv hc hq ⟨t,g⟩
  have he (u : ↥(productTriples K)) :
      (weightChart K hc).symm (t * tripleAction K g u) = e.val ((weightChart K hc).symm u) := by
    apply (vertex_weights_bijective K hc).1
    unfold e
    rw [vertex_chart_symm,join_split_weights,vertex_chart_symm]
  rw [chartRelation,he,he]
  exact hr.2 e _ _ hab

include hq in
theorem chart_translate (hr : InvariantRelation R)
    (t a b : ↥(productTriples K)) (hab : chartRelation hc R a b) :
    chartRelation hc R (t * a) (t * b) := by
  simpa only [map_one,MulAut.one_apply] using chart_invariant hc hq hr 1 t a b hab

#print axioms block_equivalence
#print axioms vertex_chart_symm
#print axioms test_at_origin
#print axioms relation_injective
#print axioms stable_relation
#print axioms chart_invariant
#print axioms chart_translate

end Effective
end ChebyshevLocal
