namespace AffineSpan

-- The rank of all affine multiples bounds the rank of the target slice.
theorem once (r g T Q rank : Nat)
    (rows : rank ≤ g + r*g) (complete : T + Q ≤ rank) :
    T + Q ≤ (r+1)*g := by
  rw [Nat.add_mul, Nat.one_mul]
  omega

-- Full cubic rank leaves at most r*g - T dimensions for new low rows.
theorem low (r g T rank lowRank : Nat)
    (rows : rank ≤ g + r*g) (projection : rank = T + lowRank)
    (tight : r*g = T) : lowRank ≤ g := by omega

-- A stationary first step of a dimension trace of nested subspaces
-- forces every later step to be stationary for a fixed closure map.
theorem stable (d : Nat → Nat) (start : d 1 = d 0)
    (step : ∀ i, d (i+1) = d i → d (i+2) = d (i+1)) :
    ∀ i, d i = d 0 := by
  have fixed : ∀ i, d (i+1) = d i := by
    intro i
    induction i with
    | zero => exact start
    | succ i ih => exact step i ih
  intro i
  induction i with
  | zero => rfl
  | succ i ih => exact (fixed i).trans ih

theorem obstruction (r g T Q rank : Nat) (d : Nat → Nat)
    (initial : d 0 = g) (nested : d 0 ≤ d 1)
    (rows : rank ≤ g + r*g) (projection : rank = T + d 1)
    (tight : r*g = T) (gap : g < Q)
    (step : ∀ i, d (i+1) = d i → d (i+2) = d (i+1)) :
    ∀ i, d i < Q := by
  have h := low r g T rank (d 1) rows projection tight
  have start : d 1 = d 0 := by omega
  intro i
  rw [stable d start step i, initial]
  exact gap

end AffineSpan
#print axioms AffineSpan.once
#print axioms AffineSpan.low
#print axioms AffineSpan.stable
#print axioms AffineSpan.obstruction
