import ConjugacySizes

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : H}

def conjugateProjection (x : SquareFiber K h) (y : {y // IsConj x.val y}) :
    {k : H // IsConj h k} :=
  ⟨projection H K y.val,by
    have he := conjugate_projection y.property
    rwa [x.property.1] at he⟩

theorem orbit_as_slice (hn : h ≠ 1) (x : SquareFiber K h) (y : Effective H K) :
    y ∈ diagOrbit x.val ↔ IsConj x.val y ∧ projection H K y = h := by
  constructor
  · intro hy
    obtain ⟨e,rfl⟩ := hy
    exact ⟨isConj_iff.mpr ⟨diagonalMap H K e,rfl⟩,(conj_projection _ _).trans x.property.1⟩
  · rintro ⟨hc,hp⟩
    have hs := hc.pow 2
    rw [x.property.2,isConj_one_right] at hs
    exact diagOrbit_eq.mp ((same_fiber_conj hn x ⟨y,hp,hs⟩).mp hc)

theorem projection_slice (hn : h ≠ 1) (x : SquareFiber K h) (k : {k : H // IsConj h k}) :
    Nat.card {y // conjugateProjection x y = k} = Nat.card (diagOrbit x.val) := by
  obtain ⟨k,hk⟩ := k
  obtain ⟨w,rfl⟩ := isConj_iff.mp hk
  symm
  let f : Effective H K → Prop := fun y => IsConj x.val y
  let p : Effective H K → Prop := fun y => projection H K y = w*h*w⁻¹
  apply Nat.card_congr
  refine Equiv.trans ?_ ((Equiv.subtypeSubtypeEquivSubtypeInter f p).symm.trans ?_)
  · refine Equiv.subtypeEquiv (MulAut.conj (sectionMap H K w)).toEquiv ?_
    intro y
    change y ∈ diagOrbit x.val ↔
      IsConj x.val (vertexConj w y) ∧ projection H K (vertexConj w y) = w*h*w⁻¹
    have hc : IsConj y (vertexConj w y) := isConj_iff.mpr ⟨sectionMap H K w,rfl⟩
    rw [orbit_as_slice hn,vertex_conj_projection,mul_left_inj,mul_right_inj]
    exact and_congr_left' ⟨fun he => he.trans hc,fun he => he.trans hc.symm⟩
  · apply Equiv.subtypeEquivRight
    intro y
    rw [Subtype.ext_iff]
    rfl

variable [Fintype K]

theorem projected_class_size (hn : h ≠ 1) (x : SquareFiber K h) :
    conjSize x.val = conjSize h * orbitTable (Fintype.card K-1) (vertexRow h.val) := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  rw [← diag_orbit_size x]
  exact card_fibers (conjugateProjection x) _ (projection_slice hn x)

theorem projected_central_order (hn : h ≠ 1) (x : SquareFiber K h) :
    centralOrder x.val = centralOrder h * Nat.card (fixedDiagonal K h.val) := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  have hp : 0 < conjSize x.val := Nat.card_pos_iff.mpr ⟨⟨toConjugate x.val 1⟩,inferInstance⟩
  apply Nat.eq_of_mul_eq_mul_left hp
  rw [class_product,effective_order,projected_class_size hn x,← diag_orbit_size x,
    mul_mul_mul_comm,class_product]
  have he := conj_orbit_stabilizer x.val
  rw [x.property.1] at he
  rw [he]

theorem single_class_orders (hn : h ≠ 1) (x : SquareFiber K h) (hr : vertexRow h.val = 1) :
    conjSize x.val = conjSize h * (Fintype.card K-1) ∧
    centralOrder x.val = centralOrder h * (Fintype.card K-1)^3 := by
  rw [projected_class_size hn x,projected_central_order hn x,fixed_row,hr,fixed_single_card]
  exact ⟨rfl,rfl⟩

theorem double_class_orders (hn : h ≠ 1) (x : SquareFiber K h) (hr : vertexRow h.val = 2) :
    conjSize x.val = conjSize h * ((Fintype.card K-1)^2 / Nat.gcd 2 (Fintype.card K-1)) ∧
    centralOrder x.val = centralOrder h *
      ((Fintype.card K-1)^2 * Nat.gcd 2 (Fintype.card K-1)) := by
  rw [projected_class_size hn x,projected_central_order hn x,fixed_row,hr,fixed_double_card]
  exact ⟨rfl,rfl⟩

#print axioms orbit_as_slice
#print axioms projection_slice
#print axioms projected_class_size
#print axioms projected_central_order
#print axioms single_class_orders
#print axioms double_class_orders

end Effective
end ChebyshevLocal
