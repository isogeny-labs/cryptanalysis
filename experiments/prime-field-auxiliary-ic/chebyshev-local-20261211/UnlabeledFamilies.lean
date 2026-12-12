import FamilyStabilizers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {ι : Type*} [Fintype ι] [Nonempty ι]
variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

def familyRelabeling (K : Type*) [Field K] (h : ThreeVertex H) (ι : Type*) [Fintype ι] :
    Setoid (CartesianFamilies K h ι) where
  r p q := ∃ σ : Equiv.Perm ι, ∀ i, q.val (σ i) = p.val i
  iseqv := by
    constructor
    · exact fun _ => ⟨1,fun _ => rfl⟩
    · rintro p q ⟨σ,he⟩
      refine ⟨σ.symm,fun i => ?_⟩
      rw [← he,Equiv.apply_symm_apply]
    · rintro p q r ⟨σ,hσ⟩ ⟨τ,hτ⟩
      exact ⟨τ * σ,fun i => (hτ (σ i)).trans (hσ i)⟩

abbrev UnlabeledFamilies (K : Type*) [Field K] (h : ThreeVertex H) (ι : Type*) [Fintype ι] :=
  Quotient (familyRelabeling K h ι)

def orbitPartition : UnlabeledFamilies K h ι → SupportPartitions K ι :=
  Quotient.lift (supportPartition hc hq)
    (fun p q he => (support_partition_iff hc hq p q).mpr he)

theorem orbit_partition_bijective :
    Function.Bijective (orbitPartition (ι := ι) hc hq) := by
  constructor
  · intro x y
    induction x, y using Quotient.inductionOn₂ with
    | _ p q =>
      intro he
      exact Quotient.sound ((support_partition_iff hc hq p q).mp he)
  · intro t
    obtain ⟨p,hp⟩ := support_partition_surjective hc hq t
    exact ⟨Quotient.mk _ p,hp⟩

def unlabeledEquiv : UnlabeledFamilies K h ι ≃ SupportPartitions K ι :=
  Equiv.ofBijective _ (orbit_partition_bijective hc hq)

theorem unlabeled_equiv_apply (p : CartesianFamilies K h ι) :
    unlabeledEquiv hc hq (Quotient.mk _ p) = supportPartition hc hq p := rfl

theorem unlabeled_blocks (p : CartesianFamilies K h ι) :
    Nat.card (Quotient (unlabeledEquiv hc hq (Quotient.mk _ p)).val) =
      Nat.card (usedCoordinates p) := (used_count hc hq p).symm

#print axioms orbit_partition_bijective
#print axioms unlabeled_equiv_apply
#print axioms unlabeled_blocks

end Effective
end ChebyshevLocal
