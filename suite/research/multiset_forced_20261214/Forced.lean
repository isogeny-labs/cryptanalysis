namespace Forced

-- Each feature is an integer count. A branch imposes an upper or lower bound.
inductive Bound where
  | upper (feature : Nat) (limit : Int)
  | lower (feature : Nat) (limit : Int)

def Bound.holds (n : Nat → Int) : Bound → Prop
  | .upper i q => n i ≤ q
  | .lower i q => q ≤ n i

-- Nonnegative multipliers are applied with opposite signs on the two arms.
def Bound.term (n : Nat → Int) (a : Nat) : Bound → Int
  | .upper i q => (a : Int) * (n i - q)
  | .lower i q => (a : Int) * (q - n i)

theorem correction (n : Nat → Int) (a : Bound → Nat) (path : List Bound)
    (h : ∀ b ∈ path, b.holds n) :
    (path.map fun b => b.term n (a b)).sum ≤ 0 := by
  induction path with
  | nil => simp
  | cons b bs ih =>
    have hb := h b (by simp)
    have rest := ih fun c hc => h c (by simp [hc])
    have step : b.term n (a b) ≤ 0 := by
      cases b with
      | upper i q =>
        exact Int.mul_nonpos_of_nonneg_of_nonpos (Int.natCast_nonneg _) (Int.sub_nonpos_of_le hb)
      | lower i q =>
        exact Int.mul_nonpos_of_nonneg_of_nonpos (Int.natCast_nonneg _) (Int.sub_nonpos_of_le hb)
    simp only [List.map_cons, List.sum_cons]
    omega

-- At a leaf the summed row inequalities give a nonnegative actual margin.
-- The finite checker supplies a strictly negative margin at the branch limits.
inductive Refuted (n : Nat → Int) : List Bound → Prop where
  | leaf (path : List Bound) (a : Bound → Nat) (gap : Int)
      (actual : 0 ≤ gap + (path.map fun b => b.term n (a b)).sum)
      (strict : gap < 0) : Refuted n path
  | split (path : List Bound) (i : Nat) (q : Int)
      (left : Refuted n (.upper i q :: path))
      (right : Refuted n (.lower i (q+1) :: path)) : Refuted n path

theorem sound (n : Nat → Int) (path : List Bound) (tree : Refuted n path)
    (valid : ∀ b ∈ path, b.holds n) : False := by
  induction tree with
  | leaf p a gap actual strict =>
    have h := correction n a p valid
    omega
  | split p i q l r il ir =>
    by_cases h : n i ≤ q
    · apply il
      intro b hb
      rcases List.mem_cons.mp hb with h' | h'
      · subst b
        exact h
      · exact valid b h'
    · apply ir
      intro b hb
      rcases List.mem_cons.mp hb with h' | h'
      · subst b
        show q + 1 ≤ n i
        omega
      · exact valid b h'

theorem together (n : Nat → Int) (pack : List Nat) (sites : Nat → List Nat)
    (s8 : sites 8 = [57, 67, 154, 291]) (s19 : sites 19 = [67, 235, 265, 291])
    (outside : 8 ∉ pack → 19 ∉ pack → Refuted n []) :
    ∃ i ∈ pack, 67 ∈ sites i ∧ 291 ∈ sites i := by
  by_cases h : 8 ∈ pack
  · exact ⟨8, h, by rw [s8]; decide⟩
  by_cases h' : 19 ∈ pack
  · exact ⟨19, h', by rw [s19]; decide⟩
  exact False.elim (sound n [] (outside h h') (by simp))

#print axioms correction
#print axioms sound
#print axioms together
end Forced
