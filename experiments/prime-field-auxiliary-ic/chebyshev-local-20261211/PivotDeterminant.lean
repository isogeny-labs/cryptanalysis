import SingleFamilies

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

variable (hb : p b) (hpq : ∀ i, p i → q i) (ha : q a) (hn : ¬ p a)
variable (hadd : ∀ i, q i → ¬ p i → i = a)

def deletionDet (p : TargetBlock h U → Prop) [DecidablePred p] : ℚ :=
  (principalDeletion (quotientLap h U) p).det

include hpq hn hadd in
theorem unpin_added_row :
    (pinRows (quotientLap h U) q).updateRow a (quotientLap h U a) =
      pinRows (quotientLap h U) p := by
  ext i k
  by_cases hi : i = a
  · subst i
    simp [pinRows,hn]
  · have hiff : q i ↔ p i := ⟨fun hq => by
      by_contra hnp
      exact hi (hadd i hq hnp),hpq i⟩
    simp [Matrix.updateRow_ne hi,pinRows,hiff]

include hc hr hu ha in
theorem pinned_measure_column :
    (pinRows (quotientLap h U) q).mulVec (fun i => harmonicMeasure q i a) =
      Pi.single a 1 := by
  have he := (harmonic_system _ _).mp (measure_harmonic hc hr hu ha (Pi.single a 1))
  have hz : boundaryRhs q (Pi.single a 1) = Pi.single a 1 := by
    funext i
    by_cases hi : i = a
    · subst i
      simp [boundaryRhs,ha]
    · simp [boundaryRhs,hi]
  rw [hz] at he
  simp [Matrix.mulVec_single] at he
  exact he

include hc hr hu hpq ha hn hadd in
theorem pivot_determinant :
    deletionDet p = boundaryFlux q a a * deletionDet q := by
  have he := row_det_from_solution (pinned_measure_column hc hr hu ha) (quotientLap h U a)
  rw [unpin_added_row hpq hn hadd,pin_rows_det,pin_rows_det,mul_comm] at he
  exact he

include hc hr hu hpq ha hn hadd in
theorem pivot_ratio :
    boundaryFlux q a a = deletionDet p / deletionDet q := by
  have hne : deletionDet q ≠ 0 := (deletion_det_positive hc hr hu ha).ne'
  rw [eq_div_iff hne]
  exact (pivot_determinant hc hr hu hpq ha hn hadd).symm

#print axioms unpin_added_row
#print axioms pinned_measure_column
#print axioms pivot_determinant
#print axioms pivot_ratio

end Effective
end ChebyshevLocal
