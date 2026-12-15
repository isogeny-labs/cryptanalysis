namespace FullInterval

theorem inner (f : Nat) (initial : 7 ≤ f ∧ f ≤ 12)
    (seven : f ≠ 7) (eight : f ≠ 8) (twelve : f ≠ 12) :
    9 ≤ f ∧ f ≤ 11 := by omega

theorem five (f : Nat) (initial : 5 ≤ f ∧ f ≤ 11)
    (excluded : f ≠ 5) : 6 ≤ f ∧ f ≤ 11 := by omega

-- With K common lows and n seven-large lows, the remaining lows each
-- miss at least two large fibers. At an endpoint there is one spare miss.
theorem extreme (k n f r h e : Nat)
    (counts : (k = 4 ∧ (n = 14 ∨ n = 15)) ∨ k = 5)
    (four : k = 4 → n = 14 → 9 ≤ f ∧ f ≤ 11)
    (more : k = 5 → 6 ≤ f ∧ f ≤ 11)
    (total : k + n + r = 20) (budget : n + 2*r + h + e = 18)
    (edge : f = 5 ∨ f = 12) :
    k = 4 ∧ n = 15 ∧ r = 1 ∧ h + e = 1 := by
  rcases counts with ⟨hk, hn⟩ | hk
  · rcases hn with hn | hn
    · have b := four hk hn
      omega
    · omega
  · have b := more hk
    omega

#print axioms inner
#print axioms five
#print axioms extreme
end FullInterval
