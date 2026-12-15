namespace Actions

-- Parent indices of the degree-ordered monomial basis always go backwards.
-- The same recurrence computes every multiplication operator from its unit row.
theorem propagate {R : Type} (one y : R) (mul : R → R → R)
    (identity : mul one y = y)
    (exchange : ∀ b x, mul (mul b x) y = mul (mul b y) x)
    (basis row gen : Nat → R) (parent : Nat → Nat) (n : Nat)
    (first : basis 0 = one) (start : row 0 = y)
    (older : ∀ i, i+1 < n → parent i < i+1)
    (extend : ∀ i, i+1 < n → basis (i+1) = mul (basis (parent i)) (gen i))
    (transition : ∀ i, i+1 < n → row (i+1) = mul (row (parent i)) (gen i)) :
    ∀ i, i < n → row i = mul (basis i) y := by
  intro i
  induction i using Nat.strongRecOn with
  | ind i ih =>
    intro hi
    cases i with
    | zero => rw [start, first, identity]
    | succ j =>
      have h := older j hi
      rw [transition j hi, extend j hi, exchange, ih (parent j) h (by omega)]

-- The kernel of restriction to the zero set of g is the image of g.
theorem principal {X K : Type} (zero : K) (mul : K → K → K)
    (absorb : ∀ b, mul zero b = zero)
    (solve : ∀ a, a ≠ zero → ∀ b, ∃ c, mul a c = b)
    (g v : X → K) :
    (∃ c : X → K, ∀ x, v x = mul (g x) (c x)) ↔
      (∀ x, g x = zero → v x = zero) := by
  constructor
  · rintro ⟨c, hc⟩ x hx
    rw [hc, hx, absorb]
  · intro hv
    have parts : ∀ x, ∃ b, v x = mul (g x) b := by
      intro x
      by_cases h : g x = zero
      · exact ⟨zero, by rw [hv x h, h, absorb]⟩
      · obtain ⟨b, hb⟩ := solve (g x) h (v x)
        exact ⟨b, hb.symm⟩
    exact ⟨fun x => Classical.choose (parts x), fun x => Classical.choose_spec (parts x)⟩

-- Failure at a-1 excludes all smaller auxiliary counts by monotonicity.
theorem tight (capacity : Nat → Nat) (possible : Nat → Prop) (n a : Nat)
    (mono : ∀ i j, i ≤ j → capacity i ≤ capacity j)
    (necessary : ∀ b, possible b → n ≤ capacity b)
    (fail : a = 0 ∨ capacity (a-1) < n) (found : possible a) :
    possible a ∧ ∀ b, possible b → a ≤ b := by
  refine ⟨found, ?_⟩
  intro b hb
  by_cases h : a ≤ b
  · exact h
  · have m := mono b (a-1) (by omega)
    have p := necessary b hb
    omega

end Actions
#print axioms Actions.propagate
#print axioms Actions.principal
#print axioms Actions.tight
