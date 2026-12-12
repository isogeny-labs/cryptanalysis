import SizeSpectrum

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

theorem only_extreme_sizes {n : ℕ} (hn : 4 ≤ n) :
    (∀ k, AdmissibleSize n k → k = 1 ∨ k = n^2) ↔ n.Prime := by
  constructor
  · intro he
    refine Nat.prime_def.mpr ⟨by omega,fun d hd => ?_⟩
    rcases he (d^2) (Or.inl ⟨d,hd,rfl⟩) with h1|h2
    · left
      nlinarith
    · right
      nlinarith
  · intro hp k hk
    rcases hk with ⟨d,hd,rfl⟩|⟨d,hd,rfl⟩
    · rcases (Nat.prime_def.mp hp).2 d hd with rfl|rfl
      · exact Or.inl (by decide)
      · exact Or.inr rfl
    · have ht := (Nat.prime_def.mp hp).2 3 (dvd_trans (dvd_mul_right 3 d) hd)
      omega

variable {h : ThreeVertex H}

def JoinPrimitive (K : Type*) [Field K] (h : ThreeVertex H) :=
  ∀ R : OrientedLift K h → OrientedLift K h → Prop, InvariantRelation R →
    R = Eq ∨ R = (fun _ _ => True)

theorem join_eq_invariant : InvariantRelation (Eq (α := OrientedLift K h)) :=
  ⟨⟨fun _ => rfl,Eq.symm,Eq.trans⟩,fun e _ _ hxy => congrArg e.val hxy⟩

theorem join_all_invariant :
    InvariantRelation (fun _ _ : OrientedLift K h => True) :=
  ⟨⟨fun _ => trivial,fun _ => trivial,fun _ _ => trivial⟩,fun _ _ _ _ => trivial⟩

theorem eq_class_size (x : OrientedLift K h) : classSize Eq x = 1 := by
  let e : {y // y = x} ≃ Unit :=
    { toFun := fun _ => ()
      invFun := fun _ => ⟨x,rfl⟩
      left_inv := fun y => Subtype.ext y.property.symm
      right_inv := fun _ => rfl }
  exact (Nat.card_congr e).trans (by simp)

variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

include hc in
theorem all_class_size (x : OrientedLift K h) :
    classSize (fun _ _ => True) x = (Fintype.card K - 1)^2 := by
  let e : { _y : OrientedLift K h // True } ≃ OrientedLift K h :=
    ⟨Subtype.val,fun y => ⟨y,trivial⟩,fun _ => rfl,fun _ => rfl⟩
  exact (Nat.card_congr e).trans (lift_count K hc)

include hc hq in
theorem primitive_iff_prime : JoinPrimitive K h ↔ (Fintype.card K - 1).Prime := by
  let x := joinOrigin hc K
  rw [← only_extreme_sizes (show 4 ≤ Fintype.card K - 1 by omega)]
  constructor
  · intro hp k hk
    obtain ⟨R,hr,rfl⟩ := (size_spectrum hc hq x k).mpr hk
    rcases hp R hr with rfl|rfl
    · exact Or.inl (eq_class_size x)
    · exact Or.inr (all_class_size hc x)
  · intro he R hr
    rcases he _ ((size_spectrum hc hq x _).mp ⟨R,hr,rfl⟩) with h1|h2
    · exact Or.inl (partition_unique hc hq hr join_eq_invariant x
        (h1.trans (eq_class_size x).symm))
    · exact Or.inr (partition_unique hc hq hr join_all_invariant x
        (h2.trans (all_class_size hc x).symm))

#print axioms only_extreme_sizes
#print axioms join_eq_invariant
#print axioms join_all_invariant
#print axioms eq_class_size
#print axioms all_class_size
#print axioms primitive_iff_prime

end Effective
end ChebyshevLocal
