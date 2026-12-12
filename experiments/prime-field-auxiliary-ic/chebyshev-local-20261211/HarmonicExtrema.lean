import WeightedExtrema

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

variable {s t : Finset (TargetBlock h U)} {a b : TargetBlock h U}

include hc hr hu in
theorem reachable_mass (hs : s.Nonempty) (ha : a ∉ s) :
    ∑ i ∈ reachableBoundary s a, setMeasure s a i = 1 := by
  have he : ∑ i, setMeasure s a i = 1 := by
    obtain ⟨b,hb⟩ := hs
    exact measure_sum hc hr hu (p := fun k => k ∈ s) hb a
  rw [← he]
  exact Finset.sum_subset (Finset.subset_univ _)
    (fun i _ hi => (measure_support_zero hc hr hu hs ha i).mpr hi)

include hc hr hu in
theorem reachable_average (hs : s.Nonempty) (ha : a ∉ s) (f : QuotientVector h U) :
    (setMeasure s).mulVec f a = ∑ i ∈ reachableBoundary s a, setMeasure s a i * f i := by
  rw [Matrix.mulVec,dotProduct]
  symm
  apply Finset.sum_subset (Finset.subset_univ _)
  intro i _ hi
  rw [(measure_support_zero hc hr hu hs ha i).mpr hi,zero_mul]

include hc hr hu in
theorem harmonic_extrema (hs : s.Nonempty) (ha : a ∉ s) (f : QuotientVector h U) :
    LocalExtrema (reachableBoundary s a) f ((setMeasure s).mulVec f a) := by
  rw [reachable_average hc hr hu hs ha]
  exact weighted_extrema (reachable_nonempty hc hr hu hs ha)
    (fun i hi => (measure_support hc hr hu ha i).mpr hi) (reachable_mass hc hr hu hs ha) f

include hc hr hu in
theorem extension_extrema (hs : s.Nonempty) (ha : a ∉ s) (f : QuotientVector h U) :
    LocalExtrema (reachableBoundary s a) f (harmonicLift (fun i => i ∈ s) f a) := by
  rw [← measure_action]
  exact harmonic_extrema hc hr hu hs ha f

#print axioms reachable_mass
#print axioms reachable_average
#print axioms harmonic_extrema
#print axioms extension_extrema

end Effective
end ChebyshevLocal
