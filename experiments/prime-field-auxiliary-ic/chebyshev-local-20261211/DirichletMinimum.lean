import HarmonicExtension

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

variable {p : TargetBlock h U → Prop}

variable {f u v : QuotientVector h U}

theorem boundary_orthogonal (he : HarmonicExtension p f u) (hv : MatchesBoundary p f v) :
    dotProduct (v - u) ((quotientLap h U).mulVec u) = 0 := by
  apply Finset.sum_eq_zero
  intro i _
  by_cases hi : p i
  · rw [Pi.sub_apply,hv i hi,he.1 i hi,sub_self,zero_mul]
  · rw [he.2 i hi,mul_zero]

include hc hr hu in
theorem lap_pair_symmetric (u v : QuotientVector h U) :
    dotProduct u ((quotientLap h U).mulVec v) =
      dotProduct v ((quotientLap h U).mulVec u) := by
  have ht : (quotientLap h U).transpose = quotientLap h U := by
    rw [quotientLap,Matrix.transpose_sub,Matrix.scalar_apply,Matrix.diagonal_transpose,
      weight_symmetric hc hr hu]
  rw [Matrix.dotProduct_mulVec,← Matrix.mulVec_transpose,ht,dotProduct_comm]

include hc hr hu in
theorem dirichlet_split (he : HarmonicExtension p f u) (hv : MatchesBoundary p f v) :
    lapEnergy v = lapEnergy u + lapEnergy (v-u) := by
  have hz := boundary_orthogonal he hv
  calc
    lapEnergy v = lapEnergy (u + (v-u)) := by rw [add_sub_cancel]
    _ = _ := by
      unfold lapEnergy
      rw [Matrix.mulVec_add,add_dotProduct,dotProduct_add,dotProduct_add,
        lap_pair_symmetric hc hr hu u (v-u),hz,add_zero,zero_add]

include hc hr hu in
theorem dirichlet_minimum (he : HarmonicExtension p f u) (hv : MatchesBoundary p f v) :
    lapEnergy u ≤ lapEnergy v := by
  rw [dirichlet_split hc hr hu he hv]
  exact le_add_of_nonneg_right (lap_energy_nonneg hc hr hu _)

include hc hr hu in
theorem dirichlet_equality (hb : p b) (he : HarmonicExtension p f u)
    (hv : MatchesBoundary p f v) : lapEnergy v = lapEnergy u ↔ v = u := by
  constructor
  · intro hE
    have hz : lapEnergy (v-u) = 0 := by linarith [dirichlet_split hc hr hu he hv]
    obtain ⟨c,hs⟩ := (lap_energy_zero hc hr hu _).mp hz
    have h0 := hs b
    rw [Pi.sub_apply,hv b hb,he.1 b hb,sub_self] at h0
    exact sub_eq_zero.mp (funext fun i => (hs i).trans h0.symm)
  · rintro rfl
    rfl

include hc hr hu in
theorem dirichlet_strict (hb : p b) (he : HarmonicExtension p f u)
    (hv : MatchesBoundary p f v) (hne : v ≠ u) : lapEnergy u < lapEnergy v :=
  lt_of_le_of_ne (dirichlet_minimum hc hr hu he hv)
    (fun hE => hne ((dirichlet_equality hc hr hu hb he hv).mp hE.symm))

#print axioms boundary_orthogonal
#print axioms lap_pair_symmetric
#print axioms dirichlet_split
#print axioms dirichlet_minimum
#print axioms dirichlet_equality
#print axioms dirichlet_strict

end Effective
end ChebyshevLocal
