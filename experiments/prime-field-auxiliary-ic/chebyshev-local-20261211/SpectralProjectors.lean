import RationalQuotient

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {D S : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable (hc : IsConj h.val h.val⁻¹) {g : ℕ} [Fintype K]

inductive WalkMode
  | constant
  | plus
  | minus
  deriving DecidableEq

open WalkMode

def walkRoot (K : Type*) [Fintype K] : WalkMode → ℚ
  | constant => joinValency K
  | plus => (unitNumber K : ℚ) - 3
  | minus => -3

def meanProjector (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    QuotientMatrix h U :=
  ((Nat.card U : ℚ) / (unitNumber K : ℚ)^2) • allEntries h U

def plusProjector (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    QuotientMatrix h U :=
  (unitNumber K : ℚ)⁻¹ • (weightMatrix h U + (3 : ℚ) • (1 : QuotientMatrix h U)) -
    (3 : ℚ) • meanProjector h U

def projector (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    WalkMode → QuotientMatrix h U
  | constant => meanProjector h U
  | plus => plusProjector h U
  | minus => 1 - meanProjector h U - plusProjector h U

theorem projector_sum (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    projector h U constant + projector h U plus + projector h U minus = 1 := by
  simp only [projector]
  abel

theorem valency_rat (K : Type*) [Field K] [Fintype K] :
    (joinValency K : ℚ) = 3 * ((unitNumber K : ℚ) - 1) := by
  have he := congrArg (Int.cast : ℤ → ℚ) (valency_int K)
  push_cast at he
  exact he

theorem root_injective (K : Type*) [Field K] [Fintype K] : Function.Injective (walkRoot K) := by
  have hn : 0 < (unitNumber K : ℚ) := by exact_mod_cast unitNumber_pos K
  intro i j e
  cases i <;> cases j <;> first | rfl | (simp only [walkRoot,valency_rat] at e; linarith)

include hc in
theorem projector_symmetric (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2)
    (i : WalkMode) : (projector h U i).transpose = projector h U i := by
  have hj : (allEntries h U).transpose = allEntries h U := rfl
  cases i <;> simp only [projector,plusProjector,meanProjector,Matrix.transpose_sub,
    Matrix.transpose_add,Matrix.transpose_smul,Matrix.transpose_one,hj,weight_symmetric hc hr hu]

theorem mean_eigen (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    weightMatrix h U * meanProjector h U = (joinValency K : ℚ) • meanProjector h U := by
  rw [meanProjector,Matrix.mul_smul,constant_product,smul_comm]

include hc in
theorem plus_eigen (hr : CoordinateRule U D S) :
    weightMatrix h U * plusProjector h U = ((unitNumber K : ℚ) - 3) • plusProjector h U := by
  have hn : (unitNumber K : ℚ) ≠ 0 := by exact_mod_cast (unitNumber_pos K).ne'
  rw [plusProjector,mul_sub,Matrix.mul_smul,Matrix.mul_smul,mul_add,
    Matrix.mul_smul,mul_one,rational_square hc hr,mean_eigen]
  apply Matrix.ext
  intro a b
  simp only [meanProjector,Matrix.sub_apply,Matrix.add_apply,Matrix.smul_apply,
    smul_eq_mul,valency_rat]
  field_simp
  ring

include hc in
theorem projector_eigen (hr : CoordinateRule U D S) (i : WalkMode) :
    weightMatrix h U * projector h U i = walkRoot K i • projector h U i := by
  cases i
  · exact mean_eigen h U
  · exact plus_eigen hc hr
  · have hn : (unitNumber K : ℚ) ≠ 0 := by exact_mod_cast (unitNumber_pos K).ne'
    rw [projector,walkRoot,mul_sub,mul_sub,mul_one,mean_eigen,plus_eigen hc hr]
    apply Matrix.ext
    intro a b
    simp only [plusProjector,Matrix.sub_apply,Matrix.add_apply,Matrix.smul_apply,
      smul_eq_mul,valency_rat]
    field_simp
    ring

#print axioms projector_sum
#print axioms valency_rat
#print axioms root_injective
#print axioms projector_symmetric
#print axioms mean_eigen
#print axioms plus_eigen
#print axioms projector_eigen

end Effective
end ChebyshevLocal
