import NestedFlux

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

variable {p : TargetBlock h U → Prop} [DecidablePred p]

variable {q : TargetBlock h U → Prop} [DecidablePred q]

include hc hr hu in
theorem flux_energy_difference (hb : p b) (hpq : ∀ i, p i → q i) (f : QuotientVector h U) :
    dotProduct f ((boundaryFlux q).mulVec f) - dotProduct f ((boundaryFlux p).mulVec f) =
      lapEnergy ((harmonicMeasure q).mulVec f - (harmonicMeasure p).mulVec f) := by
  have hs := measure_harmonic hc hr hu hb f
  have ht := measure_harmonic hc hr hu (hpq b hb) f
  rw [flux_energy hc hr hu (hpq b hb),flux_energy hc hr hu hb,
    dirichlet_split hc hr hu hs (v := (harmonicMeasure q).mulVec f)
      (fun i hi => ht.1 i (hpq i hi)),add_sub_cancel_left]

include hc hr hu in
theorem flux_energy_same (hb : p b) (hpq : ∀ i, p i → q i) (f : QuotientVector h U) :
    dotProduct f ((boundaryFlux q).mulVec f) = dotProduct f ((boundaryFlux p).mulVec f) ↔
      (harmonicMeasure q).mulVec f = (harmonicMeasure p).mulVec f := by
  have hs := measure_harmonic hc hr hu hb f
  have ht := measure_harmonic hc hr hu (hpq b hb) f
  rw [flux_energy hc hr hu (hpq b hb),flux_energy hc hr hu hb]
  exact dirichlet_equality hc hr hu hb hs (fun i hi => ht.1 i (hpq i hi))

include hc hr hu in
theorem flux_energy_iff_zero_new (hb : p b) (hpq : ∀ i, p i → q i) (f : QuotientVector h U) :
    dotProduct f ((boundaryFlux q).mulVec f) = dotProduct f ((boundaryFlux p).mulVec f) ↔
      ∀ i, q i → ¬ p i → (boundaryFlux q).mulVec f i = 0 := by
  have hs := measure_harmonic hc hr hu hb f
  have ht := measure_harmonic hc hr hu (hpq b hb) f
  rw [flux_energy_same hc hr hu hb hpq,boundaryFlux,← Matrix.mulVec_mulVec]
  constructor
  · intro he i _ hi
    rw [he]
    exact hs.2 i hi
  · intro hz
    rw [measure_action (p := p)]
    apply (harmonic_iff_lift hc hr hu hb _ _).mp
    refine ⟨fun i hi => ht.1 i (hpq i hi),?_⟩
    intro i hi
    by_cases hq : q i
    · exact hz i hq hi
    · exact ht.2 i hq

#print axioms flux_energy_difference
#print axioms flux_energy_same
#print axioms flux_energy_iff_zero_new

end Effective
end ChebyshevLocal
