import FanoDirections

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}
variable {A B L M : Subgroup (Effective H K)}

-- The four nonabelian points form a quadrangle.
theorem no_three_affine (hl : L ∈ twelveLayer u S) (U V W : ThroughSix u.val)
    (hu : U.val ≤ L) (hv : V.val ≤ L) (hw : W.val ≤ L) (hne : U ≠ V) :
    W = U ∨ W = V := by
  rcases hl with rfl|⟨P,rfl⟩
  · exact (fiber_not_flat u S U hu).elim
  · have he : P.val = {U,V} := by
      symm
      apply Finset.eq_of_subset_of_card_le
      · exact Finset.insert_subset_iff.mpr ⟨(pair_incidence u P U).mp hu,
          Finset.singleton_subset_iff.mpr ((pair_incidence u P V).mp hv)⟩
      · simp [P.property,hne]
    simpa [he] using (pair_incidence u P W).mp hw

def FanoIncidence (u : CubeFiber K h) (S : ThroughSix u.val) : Prop :=
  (sixLayer u S).ncard = 7 ∧ (twelveLayer u S).ncard = 7 ∧
  (∀ A ∈ sixLayer u S, (linesThrough u S A).ncard = 3) ∧
  (∀ L ∈ twelveLayer u S, (pointsOn u S L).ncard = 3) ∧
  (∀ A ∈ sixLayer u S, ∀ B ∈ sixLayer u S, A ≠ B →
    A ⊔ B ∈ twelveLayer u S ∧ ∃! L, L ∈ twelveLayer u S ∧ A ≤ L ∧ B ≤ L) ∧
  (∀ L ∈ twelveLayer u S, ∀ M ∈ twelveLayer u S, L ≠ M →
    L ⊓ M ∈ sixLayer u S ∧ ∃! A, A ∈ sixLayer u S ∧ A ≤ L ∧ A ≤ M)

theorem fano_incidence (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2) :
    FanoIncidence u S :=
  ⟨six_layer_count u S hc,twelve_layer_count u S hc,fun _ ha => point_degree hc ha,
    fun _ hl => line_degree hc hl,
    fun _ ha _ hb he => ⟨point_join_line hc ha hb he,unique_join_line hc ha hb he⟩,
    fun _ hl _ hm he => ⟨line_meet_point hc hl hm he,unique_meet_point hc hl hm he⟩⟩

theorem fano_three (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K = 3) :
    FanoIncidence u S := fano_incidence u S (by omega)

-- In characteristic two use actual subgroup orders in the closed interval.
theorem fano_two (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K = 2) :
    {A ∈ joinInterval u S | Nat.card ↥A = 6} = {S.val} ∧
    {L ∈ joinInterval u S | Nat.card ↥L = 12} = ∅ := by
  rw [interval_two u S hc]
  constructor
  · ext A
    constructor
    · rintro ⟨rfl|he,ho⟩
      · rw [Nat.card_zpowers,cube_order] at ho; contradiction
      · exact he
    · rintro rfl
      exact ⟨Or.inr rfl,S.property.2.1⟩
  · apply Set.eq_empty_of_forall_notMem
    rintro L ⟨rfl|rfl,ho⟩
    · rw [Nat.card_zpowers,cube_order] at ho; contradiction
    · rw [S.property.2.1] at ho; contradiction

#print axioms FanoIncidence

#print axioms no_three_affine
#print axioms fano_incidence
#print axioms fano_three
#print axioms fano_two

end Effective
end ChebyshevLocal
