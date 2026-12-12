import SpectralProjectors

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

include hc hr hu in
theorem projector_right (i : WalkMode) :
    projector h U i * weightMatrix h U = walkRoot K i • projector h U i := by
  have he := congrArg Matrix.transpose (projector_eigen hc hr i)
  rw [Matrix.transpose_mul,Matrix.transpose_smul,projector_symmetric hc hr hu,
    weight_symmetric hc hr hu] at he
  exact he

include hc hr hu in
theorem projector_disjoint (hne : i ≠ j) :
    projector h U i * projector h U j = 0 := by
  have he : (walkRoot K i - walkRoot K j) • (projector h U i * projector h U j) = 0 := by
    rw [sub_smul,← Matrix.smul_mul,← Matrix.mul_smul,← projector_right hc hr hu,
      ← projector_eigen hc hr,Matrix.mul_assoc,sub_self]
  exact (smul_eq_zero.mp he).resolve_left (sub_ne_zero.mpr ((root_injective K).ne hne))

include hc hr hu in
theorem projector_idempotent (i : WalkMode) :
    projector h U i * projector h U i = projector h U i := by
  have he := congrArg (projector h U i * ·) (projector_sum h U)
  rw [mul_add,mul_add,mul_one] at he
  cases i
  · rw [projector_disjoint hc hr hu (show constant ≠ plus by decide),
      projector_disjoint hc hr hu (show constant ≠ minus by decide),add_zero,add_zero] at he
    exact he
  · rw [projector_disjoint hc hr hu (show plus ≠ constant by decide),
      projector_disjoint hc hr hu (show plus ≠ minus by decide),zero_add,add_zero] at he
    exact he
  · rw [projector_disjoint hc hr hu (show minus ≠ constant by decide),
      projector_disjoint hc hr hu (show minus ≠ plus by decide),zero_add,zero_add] at he
    exact he

include hc hr in
theorem weight_reconstruction :
    weightMatrix h U = walkRoot K constant • projector h U constant +
      walkRoot K plus • projector h U plus + walkRoot K minus • projector h U minus := by
  rw [← projector_eigen hc hr,← projector_eigen hc hr,← projector_eigen hc hr,
    ← mul_add,← mul_add,projector_sum,mul_one]

#print axioms projector_right
#print axioms projector_disjoint
#print axioms projector_idempotent
#print axioms weight_reconstruction

end Effective
end ChebyshevLocal
