import SubgroupConjugation

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {x : G}

abbrev SixFamily (x : G) :=
  {S : Subgroup G // (∃ y : G, IsConj x y ∧ y ∈ S) ∧ Nat.card S = 6 ∧ ¬ IsMulCommutative ↥S}

def sixClass (S : SixFamily x) := subgroupClass S.val

abbrev SixClasses (x : G) := ↥(Set.range (sixClass (x := x)))

def intoFamily (S : ThroughSix x) : SixFamily x :=
  ⟨S.val,⟨x,IsConj.refl _,S.property.1⟩,S.property.2⟩

def familyClass (S : SixFamily x) : SixClasses x := ⟨sixClass S,S,rfl⟩

def throughClass (S : ThroughSix x) := familyClass (intoFamily S)

theorem sub_conj_properties (a : G) (S : Subgroup G) (hc : Nat.card S = 6)
    (hn : ¬ IsMulCommutative ↥S) :
    Nat.card (subConj a S) = 6 ∧ ¬ IsMulCommutative ↥(subConj a S) := by
  let e : ↥S ≃* ↥(subConj a S) :=
    S.equivMapOfInjective (MulAut.conj a).toMonoidHom (MulAut.conj a).injective
  refine ⟨(Nat.card_congr e.toEquiv).symm.trans hc,?_⟩
  intro ha
  apply hn
  apply isMulCommutative_iff.mpr
  intro b c
  apply e.injective
  rw [map_mul,map_mul,isMulCommutative_iff.mp ha (e b) (e c)]

theorem six_family_move (S : SixFamily x) (a : G) :
    ∃ T : SixFamily x, T.val = subConj a S.val := by
  obtain ⟨⟨y,hy,hm⟩,hc,hn⟩ := S.property
  exact ⟨⟨_,⟨_,hy.trans (isConj_iff.mpr ⟨a,rfl⟩),(sub_conj_apply a y S.val).mpr hm⟩,
    sub_conj_properties a _ hc hn⟩,rfl⟩

theorem family_through (S : SixFamily x) :
    ∃ T : ThroughSix x, subgroupClass T.val = subgroupClass S.val := by
  obtain ⟨⟨y,hy,hm⟩,hc,hn⟩ := S.property
  obtain ⟨a,rfl⟩ := isConj_iff.mp hy
  have hp : x ∈ subConj a⁻¹ S.val := by rw [sub_conj_mem,inv_inv]; exact hm
  exact ⟨⟨_,hp,sub_conj_properties a⁻¹ _ hc hn⟩,sub_class_move _ _⟩

theorem family_fiber (C : SixClasses x) :
    Nat.card {S : SixFamily x // familyClass S = C} = Nat.card C.val := by
  apply Nat.card_congr
  let f : {S : SixFamily x // familyClass S = C} → ↥C.val := fun S =>
    ⟨S.val.val,by
      have he : subgroupClass S.val.val = C.val := congrArg Subtype.val S.property
      exact (Set.ext_iff.mp he _).mp (subgroup_mem_class _)⟩
  apply Equiv.ofBijective f
  constructor
  · intro S T he
    have ht : S.val.val = T.val.val := congrArg (fun z : ↥C.val => z.val) he
    exact Subtype.ext (Subtype.ext ht)
  · obtain ⟨_,S,rfl⟩ := C
    rintro ⟨_,a,rfl⟩
    obtain ⟨T,ht⟩ := six_family_move S a
    have he : familyClass T = familyClass S :=
      Subtype.ext (show subgroupClass T.val = subgroupClass S.val by rw [ht,sub_class_move])
    exact ⟨⟨T,he⟩,Subtype.ext ht⟩

variable {h : ThreeVertex H}

theorem through_bijective (u : CubeFiber K h) :
    Function.Bijective (throughClass (x := u.val)) := by
  constructor
  · intro S T he
    have hc : subgroupClass S.val = subgroupClass T.val := congrArg Subtype.val he
    exact (six_no_fusion u S T).mp ((sub_class_eq _ _).mp hc)
  · rintro ⟨_,S,rfl⟩
    obtain ⟨T,ht⟩ := family_through S
    exact ⟨T,Subtype.ext ht⟩

theorem unique_through (u : CubeFiber K h) (C : SixClasses u.val) :
    ∃! T : ThroughSix u.val, T.val ∈ C.val := by
  obtain ⟨S,rfl⟩ := (through_bijective u).2 C
  exact ⟨S,subgroup_mem_class _,fun T ht => ((six_no_fusion u S T).mp ht).symm⟩

#print axioms sub_conj_properties
#print axioms six_family_move
#print axioms family_through
#print axioms family_fiber
#print axioms through_bijective
#print axioms unique_through

end Effective
end ChebyshevLocal
