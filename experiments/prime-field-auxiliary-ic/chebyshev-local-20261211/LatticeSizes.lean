import SizeClosure

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {R S P : OrientedLift K h → OrientedLift K h → Prop}

variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

include hc hq in
theorem meet_size (hr : InvariantRelation R) (hs : InvariantRelation S)
    (x : OrientedLift K h) :
    classSize (partitionMeet R S) x = Nat.gcd (classSize R x) (classSize S x) := by
  have hm := meet_invariant hr hs
  apply Nat.dvd_antisymm
  · exact Nat.dvd_gcd
      ((refines_iff_dvd hc hq hm hr x).mp fun _ _ h => h.1)
      ((refines_iff_dvd hc hq hm hs x).mp fun _ _ h => h.2)
  · obtain ⟨T,ht,he⟩ := gcd_partition hc hq hr hs x
    rw [← he,← refines_iff_dvd hc hq ht hm,meet_greatest,
      refines_iff_dvd hc hq ht hr x,refines_iff_dvd hc hq ht hs x,he]
    exact ⟨Nat.gcd_dvd_left _ _,Nat.gcd_dvd_right _ _⟩

include hc hq in
theorem comp_size (hr : InvariantRelation R) (hs : InvariantRelation S)
    (x : OrientedLift K h) :
    classSize (partitionComp R S) x = Nat.lcm (classSize R x) (classSize S x) := by
  have hm := comp_invariant hc hq hr hs
  apply Nat.dvd_antisymm
  · obtain ⟨T,ht,he⟩ := lcm_partition hc hq hr hs x
    rw [← he,← refines_iff_dvd hc hq hm ht,comp_least hr.1 hs.1 ht.1,
      refines_iff_dvd hc hq hr ht x,refines_iff_dvd hc hq hs ht x,he]
    exact ⟨Nat.dvd_lcm_left _ _,Nat.dvd_lcm_right _ _⟩
  · exact Nat.lcm_dvd
      ((refines_iff_dvd hc hq hr hm x).mp fun _ y h => ⟨y,h,hs.1.refl y⟩)
      ((refines_iff_dvd hc hq hs hm x).mp fun y _ h => ⟨y,hr.1.refl y,h⟩)

include hc hq in
theorem meet_distributes (hr : InvariantRelation R) (hs : InvariantRelation S)
    (hp : InvariantRelation P) :
    partitionMeet R (partitionComp S P) =
      partitionComp (partitionMeet R S) (partitionMeet R P) := by
  let x := joinOrigin hc K
  apply partition_unique hc hq (meet_invariant hr (comp_invariant hc hq hs hp))
    (comp_invariant hc hq (meet_invariant hr hs) (meet_invariant hr hp)) x
  rw [meet_size hc hq hr (comp_invariant hc hq hs hp),comp_size hc hq hs hp,
    comp_size hc hq (meet_invariant hr hs) (meet_invariant hr hp),
    meet_size hc hq hr hs,meet_size hc hq hr hp]
  exact gcd_distributes (size_nonzero hc hq hr x) (size_nonzero hc hq hs x) (size_nonzero hc hq hp x)

include hc hq in
theorem comp_distributes (hr : InvariantRelation R) (hs : InvariantRelation S)
    (hp : InvariantRelation P) :
    partitionComp R (partitionMeet S P) =
      partitionMeet (partitionComp R S) (partitionComp R P) := by
  let x := joinOrigin hc K
  apply partition_unique hc hq (comp_invariant hc hq hr (meet_invariant hs hp))
    (meet_invariant (comp_invariant hc hq hr hs) (comp_invariant hc hq hr hp)) x
  rw [comp_size hc hq hr (meet_invariant hs hp),meet_size hc hq hs hp,
    meet_size hc hq (comp_invariant hc hq hr hs) (comp_invariant hc hq hr hp),
    comp_size hc hq hr hs,comp_size hc hq hr hp]
  exact lcm_distributes (size_nonzero hc hq hr x) (size_nonzero hc hq hs x) (size_nonzero hc hq hp x)

#print axioms meet_size
#print axioms comp_size
#print axioms meet_distributes
#print axioms comp_distributes

end Effective
end ChebyshevLocal
