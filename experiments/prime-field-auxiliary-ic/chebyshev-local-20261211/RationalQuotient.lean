import WalkTraces

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {R : OrientedLift K h → OrientedLift K h → Prop}
variable {D S : Subgroup Kˣ} {U V : Subgroup ↥(productTriples K)}
variable {x x' y y' : OrientedLift K h} {i : Fin 3}
variable (hc : IsConj h.val h.val⁻¹)

variable {g : ℕ}

variable [Fintype K]

abbrev QuotientMatrix (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :=
  Matrix (TargetBlock h U) (TargetBlock h U) ℚ

def weightMatrix (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    QuotientMatrix h U := Matrix.of fun a b => (quotientWeight a b : ℚ)

def allEntries (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    QuotientMatrix h U := Matrix.of fun _ _ => 1

omit [Fintype K] in
theorem model_symmetric (d : ℕ) (p q : TripleCopy S g) :
    modelWeight d p q = modelWeight d q p := by
  have hs : SharesPosition p.1 q.1 ↔ SharesPosition q.1 p.1 :=
    exists_congr fun _ => eq_comm
  unfold modelWeight
  exact if_congr eq_comm rfl (if_congr eq_comm rfl (if_congr hs rfl rfl))

include hc in
theorem weight_symmetric (hr : CoordinateRule U D S)
    (hu : Nat.card U = g * (Nat.card D)^2) :
    (weightMatrix h U).transpose = weightMatrix h U := by
  apply Matrix.ext
  intro a b
  change (quotientWeight b a : ℚ) = quotientWeight a b
  rw [copy_weight hc hr hu,copy_weight hc hr hu,model_symmetric]

theorem constant_product (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    weightMatrix h U * allEntries h U = (joinValency K : ℚ) • allEntries h U := by
  apply Matrix.ext
  intro a b
  simp only [Matrix.mul_apply,weightMatrix,allEntries,Matrix.of_apply,Matrix.smul_apply,
    smul_eq_mul,mul_one,← Nat.cast_sum,weight_sum]

include hc in
theorem rational_square (hr : CoordinateRule U D S) :
    weightMatrix h U * weightMatrix h U =
      ((unitNumber K : ℚ) - 6) • weightMatrix h U +
      ((joinValency K : ℚ) - 6) • (1 : QuotientMatrix h U) +
      (6 * (Nat.card U : ℚ)) • allEntries h U := by
  apply Matrix.ext
  intro a b
  have hw : walkPower U 2 a b = ∑ c, quotientWeight a c * quotientWeight c b := by
    rw [walkPower]
    simp only [walkPower_one]
  have he := congrArg (Nat.cast : ℕ → ℚ) (quotient_square hc hr a b)
  rw [hw] at he
  have hn : Fintype.card K - 1 = unitNumber K := rfl
  have hk : 3 * (Fintype.card K - 1 - 1) = joinValency K := rfl
  rw [hk,hn] at he
  simp only [Matrix.mul_apply,weightMatrix,allEntries,Matrix.of_apply,Matrix.smul_apply,
    Matrix.add_apply,Matrix.one_apply,smul_eq_mul,mul_one]
  push_cast at he
  by_cases e : a = b <;> simp only [e,ite_true,ite_false] at he ⊢ <;> linarith

#print axioms model_symmetric
#print axioms weight_symmetric
#print axioms constant_product
#print axioms rational_square

end Effective
end ChebyshevLocal
