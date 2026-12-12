import FluxSigns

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

def FluxLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :=
  ∀ (p : TargetBlock h U → Prop) [DecidablePred p] (b : TargetBlock h U), p b →
    let M := harmonicMeasure p
    let R := boundaryFlux p
    R = quotientLap h U * M ∧
    R = M.transpose * quotientLap h U * M ∧
    R.transpose = R ∧ R.PosSemidef ∧
    (∀ i, ¬ p i → ∀ j, R i j = 0 ∧ R j i = 0) ∧
    (∀ i, ∑ j, R i j = 0) ∧
    (∀ i j, i ≠ j → R i j ≤ 0) ∧
    (∀ f, dotProduct f (R.mulVec f) = lapEnergy (M.mulVec f)) ∧
    (∀ f, dotProduct f (R.mulVec f) = 0 ↔ ∃ c : ℚ, ∀ i, p i → f i = c) ∧
    ((∀ i, p i → i = b) → R = 0) ∧
    ((∀ i, p i) → R = quotientLap h U)

include hc hr hu in
theorem quotient_flux : FluxLaw h U := by
  intro p _ b hb
  exact ⟨rfl,flux_factor hc hr hu hb,flux_symmetric hc hr hu hb,
    flux_semidefinite hc hr hu hb,
    fun _ hi j => ⟨flux_row hc hr hu hb hi j,flux_column hi j⟩,
    flux_sum hc hr hu hb,flux_offdiag hc hr hu hb,flux_energy hc hr hu hb,
    flux_energy_zero hc hr hu hb,flux_singleton hc hr hu hb,flux_full hc hr hu⟩

include hc in
theorem small_flux (D : Subgroup Kˣ) : FluxLaw h (smallBlock D) :=
  quotient_flux hc (small_rule D) (g := 1) (by rw [one_mul,small_order])

include hc in
theorem large_flux (D : Subgroup Kˣ) : FluxLaw h (largeBlock D) :=
  quotient_flux hc (large_rule D) (large_order D)

#print axioms quotient_flux
#print axioms small_flux
#print axioms large_flux

end Effective
end ChebyshevLocal
