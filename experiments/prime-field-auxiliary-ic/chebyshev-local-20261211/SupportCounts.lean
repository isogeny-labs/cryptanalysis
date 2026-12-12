import SupportSwap

namespace ChebyshevLocal
variable {K : Type*} [Field K] [DecidableEq K]

open Finset

theorem actual_tests (h₂ : (2 : K) ≠ 0) (q : Six K) (c : Four K) (d : K) :
    (lineTest (pivotProd q) (sideProds q) ↔ couplingOp q c d ^ 2 = 0) ∧
    (detTest (pivotProd q) (sideProds q) ↔ midRank q < 4) := by
  constructor
  · exact (coupling_powers h₂ _ _ _).1.symm
  · have he : detTest (pivotProd q) (sideProds q) ↔ discriminant q = 0 := by
      unfold detTest pivotProd sideProds conic discriminant
      dsimp only
      ring_nf
    rw [he]
    by_cases hq : q = 0
    · simp [hq, midRank_zero, discriminant]
    rw [midRank, middle_criterion h₂ q hq]
    split_ifs <;> simp_all

theorem swap_operators (h₂ : (2 : K) ≠ 0) (q : Six K) (c : Four K) (d : K) :
    (couplingOp (swapSix q) c d ^ 2 = 0 ↔ midRank q < 4) ∧
    (midRank (swapSix q) < 4 ↔ couplingOp q c d ^ 2 = 0) ∧
    (swapSix q = q ↔ (couplingOp q c d ^ 2 = 0 ↔ midRank q < 4)) := by
  obtain ⟨hp,hd⟩ := actual_tests h₂ q c d
  obtain ⟨hp',hd'⟩ := actual_tests h₂ (swapSix q) c d
  rw [← hp, ← hd, ← hp', ← hd']
  exact ⟨(swap_tests h₂ q).1,(swap_tests h₂ q).2,swap_fixed h₂ q⟩

def positions (q : Six K) := univ.filter (fun i => q i ≠ 0)

theorem positions_swap (h₂ : (2 : K) ≠ 0) (q : Six K) :
    positions (swapSix q) = positions q := by
  ext i
  simp [positions, swap_support h₂]

def swapEquiv (h₂ : (2 : K) ≠ 0) : Six K ≃ Six K where
  toFun := swapSix
  invFun := swapSix
  left_inv := swap_involutive h₂
  right_inv := swap_involutive h₂

-- This equivalence makes sense even over infinite fields.
def supportEquiv (h₂ : (2 : K) ≠ 0) (S : Finset (Fin 6)) (c : Four K) (d : K) :
    {q : Six K // positions q = S ∧ couplingOp q c d ^ 2 = 0} ≃
    {q : Six K // positions q = S ∧ midRank q < 4} where
  toFun q := ⟨swapSix q, (positions_swap h₂ q).trans q.property.1,
    (swap_operators h₂ q c d).2.1.mpr q.property.2⟩
  invFun q := ⟨swapSix q, (positions_swap h₂ q).trans q.property.1,
    (swap_operators h₂ q c d).1.mpr q.property.2⟩
  left_inv q := Subtype.ext (swap_involutive h₂ q)
  right_inv q := Subtype.ext (swap_involutive h₂ q)

variable [Fintype K]

theorem restricted_counts (h₂ : (2 : K) ≠ 0) (c : Four K) (d : K)
    (P : Six K → Prop) (hp : ∀ q, P (swapSix q) ↔ P q) :
    tally (fun q : Six K => P q ∧ couplingOp q c d ^ 2 = 0) =
    tally (fun q : Six K => P q ∧ midRank q < 4) := by
  unfold tally
  rw [← Equiv.sum_comp (swapEquiv h₂) (fun q : Six K => tick (P q ∧ couplingOp q c d ^ 2 = 0))]
  apply sum_congr rfl
  intro q _
  change tick (P (swapSix q) ∧ couplingOp (swapSix q) c d ^ 2 = 0) = _
  rw [hp, (swap_operators h₂ q c d).1]

theorem support_counts (hQ : Odd (Fintype.card K)) (S : Finset (Fin 6)) (c : Four K) (d : K) :
    tally (fun q : Six K => positions q = S ∧ couplingOp q c d ^ 2 = 0) =
    tally (fun q : Six K => positions q = S ∧ midRank q < 4) :=
  restricted_counts (odd_two hQ) c d (fun q => positions q = S)
    (fun q => by rw [positions_swap (odd_two hQ)])

theorem frozen_counts (hQ : Odd (Fintype.card K)) (S : Finset (Fin 6)) (c : Four K) (d : K)
    (a b e f : K) :
    let P := fun q : Six K => positions q = S ∧ (q 0,q 1,q 2,q 4) = (a,b,e,f)
    tally (fun q : Six K => P q ∧ couplingOp q c d ^ 2 = 0) =
    tally (fun q : Six K => P q ∧ midRank q < 4) := by
  apply restricted_counts (odd_two hQ)
  intro q
  rw [positions_swap (odd_two hQ)]
  rfl

#print axioms actual_tests
#print axioms swap_operators
#print axioms positions_swap
#print axioms restricted_counts
#print axioms support_counts
#print axioms frozen_counts

end ChebyshevLocal
