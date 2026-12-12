import TupleFibers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

theorem uniform_range_count {X Y : Type*} [Finite X] (f : X → Y) (m : ℕ)
    (h : ∀ y ∈ Set.range f, Nat.card {x // f x = y} = m) :
    Nat.card (Set.range f) * m = Nat.card X := by
  let _ := Fintype.ofFinite (Set.range f)
  let g := Set.rangeFactorization f
  have hc (t : Set.range f) : Nat.card {x // g x = t} = m := by
    have he : (fun x => g x = t) = (fun x => f x = t.val) :=
      funext fun _ => propext Subtype.ext_iff
    rw [he]
    exact h _ t.property
  have he := Nat.card_congr (Equiv.sigmaFiberEquiv g)
  rw [Nat.card_sigma] at he
  simp only [hc,Finset.sum_const,Finset.card_univ,smul_eq_mul] at he
  rw [Nat.card_eq_fintype_card]
  exact he

variable {h : ThreeVertex H} {ι : Type*}
variable {F : ι → OrientedLift K h → OrientedLift K h → Prop}
variable (hf : ∀ i, InvariantRelation (F i))

variable [Fintype ι] [Nonempty ι] (o : OrientedLift K h)

variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

include hc hq in
theorem tuple_image_product :
    Nat.card (Set.range (tupleProjection hf)) * univ.gcd (fun i => classSize (F i) o) =
      (Fintype.card K - 1)^2 := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  exact (uniform_range_count (tupleProjection hf) _ (fun _ ht =>
    projection_fiber hf o hc hq ht)).trans (lift_count K hc)

include hc hq in
theorem tuple_image_count :
    Nat.card (Set.range (tupleProjection hf)) =
      (Fintype.card K - 1)^2 / univ.gcd (fun i => classSize (F i) o) := by
  rw [← tuple_image_product hf o hc hq,Nat.mul_div_cancel _ (projection_gcd_pos hf o hc hq)]

include hc hq in
theorem compatible_tuple_count :
    Nat.card {t : ClassTuple hf // pairwiseTuple hf t} =
      (Fintype.card K - 1)^2 / univ.gcd (fun i => classSize (F i) o) := by
  have he : {t : ClassTuple hf | pairwiseTuple hf t} = Set.range (tupleProjection hf) :=
    Set.ext fun t => (projection_image hf hc hq t).symm
  change Nat.card ↥{t : ClassTuple hf | pairwiseTuple hf t} = _
  rw [he,tuple_image_count hf o hc hq]

#print axioms uniform_range_count
#print axioms tuple_image_product
#print axioms tuple_image_count
#print axioms compatible_tuple_count

end Effective
end ChebyshevLocal
