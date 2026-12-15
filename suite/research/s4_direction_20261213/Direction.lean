namespace Direction
variable {I K : Type} [Mul K]

def value (x : I → K) (c : K) : List I → K
  | [] => c
  | i :: l => x i * value x c l

-- The normalized pivot column is indexed by b. A word indexes the
-- commutative monomial obtained by multiplying its letters.
theorem factor (h : List I → K) (x : I → K) (b : I) (d : Nat)
    (replaceLetter : ∀ (i : I) (l : List I), (i :: l).length = d →
      h (i :: l) = x i * h (b :: l))
    (rotate : ∀ l : List I, (b :: l).length = d →
      h (b :: l) = h (l ++ [b]))
    (l : List I) (n : Nat) (size : l.length + n = d) :
    h (l ++ List.replicate n b) = value x (h (List.replicate d b)) l := by
  induction l generalizing n with
  | nil =>
    have hn : n = d := by simpa using size
    subst n
    rfl
  | cons i l ih =>
    have hs : l.length + (n+1) = d := by simp at size; omega
    have ha : (i :: (l ++ List.replicate n b)).length = d := by simp; omega
    have hb : (b :: (l ++ List.replicate n b)).length = d := ha
    change h (i :: (l ++ List.replicate n b)) = x i * value x (h (List.replicate d b)) l
    rw [replaceLetter i _ ha, rotate _ hb, List.append_assoc,
        ← List.replicate_succ', ih (n+1) hs]

theorem converse (x : I → K) (c : K) (b : I) (unit : ∀ z, x b * z = z)
    (i : I) (l : List I) :
    value x c (i :: l) = x i * value x c (b :: l) := by
  simp only [value, unit]
end Direction
#print axioms Direction.factor
#print axioms Direction.converse
