import ClassCompatibility

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {ι : Type*} {s : Finset ι}
variable {F : ι → OrientedLift K h → OrientedLift K h → Prop}
variable {x : ι → OrientedLift K h} {a b : OrientedLift K h}
variable {R S : OrientedLift K h → OrientedLift K h → Prop}

def classGcd (F : ι → OrientedLift K h → OrientedLift K h → Prop)
    (x : ι → OrientedLift K h) (s : Finset ι) :=
  s.gcd (fun i => classSize (F i) (x i))

theorem intersection_count_at (hf : ∀ i ∈ s, InvariantRelation (F i))
    (ha : inAllClasses F x s a) :
    Nat.card {z // inAllClasses F x s z} = classSize (commonRefinement F s) a := by
  rw [intersection_class hf ha]
  rfl

theorem unique_iff_card_one :
    (∃! z, inAllClasses F x s z) ↔ Nat.card {z // inAllClasses F x s z} = 1 := by
  rw [Nat.card_eq_one_iff_exists]
  constructor
  · rintro ⟨z,hz,hu⟩
    exact ⟨⟨z,hz⟩,fun y => Subtype.ext (hu y.val y.property)⟩
  · rintro ⟨z,hu⟩
    exact ⟨z.val,z.property,fun y hy => congrArg Subtype.val (hu ⟨y,hy⟩)⟩

variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

include hc hq in
theorem common_size (hf : ∀ i ∈ s, InvariantRelation (F i)) (hs : s.Nonempty)
    (x : ι → OrientedLift K h) (a : OrientedLift K h) :
    classSize (commonRefinement F s) a = classGcd F x s := by
  induction s using Finset.induction_on with
  | empty => exact (Finset.not_nonempty_empty hs).elim
  | @insert i t _ ih =>
    rw [Finset.forall_mem_insert] at hf
    obtain ⟨hi,ht⟩ := hf
    rcases t.eq_empty_or_nonempty with rfl|hne
    · rw [Finset.insert_empty,common_singleton,classGcd,Finset.gcd_singleton]
      simpa using uniform_size hc hq hi a (x i)
    · rw [common_insert,meet_size hc hq hi (common_invariant ht),
        uniform_size hc hq hi a (x i),ih ht hne,classGcd,classGcd,Finset.gcd_insert]
      rfl

include hc hq in
theorem compatible_count (hf : ∀ i ∈ s, InvariantRelation (F i)) (hs : s.Nonempty)
    (hp : classesCompatible F x s) :
    Nat.card {z // inAllClasses F x s z} = classGcd F x s := by
  obtain ⟨a,ha⟩ := compatible_implies_common hc hq hf hp
  exact (intersection_count_at hf ha).trans (common_size hc hq hf hs x a)

include hc hq in
theorem intersection_count (hf : ∀ i ∈ s, InvariantRelation (F i)) (hs : s.Nonempty)
    (x : ι → OrientedLift K h) :
    Nat.card {z // inAllClasses F x s z} =
      if classesCompatible F x s then classGcd F x s else 0 := by
  split
  · exact compatible_count hc hq hf hs ‹_›
  · rename_i hn
    let _ : IsEmpty {z // inAllClasses F x s z} :=
      ⟨fun z => hn (common_implies_compatible hf z.property)⟩
    simp

include hc hq in
theorem unique_common_iff (hf : ∀ i ∈ s, InvariantRelation (F i)) (hs : s.Nonempty) :
    (∃! z, inAllClasses F x s z) ↔ classesCompatible F x s ∧ classGcd F x s = 1 := by
  rw [unique_iff_card_one,intersection_count hc hq hf hs]
  by_cases hp : classesCompatible F x s <;> simp [hp]

#print axioms intersection_count_at
#print axioms unique_iff_card_one
#print axioms common_size
#print axioms compatible_count
#print axioms intersection_count
#print axioms unique_common_iff

end Effective
end ChebyshevLocal
