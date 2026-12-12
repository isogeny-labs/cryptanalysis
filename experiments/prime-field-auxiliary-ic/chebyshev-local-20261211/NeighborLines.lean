import NeighborCrossings

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

variable {x y z : OrientedLift K h}

abbrev RemainingWeights (x y : OrientedLift K h) (j : Fin 3) :=
  {a : Kˣ // a ≠ weightAt x j ∧ a ≠ weightAt y j}

variable {i j : Fin 3}

theorem line_weight (hxy : x ≠ y) (hi : weightAt x i = weightAt y i)
    (u : WithInverter x y) : weightAt x i = weightAt u.val.val i := by
  obtain ⟨k,hk,hu⟩ := (triple_inversion _ _ _).mp u.property
  rwa [weight_unique hxy hi hk]

def lineParameter (hxy : x ≠ y) (hi : weightAt x i = weightAt y i) (hne : i ≠ j)
    (u : WithInverter x y) : RemainingWeights x y j :=
  let he := line_weight hxy hi u
  ⟨weightAt u.val.val j,
    fun ht => hne (weight_unique u.val.property.1 he.symm ht),
    fun ht => hne (weight_unique u.val.property.2.1 (he.symm.trans hi) ht)⟩

theorem line_bijective (hxy : x ≠ y) (hi : weightAt x i = weightAt y i) (hne : i ≠ j) :
    Function.Bijective (lineParameter hxy hi hne) := by
  constructor
  · intro u v he
    apply Subtype.ext
    apply Subtype.ext
    by_contra hn
    exact hne (weight_unique hn ((line_weight hxy hi u).symm.trans (line_weight hxy hi v))
      (show weightAt u.val.val j = weightAt v.val.val j from congrArg Subtype.val he))
  · intro a
    obtain ⟨z,⟨hz,hj⟩,_⟩ := weight_cross x hne (weightAt x i) a.val
    have hx : z ≠ x := fun he => a.property.1 (by rw [he] at hj; exact hj.symm)
    have hy : z ≠ y := fun he => a.property.2 (by rw [he] at hj; exact hj.symm)
    let u : CommonNeighbors x y := ⟨z,hx,hy,(weight_match x z).mpr ⟨i,hz.symm⟩,
      (weight_match y z).mpr ⟨i,(hz.trans hi).symm⟩⟩
    have ha := (triple_inversion x y z).mpr ⟨i,hi,hz.symm⟩
    exact ⟨⟨u,ha⟩,Subtype.ext hj⟩

theorem remaining_card [Fintype K] (hn : weightAt x j ≠ weightAt y j) :
    Nat.card (RemainingWeights x y j) = (Fintype.card K - 1) - 2 := by
  let s : Set Kˣ := {weightAt x j,weightAt y j}
  have hc : Fintype.card ↥s = 2 := by
    rw [← Nat.card_eq_fintype_card]
    exact Set.ncard_pair hn
  have he : RemainingWeights x y j ≃ {a : Kˣ // ¬a ∈ s} :=
    Equiv.subtypeEquivRight fun a => by simp [s]
  rw [Nat.card_congr he,Nat.card_eq_fintype_card,Fintype.card_subtype_compl (fun a => a ∈ s),
    Fintype.card_units,hc]

theorem line_count [Fintype K] (hxy : x ≠ y) (ha : (jointInverters x.val y.val).Nonempty) :
    Nat.card (WithInverter x y) = (Fintype.card K - 1) - 2 := by
  obtain ⟨k,hk⟩ := (weight_match x y).mp ha
  obtain ⟨l,hl⟩ := exists_ne k
  rw [Nat.card_congr (Equiv.ofBijective _ (line_bijective hxy hk hl.symm))]
  exact remaining_card (fun he => hl (weight_unique hxy he hk))

#print axioms line_weight
#print axioms line_bijective
#print axioms remaining_card
#print axioms line_count

end Effective
end ChebyshevLocal
