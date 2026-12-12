import NormalizerClasses

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

theorem normal_fiber_equicardinal (u : CubeFiber K h) (N : FamilyNormals u.val) :
    Nat.card (NormalFiber N) = Nat.card (ThroughSix u.val) :=
  (Nat.card_congr (Equiv.ofBijective _ (fiber_class_bijective u N))).trans
    (Nat.card_congr (Equiv.ofBijective _ (through_bijective u))).symm

theorem empty_normal_family (u : CubeFiber K h)
    (he : ¬ IsConj h.val h.val⁻¹ ∨ cycleLabel u ≠ unitColor K) :
    IsEmpty (FamilyNormals u.val) := by
  have hi := empty_family u he
  exact ⟨fun ⟨_,S,_⟩ => hi.false S⟩

variable [Fintype K]

theorem distinct_normalizers (u : CubeFiber K h) (hc : IsConj h.val h.val⁻¹)
    (hr : cycleLabel u = unitColor K) :
    Nat.card (FamilyNormals u.val) = conjSize h.val * (Fintype.card K-1)^2 / 2 := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  obtain ⟨T⟩ := (six_exists u).mpr ⟨hc,hr⟩
  let S := intoFamily T
  unfold FamilyNormals
  rw [family_normal_range u S,← six_class_size u (familyClass S)]
  change Nat.card (subgroupClass (subNormal S.val)) = Nat.card (subgroupClass S.val)
  have hp : 0 < Nat.card ↥(subNormal S.val) := Nat.card_pos
  apply Nat.eq_of_mul_eq_mul_right hp
  have ht := sub_class_product (subNormal S.val)
  change Nat.card _ * Nat.card ↥(subNormal (subNormal S.val)) = _ at ht
  rw [family_normal_tower u S] at ht
  exact ht.trans (sub_class_product S.val).symm

theorem normal_multiplicity (u : CubeFiber K h) (N : FamilyNormals u.val) :
    Nat.card (NormalFiber N) = Nat.gcd 2 (Fintype.card K-1)^2 := by
  obtain ⟨_,S,rfl⟩ := N
  obtain ⟨T,_⟩ := family_through S
  obtain ⟨hc,hr⟩ := (six_exists u).mp ⟨T⟩
  exact (normal_fiber_equicardinal u _).trans (six_count u hc hr)

theorem normal_char_two (u : CubeFiber K h) (ht : ringChar K = 2)
    (N : FamilyNormals u.val) : Nat.card (NormalFiber N) = 1 := by
  obtain ⟨_,S,rfl⟩ := N
  obtain ⟨T,_⟩ := family_through S
  obtain ⟨hc,hr⟩ := (six_exists u).mp ⟨T⟩
  exact (normal_fiber_equicardinal u _).trans (six_char_two u hc hr ht)

theorem normal_odd (u : CubeFiber K h) (ht : ringChar K ≠ 2)
    (N : FamilyNormals u.val) : Nat.card (NormalFiber N) = 4 := by
  obtain ⟨_,S,rfl⟩ := N
  obtain ⟨T,_⟩ := family_through S
  obtain ⟨hc,hr⟩ := (six_exists u).mp ⟨T⟩
  exact (normal_fiber_equicardinal u _).trans (six_odd u hc hr ht)

theorem normal_char_three (u : CubeFiber K h) (hc : IsConj h.val h.val⁻¹)
    (ht : ringChar K = 3) :
    Nat.card (FamilyNormals u.val) = conjSize h.val * (Fintype.card K-1)^2 / 2 ∧
      ∀ N : FamilyNormals u.val, Nat.card (NormalFiber N) = 4 := by
  have hs : Nat.card (CubeSign K) = 1 := by
    rw [cube_signs_card,← full_three_classes,full_three_char_three ht]
  exact ⟨distinct_normalizers u hc ((Nat.card_eq_one_iff_unique.mp hs).1.elim _ _),
    normal_odd u (by omega)⟩

#print axioms normal_fiber_equicardinal
#print axioms empty_normal_family
#print axioms distinct_normalizers
#print axioms normal_multiplicity
#print axioms normal_char_two
#print axioms normal_odd
#print axioms normal_char_three

end Effective
end ChebyshevLocal
