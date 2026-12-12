import BoundarySeparation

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

theorem negative_update_iff {x y z c : ℚ} (hx : x ≤ 0) (hy : y ≤ 0) (hz : z ≤ 0)
    (hc : 0 < c) : x - y * (z / c) < 0 ↔ x < 0 ∨ (y < 0 ∧ z < 0) := by
  rcases hy.eq_or_lt with rfl | hy
  · simp
  rcases hz.eq_or_lt with rfl | hz
  · simp
  have hp := mul_pos_of_neg_of_neg hy (div_neg_of_neg_of_pos hz hc)
  exact iff_of_true (sub_neg.mpr (lt_of_le_of_lt hx hp)) (Or.inr ⟨hy,hz⟩)

include hc hr hu in
theorem response_insert {i j : TargetBlock h U} (hi : i ∈ s) (hj : j ∈ s)
    (hne : i ≠ j) (ha : a ∉ s) :
    setFlux s i j < 0 ↔ setFlux (insert a s) i j < 0 ∨
      (setFlux (insert a s) i a < 0 ∧ setFlux (insert a s) a j < 0) := by
  have he := flux_single_update hc hr hu (p := fun k => k ∈ s)
    (q := fun k => k ∈ insert a s) hi (fun _ h => mem_insert_of_mem h)
    (mem_insert_self a s) ha (fun _ h hn => (mem_insert.mp h).resolve_right hn)
  have hs := Finset.insert_nonempty a s
  have hi' : i ≠ a := fun h => ha (h ▸ hi)
  have hj' : a ≠ j := fun h => ha (h.symm ▸ hj)
  have hentry := congrArg (fun M => M i j) he
  change setFlux (insert a s) i j - setFlux s i j =
    setFlux (insert a s) i a * (setFlux (insert a s) j a / setFlux (insert a s) a a) at hentry
  rw [set_flux_symmetric hc hr hu hs j a] at hentry
  rw [← sub_sub_cancel (setFlux (insert a s) i j) (setFlux s i j),hentry]
  exact negative_update_iff (set_flux_nonpos hc hr hu hs hne)
    (set_flux_nonpos hc hr hu hs hi') (set_flux_nonpos hc hr hu hs hj')
    (insert_pivot_positive hc hr hu ⟨i,hi⟩ ha)

include hc hr hu in
theorem response_full_edge (hall : ∀ k, k ∈ s) (hne : a ≠ b) :
    setFlux s a b < 0 ↔ 0 < weightMatrix h U a b := by
  rw [setFlux,flux_full hc hr hu (p := fun k => k ∈ s) hall,quotientLap,Matrix.sub_apply,
    Matrix.scalar_apply,Matrix.diagonal_apply_ne _ hne,zero_sub,neg_lt_zero]

#print axioms negative_update_iff
#print axioms response_insert
#print axioms response_full_edge

end Effective
end ChebyshevLocal
