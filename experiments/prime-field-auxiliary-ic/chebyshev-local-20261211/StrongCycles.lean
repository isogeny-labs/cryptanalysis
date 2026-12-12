import StrongInversion

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

set_option maxHeartbeats 5000000 in
theorem reversing_square (s w : FourPerm) (hs : vertexRow s = 3)
    (hw : w*s*w⁻¹ = s⁻¹) : w^2 = 1 := by
  obtain ⟨i,rfl⟩ := vertex_bijective.2 s
  obtain ⟨j,rfl⟩ := vertex_bijective.2 w
  revert hw
  revert j
  revert hs i
  simp only [Equiv.ext_iff,pow_two]
  decide +kernel

theorem reversing_order (h : ThreeVertex H) (w : H) (hw : w*h.val*w⁻¹ = h.val⁻¹) :
    orderOf w = 2 := by
  have hs : w^2 = 1 :=
    Subtype.ext (reversing_square h.val.val w.val (three_vertex_row h) (congrArg Subtype.val hw))
  apply orderOf_eq_prime hs
  rintro rfl
  exact three_not_self (orderOf_eq_prime h.property.1 h.property.2) (by simpa using hw)

theorem model_involution (h : ThreeVertex H) (r : CubeSign K) (hr : r = unitColor K)
    (w : H) (hw : w*h.val*w⁻¹ = h.val⁻¹) :
    orderOf (sectionMap H K w) = 2 ∧
      sectionMap H K w * cubeModel h r * (sectionMap H K w)⁻¹ = (cubeModel h r)⁻¹ := by
  constructor
  · have ho := reversing_order h w hw
    apply orderOf_eq_prime
    · rw [← map_pow,← ho,pow_orderOf_eq_one,map_one]
    · intro he
      have ht := congrArg (projection H K) he
      rw [projection_section,map_one] at ht
      simp [ht] at ho
  · rw [inverse_model,← (inv_color_fixed _).mpr hr]
    exact cycle_model_move (k := invVertex h) r w hw

variable {h : ThreeVertex H}

def cycleReverser (x : CubeFiber K h) (w : H) :=
  let a := diagonalMap H K (cycleWitness x)
  a * sectionMap H K w * a⁻¹

theorem cycle_reverser (x : CubeFiber K h) (hr : cycleLabel x = unitColor K)
    (w : H) (hw : w*h.val*w⁻¹ = h.val⁻¹) :
    orderOf (cycleReverser x w) = 2 ∧
      cycleReverser x w * x.val * (cycleReverser x w)⁻¹ = x.val⁻¹ := by
  obtain ⟨ho,he⟩ := model_involution h _ hr w hw
  have hm := move_inverter (diagonalMap H K (cycleWitness x)) ho he
  have hx := cycle_witness x
  unfold diagConj at hx
  rw [hx] at hm
  exact hm

theorem strong_cycle (x : CubeFiber K h) :
    strong x.val ↔ IsConj h.val h.val⁻¹ ∧ cycleLabel x = unitColor K := by
  constructor
  · exact fun hx => (real_cycle x).mp (strong_real hx)
  · rintro ⟨hc,hr⟩
    obtain ⟨w,hw⟩ := isConj_iff.mp hc
    exact ⟨_,cycle_reverser x hr w hw⟩

#print axioms reversing_square
#print axioms reversing_order
#print axioms model_involution
#print axioms cycle_reverser
#print axioms strong_cycle

end Effective
end ChebyshevLocal
