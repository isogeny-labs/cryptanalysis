namespace FourMin

theorem shift (t : Int) : 18*t + 14*t - 16*(2*t) = 0 := by omega

-- The ledger supplies the remaining count choices. The equality counts
-- misses in excess of the first two on each low serving at most six.
theorem excess (k n r high extra : Nat)
    (total : k + n + r = 20)
    (budget : n + 2*r + high + extra = 18) :
    n + 2*k = 22 + high + extra := by omega

theorem forced (k n r high extra : Nat)
    (total : k + n + r = 20)
    (budget : n + 2*r + high + extra = 18)
    (survive : (k = 4 ∧ n = 15) ∨ (k = 5 ∧ n = 13)) :
    (high = 1 ∧ extra = 0) ∨ (high = 0 ∧ extra = 1) := by
  have h := excess k n r high extra total budget
  omega

theorem requireNine (k n : Nat) (nine sixteen : Prop)
    (options : nine ∨ sixteen)
    (bound : sixteen → n + 2*k = 23)
    (outside : n + 2*k ≠ 23) : nine := by
  rcases options with h | h
  · exact h
  · exact (outside (bound h)).elim

#print axioms shift
#print axioms excess
#print axioms forced
#print axioms requireNine
end FourMin
