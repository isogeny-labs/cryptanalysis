import SubgroupStabilizers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

variable {H : Subgroup FourPerm}

def subgroupKernel (p : GroupTuples H K) := trivialTuple (liftTuple p)

def scalarTuple (H : Subgroup FourPerm) (v : Kˣ) : GroupTuples H K :=
  (1,(v^2)⁻¹,fun _ => v)

theorem subgroup_kernel_iff (p : GroupTuples H K) :
    subgroupKernel p ↔ ∃ v : Kˣ, p = scalarTuple H v := by
  rw [subgroupKernel,kernel_iff]
  constructor
  · rintro ⟨v,h⟩
    exact ⟨v,Prod.ext (Subtype.ext (congrArg Prod.fst h)) (congrArg (fun x : Transforms K => x.2) h)⟩
  · rintro ⟨v,rfl⟩
    exact ⟨v,rfl⟩

def subgroupKernelEquiv (H : Subgroup FourPerm) (K : Type*) [Field K] :
    Kˣ ≃ {p : GroupTuples H K // subgroupKernel p} where
  toFun v := ⟨scalarTuple H v,central_trivial v⟩
  invFun p := p.val.2.2 0
  left_inv _ := rfl
  right_inv p := by
    obtain ⟨p,hp⟩ := p
    obtain ⟨v,rfl⟩ := (subgroup_kernel_iff p).mp hp
    rfl

variable [Fintype K]

theorem subgroup_kernel_count (H : Subgroup FourPerm) :
    Nat.card {p : GroupTuples H K // subgroupKernel p} = Fintype.card K - 1 := by
  rw [← Nat.card_congr (subgroupKernelEquiv H K),Nat.card_eq_fintype_card,Fintype.card_units]

theorem subgroup_fixers_bound (H : Subgroup FourPerm) (q : Six K) :
    Fintype.card K - 1 ≤ groupFixers H q ∧
      (groupFixers H q = Fintype.card K - 1 ↔
        ∀ p : GroupTuples H K, applyTuple (liftTuple p) q = q ↔ subgroupKernel p) := by
  rw [← subgroup_kernel_count (K := K) H]
  let f : {p : GroupTuples H K // subgroupKernel p} →
      {p : GroupTuples H K // applyTuple (liftTuple p) q = q} := fun p => ⟨p.val,p.property q⟩
  have hi : Function.Injective f := by
    intro a b he
    have he' := congrArg Subtype.val he
    exact Subtype.ext he'
  refine ⟨Nat.card_le_card_of_injective f hi,?_,fun h =>
    Nat.card_congr (Equiv.subtypeEquivRight h)⟩
  intro h
  have hb : Function.Bijective f := by
    rw [Fintype.bijective_iff_injective_and_card]
    refine ⟨hi,?_⟩
    simpa only [groupFixers,Nat.card_eq_fintype_card] using h.symm
  intro p
  refine ⟨fun hp => ?_,fun hp => hp q⟩
  obtain ⟨u,hu⟩ := hb.2 ⟨p,hp⟩
  have he : u.val = p := congrArg Subtype.val hu
  exact he ▸ u.property

theorem subgroup_sharp (H : Subgroup FourPerm) (q : Six K) (n b : ℕ) (hn : 0 < n)
    (hp : n * groupFixers H q = b * (Fintype.card K-1)^5) :
    let t := Fintype.card K-1
    n ≤ b*t^4 ∧ (n = b*t^4 ↔ groupFixers H q = t) := by
  let t := Fintype.card K-1
  have ht : 0 < t := Nat.sub_pos_of_lt Fintype.one_lt_card
  have hb := (subgroup_fixers_bound H q).1
  have hm : n * groupFixers H q = b*t^4*t := by rw [hp]; unfold t; ring
  refine ⟨Nat.le_of_mul_le_mul_right ((Nat.mul_le_mul_left n hb).trans hm.le) ht,?_,?_⟩
  · intro h
    rw [← h] at hm
    exact Nat.eq_of_mul_eq_mul_left hn hm
  · intro h
    rw [h] at hm
    exact Nat.eq_of_mul_eq_mul_right ht hm

theorem klein_sharp (q : Six K) :
    let t := Fintype.card K-1
    kleinSize q ≤ 4*t^4 ∧ (kleinSize q = 4*t^4 ↔ groupFixers kleinSubgroup q = t) :=
  subgroup_sharp kleinSubgroup q _ _ (klein_size_pos q) (klein_stabilizer q)

theorem matching_sharp (q : Six K) :
    let t := Fintype.card K-1
    matchingSize q ≤ 8*t^4 ∧ (matchingSize q = 8*t^4 ↔ groupFixers matchingSubgroup q = t) :=
  subgroup_sharp matchingSubgroup q _ _ (matching_size_pos q) (matching_stabilizer q)

theorem klein_extreme_kernel (q : Six K) :
    kleinSize q = 4*(Fintype.card K-1)^4 ↔
      ∀ p : GroupTuples kleinSubgroup K, applyTuple (liftTuple p) q = q ↔ subgroupKernel p :=
  (klein_sharp q).2.trans (subgroup_fixers_bound _ q).2

theorem matching_extreme_kernel (q : Six K) :
    matchingSize q = 8*(Fintype.card K-1)^4 ↔
      ∀ p : GroupTuples matchingSubgroup K, applyTuple (liftTuple p) q = q ↔ subgroupKernel p :=
  (matching_sharp q).2.trans (subgroup_fixers_bound _ q).2

#print axioms subgroup_kernel_iff
#print axioms subgroup_kernel_count
#print axioms subgroup_fixers_bound
#print axioms subgroup_sharp
#print axioms klein_sharp
#print axioms matching_sharp
#print axioms klein_extreme_kernel
#print axioms matching_extreme_kernel

end ChebyshevLocal
