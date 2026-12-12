import BlockRowSums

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

def sliceUnion (hr : CoordinateRule U D S) :
    (Σ t : S, BlockSlice U 0 t.val) ≃ U where
  toFun a := ⟨a.2.val,a.2.property.1⟩
  invFun a := ⟨⟨a.val.val 0,rule_entry hr a.property 0⟩,⟨a.val,a.property,rfl⟩⟩
  left_inv := by
    rintro ⟨⟨t,ht⟩,⟨a,ha,he⟩⟩
    change a.val 0 = t at he
    subst t
    rfl
  right_inv _ := rfl

theorem coarse_le (hr : CoordinateRule U D S) : U ≤ smallBlock S :=
  fun _ ha i => rule_entry hr ha i

variable [Fintype K] {g : ℕ}

theorem projection_order (hr : CoordinateRule U D S)
    (hu : Nat.card U = g * (Nat.card D)^2) : Nat.card S = g * Nat.card D := by
  let _ : ∀ a : S, Finite (BlockSlice U 0 a.val) := fun _ => by unfold BlockSlice; infer_instance
  have he := Nat.card_congr (sliceUnion hr)
  have hs (t : S) : Nat.card (BlockSlice U 0 t.val) = Nat.card D := by
    rw [block_slice_count hr.1,hr.2.2,ite_eq_left t.property,hr.2.1]
  rw [Nat.card_sigma,hu,sq,← mul_assoc] at he
  simp only [hs,sum_const,card_univ,smul_eq_mul,← Nat.card_eq_fintype_card] at he
  exact Nat.eq_of_mul_eq_mul_right Nat.card_pos he

theorem unit_index (D : Subgroup Kˣ) :
    D.index * Nat.card D = Fintype.card K - 1 := by
  rw [mul_comm,D.card_mul_index,Nat.card_eq_fintype_card,Fintype.card_units]

include hc in
theorem target_order (hu : Nat.card U = g * (Nat.card D)^2) :
    Fintype.card (TargetBlock h U) = D.index ^ 2 / g := by
  have he := target_sum (h := h) U (fun _ => True)
  have ht : Nat.card {z : OrientedLift K h // True} = (Fintype.card K - 1)^2 :=
    (Nat.card_congr (Equiv.subtypeUnivEquiv (fun _ => trivial))).trans
      (lift_count K hc)
  rw [ht,← unit_index D,mul_pow] at he
  have hz (y : OrientedLift K h) : Nat.card {z // blockRelation h U z y} = Nat.card U :=
    class_size_block hc U y
  simp only [and_true,hz,sum_const,card_univ,smul_eq_mul,
    hu,← mul_assoc] at he
  have hp : 0 < Nat.card U := Nat.card_pos
  rw [hu] at hp
  have hg : 0 < g := Nat.pos_of_mul_pos_right hp
  have hm := Nat.eq_of_mul_eq_mul_right (pow_pos (Nat.card_pos (α := ↥D)) 2) he
  rw [← hm,Nat.mul_div_cancel _ hg]

def inCoarse (V : Subgroup ↥(productTriples K)) (x : OrientedLift K h) (b : TargetBlock h U) :=
  blockRelation h V x b.out

include hc in
theorem coarse_product (hl : U ≤ V) (x : OrientedLift K h) :
    (∑ b : TargetBlock h U, if inCoarse V x b then 1 else 0) * Nat.card U = Nat.card V := by
  have ht := target_sum U (fun z => blockRelation h V x z)
  have e := block_equivalence h V
  have hv : Nat.card {z // blockRelation h V x z} = Nat.card V := by
    refine Eq.trans (Nat.card_congr (Equiv.subtypeEquivRight (fun z => ?_))) (class_size_block hc V x)
    exact ⟨e.symm,e.symm⟩
  rw [sum_mul,← hv,← ht]
  apply sum_congr rfl
  intro b _
  have hf {z} (hz : blockRelation h U z b.out) : blockRelation h V z b.out := hl hz
  split
  · next hb =>
      rw [one_mul,← class_size_block hc U b.out]
      exact Nat.card_congr (Equiv.subtypeEquivRight
        (fun z => ⟨fun p => ⟨p,e.trans hb (e.symm (hf p))⟩,And.left⟩))
  · next hb =>
      rw [zero_mul]
      let _ : IsEmpty {z // blockRelation h U z b.out ∧ blockRelation h V x z} :=
        ⟨fun z => hb (e.trans z.property.2 (hf z.property.1))⟩
      exact Nat.card_of_isEmpty.symm

include hc in
theorem coarse_count (hr : CoordinateRule U D S)
    (hu : Nat.card U = g * (Nat.card D)^2) (x : OrientedLift K h) :
    (∑ b : TargetBlock h U, if inCoarse (smallBlock S) x b then 1 else 0) = g := by
  apply Nat.eq_of_mul_eq_mul_right (Nat.card_pos (α := ↥U))
  rw [coarse_product hc (coarse_le hr),small_order,projection_order hr hu,hu,mul_pow,sq g,mul_assoc]

#print axioms coarse_le
#print axioms projection_order
#print axioms unit_index
#print axioms target_order
#print axioms coarse_product
#print axioms coarse_count

end Effective
end ChebyshevLocal
