import HarmonicFamilies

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

def harmonicMeasure (p : TargetBlock h U → Prop) [DecidablePred p] :
    QuotientMatrix h U :=
  (pinRows (quotientLap h U) p)⁻¹ *
    Matrix.diagonal (fun i => if p i then (1 : ℚ) else 0)

theorem measure_action (f : QuotientVector h U) :
    (harmonicMeasure p).mulVec f = harmonicLift p f := by
  rw [harmonicMeasure,← Matrix.mulVec_mulVec,harmonicLift]
  congr 1
  funext i
  rw [Matrix.mulVec_diagonal,boundaryRhs]
  split <;> simp

theorem measure_entry (i j : TargetBlock h U) :
    harmonicMeasure p i j = harmonicLift p (Pi.single j 1) i := by
  rw [← measure_action]
  simp [Matrix.mulVec_single]

include hc hr hu in
theorem measure_harmonic (hb : p b) (f : QuotientVector h U) :
    HarmonicExtension p f ((harmonicMeasure p).mulVec f) :=
  (harmonic_iff_lift hc hr hu hb _ _).mpr (measure_action f)

include hc hr hu in
theorem measure_nonnegative (hb : p b) (i j : TargetBlock h U) :
    0 ≤ harmonicMeasure p i j := by
  have he := measure_harmonic hc hr hu hb (Pi.single j 1)
  have hn := harmonic_lower hc hr hu hb he 0
    (by intro k _; simp [Pi.single_apply]; split <;> norm_num) i
  simpa [Matrix.mulVec_single] using hn

include hc hr hu in
theorem measure_boundary_row (hi : p a) (j : TargetBlock h U) :
    harmonicMeasure p a j = (1 : QuotientMatrix h U) a j := by
  have he := (measure_harmonic hc hr hu hi (Pi.single j 1)).1 a hi
  simpa [Matrix.mulVec_single,Pi.single_apply,Matrix.one_apply] using he

theorem measure_outside (ha : ¬ p a) (i : TargetBlock h U) :
    harmonicMeasure p i a = 0 := by
  simp [harmonicMeasure,Matrix.mul_diagonal,ha]

include hc hr hu in
theorem measure_sum (hb : p b) (i : TargetBlock h U) :
    ∑ j, harmonicMeasure p i j = 1 := by
  have he := measure_harmonic hc hr hu hb (fun _ => 1)
  have hi := harmonic_upper hc hr hu hb he 1 (fun _ _ => le_rfl) i
  have lo := harmonic_lower hc hr hu hb he 1 (fun _ _ => le_rfl) i
  simpa [Matrix.mulVec,dotProduct] using le_antisymm hi lo

#print axioms measure_action
#print axioms measure_entry
#print axioms measure_harmonic
#print axioms measure_nonnegative
#print axioms measure_boundary_row
#print axioms measure_outside
#print axioms measure_sum

end Effective
end ChebyshevLocal
