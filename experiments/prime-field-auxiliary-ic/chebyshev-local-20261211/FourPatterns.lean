import StrongObstruction

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def fourPattern (r : CubeSign K) : CubeColors K := ![r,invColor r,r,invColor r]

theorem pattern_flip (r : CubeSign K) : flips (cycleRep 4) (fourPattern r) := by
  funext i
  fin_cases i
  · rfl
  · exact (inv_color_twice r).symm
  · rfl
  · exact (inv_color_twice r).symm

theorem pattern_unique (c : CubeColors K) (hf : flips (cycleRep 4) c) :
    c = fourPattern (c 0) := by
  funext i
  fin_cases i
  · rfl
  · exact congrFun hf 0
  · exact flip_twice hf 0
  · exact (flip_twice hf 1).trans (congrFun hf 0)

theorem pattern_unit (K : Type*) [Field K] (w : FourPerm) :
    fourPattern (unitColor K) ∘ w = fun _ => unitColor K := by
  funext i
  change fourPattern (unitColor K) (w i) = _
  unfold fourPattern
  rw [← (inv_color_fixed (unitColor K)).mpr rfl]
  generalize w i = j
  fin_cases j <;> rfl

theorem unit_map (H : Subgroup FourPerm) :
    (coloredMap H (fun _ => unitColor K)).val = 1 := by
  change diagonalMap H K (colorTuple _).val = 1
  have he : (colorTuple (fun _ => unitColor K)).val = 1 := by
    simp [colorTuple,unitColor]
  rw [he,map_one]

theorem pattern_order (H : Subgroup FourPerm) (r : CubeSign K) (hr : r ≠ unitColor K)
    (w : FourPerm) : orderOf (coloredMap H (fourPattern r ∘ w)).val = 3 := by
  apply orderOf_eq_prime (coloredMap H _).property.1
  intro he
  have hc := (colored_bijective H K).1 (Subtype.ext (he.trans (unit_map H).symm))
  have ht : fourPattern r (w (w⁻¹ 0)) = unitColor K := congrFun hc (w⁻¹ 0)
  have hi : w (w⁻¹ 0) = 0 := w.apply_symm_apply 0
  rw [hi] at ht
  exact hr ht

theorem color_polynomial (r : CubeSign K) (hr : r ≠ unitColor K) :
    (r.val : K)^2 + (r.val : K) + 1 = 0 := by
  have hn : (r.val : K) ≠ 1 := fun h => hr (Subtype.ext (Units.ext h))
  have hc : (r.val : K)^3 = 1 := by simpa using congrArg Units.val r.property
  apply (mul_eq_zero.mp (show ((r.val : K)-1) * ((r.val : K)^2 + (r.val : K) + 1) = 0 from
    by linear_combination hc)).resolve_left (sub_ne_zero.mpr hn)

theorem color_pair (r t : CubeSign K) (hr : r ≠ unitColor K) (ht : t ≠ unitColor K) :
    t = r ∨ t = invColor r := by
  have h : ((t.val : K)-(r.val : K)) * ((t.val : K)-(r.val : K)^2) = 0 := by
    have hc : (r.val : K)^3 = 1 := by simpa using congrArg Units.val r.property
    linear_combination color_polynomial t ht - (t.val : K) * color_polynomial r hr + hc
  rcases mul_eq_zero.mp h with he|he
  · exact Or.inl (Subtype.ext (Units.ext (sub_eq_zero.mp he)))
  · have heq : t.val = r.val^2 := Units.ext (by simpa using sub_eq_zero.mp he)
    exact Or.inr (Subtype.ext (heq.trans (mul_eq_one_iff_eq_inv.mp
      (by rw [← pow_succ]; exact r.property))))

#print axioms pattern_flip
#print axioms pattern_unique
#print axioms pattern_unit
#print axioms unit_map
#print axioms pattern_order
#print axioms color_polynomial
#print axioms color_pair

end Effective
end ChebyshevLocal
