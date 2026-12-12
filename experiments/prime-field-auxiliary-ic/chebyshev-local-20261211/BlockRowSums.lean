import EquitableBlocks

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {R : OrientedLift K h → OrientedLift K h → Prop}
variable {D S : Subgroup Kˣ} {U V : Subgroup ↥(productTriples K)}
variable {x x' y y' : OrientedLift K h} {i : Fin 3}
variable (hc : IsConj h.val h.val⁻¹)

def blockSetoid (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    Setoid (OrientedLift K h) := ⟨blockRelation h U,block_equivalence h U⟩

abbrev TargetBlock (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :=
  Quotient (blockSetoid h U)

def targetOf (U : Subgroup ↥(productTriples K)) (x : OrientedLift K h) : TargetBlock h U :=
  Quotient.mk _ x

theorem target_eq (b : TargetBlock h U) :
    targetOf U x = b ↔ blockRelation h U x b.out := by
  constructor
  · exact fun he => Quotient.exact (s := blockSetoid h U) (he.trans (Quotient.out_eq b).symm)
  · exact fun hr => (Quotient.sound (s := blockSetoid h U) hr).trans (Quotient.out_eq b)

def rowDegree (x : OrientedLift K h) (b : TargetBlock h U) :=
  blockDegree (blockRelation h U) x b.out

def targetFiber (b : TargetBlock h U) (P : OrientedLift K h → Prop) :
    {z : Subtype P // targetOf U z.val = b} ≃ {z // blockRelation h U z b.out ∧ P z} where
  toFun z := ⟨z.val.val,(target_eq b).mp z.property,z.val.property⟩
  invFun z := ⟨⟨z.val,z.property.2⟩,(target_eq b).mpr z.property.1⟩
  left_inv _ := rfl
  right_inv _ := rfl

variable [Fintype K]

instance finiteTargets (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    Fintype (TargetBlock h U) := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  exact Fintype.ofFinite _

theorem target_sum (U : Subgroup ↥(productTriples K)) (P : OrientedLift K h → Prop) :
    ∑ b : TargetBlock h U, Nat.card {z // blockRelation h U z b.out ∧ P z} =
      Nat.card (Subtype P) := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  have he := Nat.card_congr (Equiv.sigmaFiberEquiv (fun z : Subtype P => targetOf U z.val))
  rw [Nat.card_sigma] at he
  exact (sum_congr rfl (fun b _ => (Nat.card_congr (targetFiber b P)).symm)).trans he

theorem row_sum (U : Subgroup ↥(productTriples K)) (x : OrientedLift K h) :
    ∑ b : TargetBlock h U, rowDegree x b = 3 * ((Fintype.card K - 1) - 1) := by
  refine (target_sum U (JoinEdge x)).trans (Eq.trans ?_ (lift_degree x))
  apply Nat.card_congr
  exact Equiv.subtypeEquivRight (fun y => and_congr ne_comm Iff.rfl)

#print axioms target_eq
#print axioms target_sum
#print axioms row_sum

end Effective
end ChebyshevLocal
