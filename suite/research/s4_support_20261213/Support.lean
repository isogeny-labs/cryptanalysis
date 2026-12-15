namespace Support

-- l low pivots survive among the selected rows. Rank-nullity for
-- the projection onto the omitted coordinates gives the third premise.
theorem omissionBound (budget gap low mid dim rank : Nat)
    (count : low + mid ≤ budget)
    (products : gap ≤ mid + 3 * low)
    (restriction : low + rank ≤ dim) :
    gap + 2 * rank ≤ budget + 2 * dim := by
  omega

theorem tight (budget low mid rank : Nat)
    (count : low + mid ≤ budget) (products : 30 ≤ mid + 3 * low)
    (restriction : low + rank ≤ 9) (small : budget ≤ 13) :
    rank = 0 ∧ low = 9 := by
  have h := omissionBound budget 30 low mid 9 rank count products restriction
  omega

-- Every coordinate occurring in the kernel must remain when the
-- restriction has rank zero, expressed here by its vanishing.
theorem forced {I V K : Type} [Zero K] (coord : I → V → K)
    (excluded : I → Prop) (vanish : ∀ i, excluded i → ∀ v, coord i v = 0)
    (i : I) (used : ∃ v, coord i v ≠ 0) : ¬ excluded i := by
  obtain ⟨v, hv⟩ := used
  exact fun h => hv (vanish i h v)

end Support
#print axioms Support.omissionBound
#print axioms Support.tight
#print axioms Support.forced
