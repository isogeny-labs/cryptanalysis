import QuotientSquare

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

def joinValency (K : Type*) [Fintype K] := 3 * (Fintype.card K - 1 - 1)

theorem weight_sum (a : TargetBlock h U) :
    ∑ c : TargetBlock h U, quotientWeight a c = joinValency K :=
  row_sum U a.out

theorem weighted_step (a b : TargetBlock h U) (t s : ℕ) :
    ∑ c : TargetBlock h U, quotientWeight a c * (s * walkPower U t c b) =
      s * walkPower U (t+1) a b := by
  rw [walkPower,mul_sum]
  exact sum_congr rfl fun _ _ => mul_left_comm _ _ _

include hc in
theorem walk_recurrence (hr : CoordinateRule U D S) (t : ℕ) (a b : TargetBlock h U) :
    walkPower U (t+2) a b + 6 * walkPower U (t+1) a b + 6 * walkPower U t a b =
      joinValency K * walkPower U t a b +
        (Fintype.card K - 1) * walkPower U (t+1) a b +
        6 * Nat.card U * joinValency K ^ t := by
  induction t generalizing a with
  | zero =>
    rw [pow_zero,mul_one,walkPower_one]
    exact quotient_square hc hr a b
  | succ t ih =>
    have he := sum_congr (s₁ := (univ : Finset (TargetBlock h U))) rfl
      (fun c _ => congrArg (quotientWeight a c * ·) (ih c))
    simp only [mul_add,sum_add_distrib,weighted_step] at he
    rw [← sum_mul,weight_sum] at he
    rw [pow_succ,← mul_assoc,mul_comm _ (joinValency K)]
    exact he

def WalkLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :=
  (∀ b : TargetBlock h U, ∀ t x,
    Nat.card (EndingWalk b t x) = walkPower U t (targetOf U x) b) ∧
  ∀ t, ∀ a b : TargetBlock h U,
    walkPower U (t+2) a b + 6 * walkPower U (t+1) a b + 6 * walkPower U t a b =
      joinValency K * walkPower U t a b +
        (Fintype.card K - 1) * walkPower U (t+1) a b +
        6 * Nat.card U * joinValency K ^ t

include hc in
theorem small_walk_law (D : Subgroup Kˣ) : WalkLaw h (smallBlock D) :=
  ⟨walk_count hc (small_rule D),walk_recurrence hc (small_rule D)⟩

include hc in
theorem large_walk_law (D : Subgroup Kˣ) : WalkLaw h (largeBlock D) :=
  ⟨walk_count hc (large_rule D),walk_recurrence hc (large_rule D)⟩

#print axioms weight_sum
#print axioms weighted_step
#print axioms walk_recurrence
#print axioms small_walk_law
#print axioms large_walk_law

end Effective
end ChebyshevLocal
