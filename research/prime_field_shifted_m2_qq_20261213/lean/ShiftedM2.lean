/-
Shifted-m2 quadratic-quotient Horner: the two identities the method rests on.
Lean core only (no Mathlib), `grind` for the commutative-ring algebra.

(1) `residual_quadratic`: for f(x) = x^3 + a x + b and a point (xQ, yQ) with f(xQ) = yQ^2, the secant
    y = mu (x - xQ) - yQ through -Q = (xQ, -yQ) satisfies, in t = x - xQ,
      f(xQ + t) - (mu t - yQ)^2 = t * (t^2 + (3 xQ - mu^2) t + (3 xQ^2 + a + 2 mu yQ)).
    Proved over any commutative ring (so over every F_p).
(2) `pigeonhole3`, `minority_unique`: any three signs have two equal; a mixed-sign triple has a unique minority.

Gap recorded: the full theorem "shifted-m2 recovers exactly the set of all-8 relations" is the
combination of (1)-(2) with the group law on E(F_p); the elliptic-curve group law and the Horner
remainder/pseudo-GCD correctness are NOT formalized here (the bijection is checked exhaustively by the Rust suite).
-/

theorem residual_quadratic {α : Type} [Lean.Grind.CommRing α] (a b xQ yQ mu t : α)
    (hQ : xQ * xQ * xQ + a * xQ + b = yQ * yQ) :
    ((xQ + t) * (xQ + t) * (xQ + t) + a * (xQ + t) + b) - (mu * t - yQ) * (mu * t - yQ)
      = t * (t * t + (3 * xQ - mu * mu) * t + (3 * xQ * xQ + a + 2 * mu * yQ)) := by
  grind

/-- Same identity over `Int` (concrete instance, fully elaborated check). -/
theorem residual_quadratic_int (a b xQ yQ mu t : Int)
    (hQ : xQ * xQ * xQ + a * xQ + b = yQ * yQ) :
    ((xQ + t) * (xQ + t) * (xQ + t) + a * (xQ + t) + b) - (mu * t - yQ) * (mu * t - yQ)
      = t * (t * t + (3 * xQ - mu * mu) * t + (3 * xQ * xQ + a + 2 * mu * yQ)) :=
  residual_quadratic a b xQ yQ mu t hQ

/-- Pigeonhole: among three signs two coincide. -/
theorem pigeonhole3 (s : Fin 3 → Bool) :
    ∃ i j : Fin 3, i ≠ j ∧ s i = s j := by
  cases h0 : s 0 <;> cases h1 : s 1 <;> cases h2 : s 2
  · exact ⟨0, 1, by decide, by rw [h0, h1]⟩
  · exact ⟨0, 1, by decide, by rw [h0, h1]⟩
  · exact ⟨0, 2, by decide, by rw [h0, h2]⟩
  · exact ⟨1, 2, by decide, by rw [h1, h2]⟩
  · exact ⟨1, 2, by decide, by rw [h1, h2]⟩
  · exact ⟨0, 2, by decide, by rw [h0, h2]⟩
  · exact ⟨0, 1, by decide, by rw [h0, h1]⟩
  · exact ⟨0, 1, by decide, by rw [h0, h1]⟩

/-- A mixed (not all equal) sign triple `(a, b, c)` has exactly one minority position: index 0 is the
minority iff the other two agree and differ from it, and likewise for 1 and 2; exactly one holds. -/
theorem minority_unique : ∀ a b c : Bool, ¬ (a = b ∧ b = c) →
    (((b = c ∧ a ≠ b) ∨ (a = c ∧ b ≠ a) ∨ (a = b ∧ c ≠ a)) ∧
      ¬ ((b = c ∧ a ≠ b) ∧ (a = c ∧ b ≠ a)) ∧
      ¬ ((b = c ∧ a ≠ b) ∧ (a = b ∧ c ≠ a)) ∧
      ¬ ((a = c ∧ b ≠ a) ∧ (a = b ∧ c ≠ a))) := by
  decide

#print axioms residual_quadratic
#print axioms pigeonhole3
#print axioms minority_unique
