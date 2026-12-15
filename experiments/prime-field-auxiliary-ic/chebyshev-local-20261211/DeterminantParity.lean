import QuotientCharpoly

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {D S : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable (hc : IsConj h.val h.val⁻¹) {g : ℕ} [Fintype K]

open WalkMode

variable (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2)
variable {i j : WalkMode}

variable (hq : 5 ≤ Fintype.card K)


open Polynomial

theorem minus_multiplicity_even (q : ℕ) (hg : Odd g) :
    Even (g * q ^ 2 - 1 - 3 * (q - 1)) := by
  obtain ⟨a,ha⟩ := hg
  have hp : g * q ^ 2 % 2 = q % 2 := by
    rw [Nat.mul_mod,show g % 2 = 1 by omega,one_mul,Nat.mod_mod,pow_two,Nat.mul_mod]
    rcases Nat.mod_two_eq_zero_or_one q with h | h <;> rw [h]
  rw [Nat.even_iff]
  by_cases hz : q = 0
  · simp [hz]
  omega

include hc hr hu in
theorem determinant_unsigned (hg : Odd g) :
    let q := D.index / g
    let r := 3 * (q - 1)
    LinearMap.det (quotientOp h U) =
      (joinValency K : ℚ) * ((unitNumber K : ℚ) - 3) ^ r *
        3 ^ (g * q ^ 2 - 1 - r) := by
  dsimp only
  rw [quotient_determinant hc hr hu,(minus_multiplicity_even _ hg).neg_pow]

include hc hr hu hq in
theorem quotient_det_positive (hg : Odd g) :
    0 < LinearMap.det (quotientOp h U) := by
  rw [determinant_unsigned hc hr hu hg]
  have hk : 0 < joinValency K := by unfold joinValency; omega
  have hn : (3 : ℚ) < unitNumber K := by
    exact_mod_cast (show 3 < unitNumber K by unfold unitNumber; omega)
  exact mul_pos (mul_pos (by exact_mod_cast hk) (pow_pos (sub_pos.mpr hn) _))
    (pow_pos (by norm_num) _)

#print axioms minus_multiplicity_even
#print axioms determinant_unsigned
#print axioms quotient_det_positive

end Effective
end ChebyshevLocal
