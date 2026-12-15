namespace Associators

-- In the associative quotient these three table entries force the output to vanish.
theorem recover {A : Type} (mul : A → A → A) (o : A)
    (assoc : ∀ a b c, mul (mul a b) c = mul a (mul b c))
    (zero : ∀ a, mul a o = o)
    (x y v z : A) (sq : mul x x = v) (mixed : mul x y = o)
    (next : mul v y = z) : z = o := by
  rw [← next, ← sq, assoc, mixed, zero]

-- For cubic row closure, any difference between two reductions is a consequence.
theorem cycle {A I : Type} (mul : A → A → A) (o : A) (R : A → A → Prop)
    (diamond : ∀ a b c, R (mul (mul a b) c) (mul a (mul b c)))
    (zero : ∀ a, mul a o = o)
    (z : I → A) (s : I → I) (onto : ∀ i, ∃ j, s j = i)
    (sq : ∀ i, mul (z i) (z i) = z (s i))
    (mixed : ∀ i, mul (z i) (z (s i)) = o) :
    ∀ i, R (z i) o := by
  intro i
  obtain ⟨j, rfl⟩ := onto i
  obtain ⟨k, rfl⟩ := onto j
  have h := diamond (z k) (z k) (z (s k))
  rw [sq, sq, mixed, zero] at h
  exact h

theorem unitCase {A : Type} (mul : A → A → A) (o e x y : A) (R : A → A → Prop)
    (diamond : ∀ a b c, R (mul (mul a b) c) (mul a (mul b c)))
    (zero : ∀ a, mul a o = o) (xx : mul x x = y) (xy : mul x y = o)
    (yy : mul y y = e) : R e o := by
  have h := diamond x x y
  rw [xx, yy, xy, zero] at h
  exact h

theorem single {A : Type} (mul : A → A → A) (o y z : A) (R : A → A → Prop)
    (diamond : ∀ a b c, R (mul (mul a b) c) (mul a (mul b c)))
    (zero : ∀ a, mul a o = o) (mixed : mul y z = o)
    (adjusted : mul (mul y y) z = z) : R z o := by
  have h := diamond y y z
  rw [adjusted, mixed, zero] at h
  exact h

end Associators
#print axioms Associators.recover
#print axioms Associators.cycle
#print axioms Associators.unitCase
#print axioms Associators.single
