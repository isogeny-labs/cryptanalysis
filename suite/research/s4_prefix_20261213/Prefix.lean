namespace Prefix

-- Membership of each target vector persists as rows are appended.
theorem first {V : Type} (covers : Nat → V → Prop)
    (grow : ∀ i j, i ≤ j → ∀ v, covers i v → covers j v)
    (k : Nat) (full : ∀ v, covers k v)
    (missing : k = 0 ∨ ∃ v, ¬ covers (k-1) v) :
    ∀ j, (∀ v, covers j v) ↔ k ≤ j := by
  intro j
  constructor
  · intro allRows
    by_cases h : k ≤ j
    · exact h
    · rcases missing with hk | ⟨v,hv⟩
      · omega
      · exact False.elim (hv (grow j (k-1) (by omega) v (allRows v)))
  · exact fun h v => grow k j h v (full v)

-- An attainable budget at k together with insufficient capacity below
-- k gives the exact first prefix for that fixed budget.
theorem compact (possible : Nat → Prop) (cap : Nat → Nat) (gap k : Nat)
    (grow : ∀ i j, i ≤ j → possible i → possible j)
    (necessary : ∀ i, possible i → gap ≤ cap i)
    (prior : ∀ i, i < k → cap i < gap)
    (witnessRowSet : possible k) :
    ∀ i, possible i ↔ k ≤ i := by
  intro i
  constructor
  · intro hi
    by_cases h : k ≤ i
    · exact h
    · exact False.elim (Nat.not_lt_of_ge (necessary i hi) (prior i (by omega)))
  · exact fun h => grow k i h witnessRowSet

end Prefix
#print axioms Prefix.first
#print axioms Prefix.compact
