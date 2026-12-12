import ActiveWalkModes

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

open Polynomial

include hc hr hu in
theorem quotient_minpoly :
    minpoly ℚ (quotientOp h U) = modeProduct K (activeModes (D.index / g) g) := by
  symm
  apply minpoly.unique ℚ _ (mode_product_monic _)
  · rw [active_annihilator hc hr hu]
    exact fun _ hi => mode_product_root hi
  · intro p hp hz
    rw [degree_eq_natDegree (mode_product_monic _).ne_zero,mode_product_degree,
      degree_eq_natDegree hp.ne_zero]
    exact_mod_cast mode_degree_bound _ hp.ne_zero ((active_annihilator hc hr hu p).mp hz)

theorem active_mode_count (q g : ℕ) :
    (activeModes q g).card = 1 + (if q = 1 then 0 else 1) +
      (if g = 1 ∧ (q = 1 ∨ q = 2) then 0 else 1) := by
  unfold activeModes
  split_ifs <;> decide

include hc hr hu in
theorem quotient_minpoly_degree :
    (minpoly ℚ (quotientOp h U)).natDegree =
      1 + (if D.index / g = 1 then 0 else 1) +
        (if g = 1 ∧ (D.index / g = 1 ∨ D.index / g = 2) then 0 else 1) := by
  rw [quotient_minpoly hc hr hu,mode_product_degree,active_mode_count]

include hc hr hu in
theorem quotient_degree_cases :
    let q := D.index / g
    let m := (minpoly ℚ (quotientOp h U)).natDegree
    (m = 1 ↔ q = 1 ∧ g = 1) ∧
    (m = 2 ↔ (q = 1 ∧ g ≠ 1) ∨ (q = 2 ∧ g = 1)) ∧
    (m = 3 ↔ (q = 2 ∧ g ≠ 1) ∨ 3 ≤ q) := by
  have hq := quotient_index_positive hr hu
  dsimp only
  rw [quotient_minpoly_degree hc hr hu]
  split_ifs <;> omega

#print axioms quotient_minpoly
#print axioms active_mode_count
#print axioms quotient_minpoly_degree
#print axioms quotient_degree_cases

end Effective
end ChebyshevLocal
