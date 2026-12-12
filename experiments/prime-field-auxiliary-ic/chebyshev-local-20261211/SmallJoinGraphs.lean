import NeighborCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

variable {x y z : OrientedLift K h}

variable [Fintype K]

theorem singleton_lifts (hc : IsConj h.val h.val⁻¹) (hq : Fintype.card K = 2) :
    Subsingleton (OrientedLift K h) ∧ Nonempty (OrientedLift K h) := by
  rw [← Nat.card_eq_one_iff_unique,lift_count K hc,hq]
  rfl

theorem complete_at_iff (x : OrientedLift K h) :
    (∀ y : OrientedLift K h, y ≠ x → (jointInverters x.val y.val).Nonempty) ↔
      Fintype.card K ≤ 3 := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  constructor
  · intro ha
    by_contra hn
    have hp : 0 < Nat.card (LiftNonneighbors x) := by
      rw [lift_nonneighbors]
      exact Nat.mul_pos (by omega) (by omega)
    obtain ⟨⟨y,hy,he⟩⟩ := (Nat.card_pos_iff.mp hp).1
    exact he (ha y hy)
  · intro hq y hy
    by_contra hn
    have hp : 0 < Nat.card (LiftNonneighbors x) :=
      Nat.card_pos_iff.mpr ⟨⟨⟨y,hy,hn⟩⟩,inferInstance⟩
    rw [lift_nonneighbors,show Fintype.card K - 1 - 2 = 0 by omega,mul_zero] at hp
    exact (lt_irrefl 0) hp

theorem four_lifts (hc : IsConj h.val h.val⁻¹) (hq : Fintype.card K = 3) :
    Nat.card (OrientedLift K h) = 4 ∧
      ∀ x y : OrientedLift K h, x ≠ y →
        (jointInverters x.val y.val).Nonempty ∧ Nat.card (CommonNeighbors x y) = 2 ∧
        IsEmpty (WithInverter x y) ∧ Nat.card (WithoutInverter x y) = 2 := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  refine ⟨by rw [lift_count K hc,hq]; rfl,?_⟩
  intro x y hne
  have ha := (complete_at_iff x).mpr hq.le y hne.symm
  obtain ⟨ht,hl,hc'⟩ := adjacent_neighbors hne ha
  rw [hq] at ht hl
  refine ⟨ha,ht,⟨fun u => ?_⟩,hc'⟩
  have hp : 0 < Nat.card (WithInverter x y) := Nat.card_pos_iff.mpr ⟨⟨u⟩,inferInstance⟩
  omega

#print axioms singleton_lifts
#print axioms complete_at_iff
#print axioms four_lifts

end Effective
end ChebyshevLocal
