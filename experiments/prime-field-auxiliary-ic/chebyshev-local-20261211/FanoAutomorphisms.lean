import FanoExtensions

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}

-- The two point sorts are the actual nonabelian and cyclic subgroups.
-- The line permutation acts on the entire order-twelve layer.
abbrev PlanePerms (u : CubeFiber K h) (S : ThroughSix u.val) :=
  Equiv.Perm (ThroughSix u.val) × Equiv.Perm (CyclicPoints u S) × Equiv.Perm (PlaneLines u S)

def planeAut (u : CubeFiber K h) (S : ThroughSix u.val) : Subgroup (PlanePerms u S) where
  carrier := {g | g.2.2 (fixedLine u S) = fixedLine u S ∧
    (∀ (U : ThroughSix u.val) (L : PlaneLines u S), U.val ≤ L.val ↔ (g.1 U).val ≤ (g.2.2 L).val) ∧
    (∀ (a : CyclicPoints u S) (L : PlaneLines u S), a.val ≤ L.val ↔ (g.2.1 a).val ≤ (g.2.2 L).val)}
  one_mem' := ⟨rfl,fun _ _ => Iff.rfl,fun _ _ => Iff.rfl⟩
  mul_mem' := by
    rintro g f ⟨hg,ha,hb⟩ ⟨hf,hc,hd⟩
    exact ⟨(congrArg g.2.2 hf).trans hg,fun U L => (hc U L).trans (ha _ _),
      fun a L => (hd a L).trans (hb _ _)⟩
  inv_mem' := by
    rintro g ⟨hg,ha,hb⟩
    refine ⟨g.2.2.injective ((g.2.2.apply_symm_apply _).trans hg.symm),?_,?_⟩
    · intro U L
      simpa using (ha (g.1⁻¹ U) (g.2.2⁻¹ L)).symm
    · intro a L
      simpa using (hb (g.2.1⁻¹ a) (g.2.2⁻¹ L)).symm

def affineRestriction (u : CubeFiber K h) (S : ThroughSix u.val) :
    ↥(planeAut u S) →* Equiv.Perm (ThroughSix u.val) where
  toFun g := g.val.1
  map_one' := rfl
  map_mul' _ _ := rfl

def cyclicRestriction (u : CubeFiber K h) (S : ThroughSix u.val) :
    ↥(planeAut u S) →* Equiv.Perm (CyclicPoints u S) where
  toFun g := g.val.2.1
  map_one' := rfl
  map_mul' _ _ := rfl

def extendAffine (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2)
    (σ : Equiv.Perm (ThroughSix u.val)) : planeAut u S := by
  refine ⟨(σ,extendDirections u S hc σ,extendLines u S σ),extend_fixed u S σ,?_,?_⟩
  · intro U L
    change U.val ≤ L.val ↔ (σ U).val ≤ (extendLines u S σ L).val
    rcases line_cases L with rfl|⟨P,rfl⟩
    · rw [extend_fixed]
      exact iff_of_false (fiber_not_flat u S U) (fiber_not_flat u S (σ U))
    · rw [extend_moving]
      exact (pair_incidence u P U).trans ((move_pair_mem σ P U).symm.trans
        (pair_incidence u _ _).symm)
  · intro a L
    let τ := extendDirections u S hc σ
    change a.val ≤ L.val ↔ (τ a).val ≤ (extendLines u S σ L).val
    rcases line_cases L with rfl|⟨P,rfl⟩
    · rw [extend_fixed]
      exact iff_of_true a.property.2 (τ a).property.2
    · rw [extend_moving]
      have ht : τ (pairDirection u S hc P) = pairDirection u S hc (movePair σ P) :=
        push_direction_apply hc σ P
      exact (direction_incidence hc P a).trans (by
        rw [← τ.injective.eq_iff,ht]
        exact (direction_incidence hc _ _).symm)

#print axioms planeAut
#print axioms extendAffine



end Effective
end ChebyshevLocal
