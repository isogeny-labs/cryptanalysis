import UnitCurrent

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

variable {a b : TargetBlock h U}

theorem green_entry (a b : TargetBlock h U) :
    greenMatrix h U a b =
      (weightMatrix h U a b + (2 * (unitNumber K : ℚ) + 3) * (1 : QuotientMatrix h U) a b -
        5 * unitNumber K * meanProjector h U a b) / (6 * (unitNumber K : ℚ)^2) := by
  have hn : (unitNumber K : ℚ) ≠ 0 := by exact_mod_cast (unitNumber_pos K).ne'
  simp only [greenMatrix,projector,plusProjector,Matrix.add_apply,Matrix.sub_apply,
    Matrix.smul_apply,smul_eq_mul]
  field_simp
  ring

def pairResistance (D : Subgroup Kˣ) (a b : TargetBlock h U) : ℚ :=
  (2 * (unitNumber K : ℚ) + 3 * Nat.card D - weightMatrix h U a b) /
    (3 * (unitNumber K : ℚ)^2)

include hc hr hu in
theorem green_drop (hne : a ≠ b) :
    greenPotential a b a - greenPotential a b b = pairResistance D a b := by
  have hd (x : TargetBlock h U) :
      weightMatrix h U x x = 3 * ((Nat.card D : ℚ) - 1) := by
    have he := congrArg (Int.cast : ℤ → ℚ) (diagonal_int hc hr x)
    push_cast at he
    exact he
  have ht : weightMatrix h U b a = weightMatrix h U a b :=
    congrArg (fun M => M a b) (weight_symmetric hc hr hu)
  simp only [greenPotential,current_action,green_entry,hd,ht,Matrix.one_apply_eq,
    Matrix.one_apply_ne hne,Matrix.one_apply_ne hne.symm,meanProjector,allEntries,
    Matrix.smul_apply,Matrix.of_apply,smul_eq_mul,pairResistance]
  have hn : (unitNumber K : ℚ) ≠ 0 := by exact_mod_cast (unitNumber_pos K).ne'
  field_simp
  ring

include hc hr in
theorem resistance_positive (hne : a ≠ b) : 0 < pairResistance D a b := by
  have hn := unitNumber_pos K
  have hb : quotientWeight a b ≤ 3 * Nat.card D := by
    rcases external_weight_cases hc hr hne with hz | hs | ht <;> omega
  have hw : weightMatrix h U a b ≤ 3 * (Nat.card D : ℚ) := by
    unfold weightMatrix
    rw [Matrix.of_apply]
    exact_mod_cast hb
  have hp : 0 < (unitNumber K : ℚ) := by exact_mod_cast hn
  exact div_pos (by linarith) (by positivity)

include hc hr hu in
theorem resistance_law (hne : a ≠ b) {v : QuotientVector h U}
    (hv : (quotientLap h U).mulVec v = unitCurrent a b) :
    v a - v b = pairResistance D a b ∧ 0 < v a - v b := by
  rw [potential_difference hc hr hu (hv.trans (green_solves hc hr a b).symm) a b,
    green_drop hc hr hu hne]
  exact ⟨rfl,resistance_positive hc hr hne⟩

#print axioms green_entry
#print axioms green_drop
#print axioms resistance_positive
#print axioms resistance_law

end Effective
end ChebyshevLocal
