namespace AllSets

theorem restriction {A B C : Type} (slots : A → B) (res : B → C)
    (full : ∀ b, ∃ a, slots a = b) (ext : ∀ c, ∃ b, res b = c) :
    ∀ c, ∃ a, res (slots a) = c := by
  intro c
  obtain ⟨b, hb⟩ := ext c
  obtain ⟨a, ha⟩ := full b
  exact ⟨a, by rw [ha, hb]⟩

theorem diagonal {I F : Type} (z : F) (mul div : F → F → F)
    (zero : ∀ b, mul z b = z) (cancel : ∀ a b, a ≠ z → mul a (div b a) = b)
    (q f : I → F) :
    (∃ g : I → F, ∀ i, mul (q i) (g i) = f i) ↔ (∀ i, q i = z → f i = z) := by
  constructor
  · rintro ⟨g, h⟩ i hi
    rw [← h i, hi, zero]
  · intro h
    refine ⟨fun i => div (f i) (q i), ?_⟩
    intro i
    by_cases hi : q i = z
    · simp only [hi, h i hi, zero]
    · exact cancel _ _ hi

theorem ranks (n size : Nat) (small : n ≤ size) (cap : n ≤ 57) (limit : size ≤ 969) :
    684 + (969 - size) + (size - n) = 1653 - n ∧
    (1653 - n) - (57 - n) = 1596 := by omega

theorem minima (slots rows : Nat) (bound : 57 ≤ slots)
    (empty : slots * (slots + 1) / 2 ≤ rows) : 1653 ≤ rows := by
  have h : 3306 ≤ slots * (slots + 1) := Nat.mul_le_mul bound (Nat.succ_le_succ bound)
  omega

end AllSets
#print axioms AllSets.restriction
#print axioms AllSets.diagonal
#print axioms AllSets.ranks
#print axioms AllSets.minima
