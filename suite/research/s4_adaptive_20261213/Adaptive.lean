namespace Adaptive

-- Inductive linear combinations, stated without a library dependency.
inductive Span {K V : Type} (add : V → V → V) (smul : K → V → V)
    (gen : V → Prop) : V → Prop where
  | generator {x} : gen x → Span add smul gen x
  | sum {x y} : Span add smul gen x → Span add smul gen y →
      Span add smul gen (add x y)
  | scale (a : K) {x} : Span add smul gen x → Span add smul gen (smul a x)

variable {K V M : Type} (add : V → V → V) (smul : K → V → V)

-- Multiplication of an earlier combination by any common monomial
-- stays an earlier combination in the shifted order.
theorem prune (before : M → M → Prop) (shift : M → M)
    (preserve : ∀ i j, before i j → before (shift i) (shift j))
    (row : M → V) (T : V → V)
    (compat : ∀ i, T (row i) = row (shift i))
    (linearAdd : ∀ x y, T (add x y) = add (T x) (T y))
    (linearScale : ∀ a x, T (smul a x) = smul a (T x))
    (m : M) (dep : Span add smul (fun x => ∃ i, before i m ∧ row i = x) (row m)) :
    Span add smul (fun x => ∃ i, before i (shift m) ∧ row i = x) (row (shift m)) := by
  have transport : ∀ x, Span add smul (fun y => ∃ i, before i m ∧ row i = y) x →
      Span add smul (fun y => ∃ i, before i (shift m) ∧ row i = y) (T x) := by
    intro x hx
    induction hx with
    | generator h =>
      obtain ⟨i, hi, rfl⟩ := h
      exact .generator ⟨shift i, preserve i m hi, (compat i).symm⟩
    | sum _ _ ih jh =>
      rw [linearAdd]
      exact .sum ih jh
    | scale a _ ih =>
      rw [linearScale]
      exact .scale a ih
  rw [← compat]
  exact transport _ dep

-- The shifted normalized row and the true child have the same
-- membership in every subspace containing the correction term.
theorem replaceRow (sub : V → V → V) (S : V → Prop)
    (plus : ∀ x y, S x → S y → S (add x y))
    (minus : ∀ x y, S x → S y → S (sub x y))
    (scale : ∀ a x, S x → S (smul a x))
    (a b : K) (x y e : V) (he : S e)
    (forward : y = add (smul a x) e)
    (undo : smul b (sub (add (smul a x) e) e) = x) :
    S y ↔ S x := by
  constructor
  · intro hy
    rw [forward] at hy
    have h := scale b _ (minus _ _ hy he)
    rwa [undo] at h
  · intro hx
    rw [forward]
    exact plus _ _ (scale a _ hx) he

-- Once two successive filtered spans agree, the recurrence forces
-- every later span, including the complete grid image, to agree.
theorem stop {A : Type} (W : Nat → A) (nextSpace : A → A)
    (step : ∀ i, W (i+1) = nextSpace (W i)) (d : Nat)
    (flat : W (d+1) = W d) : ∀ k, W (d+k) = W d := by
  intro k
  induction k with
  | zero => rfl
  | succ k ih => rw [Nat.add_succ, step, ih, ← step, flat]
end Adaptive
#print axioms Adaptive.prune
#print axioms Adaptive.replaceRow
#print axioms Adaptive.stop
