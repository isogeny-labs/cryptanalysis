import UnlabeledFamilies

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {ι : Type*} [Fintype ι] [Nonempty ι]
variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

@[instance_reducible] def labelAction : MulAction (Equiv.Perm ι) (CartesianFamilies K h ι) where
  smul := relabelFamily hc hq
  one_smul := family_relabel_one hc hq
  mul_smul := family_relabel_mul hc hq

def familyOrbit (p : CartesianFamilies K h ι) :=
  Set.range (fun σ => relabelFamily hc hq σ p)

def familyStabilizer (p : CartesianFamilies K h ι) :=
  {σ : Equiv.Perm ι // relabelFamily hc hq σ p = p}

def familyFixedBy (σ : Equiv.Perm ι) :=
  {p : CartesianFamilies K h ι // relabelFamily hc hq σ p = p}

theorem family_orbit_mem (p q : CartesianFamilies K h ι) :
    q ∈ familyOrbit hc hq p ↔ (familyRelabeling K h ι).r p q := by
  change (∃ σ, relabelFamily hc hq σ p = q) ↔ ∃ σ : Equiv.Perm ι, ∀ i, q.val (σ i) = p.val i
  apply exists_congr
  intro σ
  rw [relabel_iff hc hq,← relabel_assignment,(assignmentChart hc hq).injective.eq_iff,eq_comm]

theorem label_orbit_relation :
    let _ := labelAction (ι := ι) hc hq
    MulAction.orbitRel (Equiv.Perm ι) (CartesianFamilies K h ι) = familyRelabeling K h ι := by
  let _ := labelAction (ι := ι) hc hq
  apply Setoid.ext
  intro p q
  rw [MulAction.orbitRel_apply,MulAction.mem_orbit_iff]
  exact (family_orbit_mem hc hq q p).trans
    ⟨(familyRelabeling K h ι).iseqv.symm,(familyRelabeling K h ι).iseqv.symm⟩

def stabilizerOnUnused (p : CartesianFamilies K h ι) :
    familyStabilizer hc hq p ≃ Equiv.Perm ↥(usedCoordinates p)ᶜ := by
  let e := Equiv.Set.compl (Equiv.refl ↥(usedCoordinates p))
  refine Equiv.trans ?_ e
  refine Equiv.subtypeEquiv (Equiv.refl (Equiv.Perm ι)) ?_
  intro σ
  change relabelFamily hc hq σ p = p ↔ ∀ x : ↥(usedCoordinates p), σ x.val = x.val
  rw [family_stabilizer]
  exact ⟨fun h x => h x.val x.property,fun h i hi => h ⟨i,hi⟩⟩

theorem label_stabilizer_count (p : CartesianFamilies K h ι) :
    Nat.card (familyStabilizer hc hq p) =
      (Fintype.card ι - Nat.card (usedCoordinates p)).factorial := by
  rw [Nat.card_congr (stabilizerOnUnused hc hq p),Nat.card_eq_fintype_card,
    Fintype.card_perm,Fintype.card_compl_set,Nat.card_eq_fintype_card]

#print axioms family_orbit_mem
#print axioms label_orbit_relation
#print axioms label_stabilizer_count

end Effective
end ChebyshevLocal
