namespace Eight

-- Each independent new filtered row is assigned a capacity. The full
-- pool is ordered from largest capacity to smallest.
theorem sumBound (capacity chosen : Nat → Nat)
    (descending : ∀ i j, i ≤ j → capacity j ≤ capacity i)
    (ordered : ∀ i, i ≤ chosen i) (n : Nat) :
    ((List.range n).map (fun i => capacity (chosen i))).sum ≤
      ((List.range n).map capacity).sum := by
  induction n with
  | zero => exact Nat.le_refl _
  | succ n ih =>
    simp only [List.range_succ, List.map_append, List.sum_append,
      List.map_cons, List.map_nil, List.sum_cons, List.sum_nil, Nat.add_zero]
    exact Nat.add_le_add ih (descending n (chosen n) (ordered n))

-- If there are no new pivots below degree six, the degree-eight products
-- have respective capacities six, three and one.
theorem four (six seven eight budget : Nat)
    (count : six + seven + eight ≤ budget)
    (cover : 21 ≤ 6*six + 3*seven + eight) :
    4 ≤ budget ∧ (budget = 4 → 3 ≤ six) := by
  omega

theorem scarcity (six seven eight available budget : Nat)
    (count : six + seven + eight ≤ budget) (limit : six ≤ available)
    (cover : 21 ≤ 6*six + 3*seven + eight) :
    7 ≤ budget + available := by
  omega

end Eight
#print axioms Eight.sumBound
#print axioms Eight.four
#print axioms Eight.scarcity
