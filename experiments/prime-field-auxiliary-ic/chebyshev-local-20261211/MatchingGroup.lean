import KleinFixedHistograms

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

-- Edges 0 and 5 are 01 and 23. They may be interchanged.
def preservesFirst (s : FourPerm) : Prop :=
  (edgeIndex s 0 = 0 ∧ edgeIndex s 5 = 5) ∨ (edgeIndex s 0 = 5 ∧ edgeIndex s 5 = 0)

instance (s : FourPerm) : Decidable (preservesFirst s) := by
  unfold preservesFirst
  infer_instance

theorem preserves_coset (s : FourPerm) :
    preservesFirst s ↔ keepsPairs s ∨ keepsPairs (oddSwap⁻¹ * s) := by
  obtain ⟨i,rfl⟩ := vertex_bijective.2 s
  revert i
  decide +kernel

theorem preserves_disjoint (s : FourPerm) :
    keepsPairs s → keepsPairs (oddSwap⁻¹ * s) → False := by
  obtain ⟨i,rfl⟩ := vertex_bijective.2 s
  revert i
  decide +kernel

theorem preserves_first_mul {s u : FourPerm} (hs : preservesFirst s) (hu : preservesFirst u) :
    preservesFirst (s*u) := by
  unfold preservesFirst
  rw [edgeIndex_mul,edgeIndex_mul]
  rcases hu with ⟨a,b⟩|⟨a,b⟩
  · rw [a,b]; exact hs
  · rw [a,b]
    rcases hs with ⟨c,d⟩|⟨c,d⟩
    · exact Or.inr ⟨d,c⟩
    · exact Or.inl ⟨d,c⟩

def matchingSubgroup : Subgroup FourPerm where
  carrier := {s | preservesFirst s}
  one_mem' := by change preservesFirst 1; decide +kernel
  mul_mem' := preserves_first_mul
  inv_mem' := by
    intro s
    obtain ⟨i,rfl⟩ := vertex_bijective.2 s
    exact (by decide +kernel : ∀ i, preservesFirst (vertexIndex i) →
      preservesFirst (vertexIndex i)⁻¹) i

abbrev MatchingPerm := ↥matchingSubgroup

theorem matching_mem (s : FourPerm) : s ∈ matchingSubgroup ↔ preservesFirst s := Iff.rfl

theorem klein_matching : kleinSubgroup ≤ matchingSubgroup :=
  fun s h => (preserves_coset s).mpr (Or.inl h)

theorem matching_cosets (s : FourPerm) : s ∈ matchingSubgroup ↔
    s ∈ kleinSubgroup ∨ ∃ u : KleinPerm, s = oddSwap * u.val := by
  rw [matching_mem,preserves_coset]
  apply or_congr Iff.rfl
  constructor
  · intro h
    exact ⟨⟨oddSwap⁻¹*s,h⟩,(mul_inv_cancel_left _ _).symm⟩
  · rintro ⟨u,rfl⟩
    rw [inv_mul_cancel_left]
    exact u.property

theorem matching_card : Fintype.card MatchingPerm = 8 := by
  have hc : Nat.card {s // keepsPairs s} = 4 := by
    change Nat.card KleinPerm = _
    rw [Nat.card_eq_fintype_card,klein_card]
  have he : Nat.card {s // keepsPairs (oddSwap⁻¹*s)} = Nat.card {s // keepsPairs s} :=
    Nat.card_congr (Equiv.subtypeEquiv (Equiv.mulLeft oddSwap⁻¹) (fun _ => Iff.rfl))
  rw [← Nat.card_eq_fintype_card]
  change Nat.card {s // preservesFirst s} = _
  rw [Nat.card_congr (Equiv.subtypeEquivRight preserves_coset),
    disjoint_count _ _ preserves_disjoint,he,hc]

#print axioms preserves_coset
#print axioms preserves_disjoint
#print axioms preserves_first_mul
#print axioms matching_mem
#print axioms klein_matching
#print axioms matching_cosets
#print axioms matching_card

end ChebyshevLocal
