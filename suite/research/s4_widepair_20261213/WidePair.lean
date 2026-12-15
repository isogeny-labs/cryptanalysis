namespace WidePair

-- The kernel rows lift arbitrary plain relations through any fixed section.
theorem liftSpan {V P : Type} [Add V] [Sub V]
    (collect : V → P) (lift : P → V) (rows : V → Prop) (plain : P → Prop)
    (sound : ∀ v, rows v → plain (collect v))
    (liftRows : ∀ p, plain p → rows (lift p))
    (kernel : ∀ v, rows (v - lift (collect v)))
    (closed : ∀ x y, rows x → rows y → rows (x+y))
    (cancel : ∀ x y : V, x-y+y=x) (v : V) :
    rows v ↔ plain (collect v) := by
  refine ⟨sound v, ?_⟩
  intro h
  have hr := closed _ _ (kernel v) (liftRows _ h)
  rw [cancel] at hr
  exact hr

-- A square evaluation isomorphism on the full zero set suffices for
-- simultaneous interpolation on any subset with an extension operator.
theorem restrictEval {V X Y : Type} (ev : V → X) (res : X → Y)
    (full : ∀ x, ∃ v, ev v = x) (extend : ∀ y, ∃ x, res x = y)
    (y : Y) : ∃ v, res (ev v) = y := by
  obtain ⟨x,hx⟩ := extend y
  obtain ⟨v,hv⟩ := full x
  exact ⟨v, by rw [hv,hx]⟩

-- At a given axis factor each target into the earlier-axis prefix and
-- a product. Replacing its parent modulo the previous layer is harmless.
theorem ordered {V : Type} [Add V] (shift : V → V)
    (newRows old visited : V → Prop)
    (linear : ∀ a b, shift (a+b) = shift a + shift b)
    (closed : ∀ a b, newRows a → newRows b → newRows (a+b))
    (base : ∀ a, old a → newRows (shift a))
    (inserted : ∀ b, visited b → newRows (shift b))
    (target : V)
    (splitTarget : ∃ u a b, newRows u ∧ old a ∧ visited b ∧ target = u + shift (a+b)) :
    newRows target := by
  obtain ⟨u,a,b,hu,ha,hb,h⟩ := splitTarget
  rw [h,linear]
  exact closed _ _ hu (closed _ _ (base a ha) (inserted b hb))

theorem minima (slots rows : Nat) (bound : 57 ≤ slots)
    (full : slots*(slots+1)/2 ≤ rows+10) :
    53 ≤ slots-4 ∧ 1643 ≤ rows := by
  have h : 3306 ≤ slots*(slots+1) := Nat.mul_le_mul bound (Nat.succ_le_succ bound)
  omega

theorem degreeGap (n : Nat) (bound : n ≤ 57) :
    286 < 364-n ∧ 364 < 455-n := by omega

end WidePair
#print axioms WidePair.liftSpan
#print axioms WidePair.restrictEval
#print axioms WidePair.ordered
#print axioms WidePair.minima
#print axioms WidePair.degreeGap
