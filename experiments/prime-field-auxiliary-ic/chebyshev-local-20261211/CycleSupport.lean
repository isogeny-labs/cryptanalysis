import EdgeFixedCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def nonzeroSet {J : Type*} [Fintype J] (v : J → K) := univ.filter (fun i => v i ≠ 0)

theorem mem_nonzeroSet {J : Type*} [Fintype J] (v : J → K) (i : J) :
    i ∈ nonzeroSet v ↔ v i ≠ 0 := by simp [nonzeroSet]

open Function Equiv
variable {I : Type*} (σ : Perm I)
variable [Fintype I] (w : I → Kˣ)

def cycleMask (c : GoodCycle σ w) : Finset I := univ.filter (fun i => cycleId σ i = c.val)

def selected (v : FixedVectors σ w) := nonzeroSet (fixedParameters σ w v)

def occupied (S : Finset (GoodCycle σ w)) : Finset I := S.biUnion (cycleMask σ w)

theorem mask_size (c : GoodCycle σ w) :
    (cycleMask σ w c).card = cycleLength σ c.val := by
  symm
  rw [← card_range (cycleLength σ c.val)]
  refine card_bij (fun j _ => σ^[j] c.val.out) ?_ ?_ ?_
  · intro j _
    exact mem_filter.mpr ⟨mem_univ _,cycle_iterate σ c.val j⟩
  · intro a ha b hb
    exact cycle_unique σ c.val (mem_range.mp ha) (mem_range.mp hb)
  · intro i hi
    obtain ⟨n,hn,he⟩ := cycle_reach σ c.val i (mem_filter.mp hi).2
    exact ⟨n,mem_range.mpr hn,he⟩

theorem occupied_size (S : Finset (GoodCycle σ w)) :
    (occupied σ w S).card = ∑ c ∈ S, cycleLength σ c.val := by
  have hd : (S : Set (GoodCycle σ w)).PairwiseDisjoint (cycleMask σ w) := by
    intro a _ b _ h
    apply disjoint_left.mpr
    intro i ha hb
    exact h (Subtype.ext ((mem_filter.mp ha).2.symm.trans (mem_filter.mp hb).2))
  rw [occupied,card_biUnion hd]
  exact sum_congr rfl (fun c _ => mask_size σ w c)

theorem occupied_out (S : Finset (GoodCycle σ w)) (c : GoodCycle σ w) :
    c.val.out ∈ occupied σ w S ↔ c ∈ S := by
  simp [occupied,cycleMask,cycle_out,← Subtype.ext_iff]

theorem occupied_injective : Injective (occupied σ w) := by
  intro S T he
  ext c
  rw [← occupied_out,he,occupied_out]

theorem fixed_support (v : FixedVectors σ w) :
    nonzeroSet v.val = occupied σ w (selected σ w v) := by
  ext i
  rw [mem_nonzeroSet,occupied,mem_biUnion]
  have h := fixed_walk σ w v.property (cycleId σ i) (cycleIndex σ i)
  rw [(cycle_index_spec σ i).2] at h
  constructor
  · intro hi
    have hg : cycleWeight σ w (cycleId σ i) = 1 := by
      by_contra hn
      exact hi (bad_cycle_zero σ w v.property i hn)
    refine ⟨⟨cycleId σ i,hg⟩,?_,mem_filter.mpr ⟨mem_univ _,rfl⟩⟩
    rw [selected,mem_nonzeroSet]
    change v.val (cycleId σ i).out ≠ 0
    rw [h]
    exact mul_ne_zero (Units.ne_zero _) hi
  · rintro ⟨c,hc,hi⟩ he
    rw [selected,mem_nonzeroSet] at hc
    change v.val c.val.out ≠ 0 at hc
    rw [← (mem_filter.mp hi).2,h,he,mul_zero] at hc
    exact hc rfl

theorem fixed_support_size (v : FixedVectors σ w) :
    (nonzeroSet v.val).card = ∑ c ∈ selected σ w v, cycleLength σ c.val := by
  rw [fixed_support,occupied_size]

#print axioms mem_nonzeroSet
#print axioms mask_size
#print axioms occupied_size
#print axioms occupied_out
#print axioms occupied_injective
#print axioms fixed_support
#print axioms fixed_support_size

end ChebyshevLocal
