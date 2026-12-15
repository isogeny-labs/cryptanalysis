namespace Exchange

-- At a fixed set of sites, adding any multiple of an evaluation
-- dependency preserves the entire target, including its nonzero heights.
inductive Move {P K : Type} (addMultiple : P → K → P → P)
    (kernel : P → Prop) : P → P → Prop where
  | start (p : P) : Move addMultiple kernel p p
  | update {p q : P} (k : K) (v : P) (hv : kernel v)
      (prev : Move addMultiple kernel p q) :
      Move addMultiple kernel p (addMultiple q k v)

theorem preserves {P K Site Value : Type} (addMultiple : P → K → P → P)
    (eval : P → Site → Value) (zero : Value)
    (linear : ∀ q k v x, eval v x = zero → eval (addMultiple q k v) x = eval q x)
    {p q : P}
    (moves : Move addMultiple (fun v => ∀ x, eval v x = zero) p q) :
    ∀ x, eval q x = eval p x := by
  induction moves with
  | start => intro x; rfl
  | update k v hv _ ih =>
    intro x
    exact (linear _ k v x (hv x)).trans (ih x)

theorem degree_needed {P V : Type} (small : P → Prop) (evaluate : P → V)
    (inSpan : V → Prop) (span : ∀ p, small p → inSpan (evaluate p))
    (target : V) (outside : ¬ inSpan target)
    (p : P) (realizes : evaluate p = target) : ¬ small p := by
  intro h
  exact outside (realizes ▸ span p h : inSpan target)

end Exchange

#print axioms Exchange.preserves
#print axioms Exchange.degree_needed
