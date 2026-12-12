import LabelKernels

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

theorem coordinate_relabel {n : ℕ} {ι : Type*} (σ : Equiv.Perm ι)
    (f : ↥n.primeFactors → ι) (i : ι) :
    coordinateSize (σ ∘ f) (σ i) = coordinateSize f i := by
  have he : otherPrimes (σ ∘ f) (σ i) = otherPrimes f i := by
    ext p
    simp only [otherPrimes,Finset.mem_filter,Function.comp_apply,ne_eq,σ.injective.eq_iff]
  rw [coordinateSize,coordinateSize,he]

variable {h : ThreeVertex H} {ι : Type*} [Fintype ι] [Nonempty ι]
variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

def assignmentChart : CartesianFamilies K h ι ≃ PrimeAssignment K ι :=
  cartesianEquiv (joinOrigin hc K) hc hq

def relabelFamily (σ : Equiv.Perm ι) (p : CartesianFamilies K h ι) :
    CartesianFamilies K h ι :=
  (assignmentChart hc hq).symm (σ ∘ assignmentChart hc hq p)

theorem relabel_assignment (σ : Equiv.Perm ι) (p : CartesianFamilies K h ι) :
    assignmentChart hc hq (relabelFamily hc hq σ p) = σ ∘ assignmentChart hc hq p :=
  (assignmentChart hc hq).apply_symm_apply _

theorem relabel_coordinate (σ : Equiv.Perm ι) (p : CartesianFamilies K h ι) (i : ι) :
    (relabelFamily hc hq σ p).val (σ i) = p.val i := by
  obtain ⟨hf,_⟩ := p.property
  obtain ⟨hg,_⟩ := (relabelFamily hc hq σ p).property
  let o := joinOrigin hc K
  apply partition_unique hc hq (hg (σ i)) (hf i) o
  rw [cartesian_sizes o hc hq,cartesian_sizes o hc hq]
  change coordinateSize (assignmentChart hc hq (relabelFamily hc hq σ p)) (σ i) =
    coordinateSize (assignmentChart hc hq p) i
  rw [relabel_assignment,coordinate_relabel]

theorem relabel_iff (σ : Equiv.Perm ι) (p q : CartesianFamilies K h ι) :
    (∀ i, q.val (σ i) = p.val i) ↔ assignmentChart hc hq q = σ ∘ assignmentChart hc hq p := by
  rw [← relabel_assignment,(assignmentChart hc hq).injective.eq_iff]
  constructor
  · intro he
    apply Subtype.ext
    funext j
    obtain ⟨i,rfl⟩ := σ.surjective j
    exact (he i).trans (relabel_coordinate hc hq σ p i).symm
  · rintro rfl
    exact relabel_coordinate hc hq σ p

theorem family_relabel_one (p : CartesianFamilies K h ι) : relabelFamily hc hq 1 p = p := by
  apply (assignmentChart hc hq).injective
  rw [relabel_assignment]
  rfl

theorem family_relabel_mul (σ τ : Equiv.Perm ι) (p : CartesianFamilies K h ι) :
    relabelFamily hc hq (σ * τ) p = relabelFamily hc hq σ (relabelFamily hc hq τ p) := by
  apply (assignmentChart hc hq).injective
  rw [relabel_assignment,relabel_assignment,relabel_assignment]
  rfl

#print axioms coordinate_relabel
#print axioms relabel_assignment
#print axioms relabel_coordinate
#print axioms relabel_iff
#print axioms family_relabel_one
#print axioms family_relabel_mul

end Effective
end ChebyshevLocal
