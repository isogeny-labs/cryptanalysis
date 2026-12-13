module

public import Mathlib.Algebra.Group.Hom.Basic
public import Mathlib.Tactic.Abel
public import Mathlib.Tactic.Linarith
public import Mathlib.Tactic.Ring

/-! Correcting evaluation columns on complete slices and residual rows.
The additive groups model coefficient spaces and the two evaluation spaces.
No invertibility is assumed on a rectangular prefix. -/
@[expose] public section
namespace GridPeel

variable {A B S U : Type} [AddCommGroup A] [AddCommGroup B]
    [AddCommGroup S] [AddCommGroup U]

/-- A is the space of earlier slice standards, B the other earlier columns.
Subtract the known slice coefficients f from the latter and from the query.
The corrected query belongs to the prefix iff its residual evaluation does. -/
theorem prefixDecision (s : A →+ S) (u : A →+ U) (inj : Function.Injective s)
    (f : B →+ A) (v : B →+ U) (x : A) (y : U) :
    (∃ a b, s a + s (f b) = s x ∧ u a + (u (f b) + v b) = u x + y) ↔
      ∃ b, v b = y := by
  constructor
  · rintro ⟨a,b,hs,hu⟩
    have he : a + f b = x := inj (by rw [map_add, hs])
    rw [← add_assoc, ← map_add, he] at hu
    exact ⟨b, add_left_cancel hu⟩
  · rintro ⟨b,hb⟩
    refine ⟨x - f b,b,?_,?_⟩
    · rw [← map_add, sub_add_cancel]
    · rw [← add_assoc, ← map_add, sub_add_cancel, hb]

/-- With the earlier corrected columns independent, the coefficients
in a lifted relation are unique. The argument also covers empty rows. -/
theorem uniqueLift (s : A →+ S) (u : A →+ U) (v : B →+ U)
    (hs : Function.Injective s) (hv : Function.Injective v) (f : B →+ A)
    (x y : A × B)
    (first : s x.1 + s (f x.2) = s y.1 + s (f y.2))
    (second : u x.1 + (u (f x.2) + v x.2) = u y.1 + (u (f y.2) + v y.2)) :
    x = y := by
  rw [← map_add, ← map_add] at first
  have hu := hs first
  rw [← add_assoc, ← add_assoc, ← map_add, ← map_add, hu] at second
  have h := hv (add_left_cancel second)
  rw [h] at hu
  exact Prod.ext (add_right_cancel hu) h

/-- Direct lifting cancels both evaluations for a solved correction. -/
theorem recover (s : A →+ S) (u : A →+ U) (v : B →+ U)
    (f : B →+ A) (x : A) (y : U) (b : B) (hv : v b = y) :
    s x - s (x - f b) - s (f b) = 0 ∧
    (u x + y) - u (x - f b) - (u (f b) + v b) = 0 := by
  rw [map_sub, map_sub, hv]
  constructor <;> abel

/-- Restrict the two variable-size terms in the operation bound. -/
theorem budget (w b : ℤ) (hw : 1 ≤ w) (hb : 0 ≤ b) (cap : b ≤ 5*w) :
    (b+w)*w^3 + (b+w)*b*w^2 + (b+w)*b^2 ≤ 186*w^4 := by
  have w0 : 0 ≤ w := by linarith
  have h1 := mul_le_mul_of_nonneg_right (show b+w ≤ 6*w by linarith) (pow_nonneg w0 3)
  have h2 : (b+w)*b ≤ (6*w)*(5*w) :=
    mul_le_mul (by linarith) cap hb (by linarith)
  have h3 := mul_le_mul_of_nonneg_right h2 (sq_nonneg w)
  have h4 := mul_le_mul h2 cap hb (by positivity)
  have h5 := mul_le_mul_of_nonneg_right hw (pow_nonneg w0 3)
  linarith only [h1,h3,h4,h5]

#print axioms prefixDecision
#print axioms uniqueLift
#print axioms recover
#print axioms budget
end GridPeel
