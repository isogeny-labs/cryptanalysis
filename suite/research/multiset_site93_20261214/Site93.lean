namespace Site93

-- Both pairs pay for the same sites, grouped differently.
theorem exchange (a b c d rest reward : Int)
    (same : a + b = c + d) (loss : rest - (c + d) < reward) :
    rest - (a + b) < reward := by
  rw [same]
  exact loss

theorem minimum (k n r : Nat) (total : k + n + r = 20)
    (misses : n + 2*r ≤ 18)
    (uses93 : Prop) (exclude : n = 22 - 2*k → ¬uses93)
    (present : uses93) : 23 ≤ n + 2*k := by
  have h : n ≠ 22 - 2*k := fun eq => exclude eq present
  omega

theorem interval (full : Nat) (lo : 8 ≤ full) (hi : full ≤ 11)
    (left : full ≠ 8) (right : full ≠ 11) : full = 9 ∨ full = 10 := by
  omega

#print axioms exchange
#print axioms minimum
#print axioms interval
end Site93
