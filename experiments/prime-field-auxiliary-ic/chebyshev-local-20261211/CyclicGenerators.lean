import ThreeInversion

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G]

def subgroupClass (S : Subgroup G) : Set (Subgroup G) :=
  Set.range fun z : G => S.map (MulAut.conj z).toMonoidHom

theorem subgroup_mem_class (S : Subgroup G) : S ∈ subgroupClass S :=
  ⟨1,by ext x; simp [Subgroup.mem_map]⟩

theorem powers_conj (x z : G) :
    (Subgroup.zpowers x).map (MulAut.conj z).toMonoidHom =
      Subgroup.zpowers (z*x*z⁻¹) := MonoidHom.map_zpowers _ _

theorem powers_class_congr {x y : G} (hc : IsConj x y) :
    subgroupClass (Subgroup.zpowers x) = subgroupClass (Subgroup.zpowers y) := by
  obtain ⟨z,rfl⟩ := isConj_iff.mp hc
  ext S
  constructor
  · rintro ⟨u,rfl⟩
    exact ⟨u*z⁻¹,by simp only [powers_conj]; simp [mul_assoc]⟩
  · rintro ⟨u,rfl⟩
    exact ⟨u*z,by simp only [powers_conj]; simp [mul_assoc]⟩

theorem three_generators {x y : G} (hx : orderOf x = 3) (hy : y ≠ 1)
    (hm : y ∈ Subgroup.zpowers x) : y = x ∨ y = x⁻¹ := by
  obtain ⟨k,rfl⟩ := Subgroup.mem_zpowers_iff.mp hm
  rw [← zpow_mod_orderOf x k,hx] at hy ⊢
  have he : k % (↑(3 : ℕ) : ℤ) = 0 ∨ k % (↑(3 : ℕ) : ℤ) = 1 ∨
      k % (↑(3 : ℕ) : ℤ) = 2 := by omega
  rcases he with e|e|e
  · rw [e,zpow_zero] at hy
    exact (hy rfl).elim
  · exact Or.inl (by rw [e,zpow_one])
  · right
    rw [e,show (2:ℤ) = ↑(2:ℕ) by rfl,zpow_natCast]
    exact mul_eq_one_iff_eq_inv.mp (by rw [← pow_succ,show (2+1 : ℕ) = 3 by rfl,← hx,pow_orderOf_eq_one])

theorem three_subgroup_iff {x y : G} (hx : orderOf x = 3) (hy : orderOf y = 3) :
    subgroupClass (Subgroup.zpowers x) = subgroupClass (Subgroup.zpowers y) ↔
      IsConj x y ∨ IsConj x y⁻¹ := by
  constructor
  · intro he
    have hm := subgroup_mem_class (Subgroup.zpowers y)
    rw [← he] at hm
    obtain ⟨z,hz⟩ := hm
    simp only [powers_conj] at hz
    have hn : z*x*z⁻¹ ≠ 1 := by
      intro hu
      have ht := isConj_one_left.mp (isConj_iff.mpr ⟨z,hu⟩)
      simp [ht] at hx
    have hmem := Subgroup.mem_zpowers (z*x*z⁻¹)
    rw [hz] at hmem
    exact (three_generators hy hn hmem).imp (fun e => isConj_iff.mpr ⟨z,e⟩)
      (fun e => isConj_iff.mpr ⟨z,e⟩)
  · rintro (hc|hc)
    · exact powers_class_congr hc
    · exact (powers_class_congr hc).trans (by rw [Subgroup.zpowers_inv])

def generatedClass : ConjClasses G → Set (Subgroup G) :=
  Quotient.lift (fun x : G => subgroupClass (Subgroup.zpowers x))
    (fun _ _ h => powers_class_congr h)

def threeGroup (C : AllThrees H K) := generatedClass C.val

abbrev ThreeGroups (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  ↥(Set.range (threeGroup (H := H) (K := K)))

theorem three_group_card (C : AllThrees H K) (S : Subgroup (Effective H K))
    (hS : S ∈ threeGroup C) : Nat.card S = 3 := by
  obtain ⟨_,x,hx,rfl⟩ := C
  change S ∈ subgroupClass (Subgroup.zpowers x) at hS
  obtain ⟨z,rfl⟩ := hS
  simp only [powers_conj,Nat.card_zpowers]
  change orderOf (MulAut.conj z x) = _
  rw [MulEquiv.orderOf_eq,hx]

def reverseThree (C : AllThrees H K) : AllThrees H K :=
  ⟨inverseClass C.val,by
    obtain ⟨x,hx,he⟩ := C.property
    exact ⟨x⁻¹,by rw [orderOf_inv,hx],by rw [← he,inverse_mk]⟩⟩

theorem three_group_eq (C D : AllThrees H K) :
    threeGroup C = threeGroup D ↔ C = D ∨ C = reverseThree D := by
  obtain ⟨_,x,hx,rfl⟩ := C
  obtain ⟨_,y,hy,rfl⟩ := D
  simp only [Subtype.ext_iff,reverseThree,inverse_mk,ConjClasses.mk_eq_mk_iff_isConj]
  exact three_subgroup_iff hx hy

#print axioms subgroup_mem_class
#print axioms powers_conj
#print axioms powers_class_congr
#print axioms three_generators
#print axioms three_subgroup_iff
#print axioms three_group_card
#print axioms three_group_eq

end Effective
end ChebyshevLocal
