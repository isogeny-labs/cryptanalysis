namespace GridGenerators

-- Kernel dimensions through the last two cutoffs and rank on the
-- associated graded layer imply the sharp number of fresh rows.
theorem minimum (old heads lift top fresh : Nat)
    (projection : lift = old + top) (inside : lift ≤ old + heads)
    (cover : old + heads ≤ lift + fresh) :
    heads - top ≤ fresh ∧ lift + (heads - top) = old + heads := by
  omega

theorem nullities (width prev old top pure : Nat)
    (oldLayer : prev ≤ old) (bound : top ≤ width * prev)
    (projected : top ≤ pure) (pureBound : pure ≤ width * old) :
    (width+1)*old - (old+top) = width*(old-prev) + (width*prev-top) ∧
    (width+1)*old - (old+top) = (width*old-pure) + (pure-top) := by
  have h := Nat.mul_le_mul_left width oldLayer
  rw [Nat.add_mul, Nat.one_mul, Nat.mul_sub]
  omega

def capped (t : Nat) : List Nat → Nat
  | [] => 0
  | x :: xs => min t x + capped t xs

def heavy (t : Nat) : List Nat → Nat
  | [] => 0
  | x :: xs => (if t < x then 1 else 0) + heavy t xs

theorem layer (xs : List Nat) (t : Nat) :
    capped (t+1) xs = capped t xs + heavy t xs := by
  induction xs with
  | nil => rfl
  | cons x xs ih =>
    simp only [capped, heavy, ih]
    split <;> omega

-- For a minimum basis, greedy saturation among weights ≤ t implies
-- at most as many retained rows above t as in any competitor.
theorem support (chosen other : List Nat)
    (dominates : ∀ t, heavy t chosen ≤ heavy t other) (limit : Nat) :
    capped limit chosen ≤ capped limit other := by
  induction limit with
  | zero =>
    have zero : ∀ xs, capped 0 xs = 0 := by
      intro xs
      induction xs with
      | nil => rfl
      | cons x xs ih => simp [capped, ih]
    rw [zero, zero]
    exact Nat.le_refl _
  | succ t ih =>
    rw [layer, layer]
    exact Nat.add_le_add ih (dominates t)

end GridGenerators

#print axioms GridGenerators.minimum
#print axioms GridGenerators.nullities
#print axioms GridGenerators.layer
#print axioms GridGenerators.support
