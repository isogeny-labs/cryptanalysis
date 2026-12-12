import InverterCounts
import Mathlib.GroupTheory.SpecificGroups.Dihedral
import Mathlib.GroupTheory.IndexNormal

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {x : G}

def sixGroup (x z : G) := Subgroup.closure ({x,z} : Set G)

theorem six_le {z : G} {S : Subgroup G} :
    sixGroup x z ≤ S ↔ x ∈ S ∧ z ∈ S := by
  rw [sixGroup,Subgroup.closure_le]
  exact Set.insert_subset_iff.trans (and_congr_right' Set.singleton_subset_iff)

theorem six_members (x z : G) : x ∈ sixGroup x z ∧ z ∈ sixGroup x z :=
  six_le.mp le_rfl

def turn (x : G) (i : ZMod 3) := x^i.val

theorem turn_zero (x : G) : turn x 0 = 1 := by simp [turn]

theorem turn_one (x : G) : turn x 1 = x := by rw [turn,show (1:ZMod 3).val = 1 by rfl,pow_one]

theorem turn_add (hx : orderOf x = 3) (i j : ZMod 3) :
    turn x (i+j) = turn x i * turn x j := by
  simp only [turn,ZMod.val_add,← pow_add]
  exact (congrArg (fun n => x ^ ((i.val+j.val) % n)) hx.symm).trans (pow_mod_orderOf _ _)

theorem turn_neg (hx : orderOf x = 3) (i : ZMod 3) : turn x (-i) = (turn x i)⁻¹ :=
  mul_eq_one_iff_eq_inv.mp (by rw [← turn_add hx,neg_add_cancel,turn_zero])

theorem turn_flip (hx : orderOf x = 3) (z : Inverters x) (i : ZMod 3) :
    turn x i * z.val = z.val * turn x (-i) := by
  have he : z.val * turn x i * z.val⁻¹ = (turn x i)⁻¹ := by
    have ht : MulAut.conj z.val x = x⁻¹ := z.property.2
    change MulAut.conj z.val (x^i.val) = (x^i.val)⁻¹
    rw [map_pow,ht,inv_pow]
  rw [turn_neg hx]
  symm
  apply mul_inv_eq_iff_eq_mul.mp
  simpa only [mul_inv_rev,inv_inv,mul_assoc] using congrArg Inv.inv he

open DihedralGroup

def dihedralImage (z : Inverters x) : DihedralGroup 3 → G
  | r i => turn x i
  | sr i => z.val * turn x i

def dihedralHom (hx : orderOf x = 3) (z : Inverters x) : DihedralGroup 3 →* G where
  toFun := dihedralImage z
  map_one' := turn_zero x
  map_mul' a b := by
    have hz : z.val * z.val = 1 := by
      have he := congrArg (fun i : ℕ => z.val^i) z.property.1
      exact (pow_two _).symm.trans (he.symm.trans (pow_orderOf_eq_one _))
    cases a with
    | r i =>
      cases b with
      | r j => exact turn_add hx i j
      | sr j =>
        rw [r_mul_sr,sub_eq_add_neg,add_comm]
        simp only [dihedralImage,turn_add hx,← mul_assoc,turn_flip hx]
    | sr i =>
      cases b with
      | r j =>
        rw [sr_mul_r]
        simp only [dihedralImage,turn_add hx,mul_assoc]
      | sr j =>
        rw [sr_mul_sr,sub_eq_add_neg,add_comm]
        simp only [dihedralImage,turn_add hx]
        rw [mul_assoc z.val,← mul_assoc (turn x i),turn_flip hx,← mul_assoc z.val,
          ← mul_assoc,hz,one_mul]

theorem dihedral_range (hx : orderOf x = 3) (z : Inverters x) :
    (dihedralHom hx z).range = sixGroup x z.val := by
  apply le_antisymm
  · rintro _ ⟨a,rfl⟩
    have hm := six_members x z.val
    cases a with
    | r i => exact (sixGroup _ _).pow_mem hm.1 i.val
    | sr i => exact (sixGroup _ _).mul_mem hm.2 ((sixGroup _ _).pow_mem hm.1 i.val)
  · exact six_le.mpr ⟨⟨r 1,turn_one _⟩,⟨sr 0,by change z.val * turn x 0 = _; rw [turn_zero,mul_one]⟩⟩

#print axioms six_le
#print axioms six_members
#print axioms turn_zero
#print axioms turn_one
#print axioms turn_add
#print axioms turn_neg
#print axioms turn_flip
#print axioms dihedral_range

end Effective
end ChebyshevLocal
