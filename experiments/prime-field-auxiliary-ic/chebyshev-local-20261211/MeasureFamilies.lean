import MeasureDimensions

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

def MeasureLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :=
  ∀ (p : TargetBlock h U → Prop) [DecidablePred p] (b : TargetBlock h U), p b →
    let M := harmonicMeasure p
    (∀ f, M.mulVec f = harmonicLift p f) ∧
    (∀ i j, 0 ≤ M i j) ∧
    (∀ i, ∑ j, M i j = 1) ∧
    (∀ j, ¬ p j → ∀ i, M i j = 0) ∧
    (∀ i, p i → ∀ j, M i j = (1 : QuotientMatrix h U) i j) ∧
    M.rank = Fintype.card {i // p i} ∧
    M.trace = (Fintype.card {i // p i} : ℚ) ∧
    M * M = M ∧
    (∀ (q : TargetBlock h U → Prop) [DecidablePred q], (∀ i, p i → q i) →
      M * harmonicMeasure q = M ∧ harmonicMeasure q * M = M) ∧
    ((∀ i, p i) → M = 1) ∧
    ((∀ i, p i → i = b) → ∀ i j, M i j = (1 : QuotientMatrix h U) b j)

include hc hr hu in
theorem quotient_measure : MeasureLaw h U := by
  intro p _ b hb
  exact ⟨measure_action,measure_nonnegative hc hr hu hb,measure_sum hc hr hu hb,
    fun _ hj => measure_outside hj,fun _ hi => measure_boundary_row hc hr hu hi,
    measure_rank hc hr hu hb,measure_trace hc hr hu,measure_idempotent hc hr hu hb,
    fun _ _ hpq => measure_nested hc hr hu hb hpq,measure_full hc hr hu,
    measure_singleton hc hr hu hb⟩

include hc in
theorem small_measure (D : Subgroup Kˣ) : MeasureLaw h (smallBlock D) :=
  quotient_measure hc (small_rule D) (g := 1) (by rw [one_mul,small_order])

include hc in
theorem large_measure (D : Subgroup Kˣ) : MeasureLaw h (largeBlock D) :=
  quotient_measure hc (large_rule D) (large_order D)

#print axioms quotient_measure
#print axioms small_measure
#print axioms large_measure

end Effective
end ChebyshevLocal
