import FanoAutomorphisms

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}

theorem aut_on_pair (g : planeAut u S) (P : FiberPair u.val) :
    g.val.2.2 (movingLine u S P) = movingLine u S (movePair g.val.1 P) := by
  rcases line_cases (g.val.2.2 (movingLine u S P)) with he|⟨Q,he⟩
  · have ht := g.val.2.2.injective (he.trans g.property.1.symm)
    exact (pair_ne_abelian u S P (congrArg Subtype.val ht)).elim
  · rw [he]
    apply congrArg (movingLine u S)
    apply Subtype.ext
    ext U
    obtain ⟨V,rfl⟩ := g.val.1.surjective U
    have ht := g.property.2.1 V (movingLine u S P)
    rw [he] at ht
    rw [move_pair_mem,← pair_incidence,← pair_incidence]
    exact ht.symm

theorem aut_on_direction (hc : ringChar K ≠ 2) (g : planeAut u S) (P : FiberPair u.val) :
    g.val.2.1 (pairDirection u S hc P) = pairDirection u S hc (movePair g.val.1 P) := by
  have he := (g.property.2.2 (pairDirection u S hc P) (movingLine u S P)).mp inf_le_left
  rw [aut_on_pair] at he
  exact (direction_incidence hc _ _).mp he

theorem affine_bijective (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2) :
    Function.Bijective (affineRestriction u S) := by
  constructor
  · intro g f he
    change g.val.1 = f.val.1 at he
    apply Subtype.ext
    refine Prod.ext he (Prod.ext ?_ ?_)
    · apply Equiv.ext
      intro a
      obtain ⟨P,rfl⟩ := direction_onto u S hc a
      rw [aut_on_direction,aut_on_direction,he]
    · apply Equiv.ext
      intro L
      rcases line_cases L with rfl|⟨P,rfl⟩
      · exact g.property.1.trans f.property.1.symm
      · rw [aut_on_pair,aut_on_pair,he]
  · exact fun σ => ⟨extendAffine u S hc σ,rfl⟩

def affineIso (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2) :
    ↥(planeAut u S) ≃* Equiv.Perm (ThroughSix u.val) :=
  MulEquiv.ofBijective _ (affine_bijective u S hc)

theorem plane_aut_count (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2) :
    Nat.card ↥(planeAut u S) = 24 := by
  let _ := through_finite u S
  rw [Nat.card_congr (affineIso u S hc).toEquiv,Nat.card_perm,through_count_all u S,ite_eq_right hc]
  decide

theorem cyclic_perm_count (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2) :
    Nat.card (Equiv.Perm (CyclicPoints u S)) = 6 := by
  have ht : Nat.card (CyclicPoints u S) = 3 :=
    (Nat.card_coe_set_eq _).trans (line_degree hc (abelian_line_mem u S))
  let _ : Finite (CyclicPoints u S) := Nat.finite_of_card_ne_zero (by omega)
  rw [Nat.card_perm,ht]
  decide

#print axioms affineIso
#print axioms cyclicRestriction

#print axioms aut_on_pair
#print axioms aut_on_direction
#print axioms affine_bijective
#print axioms plane_aut_count
#print axioms cyclic_perm_count

end Effective
end ChebyshevLocal
