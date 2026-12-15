namespace Seven

-- Columns are ordered so that each next prefix appends its new words.
variable {A : Type} (rk : List A → Nat)

theorem growth (one : ∀ l x, rk (l ++ [x]) ≤ rk l + 1)
    (old extra : List A) : rk (old ++ extra) ≤ rk old + extra.length := by
  induction extra generalizing old with
  | nil => simp
  | cons x xs ih =>
    have h := ih (old ++ [x])
    rw [List.append_assoc] at h
    simp only [List.singleton_append] at h
    have step := one old x
    rw [List.length_cons]
    omega

theorem inherited (one : ∀ l x, rk (l ++ [x]) ≤ rk l + 1)
    (old extra : List A) (n : Nat) (full : rk (old ++ extra) = n) :
    old.length + n ≤ rk old + (old ++ extra).length := by
  have g := growth rk one old extra
  rw [List.length_append]
  omega

theorem square (one : ∀ l x, rk (l ++ [x]) ≤ rk l + 1)
    (zero : rk [] = 0) (old extra : List A)
    (cols : (old ++ extra).length = 55) (full : rk (old ++ extra) = 55) :
    rk old = old.length := by
  have h := inherited rk one old extra 55 full
  have g := growth rk one [] old
  rw [List.nil_append,zero] at g
  omega

theorem fifth (one : ∀ l x, rk (l ++ [x]) ≤ rk l + 1)
    (old extra : List A) (init : old.length = 28)
    (cols : (old ++ extra).length = 45) (full : rk (old ++ extra) = 42) :
    25 ≤ rk old := by
  have h := inherited rk one old extra 42 full
  omega

end Seven
#print axioms Seven.growth
#print axioms Seven.inherited
#print axioms Seven.square
#print axioms Seven.fifth
