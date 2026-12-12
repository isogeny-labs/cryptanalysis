import FanoPairAction

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}

abbrev PlaneLines (u : CubeFiber K h) (S : ThroughSix u.val) := ↥(twelveLayer u S)

def fixedLine (u : CubeFiber K h) (S : ThroughSix u.val) : PlaneLines u S :=
  ⟨_,abelian_line_mem u S⟩

def movingLine (u : CubeFiber K h) (S : ThroughSix u.val) (P : FiberPair u.val) :
    PlaneLines u S := ⟨_,pair_line_mem u S P⟩

theorem line_cases (L : PlaneLines u S) :
    L = fixedLine u S ∨ ∃ P, L = movingLine u S P := by
  rcases L.property with he|⟨P,hp⟩
  · exact Or.inl (Subtype.ext he)
  · exact Or.inr ⟨P,Subtype.ext hp.symm⟩

def movingLineEquiv (u : CubeFiber K h) (S : ThroughSix u.val) :
    FiberPair u.val ≃ {L : PlaneLines u S // L ≠ fixedLine u S} := by
  let f : FiberPair u.val → {L : PlaneLines u S // L ≠ fixedLine u S} := fun P =>
    ⟨movingLine u S P,fun he => pair_ne_abelian u S P (congrArg Subtype.val he)⟩
  apply Equiv.ofBijective f
  constructor
  · intro P Q he
    exact pair_branch_injective u (congrArg (fun l => l.val.val) he)
  · rintro ⟨L,hl⟩
    obtain ⟨P,hp⟩ := (line_cases L).resolve_left hl
    exact ⟨P,Subtype.ext hp.symm⟩

def extendLines (u : CubeFiber K h) (S : ThroughSix u.val)
    (σ : Equiv.Perm (ThroughSix u.val)) : Equiv.Perm (PlaneLines u S) :=
  (pairPerm σ).extendDomain (movingLineEquiv u S)

theorem extend_fixed (u : CubeFiber K h) (S : ThroughSix u.val)
    (σ : Equiv.Perm (ThroughSix u.val)) : extendLines u S σ (fixedLine u S) = fixedLine u S :=
  (pairPerm σ).extendDomain_apply_not_subtype (movingLineEquiv u S) (not_not.mpr rfl)

theorem extend_moving (u : CubeFiber K h) (S : ThroughSix u.val)
    (σ : Equiv.Perm (ThroughSix u.val)) (P : FiberPair u.val) :
    extendLines u S σ (movingLine u S P) = movingLine u S (movePair σ P) :=
  (pairPerm σ).extendDomain_apply_image (movingLineEquiv u S) P

def pushDirection (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2)
    (σ : Equiv.Perm (ThroughSix u.val)) (a : CyclicPoints u S) : CyclicPoints u S :=
  pairDirection u S hc (movePair σ (Classical.choose (direction_onto u S hc a)))

theorem push_direction_apply (hc : ringChar K ≠ 2) (σ : Equiv.Perm (ThroughSix u.val))
    (P : FiberPair u.val) :
    pushDirection u S hc σ (pairDirection u S hc P) = pairDirection u S hc (movePair σ P) :=
  (direction_transport hc σ _ _).mpr (Classical.choose_spec (direction_onto u S hc _))

def extendDirections (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2)
    (σ : Equiv.Perm (ThroughSix u.val)) : Equiv.Perm (CyclicPoints u S) where
  toFun := pushDirection u S hc σ
  invFun := pushDirection u S hc σ⁻¹
  left_inv a := by
    obtain ⟨P,rfl⟩ := direction_onto u S hc a
    rw [push_direction_apply,push_direction_apply,← move_pair_mul,inv_mul_cancel,move_pair_one]
  right_inv a := by
    obtain ⟨P,rfl⟩ := direction_onto u S hc a
    rw [push_direction_apply,push_direction_apply,← move_pair_mul,mul_inv_cancel,move_pair_one]

#print axioms extendLines
#print axioms extendDirections

#print axioms line_cases
#print axioms extend_fixed
#print axioms extend_moving
#print axioms push_direction_apply

end Effective
end ChebyshevLocal
