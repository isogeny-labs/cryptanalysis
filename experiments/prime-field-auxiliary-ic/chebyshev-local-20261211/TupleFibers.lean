import QuotientTuples

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {ι : Type*}
variable {F : ι → OrientedLift K h → OrientedLift K h → Prop}
variable (hf : ∀ i, InvariantRelation (F i))

variable [Fintype ι] [Nonempty ι] (o : OrientedLift K h)

variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

include hf hc hq in
theorem projection_gcd (z : OrientedLift K h) :
    classSize (commonRefinement F univ) z =
      univ.gcd (fun i => classSize (F i) o) :=
  common_size hc hq (fun i _ => hf i) univ_nonempty (fun _ => o) z

include hf hc hq in
theorem projection_gcd_pos : 0 < univ.gcd (fun i => classSize (F i) o) := by
  rw [← projection_gcd hf o hc hq o]
  exact Nat.pos_of_ne_zero (size_nonzero hc hq (common_invariant (fun i _ => hf i)) o)

include hc hq in
theorem projection_fiber {t : ClassTuple hf} (ht : t ∈ Set.range (tupleProjection hf)) :
    Nat.card {z // tupleProjection hf z = t} =
      univ.gcd (fun i => classSize (F i) o) := by
  obtain ⟨y,rfl⟩ := ht
  have he : (fun z => tupleProjection hf z = tupleProjection hf y) =
      (fun z => commonRefinement F univ z y) :=
    funext fun z => propext (projection_equal hf z y)
  rw [he]
  exact projection_gcd hf o hc hq y

include hc hq in
theorem projection_fiber_card (t : ClassTuple hf) :
    Nat.card {z // tupleProjection hf z = t} =
      if pairwiseTuple hf t then univ.gcd (fun i => classSize (F i) o) else 0 := by
  rw [← projection_image hf hc hq]
  split
  · exact projection_fiber hf o hc hq ‹_›
  · rename_i ht
    let _ : IsEmpty {z // tupleProjection hf z = t} := ⟨fun z => ht ⟨z.val,z.property⟩⟩
    simp

include hc hq in
theorem tuple_injective_iff :
    Function.Injective (tupleProjection hf) ↔ univ.gcd (fun i => classSize (F i) o) = 1 := by
  rw [← projection_gcd hf o hc hq o]
  have hinv := common_invariant (s := univ) (fun i _ => hf i)
  constructor
  · intro hi
    have he : commonRefinement F univ = Eq :=
      funext fun a => funext fun b => propext ((projection_equal hf a b).symm.trans hi.eq_iff)
    rw [he,eq_class_size]
  · intro h1 a b he
    have heq := partition_unique hc hq hinv join_eq_invariant o
      (h1.trans (eq_class_size o).symm)
    have ht := (projection_equal hf a b).mp he
    rwa [heq] at ht

#print axioms projection_gcd
#print axioms projection_gcd_pos
#print axioms projection_fiber
#print axioms projection_fiber_card
#print axioms tuple_injective_iff

end Effective
end ChebyshevLocal
