namespace TripleGraph

-- In R[u]/(u²), multiplication by B+uL has components
-- (B x, B y + L x). A nonzero B in the domain R is sufficient.
theorem regular {R : Type} [Zero R] [Add R] [Mul R]
    (B L x y : R) (nonzero : B ≠ 0)
    (domain : ∀ a b : R, a*b = 0 → a = 0 ∨ b = 0)
    (mulZero : ∀ a : R, a * 0 = 0) (addZero : ∀ a : R, a + 0 = a)
    (first : B*x = 0) (second : B*y + L*x = 0) : x = 0 ∧ y = 0 := by
  have hx := (domain B x first).resolve_left nonzero
  rw [hx, mulZero, addZero] at second
  exact ⟨hx, (domain B y second).resolve_left nonzero⟩

-- When B vanishes, the nonzero class u annihilates the third head.
theorem exceptional {R : Type} [Zero R] [One R] [Add R] [Mul R]
    (L : R) (nz : (1 : R) ≠ 0)
    (right : ∀ a : R, a * 0 = 0) (left : ∀ a : R, 0 * a = 0)
    (addZero : ∀ a : R, a + 0 = a) :
    ((0 : R), (1 : R)) ≠ (0,0) ∧
      ((0 : R)*0, (0 : R)*1 + L*0) = ((0 : R), (0 : R)) := by
  constructor
  · intro h
    exact nz (congrArg Prod.snd h)
  · rw [right, left, right, addZero]

end TripleGraph
#print axioms TripleGraph.regular
#print axioms TripleGraph.exceptional
