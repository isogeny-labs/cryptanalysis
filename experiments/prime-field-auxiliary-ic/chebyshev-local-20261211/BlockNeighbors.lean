import BlockSlices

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

def blockDegree (R : OrientedLift K h → OrientedLift K h → Prop)
    (x y : OrientedLift K h) :=
  Nat.card {z // R z y ∧ JoinEdge x z}

abbrev Matched (R : OrientedLift K h → OrientedLift K h → Prop)
    (x y : OrientedLift K h) (i : Fin 3) :=
  {z // R z y ∧ weightAt x i = weightAt z i}

def matchSlice (U : Subgroup ↥(productTriples K)) (x y : OrientedLift K h) (i : Fin 3) :
    Matched (blockRelation h U) x y i ≃ BlockSlice U i (weightAt x i / weightAt y i) where
  toFun z := ⟨vertexWeights z.val / vertexWeights y,z.property.1,
    congrArg (· / weightAt y i) z.property.2.symm⟩
  invFun a := by
    refine ⟨(weightChart K hc).symm (a.val * vertexWeights y),?_,?_⟩
    · rw [blockRelation,vertex_chart_symm,mul_div_cancel_right]
      exact a.property.1
    · change _ = (vertexWeights _).val i
      rw [vertex_chart_symm,Subgroup.coe_mul,Pi.mul_apply,a.property.2]
      exact (div_mul_cancel _ _).symm
  left_inv z := by
    apply Subtype.ext
    change (weightChart K hc).symm (vertexWeights z.val / vertexWeights y * vertexWeights y) = _
    rw [div_mul_cancel]
    exact (weightChart K hc).symm_apply_apply _
  right_inv a := by
    apply Subtype.ext
    change vertexWeights ((weightChart K hc).symm (a.val * vertexWeights y)) / vertexWeights y = _
    rw [vertex_chart_symm,mul_div_cancel_right]

def neighborAxis (R : OrientedLift K h → OrientedLift K h → Prop)
    (x y : OrientedLift K h) :
    (Σ i, {z : Matched R x y i // x ≠ z.val}) ≃ {z // R z y ∧ JoinEdge x z} := by
  refine Equiv.ofBijective (fun p => ⟨p.2.val.val,p.2.val.property.1,
    edge_match.mpr ⟨p.2.property,p.1,p.2.val.property.2⟩⟩) ⟨?_,?_⟩
  · rintro ⟨i,⟨⟨z,_,hi⟩,hn⟩⟩ ⟨j,⟨⟨w,_,hj⟩,_⟩⟩ he
    have he' : z = w := congrArg Subtype.val he
    subst w
    have := weight_unique hn hi hj
    subst j
    rfl
  · rintro ⟨z,hz,he⟩
    obtain ⟨hn,i,hi⟩ := edge_match.mp he
    exact ⟨⟨i,⟨⟨z,hz,hi⟩,hn⟩⟩,rfl⟩

theorem card_delete_match [Fintype K] (R : OrientedLift K h → OrientedLift K h → Prop)
    (x y : OrientedLift K h) (i : Fin 3) :
    Nat.card {z : Matched R x y i // x ≠ z.val} =
      Nat.card (Matched R x y i) - (if R x y then 1 else 0) := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  let _ := Fintype.ofFinite (OrientedLift K h)
  rw [Nat.card_eq_fintype_card,Nat.card_eq_fintype_card,
    Fintype.card_subtype_compl (fun z : Matched R x y i => x = z.val)]
  congr 1
  split
  · next hr =>
      apply Fintype.card_eq_one_iff.mpr
      exact ⟨⟨⟨x,hr,rfl⟩,rfl⟩,fun z => Subtype.ext (Subtype.ext z.property.symm)⟩
  · next hr =>
      apply Fintype.card_eq_zero_iff.mpr
      exact ⟨fun z => hr (z.property.symm ▸ z.val.property.1)⟩

theorem degree_by_axis [Fintype K] (R : OrientedLift K h → OrientedLift K h → Prop)
    (x y : OrientedLift K h) :
    blockDegree R x y = ∑ i, (Nat.card (Matched R x y i) - (if R x y then 1 else 0)) := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  rw [blockDegree,Nat.card_congr (neighborAxis R x y).symm,Nat.card_sigma]
  exact sum_congr rfl fun i _ => card_delete_match R x y i

#print axioms card_delete_match
#print axioms degree_by_axis

end Effective
end ChebyshevLocal
