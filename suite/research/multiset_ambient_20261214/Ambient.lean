namespace Ambient

def cubic (v : Nat) := (v+1)*(v+2)*(v+3)/6

theorem width (a : Nat) (span : 455 ≤ cubic (3+a)) : 9 ≤ a := by
  apply Classical.byContradiction
  intro h
  have m := Nat.mul_le_mul
    (Nat.mul_le_mul (show 3+a+1 ≤ 12 by omega) (show 3+a+2 ≤ 13 by omega))
    (show 3+a+3 ≤ 14 by omega)
  unfold cubic at span
  omega

-- With auxiliary degree d, words containing at most two auxiliaries
-- are in filtration degree at most 2*d+1 for d positive.
theorem degree (d : Nat)
    (capacity : 455 ≤ cubic (2*d+1) + 165) : 5 ≤ d := by
  apply Classical.byContradiction
  intro h
  have m := Nat.mul_le_mul
    (Nat.mul_le_mul (show 2*d+1+1 ≤ 10 by omega) (show 2*d+1+2 ≤ 11 by omega))
    (show 2*d+1+3 ≤ 12 by omega)
  unfold cubic at capacity
  omega

-- Polynomial congruence modulo the common rules is detected by evaluation.
theorem detects {P N V : Type} (rel : P → P → Prop)
    (sym : ∀ x y, rel x y → rel y x)
    (trans : ∀ x y z, rel x y → rel y z → rel x z)
    (ev : P → V) (sound : ∀ x y, rel x y → ev x = ev y)
    (incl : N → P) (reduce : ∀ x, ∃ a, rel x (incl a))
    (indep : ∀ a b, ev (incl a) = ev (incl b) → a = b)
    (x y : P) : rel x y ↔ ev x = ev y := by
  refine ⟨sound x y, ?_⟩
  intro h
  obtain ⟨a, ha⟩ := reduce x
  obtain ⟨b, hb⟩ := reduce y
  have e := indep a b ((sound x _ ha).symm.trans (h.trans (sound y _ hb)))
  subst b
  exact trans _ _ _ ha (sym _ _ hb)

-- Vanishing after restriction is exactly being a multiple modulo the common rules.
theorem impose {P I K : Type} [Mul P] [Mul K] [Zero K] [Div K]
    (ev : P → I → K) (onto : ∀ y, ∃ x, ev x = y)
    (mul : ∀ x y i, ev (x*y) i = ev x i * ev y i)
    (vanish : ∀ a : K, a * 0 = 0)
    (divide : ∀ a b : K, b ≠ 0 → (a / b) * b = a)
    (rel : P → P → Prop) (detect : ∀ x y, rel x y ↔ ev x = ev y)
    (p q : P) :
    (∀ i, ev q i = 0 → ev p i = 0) ↔ ∃ r, rel p (r*q) := by
  constructor
  · intro h
    obtain ⟨r, hr⟩ := onto (fun i => ev p i / ev q i)
    refine ⟨r, (detect _ _).mpr ?_⟩
    funext i
    rw [mul, hr]
    by_cases z : ev q i = 0
    · rw [z, vanish, h i z]
    · exact (divide _ _ z).symm
  · rintro ⟨r, hr⟩ i hi
    rw [(detect _ _).mp hr, mul, hi, vanish]

end Ambient

#print axioms Ambient.width
#print axioms Ambient.degree
#print axioms Ambient.detects
#print axioms Ambient.impose
