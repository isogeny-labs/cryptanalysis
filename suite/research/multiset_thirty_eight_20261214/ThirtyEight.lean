namespace ThirtyEight

theorem upper (degrees : List Nat)
    (cap : ∀ d ∈ degrees, d = 9 ∨ d = 10)
    (total : degrees.length = 57) (low : degrees.count 9 = 19) :
    degrees.count 10 = 38 := by
  have split : degrees.count 9 + degrees.count 10 = degrees.length := by
    clear total low
    induction degrees with
    | nil => rfl
    | cons d ds ih =>
      have h := ih (fun e he => cap e (List.mem_cons_of_mem d he))
      rcases cap d (by simp) with hd | hd <;> subst d <;> simp <;> omega
  omega

theorem misses (common seven rest excess high : Nat)
    (low : common + seven + rest = 19)
    (budget : seven + 2*rest + excess + high = 18) :
    common ≥ 1 ∧ (common = 1 → seven = 18 ∧ rest = 0 ∧ high = 0) := by omega

theorem cost (nine ten decode equations : Nat)
    (a : nine = 2447) (b : ten = 7045)
    (c : decode = 1658) (d : equations = 15005) :
    nine + ten + decode + equations + 41 = 26196 := by omega

#print axioms upper
#print axioms misses
#print axioms cost
end ThirtyEight
