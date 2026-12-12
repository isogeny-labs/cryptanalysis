import PrimitiveJoins

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {R S P : OrientedLift K h → OrientedLift K h → Prop}

def partitionMeet (R S : OrientedLift K h → OrientedLift K h → Prop)
    (x y : OrientedLift K h) := R x y ∧ S x y

def partitionComp (R S : OrientedLift K h → OrientedLift K h → Prop)
    (x y : OrientedLift K h) := ∃ z, R x z ∧ S z y

theorem meet_invariant (hr : InvariantRelation R) (hs : InvariantRelation S) :
    InvariantRelation (partitionMeet R S) := by
  refine ⟨⟨fun x => ⟨hr.1.refl x,hs.1.refl x⟩,?_,?_⟩,?_⟩
  · exact fun h => ⟨hr.1.symm h.1,hs.1.symm h.2⟩
  · exact fun a b => ⟨hr.1.trans a.1 b.1,hs.1.trans a.2 b.2⟩
  · exact fun e x y a => ⟨hr.2 e x y a.1,hs.2 e x y a.2⟩

theorem meet_greatest :
    RefinesJoin P (partitionMeet R S) ↔ RefinesJoin P R ∧ RefinesJoin P S :=
  ⟨fun h => ⟨fun x y a => (h x y a).1,fun x y a => (h x y a).2⟩,
    fun h x y a => ⟨h.1 x y a,h.2 x y a⟩⟩

theorem comp_least (hr : Equivalence R) (hs : Equivalence S) (hp : Equivalence P) :
    RefinesJoin (partitionComp R S) P ↔ RefinesJoin R P ∧ RefinesJoin S P := by
  refine ⟨fun h => ⟨fun x y a => h x y ⟨y,a,hs.refl y⟩,
    fun x y a => h x y ⟨x,hr.refl x,a⟩⟩,?_⟩
  rintro ⟨h1,h2⟩ x y ⟨z,hxz,hzy⟩
  exact hp.trans (h1 x z hxz) (h2 z y hzy)

theorem reverse_block_path (hc : IsConj h.val h.val⁻¹)
    (U V : Subgroup ↥(productTriples K)) :
    RefinesJoin (partitionComp (blockRelation h U) (blockRelation h V))
      (partitionComp (blockRelation h V) (blockRelation h U)) := by
  rintro x y ⟨z,hxz,hzy⟩
  let w := (weightChart K hc).symm (vertexWeights x / vertexWeights z * vertexWeights y)
  refine ⟨w,?_,?_⟩
  · have he : vertexWeights x / vertexWeights w = vertexWeights z / vertexWeights y := by
      rw [show vertexWeights w = _ from vertex_chart_symm hc _]
      simp only [div_eq_mul_inv,mul_inv_rev,inv_inv]
      calc
        _ = (vertexWeights x * (vertexWeights x)⁻¹) *
            (vertexWeights z * (vertexWeights y)⁻¹) := by ac_rfl
        _ = _ := by rw [mul_inv_cancel,one_mul]
    rw [blockRelation,he]
    exact hzy
  · rw [blockRelation,show vertexWeights w = _ from vertex_chart_symm hc _,mul_div_cancel_right]
    exact hxz

variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

include hc hq in
theorem comp_commutes (hr : InvariantRelation R) (hs : InvariantRelation S) :
    partitionComp R S = partitionComp S R := by
  rw [recover_relation hc hq hr,recover_relation hc hq hs]
  exact funext fun x => funext fun y =>
    propext ⟨reverse_block_path hc _ _ x y,reverse_block_path hc _ _ x y⟩

include hc hq in
theorem comp_invariant (hr : InvariantRelation R) (hs : InvariantRelation S) :
    InvariantRelation (partitionComp R S) := by
  refine ⟨⟨fun x => ⟨x,hr.1.refl x,hs.1.refl x⟩,?_,?_⟩,?_⟩
  · rintro x y ⟨z,hxz,hzy⟩
    rw [comp_commutes hc hq hr hs]
    exact ⟨z,hs.1.symm hzy,hr.1.symm hxz⟩
  · rintro x y z ⟨u,hxu,huy⟩ ⟨v,hyv,hvz⟩
    have ht : partitionComp S R u v := ⟨y,huy,hyv⟩
    rw [comp_commutes hc hq hs hr] at ht
    obtain ⟨w,huw,hwv⟩ := ht
    exact ⟨w,hr.1.trans hxu huw,hs.1.trans hwv hvz⟩
  · rintro e x y ⟨z,hxz,hzy⟩
    exact ⟨e.val z,hr.2 e _ _ hxz,hs.2 e _ _ hzy⟩

#print axioms meet_invariant
#print axioms meet_greatest
#print axioms comp_least
#print axioms reverse_block_path
#print axioms comp_commutes
#print axioms comp_invariant

end Effective
end ChebyshevLocal
