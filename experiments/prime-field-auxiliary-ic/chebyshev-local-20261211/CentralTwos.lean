import NormalizerMultiplicities

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

def centralTwos (u : CubeFiber K h) (S : ThroughSix u.val) : Subgroup (Effective H K) where
  carrier := {c | c ∈ subCentral S.val ∧ c^2 = 1}
  one_mem' := ⟨Subgroup.one_mem _,one_pow _⟩
  mul_mem' := by
    rintro a b ⟨ha,hp⟩ ⟨hb,hq⟩
    let c : subNormal S.val := ⟨b,Subgroup.centralizer_le_normalizer _ hb⟩
    let d : subNormal S.val := ⟨a,Subgroup.centralizer_le_normalizer _ ha⟩
    have he := Subgroup.mem_center_iff.mp ((normal_center_iff u S c).mpr hb) d
    have hc : Commute a b := congrArg Subtype.val he
    exact ⟨Subgroup.mul_mem _ ha hb,by rw [hc.mul_pow,hp,hq,one_mul]⟩
  inv_mem' := by
    rintro a ⟨ha,hp⟩
    exact ⟨Subgroup.inv_mem _ ha,by rw [inv_pow,hp,inv_one]⟩

theorem central_twos_le (u : CubeFiber K h) (S : ThroughSix u.val) :
    centralTwos u S ≤ subCentral S.val := fun _ hc => hc.1

def centralSignMap (u : CubeFiber K h) (S : ThroughSix u.val) :
    ReverserDiagonal K h → ↥(centralTwos u S) := fun d =>
  ⟨diagonalMap H K d.val,(fixed_central_iff u S _).mpr d.property.1,
    by rw [← map_pow,d.property.2,map_one]⟩

theorem central_sign_bijective (u : CubeFiber K h) (S : ThroughSix u.val) :
    Function.Bijective (centralSignMap u S) := by
  constructor
  · exact fun _ _ he => Subtype.ext (diagonal_injective (H := H) (congrArg Subtype.val he))
  · rintro ⟨a,ha,hp⟩
    obtain ⟨d,rfl⟩ := (kernel_image a).mp (six_central_kernel u S a ha)
    have hd : d^2 = 1 := diagonal_injective (H := H) (by rw [map_pow,hp,map_one])
    exact ⟨⟨d,(fixed_central_iff u S _).mp ha,hd⟩,rfl⟩

def centralSigns (u : CubeFiber K h) (S : ThroughSix u.val) :
    ↥(centralTwos u S) ≃ CycleSigns K :=
  (Equiv.ofBijective _ (central_sign_bijective u S)).symm.trans (reverserSigns K h)

theorem sign_card_all (K : Type*) [Field K] :
    Nat.card (Signs K) = if ringChar K = 2 then 1 else 2 := by
  let f : Bool → Signs K := fun b => ⟨bitSign K b,bitSign_square K b⟩
  have hs : Function.Surjective f := by
    rintro ⟨u,hu⟩
    obtain ⟨b,rfl⟩ := bitSign_surj u hu
    exact ⟨b,rfl⟩
  split
  next he =>
    apply Nat.card_eq_one_iff_unique.mpr
    refine ⟨⟨fun a b => ?_⟩,⟨f false⟩⟩
    obtain ⟨i,rfl⟩ := hs a
    obtain ⟨j,rfl⟩ := hs b
    exact Subtype.ext ((bitSign_two he i).trans (bitSign_two he j).symm)
  next he =>
    have hi : Function.Injective f := fun _ _ ht => bitSign_inj he (congrArg Subtype.val ht)
    rw [← Nat.card_congr (Equiv.ofBijective _ ⟨hi,hs⟩)]
    simp

theorem central_twos_card (u : CubeFiber K h) (S : ThroughSix u.val) :
    Nat.card ↥(centralTwos u S) = if ringChar K = 2 then 1 else 4 := by
  rw [Nat.card_congr (centralSigns u S),CycleSigns,Nat.card_prod,sign_card_all]
  split <;> rfl

#print axioms centralTwos
#print axioms centralSigns

#print axioms central_twos_le
#print axioms central_sign_bijective
#print axioms sign_card_all
#print axioms central_twos_card

end Effective
end ChebyshevLocal
