import HarmonicBounds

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

def HarmonicLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :=
  ∀ (p : TargetBlock h U → Prop) [DecidablePred p] (b : TargetBlock h U), p b →
    ∀ f : QuotientVector h U,
    let u := harmonicLift p f
    (∀ v, HarmonicExtension p f v ↔ v = u) ∧
    (∀ v, MatchesBoundary p f v →
      lapEnergy v = lapEnergy u + lapEnergy (v-u) ∧
      lapEnergy u ≤ lapEnergy v ∧
      (lapEnergy v = lapEnergy u ↔ v = u) ∧
      (v ≠ u → lapEnergy u < lapEnergy v)) ∧
    (∀ r, (∀ i, p i → f i ≤ r) → ∀ i, u i ≤ r) ∧
    (∀ r, (∀ i, p i → r ≤ f i) → ∀ i, r ≤ u i) ∧
    ((∀ i, p i → i = b) → ∀ i, u i = f b) ∧
    ((∀ i, p i) → u = f)

include hc hr hu in
theorem quotient_harmonic : HarmonicLaw h U := by
  intro p _ b hb f
  have he := (harmonic_iff_lift hc hr hu hb f _).mpr rfl
  exact ⟨harmonic_iff_lift hc hr hu hb f,
    fun _ hv => ⟨dirichlet_split hc hr hu he hv,dirichlet_minimum hc hr hu he hv,
      dirichlet_equality hc hr hu hb he hv,dirichlet_strict hc hr hu hb he hv⟩,
    harmonic_upper hc hr hu hb he,harmonic_lower hc hr hu hb he,
    fun hs => singleton_harmonic hc hr hu hb hs he,fun hall => full_harmonic hall he⟩

include hc in
theorem small_harmonic (D : Subgroup Kˣ) : HarmonicLaw h (smallBlock D) :=
  quotient_harmonic hc (small_rule D) (g := 1) (by rw [one_mul,small_order])

include hc in
theorem large_harmonic (D : Subgroup Kˣ) : HarmonicLaw h (largeBlock D) :=
  quotient_harmonic hc (large_rule D) (large_order D)

#print axioms quotient_harmonic
#print axioms small_harmonic
#print axioms large_harmonic

end Effective
end ChebyshevLocal
