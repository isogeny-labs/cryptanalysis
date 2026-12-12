import CartesianCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {α ι : Type*} {s : Setoid α} {f g : α → ι}

def labelEmbedding (f : α → ι) (hf : Setoid.ker f = s) : Quotient s ↪ ι where
  toFun := Quotient.lift f (by
    intro a b h
    change s.r a b at h
    rw [← hf] at h
    exact h)
  inj' := by
    intro a b
    induction a, b using Quotient.inductionOn₂ with
    | _ x y =>
      intro h
      apply Quotient.sound
      change s.r x y
      rw [← hf]
      exact h

theorem equal_kernels_iff [Finite α] :
    Setoid.ker f = Setoid.ker g ↔ ∃ σ : Equiv.Perm ι, g = σ ∘ f := by
  constructor
  · intro he
    obtain ⟨σ,hσ⟩ := Equiv.Perm.exists_extending_pair
      (labelEmbedding f he) (labelEmbedding g rfl)
      (labelEmbedding f he).injective (labelEmbedding g rfl).injective
    exact ⟨σ,funext fun a => (hσ (Quotient.mk _ a)).symm⟩
  · rintro ⟨σ,rfl⟩
    apply Setoid.ext
    intro x y
    exact σ.injective.eq_iff.symm

abbrev LabelPartitions (α ι : Type*) :=
  {s : Setoid α // Nat.card (Quotient s) ≤ Nat.card ι}

theorem kernel_blocks (f : α → ι) :
    Nat.card (Quotient (Setoid.ker f)) = Nat.card (Set.range f) :=
  Nat.card_congr (Setoid.quotientKerEquivRange f)

def labelPartition [Finite ι] (f : α → ι) : LabelPartitions α ι :=
  ⟨Setoid.ker f,Nat.card_le_card_of_injective _ (Setoid.kerLift_injective f)⟩

theorem label_partition_surjective [Finite α] [Finite ι] :
    Function.Surjective (labelPartition (α := α) (ι := ι)) := by
  rintro ⟨t,hc⟩
  let _ := Fintype.ofFinite (Quotient t)
  let _ := Fintype.ofFinite ι
  rw [Nat.card_eq_fintype_card,Nat.card_eq_fintype_card] at hc
  obtain ⟨e⟩ := Function.Embedding.nonempty_of_card_le hc
  refine ⟨fun a => e (Quotient.mk t a),Subtype.ext ?_⟩
  apply Setoid.ext
  intro a b
  exact ⟨fun h => Quotient.exact (e.injective h),fun h => congrArg e (Quotient.sound h)⟩

#print axioms equal_kernels_iff
#print axioms kernel_blocks
#print axioms label_partition_surjective

end Effective
end ChebyshevLocal
