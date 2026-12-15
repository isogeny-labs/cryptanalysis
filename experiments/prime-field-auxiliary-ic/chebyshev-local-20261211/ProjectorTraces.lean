import WalkSpaceDimension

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

theorem trace_all_entries (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    (allEntries h U).trace = (Fintype.card (TargetBlock h U) : ℚ) := by
  simp [Matrix.trace,Matrix.diag,allEntries]

include hc hr in
theorem trace_weight :
    (weightMatrix h U).trace =
      (Fintype.card (TargetBlock h U) : ℚ) * (3 * ((Nat.card D : ℚ) - 1)) := by
  have hd (a : TargetBlock h U) : (weightMatrix h U) a a = 3 * ((Nat.card D : ℚ) - 1) := by
    have he := congrArg (Int.cast : ℤ → ℚ) (diagonal_int hc hr a)
    push_cast at he
    exact he
  simp only [Matrix.trace,Matrix.diag_apply,hd,sum_const,card_univ,nsmul_eq_mul]

include hc hr hu in
theorem mean_trace : (meanProjector h U).trace = 1 := by
  have hn : (unitNumber K : ℚ) ≠ 0 := by exact_mod_cast (unitNumber_pos K).ne'
  have he : (Fintype.card (TargetBlock h U) : ℚ) * Nat.card U = (unitNumber K : ℚ)^2 := by
    exact_mod_cast (trace_products hc hr hu).1
  rw [meanProjector,Matrix.trace_smul,trace_all_entries,smul_eq_mul,mul_comm,← mul_div_assoc,
    he,div_self (pow_ne_zero _ hn)]

include hc hr hu in
theorem plus_trace : (plusProjector h U).trace = 3 * (↑(D.index / g) - (1 : ℚ)) := by
  have hn : (unitNumber K : ℚ) ≠ 0 := by exact_mod_cast (unitNumber_pos K).ne'
  have he : (Fintype.card (TargetBlock h U) : ℚ) * Nat.card D =
      (unitNumber K : ℚ) * ↑(D.index / g) := by exact_mod_cast (trace_products hc hr hu).2
  rw [plusProjector,Matrix.trace_sub,Matrix.trace_smul,Matrix.trace_add,
    trace_weight hc hr,Matrix.trace_smul,Matrix.trace_one,Matrix.trace_smul,mean_trace hc hr hu]
  simp only [smul_eq_mul]
  field_simp
  linarith

include hc hr hu in
theorem minus_trace : (projector h U minus).trace =
    (Fintype.card (TargetBlock h U) : ℚ) - 1 - 3 * (↑(D.index / g) - (1 : ℚ)) := by
  rw [projector,Matrix.trace_sub,Matrix.trace_sub,Matrix.trace_one,
    mean_trace hc hr hu,plus_trace hc hr hu]

#print axioms trace_all_entries
#print axioms trace_weight
#print axioms mean_trace
#print axioms plus_trace
#print axioms minus_trace

end Effective
end ChebyshevLocal
