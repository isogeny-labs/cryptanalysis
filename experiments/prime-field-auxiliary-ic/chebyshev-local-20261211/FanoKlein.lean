import FanoKernel

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}

theorem cyclic_orders (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2) :
    Nat.card (DirectionKernel u S) = 4 ∧ Nat.card ↥(cyclicRestriction u S).range = 6 := by
  let _ := through_finite u S
  let _ : Finite (Equiv.Perm (CyclicPoints u S)) :=
    Nat.finite_of_card_ne_zero (by rw [cyclic_perm_count u S hc]; decide)
  have hk : Nat.card (DirectionKernel u S) ≤ 4 := by
    have ht := Nat.card_le_card_of_injective _ (kernel_eval_injective u S hc S)
    rwa [through_count_all u S,ite_eq_right hc] at ht
  have hr : Nat.card ↥(cyclicRestriction u S).range ≤ 6 := by
    have ht := Nat.card_le_card_of_injective (cyclicRestriction u S).range.subtype
      (Subgroup.subtype_injective _)
    rwa [cyclic_perm_count u S hc] at ht
  have hp : Nat.card (DirectionKernel u S) * Nat.card ↥(cyclicRestriction u S).range = 24 := by
    rw [← Subgroup.index_ker,DirectionKernel,Subgroup.card_mul_index,plane_aut_count u S hc]
  constructor
  · by_contra hn
    have := Nat.mul_le_mul (show Nat.card (DirectionKernel u S) ≤ 3 by omega) hr
    omega
  · by_contra hn
    have := Nat.mul_le_mul hk (show Nat.card ↥(cyclicRestriction u S).range ≤ 5 by omega)
    omega

theorem cyclic_surjective (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2) :
    Function.Surjective (cyclicRestriction u S) := by
  let _ : Finite (Equiv.Perm (CyclicPoints u S)) :=
    Nat.finite_of_card_ne_zero (by rw [cyclic_perm_count u S hc]; decide)
  apply MonoidHom.range_eq_top.mp
  apply Subgroup.eq_of_le_of_card_ge le_top
  rw [Subgroup.card_top,cyclic_perm_count u S hc,(cyclic_orders u S hc).2]

theorem direction_klein (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2) :
    IsKleinFour (DirectionKernel u S) := by
  have ho := (cyclic_orders u S hc).1
  refine ⟨ho,?_⟩
  have hd : Monoid.exponent (DirectionKernel u S) ∣ 2 :=
    Monoid.exponent_dvd_iff_forall_pow_eq_one.mpr (kernel_square hc)
  rcases (Nat.dvd_prime Nat.prime_two).mp hd with he|he
  · have ht (g : DirectionKernel u S) : g = 1 := by
      have hm := Monoid.pow_exponent_eq_one g
      rwa [he,pow_one] at hm
    let _ : Subsingleton (DirectionKernel u S) := ⟨fun a b => (ht a).trans (ht b).symm⟩
    have := Nat.card_unique (α := DirectionKernel u S)
    omega
  · exact he

#print axioms cyclic_orders
#print axioms cyclic_surjective
#print axioms direction_klein

end Effective
end ChebyshevLocal
