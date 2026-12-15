namespace DoubleGraph

-- The triangular correction map on the coefficients of positive
-- powers of the new variable. At the highest changed index the
-- correction cannot cancel, even if multiplication has a kernel.
theorem triangular {V : Type} [Zero V] [Sub V] (T : V → V)
    (mapZero : T 0 = 0) (subZero : ∀ x : V, x - 0 = x)
    (c : Nat → V) (N : Nat) (last : c N = 0)
    (vanish : ∀ i, i < N → c i - T (c (i+1)) = 0) :
    ∀ i, i ≤ N → c i = 0 := by
  induction N with
  | zero =>
    intro i hi
    have : i = 0 := by omega
    rw [this, last]
  | succ n ih =>
    have v := vanish n (Nat.lt_succ_self n)
    rw [last, mapZero, subZero] at v
    intro i hi
    by_cases eq : i = n+1
    · rw [eq, last]
    · exact ih v (fun j hj => vanish j (by omega)) i (by omega)

-- Dimension bound after subtracting independent overlap corrections.
theorem bound (rank ker current previous rest : Nat)
    (rn : rank + ker = current + previous + rest)
    (corrections : rest ≤ ker) : rank ≤ current + previous := by omega

end DoubleGraph
#print axioms DoubleGraph.triangular
#print axioms DoubleGraph.bound
