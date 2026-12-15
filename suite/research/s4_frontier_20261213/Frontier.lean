namespace Frontier

-- Degree of a monomial obtainable from leaves of degree at most one.
inductive Product : Nat → Nat → Prop where
  | leaf (d : Nat) (h : d ≤ 1) : Product 0 d
  | pair {t a b : Nat} : Product t a → Product t b → Product (t+1) (a+b)

theorem depth (t d : Nat) : Product t d ↔ d ≤ 2^t := by
  induction t generalizing d with
  | zero =>
    constructor
    · intro h
      cases h with
      | leaf _ h => simpa using h
    · intro h
      exact Product.leaf _ (by simpa using h)
  | succ t ih =>
    rw [Nat.pow_succ]
    constructor
    · intro h
      cases h with
      | pair ha hb =>
        have lh := (ih _).mp ha
        have rh := (ih _).mp hb
        omega
    · intro h
      have left : Product t (d/2) := (ih _).mpr (by omega)
      have right : Product t (d-d/2) := (ih _).mpr (by omega)
      have eq := Product.pair left right
      rwa [show d/2 + (d-d/2) = d by omega] at eq

theorem size (r : Nat → Nat) (growth : ∀ i, r (i+1) ≤ r i + 1)
    (k n : Nat) (full : n ≤ r k) : n - r 0 ≤ k := by
  have upper : ∀ j, r j ≤ r 0 + j := by
    intro j
    induction j with
    | zero => simp
    | succ j ih =>
      have := growth j
      omega
  have := upper k
  omega

end Frontier
#print axioms Frontier.depth
#print axioms Frontier.size
