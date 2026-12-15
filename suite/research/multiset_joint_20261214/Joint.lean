namespace Joint

-- The two pairs exchange one membership on fiber 10.
def first (x : Nat) := [33, 186, 1, 131, x]
def second (y : Nat) := [115, 86, 196, 268, y]

theorem exchange (cost : Nat → Int) (x y : Nat) :
    ((first x ++ second y).map cost).sum =
    ((first y ++ second x).map cost).sum := by
  simp [first, second]
  omega

-- A common row contributes one fee, a fixed charge for missing every
-- small fiber, and the sum of the large membership prices of its sites.
def debit (fixed : Int) (cost : Nat → Int) (rows : List (List Nat)) :=
  (rows.map fun r => fixed + (r.map cost).sum).sum

theorem transfer (fixed : Int) (cost : Nat → Int) (x y : Nat)
    (rest : List (List Nat)) (available : Int)
    (h : available - debit fixed cost (first x :: second y :: rest) < 0) :
    available - debit fixed cost (first y :: second x :: rest) < 0 := by
  have e := exchange cost x y
  simp only [List.map_append, List.sum_append] at e
  simp only [debit, List.map_cons, List.sum_cons] at h ⊢
  omega

-- The only exceptions in the parent ledger are the two exchanged pairs
-- with either choice of the common row that contains sites 67 and 291.
theorem mandatory (possible : List Nat → Prop)
    (swap : ∀ t, possible (7 :: 14 :: t) → possible (6 :: 15 :: t))
    (excluded : ∀ b, b = 8 ∨ b = 19 → ¬possible [6, 15, 9, b])
    (pack : List Nat) (ok : possible pack)
    (parent : 17 ∉ pack → ∃ b, (b = 8 ∨ b = 19) ∧
      (pack = [6, 15, 9, b] ∨ pack = [7, 14, 9, b])) :
    17 ∈ pack := by
  by_cases h : 17 ∈ pack
  · exact h
  obtain ⟨b, hb, rfl | rfl⟩ := parent h
  · exact False.elim (excluded b hb ok)
  · exact False.elim (excluded b hb (swap _ ok))

#print axioms exchange
#print axioms transfer
#print axioms mandatory
end Joint
