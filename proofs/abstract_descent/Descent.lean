import Init

namespace Descent

/-- The geometric identifications are a torsor for central inversion. -/
structure Pair (I : Type) where
  flip : I → I
  free : ∀ x, flip x ≠ x
  exhaustive : ∀ x y, y = x ∨ y = flip x

variable {I : Type} (p : Pair I) (F : I → I)

theorem involutive (x : I) : p.flip (p.flip x) = x := by
  exact (p.exhaustive x (p.flip (p.flip x))).resolve_right (p.free (p.flip x))

/-- A fixed identification preserves any base-field invariant. -/
theorem action {a b : Int} (different : a ≠ b)
    (invariant : ∀ x, F x = x → a = b) (x : I) : F x = p.flip x := by
  exact (p.exhaustive x (F x)).resolve_left (fun h => different (invariant x h))

def power (f : I → I) : Nat → I → I
  | 0, x => x
  | n+1, x => f (power f n x)

include p in
theorem descent {a b : Int} (different : a ≠ b)
    (invariant : ∀ x, F x = x → a = b) (n : Nat) (x : I) :
    power F n x = x ↔ n % 2 = 0 := by
  have h := action p F different invariant
  suffices e : power F n x = if n % 2 = 0 then x else p.flip x by
    rw [e]
    split
    · exact iff_of_true rfl ‹_›
    · exact iff_of_false (p.free x) ‹_›
  induction n with
  | zero => rfl
  | succ n ih =>
    rw [power, ih, h]
    split <;> split <;> first | rfl | exact involutive p x | omega

theorem twistedFixed {a b : Int} (different : a ≠ b)
    (invariant : ∀ x, F x = x → a = b) (x : I) :
    p.flip (F x) = x := by
  rw [action p F different invariant, involutive]

include p in
theorem oppositeTraces (t : Int) (nz : t ≠ 0)
    (invariant : ∀ x, F x = x → t = -t) (x : I) :
    F x ≠ x ∧ F (F x) = x ∧ (∀ n, power F n x = x ↔ n % 2 = 0) := by
  have d : t ≠ -t := by omega
  have h := action p F d invariant
  exact ⟨fun e => d (invariant x e), by rw [h, h, involutive],
    fun n => descent p F d invariant n x⟩

/-- The sign of a transported trace, with a nonvanishing control. -/
theorem traceSign (t : Int) (nz : t ≠ 0) (negative : Bool) :
    (if negative then -t else t) = -t ↔ negative = true := by
  cases negative <;> simp <;> omega

/-- A pullback determines at most one polarization under two cancellation laws. -/
theorem uniquePullback {U V W : Type} (postDual : U → V) (preQ : V → W)
    (epi : ∀ f g, preQ f = preQ g → f = g)
    (mono : ∀ f g, postDual f = postDual g → f = g)
    (u v : U) (same : preQ (postDual u) = preQ (postDual v)) :
    u = v := by
  exact mono u v (epi _ _ same)

#print axioms involutive
#print axioms action
#print axioms descent
#print axioms twistedFixed
#print axioms oppositeTraces
#print axioms traceSign
#print axioms uniquePullback
end Descent
