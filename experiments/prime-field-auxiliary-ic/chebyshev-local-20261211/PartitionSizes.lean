import BlockDivisibility

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {R : OrientedLift K h → OrientedLift K h → Prop}
variable {U V : Subgroup ↥(productTriples K)}

def classSize (R : OrientedLift K h → OrientedLift K h → Prop) (x : OrientedLift K h) :=
  Nat.card {y // R y x}

def RefinesJoin (R S : OrientedLift K h → OrientedLift K h → Prop) :=
  ∀ x y, R x y → S x y

variable (hc : IsConj h.val h.val⁻¹)

def classChart (U : Subgroup ↥(productTriples K)) (x : OrientedLift K h) :
    {y // blockRelation h U y x} ≃ U where
  toFun y := ⟨vertexWeights y.val / vertexWeights x,y.property⟩
  invFun a := by
    refine ⟨(weightChart K hc).symm (a.val * vertexWeights x),?_⟩
    rw [blockRelation,vertex_chart_symm,mul_div_cancel_right]
    exact a.property
  left_inv := by
    intro y
    apply Subtype.ext
    apply (vertex_weights_bijective K hc).1
    change vertexWeights ((weightChart K hc).symm
      (vertexWeights y.val / vertexWeights x * vertexWeights x)) = _
    rw [vertex_chart_symm,div_mul_cancel]
  right_inv := by
    intro a
    apply Subtype.ext
    change vertexWeights ((weightChart K hc).symm (a.val * vertexWeights x)) / vertexWeights x = _
    rw [vertex_chart_symm,mul_div_cancel_right]

include hc in
theorem class_size_block (U : Subgroup ↥(productTriples K)) (x : OrientedLift K h) :
    classSize (blockRelation h U) x = Nat.card U := Nat.card_congr (classChart hc U x)

include hc in
theorem refines_block_iff :
    RefinesJoin (blockRelation h U) (blockRelation h V) ↔ U ≤ V := by
  refine ⟨?_,fun hle _ _ hr => hle hr⟩
  intro hr a ha
  exact (test_at_origin hc a).mp (hr _ _ ((test_at_origin hc a).mpr ha))

variable [Fintype K] (hq : 5 ≤ Fintype.card K)
variable {S : OrientedLift K h → OrientedLift K h → Prop}

include hc hq in
theorem uniform_size (hr : InvariantRelation R) (x y : OrientedLift K h) :
    classSize R x = classSize R y := by
  rw [recover_relation hc hq hr,class_size_block hc,class_size_block hc]

include hc hq in
theorem refines_iff_dvd (hr : InvariantRelation R) (hs : InvariantRelation S)
    (x : OrientedLift K h) :
    RefinesJoin R S ↔ classSize R x ∣ classSize S x := by
  rw [recover_relation hc hq hr,recover_relation hc hq hs,refines_block_iff hc,
    class_size_block hc,class_size_block hc]
  exact stable_le_iff_dvd (origin_stable hc hq hr) (origin_stable hc hq hs)

include hc hq in
theorem partition_unique (hr : InvariantRelation R) (hs : InvariantRelation S)
    (x : OrientedLift K h) (he : classSize R x = classSize S x) : R = S := by
  have hf := (refines_iff_dvd hc hq hr hs x).mpr (dvd_of_eq he)
  have hg := (refines_iff_dvd hc hq hs hr x).mpr (dvd_of_eq he.symm)
  exact funext fun a => funext fun b => propext ⟨hf a b,hg a b⟩

#print axioms class_size_block
#print axioms refines_block_iff
#print axioms uniform_size
#print axioms refines_iff_dvd
#print axioms partition_unique

end Effective
end ChebyshevLocal
