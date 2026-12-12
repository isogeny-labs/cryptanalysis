import JoinMeetOrders

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

abbrev OrientedLift (K : Type*) [Field K] (h : ThreeVertex H) :=
  {x : CubeFiber K h // Nonempty (ThroughSix x.val)}

def liftPair (x : OrientedLift K h) : Kˣ × Kˣ :=
  ((cycleTuple x.val).2.1,(cycleTuple x.val).2.2.1)

def tripleDiag (p : Kˣ × Kˣ) : DiagCoords K := (1,p.1,p.2,(p.1*p.2)⁻¹)

theorem lift_tuple (x : OrientedLift K h) :
    cycleTuple x.val = tripleDiag (liftPair x) := by
  have he : (cycleTuple x.val).1 = 1 :=
    congrArg Subtype.val (((six_exists x.val).mp x.property).2)
  have ht := (cube_iff _).mp x.val.property.2
  rw [x.val.property.1] at ht
  have ha := cube_move _ (cycleChange h) _ ht
  rw [cycle_change_eq] at ha
  let p := cycleTuple x.val
  have hb := ((cube_test_at_zero (cycleRep 3) (by decide +kernel) (by decide +kernel)
    p.1 p.2.1 p.2.2.1 p.2.2.2).mp ha).2
  exact Prod.ext he (Prod.ext rfl (Prod.ext rfl
    (mul_eq_one_iff_eq_inv.mp ((mul_comm p.2.2.2 _).trans hb))))

theorem lift_pair_injective : Function.Injective (liftPair (K := K) (h := h)) := by
  intro x y he
  apply Subtype.ext
  apply Subtype.ext
  apply (splitCoords H K).injective
  refine Prod.ext ((relabelDiag K (cycleChange h)).injective ?_)
    (x.val.property.1.trans y.val.property.1.symm)
  change cycleTuple x.val = cycleTuple y.val
  rw [lift_tuple,he,lift_tuple]

theorem lift_pair_surjective (hc : IsConj h.val h.val⁻¹) :
    Function.Surjective (liftPair (K := K) (h := h)) := by
  intro p
  let w := cycleChange h
  let d := relabelDiag K w⁻¹ (tripleDiag p)
  let x := (splitCoords H K).symm (d,h.val)
  have he : splitCoords H K x = (d,h.val) := Equiv.apply_symm_apply _ _
  have hp : projection H K x = h.val := congrArg Prod.snd he
  have hd : diagonalPart x = d := congrArg Prod.fst he
  have ht : cubeTest (cycleRep 3) (tripleDiag p) :=
    (cube_test_at_zero _ (by decide +kernel) (by decide +kernel) 1 p.1 p.2 _).mpr
      ⟨one_pow _,mul_inv_cancel _⟩
  have hx : x^3 = 1 := by
    rw [cube_iff,hp,hd]
    have ha := cube_move _ w⁻¹ _ ht
    rw [← show w*h.val.val*w⁻¹ = cycleRep 3 from cycle_change_eq h,inv_inv,
      ← mul_assoc,inv_mul_cancel_left,inv_mul_cancel_right] at ha
    exact ha
  let u : CubeFiber K h := ⟨x,hp,hx⟩
  have hu : cycleTuple u = tripleDiag p := by
    change relabelDiag K w (diagonalPart x) = _
    rw [hd,show d = relabelDiag K w⁻¹ (tripleDiag p) by rfl,
      ← relabel_mul,mul_inv_cancel,relabel_one]
  have hl : cycleLabel u = unitColor K := Subtype.ext (congrArg Prod.fst hu)
  refine ⟨⟨u,(six_exists u).mpr ⟨hc,hl⟩⟩,?_⟩
  change ((cycleTuple u).2.1,(cycleTuple u).2.2.1) = p
  rw [hu]
  rfl

def liftChart (K : Type*) [Field K] (hc : IsConj h.val h.val⁻¹) :
    OrientedLift K h ≃ Kˣ × Kˣ :=
  Equiv.ofBijective liftPair ⟨lift_pair_injective,lift_pair_surjective hc⟩

#print axioms lift_tuple
#print axioms lift_pair_injective
#print axioms lift_pair_surjective

end Effective
end ChebyshevLocal
