import FanoLines

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}
variable {A B L M : Subgroup (Effective H K)}

def lineFrom (hc : ringChar K ≠ 2) (ha : A ∈ sixLayer u S)
    (B : ↥(sixLayer u S \ {A})) : ↥(linesThrough u S A) :=
  ⟨A ⊔ B.val,point_join_line hc ha B.property.1 (fun e => B.property.2 e.symm),le_sup_left⟩

theorem line_from_eq (hc : ringChar K ≠ 2) (ha : A ∈ sixLayer u S)
    (B : ↥(sixLayer u S \ {A})) (L : ↥(linesThrough u S A)) :
    lineFrom hc ha B = L ↔ B.val ≤ L.val := by
  constructor
  · intro he
    rw [← he]
    exact le_sup_right
  · intro hb
    exact Subtype.ext (line_eq_of_le hc (lineFrom hc ha B).property.1 L.property.1
      (sup_le L.property.2 hb))

theorem line_from_count (hc : ringChar K ≠ 2) (ha : A ∈ sixLayer u S)
    (L : ↥(linesThrough u S A)) :
    Nat.card {B // lineFrom hc ha B = L} = 2 := by
  have ht : (pointsOn u S L.val \ {A}).ncard = 2 := by
    have hm : A ∈ pointsOn u S L.val := ⟨ha,L.property.2⟩
    rw [Set.ncard_sdiff_singleton_of_mem hm,line_degree hc L.property.1]
  rw [← ht,← Nat.card_coe_set_eq]
  apply Nat.card_congr
  exact {
    toFun := fun b => ⟨b.val.val,⟨b.val.property.1,(line_from_eq hc ha b.val L).mp b.property⟩,
      b.val.property.2⟩
    invFun := fun b => ⟨⟨b.val,b.property.1.1,b.property.2⟩,
      (line_from_eq hc ha _ L).mpr b.property.1.2⟩
    left_inv := fun _ => rfl
    right_inv := fun _ => rfl }

theorem point_degree (hc : ringChar K ≠ 2) (ha : A ∈ sixLayer u S) :
    (linesThrough u S A).ncard = 3 := by
  have hx : (sixLayer u S \ {A}).ncard = 6 := by
    rw [Set.ncard_sdiff_singleton_of_mem ha,six_layer_count u S hc]
  have hf := Set.finite_of_ncard_ne_zero (show (sixLayer u S \ {A}).ncard ≠ 0 by omega)
  have hl := Set.finite_of_ncard_ne_zero (show (twelveLayer u S).ncard ≠ 0 by
    rw [twelve_layer_count u S hc]; decide)
  have ht : (linesThrough u S A).Finite := hl.subset (fun _ hm => hm.1)
  let _ := hf.fintype
  let _ := ht.fintype
  have he := card_fibers (lineFrom hc ha) 2 (line_from_count hc ha)
  rw [Nat.card_coe_set_eq,Nat.card_coe_set_eq] at he
  omega

#print axioms lineFrom

#print axioms line_from_eq
#print axioms line_from_count
#print axioms point_degree

end Effective
end ChebyshevLocal
