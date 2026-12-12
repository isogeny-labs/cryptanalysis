import HarmonicMeasure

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
theorem measure_nested (hb : p b) (hpq : ∀ i, p i → q i) :
    harmonicMeasure p * harmonicMeasure q = harmonicMeasure p ∧
    harmonicMeasure q * harmonicMeasure p = harmonicMeasure p := by
  have hq := hpq b hb
  constructor
  · apply Matrix.mulVec_injective
    funext f
    have hs := measure_harmonic hc hr hu hb f
    have ht := measure_harmonic hc hr hu hq f
    rw [← Matrix.mulVec_mulVec,measure_action]
    symm
    apply (harmonic_iff_lift hc hr hu hb _ _).mp
    exact ⟨fun i hi => (hs.1 i hi).trans (ht.1 i (hpq i hi)).symm,hs.2⟩
  · apply Matrix.mulVec_injective
    funext f
    have hs := measure_harmonic hc hr hu hb f
    rw [← Matrix.mulVec_mulVec,measure_action]
    symm
    apply (harmonic_iff_lift hc hr hu hq _ _).mp
    exact ⟨fun _ _ => rfl,fun i hi => hs.2 i (fun h => hi (hpq i h))⟩

include hc hr hu in
theorem measure_idempotent (hb : p b) :
    harmonicMeasure p * harmonicMeasure p = harmonicMeasure p :=
  (measure_nested hc hr hu hb (q := p) (fun _ hi => hi)).1

include hc hr hu in
theorem measure_full (hall : ∀ i, p i) :
    harmonicMeasure p = 1 := by
  apply Matrix.ext
  exact fun i => measure_boundary_row hc hr hu (hall i)

include hc hr hu in
theorem measure_singleton (hb : p b) (hs : ∀ i, p i → i = b)
    (i j : TargetBlock h U) : harmonicMeasure p i j = (1 : QuotientMatrix h U) b j := by
  have he := measure_harmonic hc hr hu hb (Pi.single j 1)
  simpa [Matrix.mulVec_single,Pi.single_apply,Matrix.one_apply] using
    singleton_harmonic hc hr hu hb hs he i

#print axioms measure_nested
#print axioms measure_idempotent
#print axioms measure_full
#print axioms measure_singleton

end Effective
end ChebyshevLocal
