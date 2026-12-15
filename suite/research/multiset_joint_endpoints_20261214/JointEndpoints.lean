namespace JointEndpoints

-- A fixed count allows either sign of its charge. Only the split varies.
theorem split (base price limit count : Int)
    (arm : (count ≤ limit ∧ 0 ≤ price) ∨ (limit ≤ count ∧ price ≤ 0))
    (loss : base + limit * price < 0) : base + count * price < 0 := by
  rcases arm with ⟨h, p⟩ | ⟨h, p⟩
  · have link := Int.mul_le_mul_of_nonneg_right h p
    omega
  · have link := Int.mul_le_mul_of_nonneg_right h (show 0 ≤ -price by omega)
    simp only [Int.mul_neg] at link
    omega

theorem endpoint (full lo : Nat) (lower : lo ≤ full)
    (excluded : full = lo → False) : lo + 1 ≤ full := by
  have ne : full ≠ lo := excluded
  omega

theorem twoFamilies (i full : Nat) (index : i = 0 ∨ i = 1)
    (lower : 7 ≤ full)
    (first : i = 0 → full = 7 → False)
    (second : i = 1 → full = 7 → False) : 8 ≤ full := by
  apply endpoint full 7 lower
  rcases index with h | h
  · exact first h
  · exact second h

#print axioms split
#print axioms endpoint
#print axioms twoFamilies
end JointEndpoints
