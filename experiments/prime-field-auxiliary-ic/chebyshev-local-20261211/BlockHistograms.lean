import RowIndicators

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

variable [Fintype K] {g : ℕ}

def externalCount (U : Subgroup ↥(productTriples K)) (x : OrientedLift K h) (k : ℕ) :=
  ∑ b : TargetBlock h U, externalFlag x k b

theorem external_card (U : Subgroup ↥(productTriples K)) (x : OrientedLift K h) (k : ℕ) :
    externalCount U x k =
      (univ.filter (fun b : TargetBlock h U => targetOf U x ≠ b ∧ rowDegree x b = k)).card := by
  simp only [externalCount,externalFlag,sum_boole,Nat.cast_id]

def RowHistogram (U : Subgroup ↥(productTriples K)) (D : Subgroup Kˣ)
    (x : OrientedLift K h) (g : ℕ) :=
  Fintype.card (TargetBlock h U) = D.index^2 / g ∧
  externalCount U x (3 * Nat.card D) = g - 1 ∧
  externalCount U x (Nat.card D) = 3 * (D.index - g) ∧
  externalCount U x 0 = D.index^2 / g - g - 3 * (D.index - g)

include hc in
theorem row_histogram (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2)
    (x : OrientedLift K h) : RowHistogram U D x g := by
  have ht := target_order hc hu
  have hs : ∑ b : TargetBlock h U, sourceFlag x b = 1 := by simp [sourceFlag]
  have hg : ∑ b : TargetBlock h U, coarseFlag S x b = g := coarse_count hc hr hu x
  have ha := sum_congr (s₁ := (univ : Finset (TargetBlock h U))) rfl
    (fun b _ => (row_indicators hc hr x b).1)
  have hb := sum_congr (s₁ := (univ : Finset (TargetBlock h U))) rfl
    (fun b _ => (row_indicators hc hr x b).2.1)
  have hc' := sum_congr (s₁ := (univ : Finset (TargetBlock h U))) rfl
    (fun b _ => (row_indicators hc hr x b).2.2)
  rw [sum_add_distrib,hs,hg] at ha
  rw [sum_add_distrib,sum_add_distrib,hg,sum_const,card_univ,smul_eq_mul,mul_one,ht] at hb
  rw [sum_add_distrib,row_sum,← mul_sum,hs,mul_one,← sum_mul,sum_add_distrib,
    ← mul_sum,hg] at hc'
  have hp : 0 < Fintype.card K - 1 := by
    rw [← Fintype.card_units]
    exact Fintype.card_pos
  have hd : 0 < Nat.card D := Nat.card_pos
  have hm : 3 * g + externalCount U x (Nat.card D) = 3 * D.index := by
    apply Nat.eq_of_mul_eq_mul_right hd
    rw [externalCount,← hc',mul_assoc,unit_index]
    omega
  unfold externalCount at hm
  refine ⟨ht,?_,?_,?_⟩ <;> unfold externalCount <;> omega

include hc in
theorem small_histogram (D : Subgroup Kˣ) (x : OrientedLift K h) :
    RowHistogram (smallBlock D) D x 1 :=
  row_histogram hc (small_rule D) (by rw [one_mul,small_order]) x

include hc in
theorem large_histogram (D : Subgroup Kˣ) (x : OrientedLift K h) :
    RowHistogram (largeBlock D) D x (Nat.gcd D.index 3) :=
  row_histogram hc (large_rule D) (large_order D) x

#print axioms external_card
#print axioms row_histogram
#print axioms small_histogram
#print axioms large_histogram

end Effective
end ChebyshevLocal
