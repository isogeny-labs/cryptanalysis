import InverseDiagonal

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

variable (hq : 5 ≤ Fintype.card K)

variable (hg : g = 1 ∨ g = Nat.gcd D.index 3)

def positiveExternal (a : TargetBlock h U) :=
  (univ.filter (fun b => a ≠ b ∧ 0 < walkInverse h U a b)).card

def externalTotal (L g : ℕ) :=
  g - 1 + if 3 ≤ L / g then 3*(L-g) else 0

include hc hr hu hq in
theorem positive_external_flag (a b : TargetBlock h U) :
    (if a ≠ b ∧ 0 < walkInverse h U a b then 1 else 0) =
      externalFlag a.out (3 * Nat.card D) b +
      (if 3 ≤ D.index / g then 1 else 0) * externalFlag a.out (Nat.card D) b := by
  have ht : targetOf U a.out = a := Quotient.out_eq a
  have hw : rowDegree a.out b = quotientWeight a b := rfl
  simp only [externalFlag,ht,hw]
  by_cases he : a = b
  · subst b
    simp
  have hd : 0 < Nat.card D := Nat.card_pos
  have hh : 3 * Nat.card D ≠ Nat.card D := by omega
  rcases external_weight_cases hc hr he with hz|hs|ht'
  · have hn := (zero_weight_negative hq he hz).not_gt
    have h0 : 0 ≠ 3 * Nat.card D := by omega
    simp only [hz,hn,h0,hd.ne,and_false,ite_false,mul_zero,add_zero]
  · have hp := (single_weight_signs hc hr hu hq he hs).2.2
    simp only [ne_eq,he,not_false_eq_true,hs,hp,hh.symm,true_and,ite_false,ite_true,zero_add,mul_one]
  · have hp := triple_weight_positive hr hu hq he ht'
    simp only [ne_eq,he,not_false_eq_true,ht',hp,hh,true_and,ite_false,ite_true,mul_zero,add_zero]

include hc hr hu hq in
theorem positive_external_count (a : TargetBlock h U) :
    positiveExternal a = externalTotal D.index g := by
  have he := sum_congr (s₁ := (univ : Finset (TargetBlock h U))) rfl
    (fun b _ => positive_external_flag hc hr hu hq a b)
  rw [sum_add_distrib,← mul_sum] at he
  have ht := row_histogram hc hr hu a.out
  have h3 := ht.2.1
  have h1 := ht.2.2.1
  unfold externalCount at h3 h1
  rw [h3,h1,sum_boole,Nat.cast_id] at he
  rw [positiveExternal,he,externalTotal]
  split <;> simp

#print axioms positive_external_flag
#print axioms positive_external_count

end Effective
end ChebyshevLocal
