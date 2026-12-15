import EnergyFamilies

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

def MatchesBoundary (p : TargetBlock h U → Prop) (f v : QuotientVector h U) :=
  ∀ i, p i → v i = f i

def HarmonicExtension (p : TargetBlock h U → Prop) (f v : QuotientVector h U) :=
  MatchesBoundary p f v ∧ ∀ i, ¬p i → (quotientLap h U).mulVec v i = 0

def boundaryRhs (p : TargetBlock h U → Prop) [DecidablePred p] (f : QuotientVector h U) :
    QuotientVector h U := fun i => if p i then f i else 0

def harmonicLift (p : TargetBlock h U → Prop) [DecidablePred p] (f : QuotientVector h U) :
    QuotientVector h U :=
  ((pinRows (quotientLap h U) p)⁻¹).mulVec (boundaryRhs p f)

theorem pinned_action (v : QuotientVector h U) (i : TargetBlock h U) :
    (pinRows (quotientLap h U) p).mulVec v i =
      if p i then v i else (quotientLap h U).mulVec v i := by
  by_cases hi : p i
  · simp only [Matrix.mulVec,dotProduct,pinRows,Matrix.of_apply,ite_eq_left hi]
    exact congrFun (Matrix.one_mulVec v) i
  · simp [Matrix.mulVec,dotProduct,pinRows,hi]

theorem harmonic_system (f v : QuotientVector h U) :
    HarmonicExtension p f v ↔
      (pinRows (quotientLap h U) p).mulVec v = boundaryRhs p f := by
  constructor
  · rintro ⟨hs,hi⟩
    funext i
    rw [pinned_action,boundaryRhs]
    split <;> first | exact hs _ (by assumption) | exact hi _ (by assumption)
  · intro he
    constructor
    · intro i hi
      simpa [pinned_action,boundaryRhs,hi] using congrFun he i
    · intro i hi
      simpa [pinned_action,boundaryRhs,hi] using congrFun he i

include hc hr hu in
theorem harmonic_iff_lift (hb : p b) (f v : QuotientVector h U) :
    HarmonicExtension p f v ↔ v = harmonicLift p f := by
  have hd : IsUnit (pinRows (quotientLap h U) p).det := by
    rw [pin_rows_det,isUnit_iff_ne_zero]
    exact (deletion_det_positive hc hr hu hb).ne'
  rw [harmonic_system,harmonicLift]
  constructor
  · intro he
    rw [← he,Matrix.mulVec_mulVec,Matrix.nonsing_inv_mul _ hd,Matrix.one_mulVec]
  · rintro rfl
    rw [Matrix.mulVec_mulVec,Matrix.mul_nonsing_inv _ hd,Matrix.one_mulVec]

include hc hr hu in
theorem unique_harmonic (hb : p b) (f : QuotientVector h U) :
    ∃! v, HarmonicExtension p f v := by
  exact ⟨harmonicLift p f,(harmonic_iff_lift hc hr hu hb f _).mpr rfl,
    fun v => (harmonic_iff_lift hc hr hu hb f v).mp⟩

#print axioms pinned_action
#print axioms harmonic_system
#print axioms harmonic_iff_lift
#print axioms unique_harmonic

end Effective
end ChebyshevLocal
