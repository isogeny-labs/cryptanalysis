-- Coefficient index i has total degree weight i, and is either in the
-- quartic remainder box or eligible for monic division.
namespace Collision

variable {K : Type} [Zero K]

def through (weight : Nat → Nat) (d : Nat) (v : Nat → K) : Prop :=
  ∀ i, d < weight i → v i = 0

-- A quotient representative and a multiple of the monic quartic cannot
-- cancel at the maximum degree of the latter. The witness is its leading
-- monomial in a graded order breaking ties by the r exponent.
theorem separate (weight : Nat → Nat) (inside : Nat → Prop)
    (v q sum : Nat → K) (d : Nat)
    (box : ∀ i, ¬ inside i → v i = 0)
    (left : ∀ i, v i = 0 → sum i = q i)
    (right : ∀ i, q i = 0 → sum i = v i)
    (lead : ¬ through weight d q →
      ∃ i, d < weight i ∧ ¬ inside i ∧ q i ≠ 0)
    (bound : through weight d sum) :
    through weight d v ∧ through weight d q := by
  have hq : through weight d q := by
    apply Classical.byContradiction
    intro h
    obtain ⟨i,hi,ho,hn⟩ := lead h
    exact hn ((left i (box i ho)).symm.trans (bound i hi))
  exact ⟨fun i hi => (right i (hq i hi)).symm.trans (bound i hi), hq⟩

-- Factorization criterion for the kernel: a zero projected head forces
-- a zero lift precisely when the two maps have equal kernels.
theorem noLower {A B C : Type} [Zero B] [Zero C]
    (lift : A → B) (project : B → C) (hz : project 0 = 0) :
    (∀ a, project (lift a) = 0 → lift a = 0) ↔
    (∀ a, project (lift a) = 0 ↔ lift a = 0) := by
  constructor
  · intro h a
    exact ⟨h a, fun ha => by rw [ha, hz]⟩
  · exact fun h a => (h a).mp

end Collision
#print axioms Collision.separate
#print axioms Collision.noLower
