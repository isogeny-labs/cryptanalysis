namespace Symbolic

-- In the split grid algebra the multiplication image is precisely
-- the kernel of restriction to the zeros of the multiplier.
theorem image {X K : Type} [Zero K] [Mul K] [Div K]
    (zeroMul : ∀ a : K, 0 * a = 0)
    (cancel : ∀ a b : K, a ≠ 0 → a * (b / a) = b)
    (Q f : X → K) :
    (∃ h : X → K, ∀ x, f x = Q x * h x) ↔
    (∀ x, Q x = 0 → f x = 0) := by
  constructor
  · rintro ⟨h, hmul⟩ x hx
    rw [hmul, hx, zeroMul]
  · intro hf
    refine ⟨fun x => f x / Q x, fun x => ?_⟩
    by_cases hz : Q x = 0
    · rw [hz, zeroMul]
      exact hf x hz
    · exact (cancel _ _ hz).symm

-- An ideal containing the emitted relations equals the evaluation
-- kernel when reduction is congruent and normal evaluations are injective.
theorem exactKernel {P V : Type} [Zero P] [Zero V]
    (ideal : P → Prop) (eval : P → V) (normal : P → P)
    (vanish : ∀ p, ideal p → eval p = 0)
    (congruent : ∀ p, eval (normal p) = eval p)
    (independent : ∀ p, eval (normal p) = 0 → normal p = 0)
    (division : ∀ p, normal p = 0 → ideal p) :
    ∀ p, ideal p ↔ eval p = 0 := by
  intro p
  exact ⟨vanish p, fun h => division p (independent p ((congruent p).trans h))⟩

-- Stabilization under the generators propagates a zero gain.
theorem stable {Space : Type} (W : Nat → Space) (step : Space → Space)
    (recurrence : ∀ i, W (i+1) = step (W i)) (d : Nat)
    (zeroGain : W (d+1) = W d) : ∀ k : Nat, W (d+k) = W d := by
  intro k
  induction k with
  | zero => rfl
  | succ k ih =>
    rw [Nat.add_succ, recurrence, ih, ← recurrence, zeroGain]
end Symbolic
#print axioms Symbolic.image
#print axioms Symbolic.exactKernel
#print axioms Symbolic.stable
