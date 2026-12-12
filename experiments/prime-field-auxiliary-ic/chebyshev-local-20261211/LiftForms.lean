import UnitSquareClasses

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def shifted (s : FourPerm) (e d : DiagCoords K) :=
  d * (e / relabelDiag K s e)

structure LiftForms (K : Type*) [Field K] (s : FourPerm) (L : Type*) where
  label : SquareParams K s → L
  rep : L → SquareParams K s
  realizes : ∀ l, label (rep l) = l
  invariant : ∀ (x y : SquareParams K s) (e : DiagCoords K),
    shifted s e x.val = y.val → label x = label y
  witness : ∀ (x y : SquareParams K s), label x = label y →
    {e : DiagCoords K // shifted s e x.val = y.val}

theorem forms_iff {s : FourPerm} {L : Type*} (F : LiftForms K s L)
    (x y : SquareParams K s) :
    F.label x = F.label y ↔ ∃ e, shifted s e x.val = y.val := by
  constructor
  · intro h
    exact ⟨(F.witness x y h).val,(F.witness x y h).property⟩
  · rintro ⟨e,he⟩
    exact F.invariant x y e he

abbrev IdentitySigns (K : Type*) [Field K] := Signs K × Signs K × Signs K × Signs K

def identityForms (K : Type*) [Field K] :
    LiftForms K (cycleRep 0) (IdentitySigns K) where
  label := (identityLifts K).symm
  rep := identityLifts K
  realizes := (identityLifts K).left_inv
  invariant x y e h := by
    change shifted 1 e x.val = y.val at h
    rw [shifted,relabel_one,div_eq_mul_inv,mul_inv_cancel,mul_one] at h
    exact congrArg _ (Subtype.ext h)
  witness x y h := ⟨1,by
    have he := (identityLifts K).symm.injective h
    subst y
    simp [shifted]⟩

def singleLabel (x : SquareParams K (cycleRep 1)) : Signs K × Signs K :=
  ((singleLifts K).symm x).2

theorem single_shift (u a b c r A B C : Kˣ) :
    shifted (cycleRep 1) (r,A,B,C) (u,a,b,c) = (u,a*(A/B),b*(B/A),c) := by
  change (u*(r/(r*1^2)),a*(A/(B*(1:Kˣ)⁻¹)),b*(B/(A*(1:Kˣ)⁻¹)),
    c*(C/(C*(1:Kˣ)⁻¹))) = _
  simp

def singleForms (K : Type*) [Field K] :
    LiftForms K (cycleRep 1) (Signs K × Signs K) where
  label := singleLabel
  rep l := singleLifts K (1,l)
  realizes _ := rfl
  invariant x y e h := by
    obtain ⟨⟨u,a,b,c⟩,hx⟩ := x
    obtain ⟨⟨v,p,q,d⟩,hy⟩ := y
    obtain ⟨r,A,B,C⟩ := e
    dsimp only at h
    rw [single_shift,Prod.mk.injEq,Prod.mk.injEq,Prod.mk.injEq] at h
    exact Prod.ext (Subtype.ext h.1) (Subtype.ext h.2.2.2)
  witness x y h := by
    obtain ⟨⟨u,a,b,c⟩,hx⟩ := x
    obtain ⟨⟨v,p,q,d⟩,hy⟩ := y
    have hu : u = v := congrArg (fun l => l.1.val) h
    have hc : c = d := congrArg (fun l => l.2.val) h
    obtain ⟨_,rfl,_⟩ := (square_single _ _ _ _).mp hx
    obtain ⟨_,rfl,_⟩ := (square_single _ _ _ _).mp hy
    refine ⟨(1,p,a,1),?_⟩
    dsimp only
    rw [single_shift,hu,hc,div_eq_mul_inv,div_eq_mul_inv,
      mul_comm p a⁻¹,← mul_assoc,mul_inv_cancel,one_mul,← mul_assoc,inv_mul_cancel,one_mul]

#print axioms identityForms
#print axioms singleForms
#print axioms forms_iff
#print axioms single_shift

end Effective
end ChebyshevLocal
