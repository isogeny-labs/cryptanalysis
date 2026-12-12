import SizeArithmetic

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {n a b : ℕ}

theorem admissible_gcd (hn : n ≠ 0) (ha : AdmissibleSize n a) (hb : AdmissibleSize n b) :
    AdmissibleSize n (Nat.gcd a b) := by
  obtain ⟨ha',d,hd,hda,had⟩ := (size_bounds hn).mp ha
  obtain ⟨_,e,he,heb,hbe⟩ := (size_bounds hn).mp hb
  apply (size_bounds hn).mpr
  refine ⟨(Nat.gcd_dvd_left a b).trans ha',Nat.gcd d e,Nat.gcd_ne_zero_left hd,?_,?_⟩
  · rw [← gcd_square hd he]
    exact Nat.dvd_gcd ((Nat.gcd_dvd_left _ _).trans hda) ((Nat.gcd_dvd_right _ _).trans heb)
  · rw [← gcd_square hd he,← Nat.gcd_mul_left]
    exact Nat.dvd_gcd ((Nat.gcd_dvd_left _ _).trans had) ((Nat.gcd_dvd_right _ _).trans hbe)

theorem admissible_lcm (hn : n ≠ 0) (ha : AdmissibleSize n a) (hb : AdmissibleSize n b) :
    AdmissibleSize n (Nat.lcm a b) := by
  obtain ⟨ha',d,hd,hda,had⟩ := (size_bounds hn).mp ha
  obtain ⟨hb',e,he,heb,hbe⟩ := (size_bounds hn).mp hb
  apply (size_bounds hn).mpr
  refine ⟨Nat.lcm_dvd ha' hb',Nat.lcm d e,Nat.lcm_ne_zero hd he,?_,?_⟩
  · rw [← lcm_square hd he]
    exact Nat.lcm_dvd (hda.trans (Nat.dvd_lcm_left _ _)) (heb.trans (Nat.dvd_lcm_right _ _))
  · rw [← lcm_square hd he,← Nat.lcm_mul_left]
    exact Nat.lcm_dvd (had.trans (Nat.dvd_lcm_left _ _)) (hbe.trans (Nat.dvd_lcm_right _ _))

variable {h : ThreeVertex H} {R S P : OrientedLift K h → OrientedLift K h → Prop}

variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

include hc hq in
theorem size_nonzero (hr : InvariantRelation R) (x : OrientedLift K h) :
    classSize R x ≠ 0 := by
  rw [recover_relation hc hq hr,class_size_block hc]
  exact Nat.card_pos.ne'

include hc hq in
theorem gcd_partition (hr : InvariantRelation R) (hs : InvariantRelation S)
    (x : OrientedLift K h) :
    ∃ P, InvariantRelation P ∧ classSize P x = Nat.gcd (classSize R x) (classSize S x) :=
  (size_spectrum hc hq x _).mpr (admissible_gcd (by omega)
    ((size_spectrum hc hq x _).mp ⟨R,hr,rfl⟩) ((size_spectrum hc hq x _).mp ⟨S,hs,rfl⟩))

include hc hq in
theorem lcm_partition (hr : InvariantRelation R) (hs : InvariantRelation S)
    (x : OrientedLift K h) :
    ∃ P, InvariantRelation P ∧ classSize P x = Nat.lcm (classSize R x) (classSize S x) :=
  (size_spectrum hc hq x _).mpr (admissible_lcm (by omega)
    ((size_spectrum hc hq x _).mp ⟨R,hr,rfl⟩) ((size_spectrum hc hq x _).mp ⟨S,hs,rfl⟩))

#print axioms admissible_gcd
#print axioms admissible_lcm
#print axioms size_nonzero
#print axioms gcd_partition
#print axioms lcm_partition

end Effective
end ChebyshevLocal
