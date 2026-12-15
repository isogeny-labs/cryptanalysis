namespace Nine

def width (r : Nat) := (r+1)*(r+2)/2
def cubics (r : Nat) := r*(r+1)*(r+2)/6

-- Linear elimination can leave any r at most 3+k.
theorem lower (k r q : Nat) (variables : r ≤ 3+k)
    (length : 54+q ≤ width r) (span : cubics r ≤ r*q) : 9 ≤ k := by
  apply Classical.byContradiction
  intro h
  have cases : r = 0 ∨ r = 1 ∨ r = 2 ∨ r = 3 ∨ r = 4 ∨ r = 5 ∨ r = 6 ∨
      r = 7 ∨ r = 8 ∨ r = 9 ∨ r = 10 ∨ r = 11 := by omega
  rcases cases with e|e|e|e|e|e|e|e|e|e|e|e <;> subst r <;>
    simp [width, cubics] at length span <;> omega

-- Evaluate the lower bound at the first feasible dimension.
theorem margin (q : Nat) (span : cubics 12 ≤ 12*q)
    (length : 54+q ≤ width 12) :
    31 ≤ q ∧ q ≤ 37 ∧ 12*q - cubics 12 ≤ 80 := by
  simp [width, cubics] at *
  omega
end Nine
#print axioms Nine.lower
#print axioms Nine.margin
