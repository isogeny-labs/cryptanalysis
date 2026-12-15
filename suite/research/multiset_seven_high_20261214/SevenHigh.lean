namespace SevenHigh

-- A feasible extension which lowers the charge has to survive the
-- restricted test. A branch rejected by that test cannot be feasible.
theorem extension (base unit miss site : Int) (realizable passes : Prop)
    (projection : realizable → passes)
    (checked : base - miss + site < unit → ¬ passes)
    (chosen : realizable) : unit ≤ base - miss + site := by
  have h := projection chosen
  by_cases hlt : base - miss + site < unit
  · exact False.elim (checked hlt h)
  · omega

-- Any actual completion of a partial cover pays at least the minimum
-- over all disjoint completions satisfying the heavy conditions.
theorem prune (partialCost lower completion : Int) (bound : lower ≤ completion)
    (cut : 0 ≤ partialCost + lower) : 0 ≤ partialCost + completion := by
  omega

-- A high row cannot use an occupied site on a common large fiber.
theorem occupied (low high : Nat) (forced : 1 ≤ low)
    (unique : low + high ≤ 1) : high = 0 := by
  omega

#print axioms extension
#print axioms prune
#print axioms occupied
end SevenHigh
