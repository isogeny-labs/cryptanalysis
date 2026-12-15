namespace FilteredReduction

-- A coalescing projection with a chosen section. Membership in the
-- original span follows from duplicate relations plus lifted rows.
theorem coalesce {V W : Type} [Add V] [Sub V]
    (project : V → W) (lift : W → V) (rows : V → Prop) (small : W → Prop)
    (sound : ∀ v, rows v → small (project v))
    (liftRows : ∀ w, small w → rows (lift w))
    (duplicates : ∀ v, rows (v - lift (project v)))
    (closed : ∀ a b, rows a → rows b → rows (a + b))
    (cancel : ∀ a b : V, a - b + b = a) (v : V) :
    rows v ↔ small (project v) := by
  constructor
  · exact sound v
  · intro h
    have hs := closed _ _ (duplicates v) (liftRows _ h)
    rw [cancel] at hs
    exact hs

-- A low reduction is certified once its difference belongs to the ideal.
-- A shift of that error and the local border reduction telescope.
theorem extendForm {V : Type} [Add V] [Sub V]
    (ideal : V → Prop) (shift : V → V)
    (closed : ∀ a b, ideal a → ideal b → ideal (a + b))
    (stable : ∀ a, ideal a → ideal (shift a))
    (linear : ∀ a b, shift (a - b) = shift a - shift b)
    (telescope : ∀ a b c : V, (a - b) + (b - c) = a - c)
    (v representative next : V)
    (prior : ideal (v - representative))
    (border : ideal (shift representative - next)) :
    ideal (shift v - next) := by
  have h := stable _ prior
  rw [linear] at h
  have step := closed _ _ h border
  rw [telescope] at step
  exact step

-- If the free columns evaluate independently, the normal-form map
-- has exactly the same equivalence classes as the full row quotient.
theorem quotient {V N W : Type} (eval : V → W) (basis : N → W)
    (nf : V → N) (equiv : V → V → Prop)
    (complete : ∀ v w, equiv v w ↔ eval v = eval w)
    (correct : ∀ v, basis (nf v) = eval v)
    (independent : ∀ a b, basis a = basis b → a = b)
    (v w : V) : equiv v w ↔ nf v = nf w := by
  rw [complete, ← correct v, ← correct w]
  exact ⟨independent _ _, congrArg basis⟩

end FilteredReduction

#print axioms FilteredReduction.coalesce
#print axioms FilteredReduction.extendForm
#print axioms FilteredReduction.quotient
