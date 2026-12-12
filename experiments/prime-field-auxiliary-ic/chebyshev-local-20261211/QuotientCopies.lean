import ResidueTriples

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

variable {g : ℕ}

abbrev TripleCopy (S : Subgroup Kˣ) (g : ℕ) := ResidueTriple S × Fin g

variable [Fintype K]

include hc in
theorem projection_card (hr : CoordinateRule U D S)
    (hu : Nat.card U = g * (Nat.card D)^2) (t : ResidueTriple S) :
    Fintype.card {b : TargetBlock h U // blockProjection hr b = t} = g := by
  obtain ⟨a,rfl⟩ := block_projection_onto hc hr t
  have he := coarse_count hc hr hu a.out
  simp only [sum_boole,Nat.cast_id] at he
  rw [Fintype.card_subtype]
  refine Eq.trans (congrArg Finset.card (filter_congr ?_)) he
  intro b _
  exact eq_comm.trans (same_projection hr a b)

def copyChart (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2) :
    TargetBlock h U ≃ TripleCopy S g :=
  (Equiv.sigmaFiberEquiv (blockProjection hr)).symm.trans
    ((Equiv.sigmaCongrRight (fun t => Fintype.equivFinOfCardEq
      (projection_card hc hr hu t))).trans (Equiv.sigmaEquivProd _ _))

theorem copy_first (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2)
    (a : TargetBlock h U) :
    (copyChart hc hr hu a).1 = blockProjection hr a := rfl

def quotientWeight (a b : TargetBlock h U) := rowDegree a.out b

include hc in
theorem weight_representatives (hr : CoordinateRule U D S) (x y : OrientedLift K h) :
    quotientWeight (targetOf U x) (targetOf U y) = blockDegree (blockRelation h U) x y := by
  have e := block_equivalence h U
  exact equitable_rule hc hr (e.symm ((target_eq _).mp rfl)) (e.symm ((target_eq _).mp rfl))

#print axioms projection_card
#print axioms copy_first
#print axioms weight_representatives

end Effective
end ChebyshevLocal
