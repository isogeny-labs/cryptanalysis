import IntervalSix

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

theorem twist_one (u : CubeFiber K h) (S : ThroughSix u.val) (z : Inverters u.val)
    (hz : z.val ∈ S.val) : twistSix u S z hz 1 = S := by
  apply Subtype.ext
  change sixGroup u.val (z.val*1) = S.val
  rw [mul_one,inverter_generates (cube_order u) S z hz]

theorem pair_members (u : CubeFiber K h) (S T U : ThroughSix u.val) (hne : S ≠ T) :
    U.val ≤ S.val ⊔ T.val ↔ U = S ∨ U = T := by
  refine ⟨?_,by rintro (rfl|rfl); exact le_sup_left; exact le_sup_right⟩
  obtain ⟨z,he⟩ := generated_six_surjective (cube_order u) S
  have hz : z.val ∈ S.val := by rw [← he]; exact (six_members _ _).2
  obtain ⟨c,rfl⟩ := (twist_bijective u S z hz).surjective T
  obtain ⟨d,rfl⟩ := (twist_bijective u S z hz).surjective U
  have ho : orderOf c.val = 2 := orderOf_eq_prime c.property.2 (fun hc =>
    hne ((twist_one u S z hz).symm.trans (congrArg _ (Subtype.ext hc.symm))))
  intro hu
  let M := S.val ⊔ (twistSix u S z hz c).val
  have hs : S.val ≤ M := le_sup_left
  have hd : d.val ∈ M := (M.mul_mem_cancel_left (hs hz)).mp (hu (twist_generator u S z hz d))
  have hp : d.val ∈ M ⊓ centralTwos u S := ⟨hd,d.property⟩
  have hl : Subgroup.zpowers c.val ≤ centralTwos u S := Subgroup.zpowers_le.mpr c.property
  unfold M at hp
  rw [twist_join,factor_recover u S le_rfl hl] at hp
  rcases two_power_mem ho hp with ht|ht
  · exact Or.inl ((congrArg (twistSix u S z hz) (show d = 1 from Subtype.ext ht)).trans
      (twist_one u S z hz))
  · exact Or.inr (congrArg _ (Subtype.ext ht))

abbrev FiberPair {G : Type*} [Group G] (x : G) :=
  {P : Finset (ThroughSix x) // P.card = 2}

def pairBranch (u : CubeFiber K h) (P : FiberPair u.val) :=
  P.val.sup (fun U => U.val)

theorem pair_eq (u : CubeFiber K h) (P : FiberPair u.val)
    (S T : ThroughSix u.val) (he : P.val = {S,T}) :
    pairBranch u P = S.val ⊔ T.val := by simp [pairBranch,he]

theorem pair_incidence (u : CubeFiber K h) (P : FiberPair u.val) (U : ThroughSix u.val) :
    U.val ≤ pairBranch u P ↔ U ∈ P.val := by
  obtain ⟨S,T,hne,he⟩ := Finset.card_eq_two.mp P.property
  rw [pair_eq u P S T he,pair_members u S T U hne,he]
  simp

theorem pair_branch_injective (u : CubeFiber K h) : Function.Injective (pairBranch u) := by
  intro P Q he
  apply Subtype.ext
  ext U
  rw [← pair_incidence u,← pair_incidence u,he]

theorem pair_branch_order (u : CubeFiber K h) (P : FiberPair u.val) :
    Nat.card ↥(pairBranch u P) = 12 := by
  obtain ⟨S,T,hne,he⟩ := Finset.card_eq_two.mp P.property
  obtain ⟨c,_,ho,_,⟨e⟩⟩ := through_pair_product u S T hne
  rw [pair_eq u P S T he,← Nat.card_congr e.toEquiv,Nat.card_prod,S.property.2.1,Nat.card_zpowers,ho]

theorem fiber_pair_count (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2) :
    Nat.card (FiberPair u.val) = 6 := by
  let _ := through_finite u S
  let _ := Fintype.ofFinite (ThroughSix u.val)
  have he := through_count_all u S
  rw [ite_eq_right hc,Nat.card_eq_fintype_card] at he
  rw [FiberPair,Nat.card_eq_fintype_card,Fintype.card_finset_len,he]
  decide

#print axioms twist_one
#print axioms pair_members
#print axioms pair_eq
#print axioms pair_incidence
#print axioms pair_branch_injective
#print axioms pair_branch_order
#print axioms fiber_pair_count

end Effective
end ChebyshevLocal
