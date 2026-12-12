import RotationNormalizer

noncomputable section
namespace ChebyshevLocal
open scoped Classical commutatorElement
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {x : G}

-- Two actions by identity or inversion commute on x.
theorem signs_fix_commutator (a b : G)
    (ha : MulAut.conj a x = x ∨ MulAut.conj a x = x⁻¹)
    (hb : MulAut.conj b x = x ∨ MulAut.conj b x = x⁻¹) :
    Commute ⁅a,b⁆ x := by
  have he : ⁅a,b⁆ * (b*a) = a*b := by simp [commutatorElement_def,mul_assoc]
  have ht : MulAut.conj (a*b) x = MulAut.conj (b*a) x := by
    rw [map_mul,map_mul,MulAut.mul_apply,MulAut.mul_apply]
    rcases ha with ha|ha <;> rcases hb with hb|hb <;> simp only [ha,hb,map_inv,inv_inv]
  have hw : MulAut.conj ⁅a,b⁆ (MulAut.conj (b*a) x) = MulAut.conj (b*a) x := by
    rw [← MulAut.mul_apply,← map_mul,he,ht]
  have hs : MulAut.conj (b*a) x = x ∨ MulAut.conj (b*a) x = x⁻¹ := by
    rw [map_mul,MulAut.mul_apply]
    rcases ha with ha|ha <;> rcases hb with hb|hb <;> simp only [ha,hb,map_inv,inv_inv,true_or,or_true]
  have hf : MulAut.conj ⁅a,b⁆ x = x := by
    rcases hs with hs|hs
    · rwa [hs] at hw
    · rwa [hs,map_inv,inv_inj] at hw
  exact mul_inv_eq_iff_eq_mul.mp hf

theorem rotation_of_commuting (hx : orderOf x = 3) (S : ThroughSix x)
    (a : G) (ha : a ∈ S.val) (hc : Commute a x) : a ∈ Subgroup.zpowers x := by
  obtain ⟨z,rfl⟩ := generated_six_surjective hx S
  rcases (six_elements hx z a).mp ha with rfl|rfl|rfl|hr
  · exact Subgroup.one_mem _
  · exact Subgroup.mem_zpowers _
  · exact Subgroup.inv_mem _ (Subgroup.mem_zpowers _)
  · exact (inverter_not_commute hx ⟨a,reflection_inverts hx z hr⟩ hc).elim

theorem reflection_commutator (hx : orderOf x = 3) (z : Inverters x) : ⁅z.val,x⁆ = x := by
  have hp : x*x = x⁻¹ := mul_eq_one_iff_eq_inv.mp
    (by rw [← pow_two,← pow_succ]; exact (congrArg (fun k : ℕ => x^k) hx.symm).trans (pow_orderOf_eq_one x))
  rw [commutatorElement_def,z.property.2,← mul_inv_rev,hp,inv_inv]

variable {h : ThreeVertex H}

theorem normal_commutator_mem (u : CubeFiber K h) (S : ThroughSix u.val)
    (a b : subNormal S.val) : ⁅a.val,b.val⁆ ∈ S.val := by
  obtain ⟨p,hp,_⟩ := normal_factor_unique (cube_order u) S b
  let c : subNormal S.val := ⟨p.2.val,Subgroup.centralizer_le_normalizer _ p.2.property⟩
  have hc := (normal_center_iff u S c).mpr p.2.property
  have he : a.val*p.2.val = p.2.val*a.val :=
    congrArg Subtype.val (Subgroup.mem_center_iff.mp hc a)
  have ht : p.2.val*a.val⁻¹ = a.val⁻¹*p.2.val := (show Commute a.val p.2.val from he).inv_left.symm
  have hm := (Subgroup.mem_normalizer_iff.mp a.property p.1.val).mp p.1.property
  rw [commutatorElement_def,← hp,mul_inv_rev,← mul_assoc,← mul_assoc a.val,
    mul_assoc _ p.2.val,ht,← mul_assoc,mul_inv_cancel_right]
  exact S.val.mul_mem hm (S.val.inv_mem p.1.property)

#print axioms signs_fix_commutator
#print axioms rotation_of_commuting
#print axioms reflection_commutator
#print axioms normal_commutator_mem

end Effective
end ChebyshevLocal
