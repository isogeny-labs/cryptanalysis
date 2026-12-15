namespace Selector

-- Plain and extended ranks are indexed by the number of degree layers.
-- Index zero denotes the empty space.
def capacity (H : Nat → Nat) : Nat → Nat → Nat
  | 0, d => H d
  | Nat.succ _, 0 => 0
  | k+1, d+1 => capacity H k (d+1) + capacity H k d

-- R describes any chain of extensions, not just the chosen witness.
theorem upper (H : Nat → Nat) (R : Nat → Nat → Nat)
    (base : ∀ d, R 0 d = H d)
    (empty : ∀ k, R k 0 = 0)
    (step : ∀ k d, R (k+1) (d+1) ≤ R k (d+1) + R k d) :
    ∀ k d, R k d ≤ capacity H k d := by
  intro k
  induction k with
  | zero =>
    intro d
    simp [base, capacity]
  | succ k ih =>
    intro d
    cases d with
    | zero => simp [empty, capacity]
    | succ d =>
      rw [capacity]
      exact Nat.le_trans (step k d) (Nat.add_le_add (ih (d+1)) (ih d))

theorem minimum (H : Nat → Nat) (R : Nat → Nat → Nat)
    (base : ∀ d, R 0 d = H d)
    (empty : ∀ k, R k 0 = 0)
    (step : ∀ k d, R (k+1) (d+1) ≤ R k (d+1) + R k d)
    (n d chosen actual : Nat)
    (smaller : ∀ k, k < chosen → capacity H k d < n)
    (attains : n ≤ R actual d) : chosen ≤ actual := by
  exact Nat.le_of_not_gt fun h =>
    Nat.not_lt_of_le (Nat.le_trans attains (upper H R base empty step actual d)) (smaller actual h)

-- Prefix dimension arithmetic after the pivot intersection property.
theorem gap (width pivots rank nextWidth nextPivots nextRank : Nat)
    (current : rank + pivots = width)
    (later : nextRank + nextPivots = nextWidth)
    (mono : rank ≤ nextRank) (nested : pivots ≤ nextPivots) :
    nextRank - rank = (nextWidth - width) - (nextPivots - pivots) := by omega

end Selector
#print axioms Selector.upper
#print axioms Selector.minimum
#print axioms Selector.gap
