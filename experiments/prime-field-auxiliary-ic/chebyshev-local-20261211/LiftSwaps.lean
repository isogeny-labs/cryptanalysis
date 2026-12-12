import LiftRatios

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

def swapAt : Fin 3 → FourPerm := ![Equiv.swap 2 3,Equiv.swap 1 3,Equiv.swap 1 2]

def movedReverse (w : VertexReversers h) : FourPerm :=
  MulAut.conj (cycleChange h) w.val.val

theorem reverse_swap (w : VertexReversers h) : ∃ i, swapAt i = movedReverse w := by
  have hc : MulAut.conj (cycleChange h) h.val.val = cycleRep 3 := cycle_change_eq h
  have he : movedReverse w * cycleRep 3 * (movedReverse w)⁻¹ = (cycleRep 3)⁻¹ := by
    have ht : w.val.val*h.val.val*w.val.val⁻¹ = h.val.val⁻¹ := congrArg Subtype.val w.property
    rw [← hc,movedReverse,← map_inv,← map_mul,← map_mul,ht,map_inv]
  have ht : ∀ s : FourPerm, s * cycleRep 3 * s⁻¹ = (cycleRep 3)⁻¹ → ∃ i, swapAt i = s := by
    intro s
    obtain ⟨j,rfl⟩ := vertex_bijective.2 s
    revert j
    simp only [Equiv.ext_iff]
    decide +kernel
  exact ht _ he

theorem reverse_swap_all (hc : IsConj h.val h.val⁻¹) (i : Fin 3) :
    ∃ w : VertexReversers h, movedReverse w = swapAt i := by
  let f := fun w : VertexReversers h => (reverse_swap w).choose
  have hf (w : VertexReversers h) : swapAt (f w) = movedReverse w := (reverse_swap w).choose_spec
  have hi : Function.Injective f := by
    intro w v he
    apply Subtype.ext
    apply Subtype.ext
    apply (MulAut.conj (cycleChange h)).injective
    change movedReverse w = movedReverse v
    rw [← hf,← hf,he]
  have hb : Function.Bijective f := (Nat.bijective_iff_injective_and_card _).mpr
    ⟨hi,by rw [vertex_reversers_card h hc,Nat.card_fin]⟩
  obtain ⟨w,rfl⟩ := hb.2 i
  exact ⟨w,(hf w).symm⟩

theorem ratio_move_iff (x y : OrientedLift K h) (w : VertexReversers h) :
    relabelDiag K w.val.val (diagonalPart y.val.val * (diagonalPart x.val.val)⁻¹) =
      (diagonalPart y.val.val * (diagonalPart x.val.val)⁻¹)⁻¹ ↔
    relabelDiag K (movedReverse w) (cycleTuple y.val * (cycleTuple x.val)⁻¹) =
      (cycleTuple y.val * (cycleTuple x.val)⁻¹)⁻¹ := by
  let p := cycleChange h
  let d := diagonalPart y.val.val * (diagonalPart x.val.val)⁻¹
  have hd : cycleTuple y.val * (cycleTuple x.val)⁻¹ = relabelDiag K p d := by
    rw [show d = diagonalPart y.val.val * (diagonalPart x.val.val)⁻¹ by rfl,map_mul,map_inv]
    rfl
  rw [hd]
  change relabelDiag K w.val.val d = d⁻¹ ↔
    relabelDiag K (p*w.val.val*p⁻¹) (relabelDiag K p d) = _
  rw [← relabel_mul,inv_mul_cancel_right,relabel_mul,← map_inv,
    (relabelDiag K p).injective.eq_iff]

theorem joint_swap_iff (x y : OrientedLift K h) :
    (jointInverters x.val y.val).Nonempty ↔
      ∃ i, relabelDiag K (swapAt i) (cycleTuple y.val * (cycleTuple x.val)⁻¹) =
        (cycleTuple y.val * (cycleTuple x.val)⁻¹)⁻¹ := by
  rw [joint_ratio_iff]
  constructor
  · rintro ⟨w,hw⟩
    obtain ⟨i,hi⟩ := reverse_swap w
    exact ⟨i,by rw [hi]; exact (ratio_move_iff x y w).mp hw⟩
  · rintro ⟨i,hi⟩
    obtain ⟨w,hw⟩ := reverse_swap_all ((six_exists x.val).mp x.property).1 i
    exact ⟨w,(ratio_move_iff x y w).mpr (by rw [hw]; exact hi)⟩

#print axioms reverse_swap
#print axioms reverse_swap_all
#print axioms ratio_move_iff
#print axioms joint_swap_iff

end Effective
end ChebyshevLocal
