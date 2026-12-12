import HarmonicExtrema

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

def SupportLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :=
  ∀ (s : Finset (TargetBlock h U)), s.Nonempty → ∀ a, a ∉ s →
    let r := reachableBoundary s a
    r.Nonempty ∧
    (∀ b, 0 < setMeasure s a b ↔ b ∈ s ∧ InteriorWalk (weightMatrix h U) s a b) ∧
    (∀ b, setMeasure s a b = 0 ↔ b ∉ r) ∧
    (∀ b, b ∉ s → InteriorWalk (weightMatrix h U) s a b → r = reachableBoundary s b) ∧
    (∑ i ∈ r, setMeasure s a i = 1) ∧
    (∀ f, (setMeasure s).mulVec f a = ∑ i ∈ r, setMeasure s a i * f i) ∧
    (∀ f, LocalExtrema r f (harmonicLift (fun i => i ∈ s) f a))

include hc hr hu in
theorem quotient_support : SupportLaw h U := by
  intro s hs a ha
  exact ⟨reachable_nonempty hc hr hu hs ha,
    fun b => (measure_support hc hr hu ha b).trans Finset.mem_filter,
    measure_support_zero hc hr hu hs ha,fun _ hb => reachable_component hc hr hu ha hb,
    reachable_mass hc hr hu hs ha,reachable_average hc hr hu hs ha,
    extension_extrema hc hr hu hs ha⟩

include hc in
theorem small_support (D : Subgroup Kˣ) : SupportLaw h (smallBlock D) :=
  quotient_support hc (small_rule D) (g := 1) (by rw [one_mul,small_order])

include hc in
theorem large_support (D : Subgroup Kˣ) : SupportLaw h (largeBlock D) :=
  quotient_support hc (large_rule D) (large_order D)

#print axioms quotient_support
#print axioms small_support
#print axioms large_support

end Effective
end ChebyshevLocal
