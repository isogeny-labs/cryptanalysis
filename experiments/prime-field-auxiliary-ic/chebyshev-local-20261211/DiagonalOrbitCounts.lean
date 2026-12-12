import DiagonalOrbitSizes

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def fiberClasses (K : Type*) [Field K] (h : H) : Set (Set (Effective H K)) :=
  Set.range fun x : SquareFiber K h => diagOrbit x.val

def toFiberClass {h : H} (x : SquareFiber K h) : ↥(fiberClasses K h) :=
  ⟨diagOrbit x.val,x,rfl⟩

def classMembers {h : H} (x : SquareFiber K h) :
    {y : SquareFiber K h // toFiberClass y = toFiberClass x} ≃ ↥(diagOrbit x.val) where
  toFun y := ⟨y.val.val,diagOrbit_eq.mp (congrArg Subtype.val y.property)⟩
  invFun y := ⟨⟨y.val,orbit_preserves_fiber x y.property⟩,Subtype.ext (diagOrbit_eq.mpr y.property)⟩
  left_inv _ := rfl
  right_inv _ := rfl

def classTable (t : ℕ) : Fin 5 → ℕ :=
  let g := Nat.gcd 2 t
  ![g^4,g^2,g^2,0,0]

variable [Fintype K]

local instance finiteMaps : Finite (Effective H K) :=
  Finite.of_equiv _ (splitCoords H K).symm

theorem class_mass (h : H) :
    Nat.card (fiberClasses K h) * (Fintype.card K-1)^4 =
      Nat.card (SquareFiber K h) * Nat.card (fixedDiagonal K h.val) := by
  have hc : Nat.card (SquareFiber K h) =
      Nat.card (fiberClasses K h) * orbitTable (Fintype.card K-1) (vertexRow h.val) := by
    apply card_fibers toFiberClass
    rintro ⟨_,x,rfl⟩
    exact (Nat.card_congr (classMembers x)).trans (diag_orbit_size x)
  by_cases hn : Nonempty (SquareFiber K h)
  · have hp : 0 < liftTable (Fintype.card K-1) (vertexRow h.val) := by
      rw [← square_fiber_count (K := K)]
      exact Nat.card_pos
    rw [hc,mul_assoc,fixed_row,size_times_fixed _ hp]
  · have hi : IsEmpty (SquareFiber K h) := not_nonempty_iff.mp hn
    have he : IsEmpty ↥(fiberClasses K h) :=
      ⟨fun ⟨_,x,_⟩ => hi.false x⟩
    simp

theorem class_table_mass (j : Fin 5) :
    classTable (Fintype.card K-1) j * (Fintype.card K-1)^4 =
      liftTable (Fintype.card K-1) j * Nat.card (fixedDiagonal K (cycleRep j)) := by
  fin_cases j
  · exact congrArg (fun n => Nat.gcd 2 (Fintype.card K-1)^4 * n) fixed_identity_card.symm
  · change Nat.gcd 2 (Fintype.card K-1)^2 * (Fintype.card K-1)^4 =
      (Fintype.card K-1) * Nat.gcd 2 (Fintype.card K-1)^2 *
        Nat.card (fixedDiagonal K (cycleRep 1))
    rw [fixed_single_card]
    ring
  · change Nat.gcd 2 (Fintype.card K-1)^2 * (Fintype.card K-1)^4 =
      (Fintype.card K-1)^2 * Nat.gcd 2 (Fintype.card K-1) *
        Nat.card (fixedDiagonal K (cycleRep 2))
    rw [fixed_double_card]
    ring
  · exact (zero_mul _).trans (zero_mul _).symm
  · exact (zero_mul _).trans (zero_mul _).symm

theorem diagonal_class_count (h : H) :
    Nat.card (fiberClasses K h) = classTable (Fintype.card K-1) (vertexRow h.val) := by
  have ht : 0 < Fintype.card K-1 := Nat.sub_pos_of_lt Fintype.one_lt_card
  apply Nat.eq_of_mul_eq_mul_right (pow_pos ht 4)
  rw [class_mass,class_table_mass,square_fiber_count,fixed_row]

#print axioms class_mass
#print axioms class_table_mass
#print axioms diagonal_class_count

end Effective
end ChebyshevLocal
