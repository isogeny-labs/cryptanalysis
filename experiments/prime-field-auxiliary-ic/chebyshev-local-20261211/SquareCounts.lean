import SquareParameters

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def liftTable (t : ℕ) : Fin 5 → ℕ :=
  let g := Nat.gcd 2 t
  ![g^4,t*g^2,t^2*g,0,0]

theorem no_square_params (s : FourPerm) (h : s*s ≠ 1) :
    IsEmpty (SquareParams K s) := ⟨fun z => h z.property.1⟩

variable [Fintype K]

theorem parameter_counts (j : Fin 5) :
    Nat.card (SquareParams K (cycleRep j)) = liftTable (Fintype.card K-1) j := by
  fin_cases j
  · change Nat.card (SquareParams K (cycleRep 0)) = liftTable (Fintype.card K-1) 0
    rw [Nat.card_congr (identityLifts K).symm]
    simp only [Nat.card_prod,signs_card]
    change _ = Nat.gcd 2 (Fintype.card K-1)^4
    ring
  · change Nat.card (SquareParams K (cycleRep 1)) = liftTable (Fintype.card K-1) 1
    rw [Nat.card_congr (singleLifts K).symm]
    simp only [Nat.card_prod,signs_card,Nat.card_units,Nat.card_eq_fintype_card (α := K)]
    change _ = (Fintype.card K-1)*Nat.gcd 2 (Fintype.card K-1)^2
    ring
  · change Nat.card (SquareParams K (cycleRep 2)) = liftTable (Fintype.card K-1) 2
    rw [Nat.card_congr (doubleLifts K).symm]
    simp only [Nat.card_prod,signs_card,Nat.card_units,Nat.card_eq_fintype_card (α := K)]
    change _ = (Fintype.card K-1)^2*Nat.gcd 2 (Fintype.card K-1)
    ring
  · let _ := no_square_params (K := K) (cycleRep 3) (by
      intro h
      exact (by decide +kernel : (cycleRep 3 * cycleRep 3) 1 ≠ (1 : FourPerm) 1)
        (DFunLike.congr_fun h 1))
    change Nat.card (SquareParams K (cycleRep 3)) = 0
    simp [Nat.card_eq_fintype_card]
  · let _ := no_square_params (K := K) (cycleRep 4) (by
      intro h
      exact (by decide +kernel : (cycleRep 4 * cycleRep 4) 0 ≠ (1 : FourPerm) 0)
        (DFunLike.congr_fun h 0))
    change Nat.card (SquareParams K (cycleRep 4)) = 0
    simp [Nat.card_eq_fintype_card]

theorem square_fiber_count (h : H) :
    Nat.card (SquareFiber K h) = liftTable (Fintype.card K-1) (vertexRow h.val) := by
  rw [square_row,parameter_counts]

local instance effectiveFintype : Fintype (Effective H K) :=
  Fintype.ofEquiv _ (splitCoords H K).symm

def vertexMultiplicity (H : Subgroup FourPerm) (i : Fin 5) :=
  Nat.card {h : H // vertexRow h.val = i}

theorem square_total (H : Subgroup FourPerm) :
    Nat.card {x : Effective H K // x^2 = 1} =
      ∑ j, vertexMultiplicity H j * liftTable (Fintype.card K-1) j := by
  let f : {x : Effective H K // x^2 = 1} → H := fun x => projection H K x.val
  have he (h : H) : Nat.card {x // f x = h} = Nat.card (SquareFiber K h) := by
    apply Nat.card_congr
    exact {
      toFun := fun x => ⟨x.val.val,x.property,x.val.property⟩
      invFun := fun x => ⟨⟨x.val,x.property.2⟩,x.property.1⟩
      left_inv := fun _ => rfl
      right_inv := fun _ => rfl }
  have hs := Fintype.sum_fiberwise f (fun _ => (1 : ℕ))
  simp only [sum_const,card_univ,smul_eq_mul,mul_one,← Nat.card_eq_fintype_card,
    he,square_fiber_count] at hs
  rw [← hs,← Fintype.sum_fiberwise (fun h : H => vertexRow h.val)]
  apply sum_congr rfl
  intro i _
  have hr (h : {h : H // vertexRow h.val = i}) : vertexRow h.val.val = i := h.property
  simp only [hr,sum_const,card_univ,smul_eq_mul,vertexMultiplicity,Nat.card_eq_fintype_card]

omit [Fintype K] in
theorem order_two_iff (x : Effective H K) : orderOf x = 2 ↔ x^2 = 1 ∧ x ≠ 1 := by
  constructor
  · intro h
    refine ⟨h ▸ pow_orderOf_eq_one x,?_⟩
    rintro rfl
    simp at h
  · rintro ⟨he,hn⟩
    exact orderOf_eq_prime he hn

theorem involution_total (H : Subgroup FourPerm) :
    Nat.card {x : Effective H K // orderOf x = 2} =
      (∑ j, vertexMultiplicity H j * liftTable (Fintype.card K-1) j) - 1 := by
  rw [← square_total (K := K)]
  have hd : Nat.card {x : Effective H K // x^2 = 1} =
      Nat.card {x : Effective H K // x = 1} +
        Nat.card {x : Effective H K // orderOf x = 2} := by
    rw [← disjoint_count _ _ (fun x h ho => ((order_two_iff x).mp ho).2 h)]
    apply Nat.card_congr
    apply Equiv.subtypeEquivRight
    intro x
    rw [order_two_iff]
    by_cases hx : x = 1 <;> simp [hx]
  rw [hd]
  simp [Nat.card_eq_fintype_card]

#print axioms no_square_params
#print axioms parameter_counts
#print axioms square_fiber_count
#print axioms square_total
#print axioms order_two_iff
#print axioms involution_total

end Effective
end ChebyshevLocal
