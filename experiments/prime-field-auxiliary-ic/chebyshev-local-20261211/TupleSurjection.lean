import TupleImageCount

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

variable [Fintype ι] (o : OrientedLift K h)
variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

include hc hq in
theorem tuple_surjective_pairs :
    Function.Surjective (tupleProjection hf) ↔
      ∀ i j, i ≠ j → ∀ a b, partitionComp (F i) (F j) a b := by
  constructor
  · intro he i j hij a b
    let x : ι → OrientedLift K h := fun k => if k = i then a else b
    have ht := (tuple_in_range hf hc hq x).mp (he (tupleOf hf x))
    simpa [x,Ne.symm hij] using ht i (mem_univ i) j (mem_univ j)
  · intro ht t
    obtain ⟨x,rfl⟩ := tuple_representatives hf t
    apply (tuple_in_range hf hc hq x).mpr
    intro i _ j _
    by_cases he : i = j
    · subst j
      exact ⟨x i,(hf i).1.refl _,(hf i).1.refl _⟩
    exact ht i j he _ _

include hf hc hq in
omit [Fintype ι] in
theorem tuple_pair_full (i j : ι) :
    (∀ a b, partitionComp (F i) (F j) a b) ↔
      Nat.lcm (classSize (F i) o) (classSize (F j) o) = (Fintype.card K - 1)^2 := by
  rw [← comp_size hc hq (hf i) (hf j) o]
  have ht := comp_invariant hc hq (hf i) (hf j)
  constructor
  · intro hall
    have he : partitionComp (F i) (F j) = fun _ _ => True :=
      funext fun a => funext fun b => propext (iff_true_intro (hall a b))
    rw [he,all_class_size hc]
  · intro he
    rw [partition_unique hc hq ht join_all_invariant o (he.trans (all_class_size hc o).symm)]
    exact fun _ _ => trivial

include hc hq in
theorem tuple_surjective_iff :
    Function.Surjective (tupleProjection hf) ↔
      ∀ i j, i ≠ j →
        Nat.lcm (classSize (F i) o) (classSize (F j) o) = (Fintype.card K - 1)^2 := by
  rw [tuple_surjective_pairs hf hc hq]
  exact ⟨fun h i j hij => (tuple_pair_full hf o hc hq i j).mp (h i j hij),
    fun h i j hij => (tuple_pair_full hf o hc hq i j).mpr (h i j hij)⟩

include hc hq in
theorem tuple_bijective_iff [Nonempty ι] :
    Function.Bijective (tupleProjection hf) ↔
      univ.gcd (fun i => classSize (F i) o) = 1 ∧
      ∀ i j, i ≠ j →
        Nat.lcm (classSize (F i) o) (classSize (F j) o) = (Fintype.card K - 1)^2 :=
  and_congr (tuple_injective_iff hf o hc hq) (tuple_surjective_iff hf o hc hq)

#print axioms tuple_surjective_pairs
#print axioms tuple_pair_full
#print axioms tuple_surjective_iff
#print axioms tuple_bijective_iff

end Effective
end ChebyshevLocal
