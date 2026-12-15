namespace SevenCuts

-- Pointwise division on the support of q characterizes its principal ideal.
theorem principal {S K : Type} (zero : K) (mul div : K → K → K)
    (cancel : ∀ x y, x ≠ zero → mul x (div y x) = y)
    (absorb : ∀ y, mul zero y = zero) (q y : S → K) :
    (∃ b : S → K, ∀ s, mul (q s) (b s) = y s) ↔
    (∀ s, q s = zero → y s = zero) := by
  constructor
  · rintro ⟨b,h⟩ s hs
    rw [← h s, hs, absorb]
  · intro h
    refine ⟨fun s => div (y s) (q s), ?_⟩
    intro s
    by_cases hs : q s = zero
    · rw [hs, absorb, h s hs]
    · exact cancel _ _ hs

def capacity (k q : Nat) : Nat := 116*k + 164*min k q

-- Even if quadratic equations are dependent, they contribute at most
-- one 280-dimensional product block per independent direction.
theorem bound (m k q a r base : Nat) (count : a ≤ k)
    (directions : r ≤ a) (flag : r ≤ q)
    (cover : m ≤ base + 280*r + 116*(k-a)) :
    m ≤ base + capacity k q := by
  unfold capacity
  omega

theorem sharp (m k q base n : Nat) (pos : 0 < n)
    (small : base + capacity (n-1) q < m)
    (cover : m ≤ base + capacity k q) : n ≤ k := by
  unfold capacity at *
  omega

theorem cases_bound (m k q : Nat)
    (cases : (q = 0 ∧ 398 ≤ m) ∨ (q = 1 ∧ m = 413) ∨ (9 ≤ q ∧ 428 ≤ m))
    (cover : m ≤ capacity k q) :
    (if q = 0 then 4 else if q = 1 then 3 else 2) ≤ k := by
  unfold capacity at cover
  split <;> first | omega | split <;> omega

end SevenCuts

#print axioms SevenCuts.principal
#print axioms SevenCuts.bound
#print axioms SevenCuts.sharp
#print axioms SevenCuts.cases_bound
