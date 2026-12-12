import HistogramCollisions

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev CubeSign (K : Type*) [Field K] := {r : Kˣ // r^3 = 1}

def cubeTest (s : FourPerm) (d : DiagCoords K) :=
  s^3 = 1 ∧ d * relabelDiag K s d * relabelDiag K (s*s) d = 1

theorem cube_iff (x : Effective H K) :
    x^3 = 1 ↔ cubeTest (projection H K x).val (diagonalPart x) := by
  rw [pow_succ,pow_two,← (splitCoords H K).injective.eq_iff]
  change (diagonalPart (x*x*x),projection H K (x*x*x)) = (1,1) ↔ _
  rw [Prod.mk.injEq,(product_coords _ _).1,(product_coords x x).1,
    map_mul,map_mul,Subtype.ext_iff,and_comm,cubeTest,pow_succ,pow_two]
  rfl

theorem three_row (s : FourPerm) :
    s^3 = 1 ∧ s ≠ 1 ↔ vertexRow s = 3 := by
  obtain ⟨i,rfl⟩ := vertex_bijective.2 s
  revert i
  simp only [ne_eq,Equiv.ext_iff]
  decide +kernel

theorem three_fixes_zero (s : FourPerm) (hr : vertexRow s = 3) (hz : s 0 = 0) :
    s = cycleRep 3 ∨ s = (cycleRep 3)⁻¹ := by
  obtain ⟨i,rfl⟩ := vertex_bijective.2 s
  revert hr hz
  revert i
  simp only [Equiv.ext_iff]
  decide +kernel

theorem cycle_three_action (u a b c : Kˣ) :
    relabelDiag K (cycleRep 3) (u,a,b,c) = (u,c,a,b) ∧
    relabelDiag K (cycleRep 3)⁻¹ (u,a,b,c) = (u,b,c,a) := by
  change (u*1^2,c*(1:Kˣ)⁻¹,a*(1:Kˣ)⁻¹,b*(1:Kˣ)⁻¹) = _ ∧
    (u*1^2,b*(1:Kˣ)⁻¹,c*(1:Kˣ)⁻¹,a*(1:Kˣ)⁻¹) = _
  simp

theorem cube_test_at_zero (s : FourPerm) (hr : vertexRow s = 3) (hz : s 0 = 0)
    (u a b c : Kˣ) :
    cubeTest s (u,a,b,c) ↔ u^3 = 1 ∧ a*b*c = 1 := by
  have hs := ((three_row s).mpr hr).1
  have hi : s*s = s⁻¹ := mul_eq_one_iff_eq_inv.mp (by
    rw [pow_succ,pow_two] at hs
    exact hs)
  have ht : (u,a,b,c) * relabelDiag K s (u,a,b,c) * relabelDiag K s⁻¹ (u,a,b,c) =
      (u^3,a*b*c,a*b*c,a*b*c) := by
    rcases three_fixes_zero s hr hz with rfl|rfl <;>
      simp only [inv_inv,(cycle_three_action u a b c).1,(cycle_three_action u a b c).2,
        Prod.ext_iff,Prod.fst_mul,Prod.snd_mul,pow_succ,pow_zero,one_mul] <;>
      repeat' first | constructor | ac_rfl
  rw [cubeTest,hs,hi,ht]
  simp [Prod.ext_iff]

theorem cube_signs_card [Fintype K] :
    Nat.card (CubeSign K) = Nat.gcd 3 (Fintype.card K-1) := by
  have h := IsCyclic.card_powMonoidHom_ker (G := Kˣ) 3
  rw [Nat.card_eq_fintype_card (α := Kˣ),Fintype.card_units,Nat.gcd_comm] at h
  exact h

#print axioms cube_iff
#print axioms three_row
#print axioms three_fixes_zero
#print axioms cycle_three_action
#print axioms cube_test_at_zero
#print axioms cube_signs_card

end Effective
end ChebyshevLocal
