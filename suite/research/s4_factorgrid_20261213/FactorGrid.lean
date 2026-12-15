namespace FactorGrid

-- A diagonal linear operator on a product. A preimage can be chosen blockwise.
theorem productImage {I : Type} {A : I → Type} (q : ∀ i, A i → A i) (v : ∀ i, A i) :
    (∃ u : ∀ i, A i, ∀ i, q i (u i) = v i) ↔ ∀ i, ∃ x, q i x = v i := by
  constructor
  · rintro ⟨u,h⟩ i
    exact ⟨u i,h i⟩
  · intro h
    exact ⟨fun i => Classical.choose (h i), fun i => Classical.choose_spec (h i)⟩

-- In a transitive orbit a compatible family is determined by the representative.
theorem representative {I A : Type} (base : I) (transport : I → A → A)
    (x y : I → A) (hx : ∀ i, x i = transport i (x base))
    (hy : ∀ i, y i = transport i (y base)) (same : x base = y base) : x = y := by
  funext i
  exact (hx i).trans ((congrArg (transport i) same).trans (hy i).symm)

-- Stabilizer invariance removes the choice of representative permutation.
theorem independent {A : Type} (f g inv : A → A)
    (right : ∀ a, g (inv a) = a) (x : A) (fixed : inv (f x) = x) : f x = g x := by
  exact (right (f x)).symm.trans (congrArg g fixed)

theorem bound (a b c : Nat) (ha : a ≤ 2) (hb : b ≤ 2) (hc : c ≤ 3) :
    a*b*c ≤ 12 :=
  Nat.mul_le_mul (Nat.mul_le_mul ha hb) hc

end FactorGrid
#print axioms FactorGrid.productImage
#print axioms FactorGrid.representative
#print axioms FactorGrid.independent
#print axioms FactorGrid.bound
