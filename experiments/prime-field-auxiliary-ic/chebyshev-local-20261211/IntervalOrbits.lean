import IntervalCentralProduct

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}

variable {T U : Subgroup (Effective H K)}

def intervalUnion (u : CubeFiber K h) (S : ThroughSix u.val) : Set (Subgroup (Effective H K)) :=
  {U | ∃ T ∈ joinInterval u S, U ∈ subgroupClass T}

def intervalClasses (u : CubeFiber K h) (S : ThroughSix u.val) :=
  Set.range (fun U : ↥(intervalUnion u S) => subgroupClass U.val)

def intervalClassMap (u : CubeFiber K h) (S : ThroughSix u.val)
    (T : ↥(joinInterval u S)) : ↥(intervalClasses u S) :=
  ⟨subgroupClass T.val,⟨T.val,T.val,T.property,subgroup_mem_class _⟩,rfl⟩

theorem interval_class_bijective (u : CubeFiber K h) (S : ThroughSix u.val) :
    Function.Bijective (intervalClassMap u S) := by
  constructor
  · intro A B he
    exact Subtype.ext ((interval_no_fusion A.property B.property).mp (congrArg Subtype.val he))
  · rintro ⟨_,⟨U,T,ht,hu⟩,rfl⟩
    exact ⟨⟨T,ht⟩,Subtype.ext ((sub_class_eq T U).mpr hu)⟩

theorem interval_class_count (u : CubeFiber K h) (S : ThroughSix u.val) :
    (intervalClasses u S).ncard = if ringChar K = 2 then 2 else 16 := by
  rw [← Nat.card_coe_set_eq,← Nat.card_congr (Equiv.ofBijective _ (interval_class_bijective u S)),
    Nat.card_coe_set_eq]
  split
  · exact interval_two_count u S (by assumption)
  · exact interval_count u S (by assumption)

theorem interval_representative (hu : U ∈ intervalUnion u S) :
    ∃! T : Subgroup (Effective H K), T ∈ joinInterval u S ∧ U ∈ subgroupClass T := by
  obtain ⟨T,ht,hm⟩ := hu
  refine ⟨T,⟨ht,hm⟩,?_⟩
  rintro V ⟨hv,hw⟩
  exact (interval_no_fusion hv ht).mp
    (((sub_class_eq V U).mpr hw).trans ((sub_class_eq T U).mpr hm).symm)

def intervalOrbitMap (u : CubeFiber K h) (S : ThroughSix u.val)
    (p : Σ T : ↥(joinInterval u S), ↥(subgroupClass T.val)) : ↥(intervalUnion u S) :=
  ⟨p.2.val,p.1.val,p.1.property,p.2.property⟩

theorem interval_orbit_bijective (u : CubeFiber K h) (S : ThroughSix u.val) :
    Function.Bijective (intervalOrbitMap u S) := by
  constructor
  · rintro ⟨A,V⟩ ⟨B,W⟩ he
    have ht : V.val = W.val := congrArg Subtype.val he
    have ha : V.val ∈ intervalUnion u S := ⟨A.val,A.property,V.property⟩
    have hab : A = B := Subtype.ext ((interval_representative ha).unique
      ⟨A.property,V.property⟩ ⟨B.property,by rw [ht]; exact W.property⟩)
    subst B
    exact congrArg (Sigma.mk A) (Subtype.ext ht)
  · rintro ⟨V,T,ht,hv⟩
    exact ⟨⟨⟨T,ht⟩,⟨V,hv⟩⟩,rfl⟩

#print axioms intervalClassMap
#print axioms intervalOrbitMap

#print axioms interval_class_bijective
#print axioms interval_class_count
#print axioms interval_representative
#print axioms interval_orbit_bijective

end Effective
end ChebyshevLocal
