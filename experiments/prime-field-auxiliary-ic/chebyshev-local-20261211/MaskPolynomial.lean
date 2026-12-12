import MaskRatios

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

variable [Fintype K]

theorem mask_two {s : FourPerm} {p : ThreePerm} {S : EdgeSet}
    (h : realizes (edgeIndex s) p) (hs : maskStable s S) (hk : completePairs S = 2) :
    maskCount K s S =
      if pairsFixed p S then Fintype.card K-1 else Nat.gcd 2 (Fintype.card K-1) := by
  rw [← live_card,card_eq_two] at hk
  obtain ⟨i,j,hne,hp⟩ := hk
  let e := Equiv.ofBijective _ (marked_bijective (K := K) hne hp)
  let w (z : MaskClasses K S) := tick (moveClass s z.val = z.val)
  have hw (x : Kˣ) : w (e x) = tick ((if pairsFixed p S then x else x⁻¹) = x) := by
    change tick (moveClass s (markedClass S i x).val = (markedClass S i x).val) = _
    rw [marked_action h hs hne hp,← Subtype.ext_iff,(marked_bijective hne hp).1.eq_iff]
  rw [mask_switch,Nat.card_eq_fintype_card,Fintype.card_subtype]
  have hw' : (univ.filter (fun z : MaskClasses K S => moveClass s z.val = z.val)).card =
      ∑ z, w z := by
    rw [card_filter]
    apply sum_congr rfl
    intro z _
    simp [w,tick]
  rw [hw']
  rw [← Equiv.sum_comp e w]
  simp only [hw]
  by_cases hf : pairsFixed p S
  · simp [hf,tick,Fintype.card_units]
  · have hi (x : Kˣ) : x⁻¹ = x ↔ x^2 = 1 := by
      rw [eq_comm,eq_inv_iff_mul_eq_one,sq]
    simp only [ite_eq_right hf,hi]
    exact square_unit_count

def maskNumber (t : ℕ) (s : FourPerm) (p : ThreePerm) (S : EdgeSet) : ℕ :=
  if maskStable s S then
    if completePairs S ≤ 1 then 1
    else if completePairs S = 2 then (if pairsFixed p S then t else Nat.gcd 2 t)
    else matchingNumber t (matchingFixes p)
  else 0

theorem fixed_mask_formula {s : FourPerm} {p : ThreePerm}
    (h : realizes (edgeIndex s) p) (S : EdgeSet) :
    maskCount K s S = maskNumber (Fintype.card K-1) s p S := by
  unfold maskNumber
  split
  next hs =>
    split
    next hk => exact mask_small hs hk
    next hk =>
      split
      next he => exact mask_two h hs he
      next he => exact mask_full h (by omega)
  next hs => exact mask_unstable hs

open Polynomial

theorem invariant_by_masks (s : FourPerm) :
    invariantPolynomial K s = ∑ S : EdgeSet, C (maskCount K s S) * X^S.card := by
  rw [invariantPolynomial,← Fintype.sum_fiberwise
    (fun z : InvariantClasses K s => classSupport z.val)]
  apply sum_congr rfl
  intro S _
  have he (z : {z : InvariantClasses K s // classSupport z.val = S}) :
      (X : ℕ[X])^(classSupport z.val.val).card = X^S.card := by rw [z.property]
  simp only [he,sum_const,card_univ,nsmul_eq_mul,maskCount,Nat.card_eq_fintype_card]
  simp

theorem mask_polynomial {s : FourPerm} {p : ThreePerm} (h : realizes (edgeIndex s) p) :
    invariantPolynomial K s =
      ∑ S : EdgeSet, C (maskNumber (Fintype.card K-1) s p S) * X^S.card := by
  rw [invariant_by_masks]
  simp only [fixed_mask_formula h]

theorem scale_mask_polynomial {s : FourPerm} {p : ThreePerm} (h : realizes (edgeIndex s) p) :
    scaleSum K s = C ((Fintype.card K-1)^5) *
      ∑ S : EdgeSet, C (maskNumber (Fintype.card K-1) s p S) * X^S.card := by
  rw [scale_polynomial,mask_polynomial h]

#print axioms mask_two
#print axioms fixed_mask_formula
#print axioms invariant_by_masks
#print axioms mask_polynomial
#print axioms scale_mask_polynomial

end ChebyshevLocal
