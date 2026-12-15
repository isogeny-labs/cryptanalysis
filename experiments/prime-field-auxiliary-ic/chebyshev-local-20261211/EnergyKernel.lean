import LaplacianEnergy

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

include hc hr hu in
theorem lap_hermitian : (quotientLap h U).IsHermitian := by
  have ht : (quotientLap h U).transpose = quotientLap h U := by
    rw [quotientLap,Matrix.transpose_sub,Matrix.scalar_apply,Matrix.diagonal_transpose,
      weight_symmetric hc hr hu]
  simpa [Matrix.IsHermitian] using ht

include hc hr hu in
theorem lap_semidefinite : (quotientLap h U).PosSemidef := by
  rw [Matrix.posSemidef_iff_dotProduct_mulVec]
  refine ⟨lap_hermitian hc hr hu,fun v => ?_⟩
  simpa [lapEnergy] using lap_energy_nonneg hc hr hu v

include hc hr hu in
theorem lap_energy_zero (v : QuotientVector h U) :
    lapEnergy v = 0 ↔ ∃ c : ℚ, ∀ a, v a = c := by
  rw [← laplacian_kernel hc hr hu v]
  constructor
  · intro he
    have hp (i j : TargetBlock h U) :
        0 ≤ weightMatrix h U i j * (v i - v j)^2 :=
      mul_nonneg (Nat.cast_nonneg _) (sq_nonneg _)
    rw [lap_energy_identity hc hr hu,div_eq_zero_iff] at he
    have hz := he.resolve_right (by norm_num)
    have hrow := (Finset.sum_eq_zero_iff_of_nonneg
      (fun i _ => Finset.sum_nonneg (fun j _ => hp i j))).mp hz
    funext i
    rw [lap_row_difference]
    apply Finset.sum_eq_zero
    intro j hj
    have hij := (Finset.sum_eq_zero_iff_of_nonneg (fun k _ => hp i k)).mp
      (hrow i (Finset.mem_univ _)) j hj
    rcases mul_eq_zero.mp hij with hw | hv
    · rw [hw,zero_mul]
    · rw [sq_eq_zero_iff.mp hv,mul_zero]
  · intro hv
    rw [lapEnergy,hv,dotProduct_zero]

#print axioms lap_hermitian
#print axioms lap_semidefinite
#print axioms lap_energy_zero

end Effective
end ChebyshevLocal
