import Higher

/-! Concrete examples in the actual localized quotient at depth three. -/
noncomputable section
namespace ChebyshevLocal
open MvPolynomial TrivSqZeroExt
local instance : Fact (Nat.Prime 7) := ⟨by decide⟩

abbrev local7 (p : Pol (ZMod 7)) :=
  Module.rank (ZMod 7) (LocalQuot (membership 3 point7) p)

theorem example_from_layers (p : Pol (ZMod 7)) (q : Six (ZMod 7)) (c : Four (ZMod 7))
    (d : ZMod 7) (h : layers (ev (ZMod 7) (Equiv.refl Idx) p) = (0,0,q,c,d)) :
    local7 p = ↑(higherDim q c d) := by
  unfold local7 LocalQuot
  rw [local_squares _ p (translated_factor (K := ZMod 7) (by decide) 3 point7
    (by intro i; fin_cases i <;> decide) (by intro i; fin_cases i <;> decide))]
  exact (box_rank p (Equiv.refl Idx)).trans (congrArg Nat.cast (higher_nullity _ _ _ _ h))

def complementaryPairs : Six (ZMod 7) := ![1,0,0,0,0,1]

theorem complementary_rank : Module.finrank (ZMod 7) (plane complementaryPairs) = 4 := by
  have h : plane complementaryPairs = ⊤ := by
    apply LinearMap.range_eq_top.mpr
    intro v
    refine ⟨![v 1,v 0,v 3,v 2],?_⟩
    funext i
    fin_cases i <;> simp [middle,complementaryPairs]
  rw [h, finrank_top]
  simp [Four,Idx,Module.finrank_fintype_fun_eq_card]

theorem quadratic7 : local7 (X 0*X 1 + X 2*X 3) = 10 := by
  rw [example_from_layers _ complementaryPairs 0 0]
  · have h : complementaryPairs ≠ 0 := by
      intro e
      have he : (1 : ZMod 7) = 0 := congrFun e 0
      exact one_ne_zero he
    simp [higherDim,h,complementary_rank]
  · refine Prod.ext ?_ (Prod.ext ?_ (Prod.ext ?_ (Prod.ext ?_ ?_)))
    all_goals try funext i; fin_cases i
    all_goals simp [layers, ev, atom, fst_mul, complementaryPairs]

theorem cubic7 : local7 (X 1*X 2*X 3) = 14 := by
  rw [example_from_layers _ 0 ![1,0,0,0] 0]
  · have h : (![1,0,0,0] : Four (ZMod 7)) ≠ 0 := by
      intro e
      have he : (1 : ZMod 7) = 0 := congrFun e 0
      exact one_ne_zero he
    simp [higherDim,h]
  · refine Prod.ext ?_ (Prod.ext ?_ (Prod.ext ?_ (Prod.ext ?_ ?_)))
    all_goals try funext i; fin_cases i
    all_goals simp [layers,ev,atom,fst_mul]

theorem quartic7 : local7 (X 0*X 1*X 2*X 3) = 15 := by
  rw [example_from_layers _ 0 0 1]
  · simp [higherDim]
  · refine Prod.ext ?_ (Prod.ext ?_ (Prod.ext ?_ (Prod.ext ?_ ?_)))
    all_goals try funext i; fin_cases i
    all_goals simp [layers,ev,atom,fst_mul]

set_option maxHeartbeats 500000 in
theorem repeated7 : local7 (X 0 ^ 2 * X 1 * X 2 * X 3) = 16 := by
  rw [example_from_layers _ 0 0 0]
  · simp [higherDim]
  · refine Prod.ext ?_ (Prod.ext ?_ (Prod.ext ?_ (Prod.ext ?_ ?_)))
    all_goals try funext i; fin_cases i
    all_goals simp [layers,ev,atom,sq]

#print axioms example_from_layers
#print axioms complementary_rank
#print axioms quadratic7
#print axioms cubic7
#print axioms quartic7
#print axioms repeated7

end ChebyshevLocal
