import CentralJoin

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

theorem through_pair_join (u : CubeFiber K h) (S T : ThroughSix u.val) (hne : S ≠ T) :
    ∃ c : centralTwos u S, orderOf c.val = 2 ∧
      S.val ⊔ T.val = S.val ⊔ Subgroup.zpowers c.val := by
  obtain ⟨z,he⟩ := generated_six_surjective (cube_order u) S
  have hz : z.val ∈ S.val := by rw [← he]; exact (six_members _ _).2
  obtain ⟨c,rfl⟩ := (twist_bijective u S z hz).surjective T
  refine ⟨c,orderOf_eq_prime c.property.2 ?_,twist_join u S z hz c⟩
  intro hc
  apply hne
  apply Subtype.ext
  change S.val = sixGroup u.val (z.val*c.val)
  rw [hc,mul_one,inverter_generates (cube_order u) S z hz]

theorem through_pair_product (u : CubeFiber K h) (S T : ThroughSix u.val) (hne : S ≠ T) :
    ∃ c : Effective H K, c ∈ subCentral S.val ∧ orderOf c = 2 ∧
      S.val ⊔ T.val = S.val ⊔ Subgroup.zpowers c ∧
      Nonempty ((↥S.val × ↥(Subgroup.zpowers c)) ≃* ↥(S.val ⊔ T.val : Subgroup _)) := by
  obtain ⟨c,ho,he⟩ := through_pair_join u S T hne
  refine ⟨c.val,c.property.1,ho,he,?_⟩
  rw [he]
  exact ⟨centralJoinEquiv (cube_order u) S _ (Subgroup.zpowers_le.mpr c.property.1)⟩

theorem fiber_pair_product (u : CubeFiber K h) (S : ThroughSix u.val)
    (A B : AtNormal S) (hne : A ≠ B) :
    ∃ c : Effective H K, c ∈ subCentral A.val.val ∧ orderOf c = 2 ∧
      A.val.val ⊔ B.val.val = A.val.val ⊔ Subgroup.zpowers c ∧
      Nonempty ((↥A.val.val × ↥(Subgroup.zpowers c)) ≃* ↥(A.val.val ⊔ B.val.val : Subgroup _)) := by
  obtain ⟨T,rfl⟩ := (through_fiber_bijective u S).surjective A
  obtain ⟨U,rfl⟩ := (through_fiber_bijective u S).surjective B
  exact through_pair_product u T U (fun he => hne (congrArg _ he))

theorem fiber_pair_order (u : CubeFiber K h) (S : ThroughSix u.val)
    (A B : AtNormal S) (hne : A ≠ B) :
    Nat.card ↥(A.val.val ⊔ B.val.val : Subgroup _) = 12 := by
  obtain ⟨c,_,ho,_,⟨e⟩⟩ := fiber_pair_product u S A B hne
  rw [← Nat.card_congr e.toEquiv,Nat.card_prod,A.val.property.2.1,Nat.card_zpowers,ho]

#print axioms through_pair_join
#print axioms through_pair_product
#print axioms fiber_pair_product
#print axioms fiber_pair_order

end Effective
end ChebyshevLocal
