import RigidCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {x y z w : OrientedLift K h}
variable {i j k : Fin 3}

variable {A B : Set (OrientedLift K h)}

abbrev ExceptionalSets (K : Type*) [Field K] (h : ThreeVertex H) :=
  {A : Set (OrientedLift K h) // ExceptionalFour A}

theorem sign_block_eq : signBlock x = signBlock y ↔ x ∈ signBlock y := by
  constructor
  · intro he
    rw [← he]
    exact fun _ => Or.inl rfl
  · intro hx
    ext z
    have he (l : Fin 3) : (weightAt z l = weightAt x l ∨ weightAt z l = -weightAt x l) ↔
        (weightAt z l = weightAt y l ∨ weightAt z l = -weightAt y l) := by
      rcases hx l with ht|ht
      · rw [ht]
      · rw [ht,neg_neg,or_comm]
    exact forall_congr' he

def signClass (h2 : ringChar K ≠ 2) (x : OrientedLift K h) : ExceptionalSets K h :=
  ⟨signBlock x,block_exceptional x h2⟩

theorem sign_fiber (h2 : ringChar K ≠ 2) (A : ExceptionalSets K h) (x : OrientedLift K h) :
    signClass h2 x = A ↔ x ∈ A.val := by
  rw [Subtype.ext_iff]
  change signBlock x = A.val ↔ _
  obtain ⟨y,he⟩ := (sign_clique_iff.mp A.property).2
  rw [he,sign_block_eq]

theorem sign_fiber_card (h2 : ringChar K ≠ 2) (A : ExceptionalSets K h) :
    Nat.card {x : OrientedLift K h // signClass h2 x = A} = 4 := by
  have e : {x : OrientedLift K h // signClass h2 x = A} ≃ ↥A.val :=
    Equiv.subtypeEquivRight (sign_fiber h2 A)
  exact (Nat.card_congr e).trans (exceptional_size A.property)

variable [Fintype K]

theorem sign_multiplicity (hc : IsConj h.val h.val⁻¹) (h2 : ringChar K ≠ 2) :
    Nat.card (ExceptionalSets K h) * 4 = (Fintype.card K - 1)^2 := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  let _ := Fintype.ofFinite (ExceptionalSets K h)
  have he := Nat.card_congr (Equiv.sigmaFiberEquiv (signClass (h := h) h2))
  rw [Nat.card_sigma,lift_count K hc] at he
  simp only [sign_fiber_card,Finset.sum_const,Finset.card_univ,smul_eq_mul] at he
  rwa [Nat.card_eq_fintype_card]

theorem exceptional_count (K : Type*) [Field K] [Fintype K] (hc : IsConj h.val h.val⁻¹) :
    Nat.card (ExceptionalSets K h) =
      if ringChar K = 2 then 0 else (Fintype.card K - 1)^2 / 4 := by
  split
  next he =>
    let _ : IsEmpty (ExceptionalSets K h) := ⟨fun A => (sign_clique_iff.mp A.property).1 he⟩
    simp
  next he =>
    have hp := sign_multiplicity hc he
    omega

#print axioms sign_block_eq
#print axioms sign_fiber
#print axioms sign_fiber_card
#print axioms sign_multiplicity
#print axioms exceptional_count

end Effective
end ChebyshevLocal
