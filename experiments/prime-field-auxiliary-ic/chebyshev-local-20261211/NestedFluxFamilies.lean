import StrictFlux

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

include hc hr hu in
theorem flux_energy_monotone {p q : TargetBlock h U → Prop} [DecidablePred p] [DecidablePred q]
    {b : TargetBlock h U} (hb : p b) (hpq : ∀ i, p i → q i) (f : QuotientVector h U) :
    dotProduct f ((boundaryFlux p).mulVec f) ≤ dotProduct f ((boundaryFlux q).mulVec f) := by
  rw [← sub_nonneg,flux_energy_difference hc hr hu hb hpq]
  exact lap_energy_nonneg hc hr hu _

def NestedFluxLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :=
  ∀ (p q : TargetBlock h U → Prop) [DecidablePred p] [DecidablePred q]
    (b : TargetBlock h U), p b → (∀ i, p i → q i) →
    let A := boundaryFlux p
    let B := boundaryFlux q
    let M := harmonicMeasure p
    let N := harmonicMeasure q
    let E (R : QuotientMatrix h U) (f : QuotientVector h U) := dotProduct f (R.mulVec f)
    (B * M = A ∧ M.transpose * B = A) ∧
    B - A = (N-M).transpose * quotientLap h U * (N-M) ∧
    (B - A).PosSemidef ∧
    (∀ f, E B f - E A f = lapEnergy (N.mulVec f - M.mulVec f)) ∧
    (∀ f, E A f ≤ E B f) ∧
    (∀ f, E B f = E A f ↔ N.mulVec f = M.mulVec f) ∧
    (∀ f, E B f = E A f ↔ ∀ i, q i → ¬ p i → B.mulVec f i = 0) ∧
    ((∃ i, q i ∧ ¬ p i) → ∃ f, E A f < E B f)

include hc hr hu in
theorem quotient_nested_flux : NestedFluxLaw h U := by
  intro p q _ _ b hb hpq
  exact ⟨flux_mixed hc hr hu hb hpq,flux_gap_factor hc hr hu hb hpq,
    flux_gap_semidefinite hc hr hu hb hpq,flux_energy_difference hc hr hu hb hpq,
    flux_energy_monotone hc hr hu hb hpq,flux_energy_same hc hr hu hb hpq,
    flux_energy_iff_zero_new hc hr hu hb hpq,flux_strict_witness hc hr hu hb hpq⟩

include hc in
theorem small_nested_flux (D : Subgroup Kˣ) : NestedFluxLaw h (smallBlock D) :=
  quotient_nested_flux hc (small_rule D) (g := 1) (by rw [one_mul,small_order])

include hc in
theorem large_nested_flux (D : Subgroup Kˣ) : NestedFluxLaw h (largeBlock D) :=
  quotient_nested_flux hc (large_rule D) (large_order D)

#print axioms flux_energy_monotone
#print axioms quotient_nested_flux
#print axioms small_nested_flux
#print axioms large_nested_flux

end Effective
end ChebyshevLocal
