namespace Degree

variable {A : Type} (F : Nat → A → Prop) (mul : A → A → A)

-- Elements of F i have representatives in the old variables of degree ≤ i.
theorem productBound
    (filtered : ∀ i j x y, F i x → F j y → F (i+j) (mul x y))
    (e : Nat) (ys : List A) (low : ∀ y ∈ ys, F e y)
    (k : Nat) (v : A) (fv : F k v) :
    F (k + ys.length * e) (ys.foldl mul v) := by
  induction ys generalizing k v with
  | nil => simpa using fv
  | cons y ys ih =>
    have f := filtered k e v y fv (low y (by simp))
    have h := ih (fun z hz => low z (List.mem_cons_of_mem _ hz)) (k+e) (mul v y) f
    rw [List.length_cons, List.foldl_cons, Nat.succ_mul]
    rw [show k + (ys.length * e + e) = k + e + ys.length * e by omega]
    exact h

-- A coefficient below either cutoff gives a product in the old filtration
-- or in a strictly shorter auxiliary block within the same total budget.
theorem absorb
    (mono : ∀ i j x, i ≤ j → F i x → F j x)
    (filtered : ∀ i j x y, F i x → F j y → F (i+j) (mul x y))
    (L s e k : Nat) (v y : A) (ys : List A)
    (fv : F k v) (low : ∀ z ∈ (y :: ys), F e z)
    (cutoff : k + (y :: ys).length * e ≤ s ∨ k + e + ys.length ≤ L) :
    F s ((y :: ys).foldl mul v) ∨
    ∃ w, F (L - ys.length) w ∧ (y :: ys).foldl mul v = ys.foldl mul w := by
  rcases cutoff with h | h
  · exact Or.inl (mono _ _ _ h (productBound F mul filtered e _ low k v fv))
  · have hy := low y (by simp)
    exact Or.inr ⟨mul v y, mono (k+e) (L - ys.length) _ (by omega) (filtered k e v y fv hy), rfl⟩

-- Telescope a list of incremental rank bounds.
def growth : Nat → List Nat → List Nat → Prop
  | _, [], [] => True
  | r, u :: us, b :: bs => u ≤ r + b ∧ growth u us bs
  | _, _, _ => False

theorem sumBound (r : Nat) (us bs : List Nat) (h : growth r us bs) :
    us.getLastD r ≤ r + bs.sum := by
  induction us generalizing r bs with
  | nil => simp
  | cons u us ih =>
    cases bs with
    | nil => simp [growth] at h
    | cons b bs =>
      rw [growth] at h
      have g := ih u bs h.2
      have step : (u :: us).getLastD r = us.getLastD u := by
        cases us <;> simp [List.getLastD]
      rw [step, List.sum_cons]
      have hu := h.1
      omega

end Degree
#print axioms Degree.productBound
#print axioms Degree.absorb
#print axioms Degree.sumBound
