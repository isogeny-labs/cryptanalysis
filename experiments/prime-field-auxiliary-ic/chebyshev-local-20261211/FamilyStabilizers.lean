import RelabelFamilies

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {ι : Type*} [Fintype ι] [Nonempty ι]
variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

abbrev SupportPartitions (K : Type*) [Field K] [Fintype K] (ι : Type*) :=
  LabelPartitions ↥(Fintype.card K - 1).primeFactors ι

def supportPartition (p : CartesianFamilies K h ι) : SupportPartitions K ι :=
  labelPartition (assignmentChart hc hq p)

def usedCoordinates (p : CartesianFamilies K h ι) : Set ι :=
  {i | p.val i ≠ (fun _ _ => True)}

include hc hq in
theorem used_coordinates_range (p : CartesianFamilies K h ι) :
    usedCoordinates p = Set.range (assignmentChart hc hq p) := by
  ext i
  change p.val i ≠ (fun _ _ => True) ↔ ∃ a, assignmentChart hc hq p a = i
  rw [ne_eq,← unused_iff_universal (joinOrigin hc K) hc hq]
  simp only [not_forall,not_not]
  rfl

theorem used_count (p : CartesianFamilies K h ι) :
    Nat.card (usedCoordinates p) = Nat.card (Quotient (supportPartition hc hq p).val) := by
  rw [used_coordinates_range hc hq]
  exact (kernel_blocks _).symm

theorem family_stabilizer (p : CartesianFamilies K h ι) (σ : Equiv.Perm ι) :
    relabelFamily hc hq σ p = p ↔ ∀ i ∈ usedCoordinates p, σ i = i := by
  rw [← (assignmentChart hc hq).injective.eq_iff,relabel_assignment,used_coordinates_range hc hq]
  constructor
  · rintro he _ ⟨q,rfl⟩
    exact congrFun he q
  · intro he
    exact funext fun q => he _ ⟨q,rfl⟩

theorem support_partition_iff (p q : CartesianFamilies K h ι) :
    supportPartition hc hq p = supportPartition hc hq q ↔
      ∃ σ : Equiv.Perm ι, ∀ i, q.val (σ i) = p.val i := by
  rw [Subtype.ext_iff]
  change Setoid.ker (assignmentChart hc hq p) = Setoid.ker (assignmentChart hc hq q) ↔ _
  rw [equal_kernels_iff]
  exact exists_congr fun σ => (relabel_iff hc hq σ p q).symm

theorem support_partition_surjective :
    Function.Surjective (supportPartition (ι := ι) hc hq) :=
  label_partition_surjective.comp (assignmentChart hc hq).surjective

#print axioms used_coordinates_range
#print axioms used_count
#print axioms family_stabilizer
#print axioms support_partition_iff
#print axioms support_partition_surjective

end Effective
end ChebyshevLocal
