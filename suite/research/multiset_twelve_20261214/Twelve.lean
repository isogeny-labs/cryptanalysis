namespace Twelve

-- The added miss charges cancel at the minimum seven-large count.
theorem shift (t : Int) : 18*t + 12*t - 15*(2*t) = 0 := by omega

-- A high misses at least one large fiber, or a low misses at least three.
theorem cover (h cost unit t : Int) (low : Bool)
    (miss : (if low then 3 else 1) ≤ h)
    (valid : (if low then unit else 0) ≤ cost + t)
    (nonneg : 0 ≤ t) :
    (if low then unit + 2*t else 0) ≤ cost + h*t := by
  have bound := Int.mul_le_mul_of_nonneg_right miss nonneg
  cases low <;> simp at * <;> omega

theorem force19 (full : Nat) (uses8 uses19 : Prop)
    (options : uses8 ∨ uses19)
    (range8 : uses8 → 9 ≤ full ∧ full ≤ 10)
    (nine : uses8 → full = 9 → False)
    (ten : uses8 → full = 10 → False) : uses19 := by
  rcases options with h | h
  · obtain ⟨lo, hi⟩ := range8 h
    have h9 : full ≠ 9 := nine h
    have h10 : full ≠ 10 := ten h
    omega
  · exact h

theorem thirteen (n full k : Nat) (lower : 12 ≤ n)
    (misses : 22 ≤ n + 2*k)
    (uses8 uses19 : Prop)
    (options : n = 12 → uses8 ∨ uses19)
    (range8 : n = 12 → uses8 → 9 ≤ full ∧ full ≤ 10)
    (eight : n = 12 → uses8 → full = 9 ∨ full = 10 → False)
    (range19 : n = 12 → uses19 → 9 ≤ full ∧ full ≤ 11)
    (nineteen : n = 12 → uses19 → full = 9 ∨ full = 10 ∨ full = 11 → False) :
    13 ≤ n ∧ 20 - k - n ≤ 2 := by
  have ne : n ≠ 12 := by
    intro eq
    have h := force19 full uses8 uses19 (options eq) (range8 eq)
      (fun u e => eight eq u (Or.inl e)) (fun u e => eight eq u (Or.inr e))
    obtain ⟨lo, hi⟩ := range19 eq h
    exact nineteen eq h (by omega)
  omega

#print axioms shift
#print axioms cover
#print axioms force19
#print axioms thirteen
end Twelve
