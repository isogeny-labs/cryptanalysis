namespace GridFloor

-- Pointwise multiplication in a split grid algebra.
theorem image {X K : Type} [Zero K] [Mul K] [Div K]
    (zeroMul : ∀ a : K, 0 * a = 0)
    (cancel : ∀ a b : K, a ≠ 0 → a * (b / a) = b)
    (q f : X → K) :
    (∃ p : X → K, ∀ x, f x = q x * p x) ↔
    (∀ x, q x = 0 → f x = 0) := by
  constructor
  · rintro ⟨p, hp⟩ x hx
    rw [hp, hx, zeroMul]
  · intro vanishes
    refine ⟨fun x => f x / q x, ?_⟩
    intro x
    by_cases h : q x = 0
    · rw [h, zeroMul, vanishes x h]
    · exact (cancel (q x) (f x) h).symm

-- Equality of consecutive evaluation spaces propagates under multiplication
-- by the variables. Every function in the union then occurs by degree d.
theorem saturation {F : Type} (occurs : Nat → F → Prop) (d : Nat)
    (grow : ∀ i j, i ≤ j → ∀ f, occurs i f → occurs j f)
    (advance : ∀ i, (∀ f, occurs (i+1) f → occurs i f) →
      ∀ f, occurs (i+2) f → occurs (i+1) f)
    (stop : ∀ f, occurs (d+1) f → occurs d f)
    (exhaust : ∀ f, ∃ n, occurs n f) :
    ∀ f, occurs d f := by
  have step : ∀ n, ∀ f, occurs (d+n+1) f → occurs (d+n) f := by
    intro n
    induction n with
    | zero => exact stop
    | succ n ih => exact advance (d+n) ih
  have down : ∀ n, ∀ f, occurs (d+n) f → occurs d f := by
    intro n
    induction n with
    | zero => exact fun _ h => h
    | succ n ih => exact fun f h => ih f (step n f h)
  intro f
  obtain ⟨n,hn⟩ := exhaust f
  exact down n f (grow n (d+n) (by omega) f hn)

end GridFloor
#print axioms GridFloor.image
#print axioms GridFloor.saturation
