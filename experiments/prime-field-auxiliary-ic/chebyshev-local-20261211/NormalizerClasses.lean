import NormalizerTower

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {x : G}

abbrev FamilyNormals (x : G) :=
  ↥(Set.range (fun S : SixFamily x => subNormal S.val))

def familyNormal (S : SixFamily x) : FamilyNormals x := ⟨_,S,rfl⟩

abbrev NormalFiber (N : FamilyNormals x) := {S : SixFamily x // familyNormal S = N}

def fiberClass (N : FamilyNormals x) (S : NormalFiber N) : SixClasses x := familyClass S.val

variable {h : ThreeVertex H}

theorem family_normal_class (u : CubeFiber K h) (S : SixFamily u.val) :
    subgroupClass (subNormal S.val) = subgroupClass (subNormal (Subgroup.zpowers u.val)) := by
  obtain ⟨T,ht⟩ := family_through S
  obtain ⟨a,ha⟩ := (sub_class_eq _ _).mp ht
  change subConj a T.val = S.val at ha
  rw [← ha,← move_normalizer,sub_class_move,normal_rotation u T]

theorem family_normal_tower (u : CubeFiber K h) (S : SixFamily u.val) :
    subNormal (subNormal S.val) = subNormal S.val := by
  obtain ⟨T,ht⟩ := family_through S
  obtain ⟨a,ha⟩ := (sub_class_eq _ _).mp ht
  change subConj a T.val = S.val at ha
  rw [← ha,← move_normalizer,← move_normalizer,normal_tower u T]

theorem family_normal_range (u : CubeFiber K h) (S : SixFamily u.val) :
    Set.range (fun T : SixFamily u.val => subNormal T.val) = subgroupClass (subNormal S.val) := by
  ext M
  constructor
  · rintro ⟨T,rfl⟩
    exact (sub_class_eq _ _).mp ((family_normal_class u S).trans (family_normal_class u T).symm)
  · rintro ⟨a,rfl⟩
    obtain ⟨T,ht⟩ := six_family_move S a
    exact ⟨T,(congrArg subNormal ht).trans (move_normalizer S.val a).symm⟩

-- Every subgroup class meets every normalizer fiber in exactly one subgroup.
theorem fiber_class_bijective (u : CubeFiber K h) (N : FamilyNormals u.val) :
    Function.Bijective (fiberClass N) := by
  constructor
  · intro S T he
    have ht : subgroupClass S.val.val = subgroupClass T.val.val := congrArg Subtype.val he
    obtain ⟨a,ha⟩ := (sub_class_eq _ _).mp ht
    change subConj a S.val.val = T.val.val at ha
    have hn : subNormal T.val.val = subNormal S.val.val :=
      congrArg Subtype.val (T.property.trans S.property.symm)
    have hm : a ∈ subNormal (subNormal S.val.val) :=
      (sub_normalizes _ _).mpr (by rw [move_normalizer,ha,hn])
    rw [family_normal_tower u S.val] at hm
    exact Subtype.ext (Subtype.ext (((sub_normalizes _ _).mp hm).symm.trans ha))
  · rintro ⟨_,S,rfl⟩
    have hm := (Set.ext_iff.mp (family_normal_range u S) N.val).mp N.property
    obtain ⟨a,ha⟩ := hm
    obtain ⟨T,ht⟩ := six_family_move S a
    have he : familyNormal T = N := by
      apply Subtype.ext
      change subNormal T.val = N.val
      rw [ht,← move_normalizer]
      exact ha
    exact ⟨⟨T,he⟩,Subtype.ext (show subgroupClass T.val = subgroupClass S.val by
      rw [ht,sub_class_move])⟩

#print axioms familyNormal
#print axioms fiberClass

#print axioms family_normal_class
#print axioms family_normal_tower
#print axioms family_normal_range
#print axioms fiber_class_bijective

end Effective
end ChebyshevLocal
