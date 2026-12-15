namespace SevenFive

-- If multiplication by the independent quadratics separates tuples of
-- affine coefficients, applying it to each row of an alternating array
-- preserves all of its independent upper-triangular entries.
theorem pair_injection {r : Nat} {V W : Type}
    (neg : V → V) (zero : V) (mul : (Fin r → V) → W)
    (inj : ∀ x y, mul x = mul y → x = y)
    (a b : Fin r → Fin r → V)
    (eqn : ∀ i, mul (fun j => if i < j then a i j else if j < i then neg (a j i) else zero) =
                mul (fun j => if i < j then b i j else if j < i then neg (b j i) else zero)) :
    ∀ i j : Fin r, i < j → a i j = b i j := by
  intro i j h
  have e := congrFun (inj _ _ (eqn i)) j
  simpa [h] using e

-- r quadratic rows among k, with no affine rows, and eight independent
-- dependencies per pair. All remaining rows contribute at most 36.
theorem minimum (m k r b : Nat)
    (profile : (b = 0 ∧ 398 ≤ m) ∨ (b = 1 ∧ m = 413) ∨ (9 ≤ b ∧ 428 ≤ m))
    (number : r ≤ k) (flag : r ≤ b)
    (cover : m + 8*(r*(r-1)/2) ≤ 116*r + 36*(k-r)) :
    (if b = 0 then 12 else if b = 1 then 10 else 5) ≤ k := by
  by_cases four : r = 4
  · subst r
    split <;> first | omega | split <;> omega
  · split <;> first | omega | split <;> omega

-- With four quadratics even a fifth row of degree four is insufficient.
theorem four_quadratics (m : Nat) (large : 428 ≤ m) :
    4*116 + 8 < m + 8*(4*3/2) := by omega

theorem exact_degree (filled : Nat → Prop) (persist : ∀ d e, d ≤ e → filled d → filled e)
    (miss : ¬ filled 4) (hit : filled 5) :
    filled 5 ∧ ∀ d, filled d → 5 ≤ d := by
  refine ⟨hit, ?_⟩
  intro d h
  apply Classical.byContradiction
  intro small
  exact miss (persist d 4 (by omega) h)

end SevenFive

#print axioms SevenFive.pair_injection
#print axioms SevenFive.minimum
#print axioms SevenFive.four_quadratics
#print axioms SevenFive.exact_degree
