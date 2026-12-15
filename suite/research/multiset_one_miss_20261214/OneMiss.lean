namespace OneMiss

theorem splitMiss (n r h e : Nat) (budget : n + 2*r + h + e = 18)
    (one : n + 2*r + 1 = 18) :
    (h = 1 ∧ e = 0) ∨ (h = 0 ∧ e = 1) := by omega

theorem lowCount (h e hits : Nat) (count : hits + 2 + e = 8)
    (one : h + e = 1) : (h = 1 ∧ hits = 6) ∨ (h = 0 ∧ hits = 5) := by omega

theorem interval (f h e : Nat) (initial : 5 ≤ f ∧ f ≤ 12)
    (edge : f = 5 ∨ f = 12 → h + e = 1)
    (high : h = 1 → e = 0 → f ≠ 5 ∧ f ≠ 12)
    (low : h = 0 → e = 1 → f ≠ 5 ∧ f ≠ 12) :
    6 ≤ f ∧ f ≤ 11 := by
  by_cases ex : f = 5 ∨ f = 12
  · have one := edge ex
    by_cases hh : h = 1
    · have b := high hh (by omega)
      omega
    · have b := low (by omega) (by omega)
      omega
  · omega

#print axioms splitMiss
#print axioms lowCount
#print axioms interval
end OneMiss
