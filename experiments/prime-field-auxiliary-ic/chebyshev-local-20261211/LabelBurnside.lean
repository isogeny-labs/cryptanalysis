import LabelFixedPoints

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {ι : Type*} [Fintype ι] [Nonempty ι]
variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

theorem label_burnside_fibers :
    (Fintype.card ι).factorial * Nat.card (UnlabeledFamilies K h ι) =
      ∑ σ : Equiv.Perm ι, Nat.card (familyFixedBy hc hq σ) := by
  let _ := labelAction (ι := ι) hc hq
  let _ : Fintype (CartesianFamilies K h ι) :=
    Fintype.ofEquiv _ (assignmentChart hc hq).symm
  let _ := Fintype.ofFinite (Quotient (MulAction.orbitRel (Equiv.Perm ι) (CartesianFamilies K h ι)))
  have he := MulAction.sum_card_fixedBy_eq_card_orbits_mul_card_group (Equiv.Perm ι)
    (CartesianFamilies K h ι)
  have heq : MulAction.orbitRel (Equiv.Perm ι) (CartesianFamilies K h ι) =
      familyRelabeling K h ι := label_orbit_relation hc hq
  rw [Fintype.card_perm,← Nat.card_eq_fintype_card (α := Quotient _),heq,mul_comm] at he
  refine he.symm.trans (Finset.sum_congr rfl ?_)
  intro σ _
  exact Nat.card_eq_fintype_card.symm

include hc hq in
theorem label_burnside :
    (Fintype.card ι).factorial * Nat.card (UnlabeledFamilies K h ι) =
      ∑ σ : Equiv.Perm ι,
        Nat.card {i // σ i = i} ^ (Fintype.card K - 1).primeFactors.card := by
  rw [label_burnside_fibers hc hq]
  exact Finset.sum_congr rfl fun σ _ => label_fixed_count hc hq σ

include hc hq in
theorem unlabeled_count :
    Nat.card (UnlabeledFamilies K h ι) =
      (∑ σ : Equiv.Perm ι,
        Nat.card {i // σ i = i} ^ (Fintype.card K - 1).primeFactors.card) /
        (Fintype.card ι).factorial := by
  rw [← label_burnside hc hq,mul_comm,Nat.mul_div_cancel _ (Nat.factorial_pos _)]

include hc hq in
theorem partition_burnside (ι : Type*) [Fintype ι] [Nonempty ι] :
    (Fintype.card ι).factorial * Nat.card (SupportPartitions K ι) =
      ∑ σ : Equiv.Perm ι,
        Nat.card {i // σ i = i} ^ (Fintype.card K - 1).primeFactors.card := by
  rw [← Nat.card_congr (unlabeledEquiv hc hq),label_burnside hc hq]

#print axioms label_burnside_fibers
#print axioms label_burnside
#print axioms unlabeled_count
#print axioms partition_burnside

end Effective
end ChebyshevLocal
