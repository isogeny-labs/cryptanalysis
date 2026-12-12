import LabelBurnside

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {D : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable {i : Fin 3} {t : Kˣ}

def BlockSlice (U : Subgroup ↥(productTriples K)) (i : Fin 3) (t : Kˣ) :=
  {a : ↥(productTriples K) // a ∈ U ∧ a.val i = t}

theorem switch_twice (i : Fin 3) (a : ↥(productTriples K)) :
    switchTriple 0 i (switchTriple 0 i a) = a := by
  apply Subtype.ext
  funext j
  rw [switch_val,switch_val,Equiv.swap_apply_self]

def sliceSwitch (hu : StableBlock U) (i : Fin 3) (t : Kˣ) :
    BlockSlice U i t ≃ BlockSlice U 0 t where
  toFun a := ⟨switchTriple 0 i a.val,stable_switch hu a.property.1 _ _,
    by rw [switch_val,Equiv.swap_apply_left,a.property.2]⟩
  invFun a := ⟨switchTriple 0 i a.val,stable_switch hu a.property.1 _ _,
    by rw [switch_val,Equiv.swap_apply_right,a.property.2]⟩
  left_inv a := Subtype.ext (switch_twice i a.val)
  right_inv a := Subtype.ext (switch_twice i a.val)

def sliceTranslate (b : BlockSlice U 0 t) :
    BlockSlice U 0 t ≃ BlockSlice U 0 1 where
  toFun a := ⟨a.val / b.val,U.div_mem a.property.1 b.property.1,
    by rw [Subgroup.coe_div,Pi.div_apply,a.property.2,b.property.2,div_self']⟩
  invFun a := ⟨a.val * b.val,U.mul_mem a.property.1 b.property.1,
    by rw [Subgroup.coe_mul,Pi.mul_apply,a.property.2,b.property.2,one_mul]⟩
  left_inv a := Subtype.ext (div_mul_cancel _ _)
  right_inv a := Subtype.ext (mul_div_cancel_right _ _)

def sliceUnits (hu : StableBlock U) :
    BlockSlice U 0 1 ≃ ↥(blockUnits U) where
  toFun a := by
    have hp := (large_block_iff.mp (stable_le_large hu a.property.1)) 1 0
    rw [a.property.2,div_one] at hp
    exact ⟨a.val.val 1,hp⟩
  invFun d := ⟨switchTriple 0 1 (switchTriple 1 2 (elementaryTriple K d.val)),
    stable_switch hu (stable_switch hu d.property 1 2) 0 1,
    by rw [switch_val,switch_val]; rfl⟩
  left_inv a := by
    apply Subtype.ext
    apply triple_coord_ext
    · exact Eq.symm a.property.2
    · rfl
  right_inv d := rfl

theorem block_slice_count (hu : StableBlock U) (i : Fin 3) (t : Kˣ) :
    Nat.card (BlockSlice U i t) =
      if Nonempty (BlockSlice U 0 t) then Nat.card ↥(blockUnits U) else 0 := by
  rw [Nat.card_congr (sliceSwitch hu i t)]
  split
  · next hb =>
      obtain ⟨b⟩ := hb
      exact Nat.card_congr ((sliceTranslate b).trans (sliceUnits hu))
  · next hb =>
      let _ : IsEmpty (BlockSlice U 0 t) := not_nonempty_iff.mp hb
      exact Nat.card_of_isEmpty

theorem small_slice_exists :
    Nonempty (BlockSlice (smallBlock D) 0 t) ↔ t ∈ D := by
  constructor
  · rintro ⟨a⟩
    exact a.property.2 ▸ (small_block_iff.mp a.property.1 0)
  · intro ht
    rw [← small_units D] at ht
    exact ⟨⟨elementaryTriple K t,ht,rfl⟩⟩

theorem large_slice_exists :
    Nonempty (BlockSlice (largeBlock D) 0 t) ↔ t^3 ∈ D := by
  rw [← QuotientGroup.eq_one_iff,← QuotientGroup.mk'_apply,map_pow]
  constructor
  · rintro ⟨a⟩
    rw [← a.property.2]
    exact residue_cube a.property.1
  · intro ht
    let a : ↥(productTriples K) :=
      ⟨![t,t,(t*t)⁻¹],(product_triple_iff _).mpr (mul_inv_cancel _)⟩
    have he (j : Fin 3) : QuotientGroup.mk' D (a.val j) = QuotientGroup.mk' D t := by
      fin_cases j
      · rfl
      · rfl
      · change QuotientGroup.mk' D (t*t)⁻¹ = _
        rw [map_inv,map_mul]
        rw [pow_succ,sq] at ht
        exact inv_eq_of_mul_eq_one_right ht
    exact ⟨⟨a,fun j k => (he j).trans (he k).symm,rfl⟩⟩

#print axioms small_slice_exists
#print axioms large_slice_exists
#print axioms switch_twice
#print axioms block_slice_count

end Effective
end ChebyshevLocal
