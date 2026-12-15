namespace Projection

-- A pair of lossless child codes is lossless for the concatenated restriction.
theorem pairCode {A B U V : Type} (l : A → U) (r : B → V)
    (hl : ∀ x y, l x = l y → x = y) (hr : ∀ x y, r x = r y → x = y)
    (a c : A) (b d : B) (h : (l a, r b) = (l c, r d)) : (a,b) = (c,d) := by
  have ha := hl a c (congrArg Prod.fst h)
  have hb := hr b d (congrArg Prod.snd h)
  rw [ha,hb]

variable {A F : Type}

def total (add : A → A → A) (z : A) : List A → A
  | [] => z
  | x :: xs => add x (total add z xs)

theorem merge (add : A → A → A) (z : A) (unit : ∀ x, add z x = x)
    (assoc : ∀ x y w, add (add x y) w = add x (add y w)) (xs ys : List A) :
    total add z (xs ++ ys) = add (total add z xs) (total add z ys) := by
  induction xs with
  | nil => exact (unit _).symm
  | cons x xs ih => rw [List.cons_append, total, ih, total, assoc]

-- Includes repeated terms and empty sums, with any coefficients.
theorem beforeAssembly (add : A → A → A) (z : A) (scale : F → A → A) (p : A → A)
    (zero : p z = z) (linear : ∀ x y, p (add x y) = add (p x) (p y))
    (hom : ∀ a x, p (scale a x) = scale a (p x)) (ts : List (F × A)) :
    p (total add z (ts.map fun t => scale t.1 t.2)) =
        total add z (ts.map fun t => scale t.1 (p t.2)) := by
  induction ts with
  | nil => exact zero
  | cons t ts ih =>
    simp only [List.map_cons, total, linear, hom, ih]

end Projection
#print axioms Projection.pairCode
#print axioms Projection.merge
#print axioms Projection.beforeAssembly
