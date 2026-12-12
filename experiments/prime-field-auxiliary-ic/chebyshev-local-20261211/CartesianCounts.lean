import CartesianFamilies

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {ι : Type*} [Fintype ι] [Nonempty ι]
variable {F : ι → OrientedLift K h → OrientedLift K h → Prop}
variable (o : OrientedLift K h)
variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

theorem cartesian_sizes (p : CartesianFamilies K h ι) (i : ι) :
    classSize (p.val i) o = coordinateSize (cartesianEquiv o hc hq p) i :=
  congrFun (family_assignment o hc hq p).choose_spec.1 i

theorem cartesian_size_formula (p : CartesianFamilies K h ι) (i : ι) (y : OrientedLift K h) :
    classSize (p.val i) y =
      (∏ q ∈ otherPrimes (cartesianEquiv o hc hq p) i,
        q ^ (Fintype.card K - 1).factorization q)^2 := by
  obtain ⟨hf,_⟩ := p.property
  exact (uniform_size hc hq (hf i) y o).trans (cartesian_sizes o hc hq p i)

theorem unused_iff_universal (p : CartesianFamilies K h ι) (i : ι) :
    (∀ q, cartesianEquiv o hc hq p q ≠ i) ↔ p.val i = fun _ _ => True := by
  rw [← allocated_full (by omega),← cartesian_sizes]
  obtain ⟨hf,_⟩ := p.property
  constructor
  · intro he
    exact partition_unique hc hq (hf i) join_all_invariant o (he.trans (all_class_size hc o).symm)
  · intro he
    rw [he,all_class_size hc]

theorem cartesian_equiv_independent (x y : OrientedLift K h) :
    cartesianEquiv (ι := ι) x hc hq = cartesianEquiv y hc hq := by
  apply Equiv.ext
  intro p
  apply coordinate_injective
  funext i
  obtain ⟨hf,_⟩ := p.property
  rw [← cartesian_sizes,← cartesian_sizes,uniform_size hc hq (hf i) x y]

include hc hq in
theorem cartesian_count :
    Nat.card (CartesianFamilies K h ι) =
      Fintype.card ι ^ (Fintype.card K - 1).primeFactors.card := by
  rw [Nat.card_congr (cartesianEquiv (joinOrigin hc K) hc hq),PrimeAssignment,
    Nat.card_eq_fintype_card,Fintype.card_fun,Fintype.card_coe]

#print axioms cartesian_sizes
#print axioms cartesian_size_formula
#print axioms unused_iff_universal
#print axioms cartesian_equiv_independent
#print axioms cartesian_count

end Effective
end ChebyshevLocal
