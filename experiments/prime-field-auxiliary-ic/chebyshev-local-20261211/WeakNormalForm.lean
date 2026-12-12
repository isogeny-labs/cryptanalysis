import FourPatterns

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def weakThree (x : Effective H K) :=
  orderOf x = 3 ∧ IsConj x x⁻¹ ∧ ¬ strong x

def relabeledFour (w : FourPerm) := w⁻¹ * cycleRep 4 * w

theorem relabeled_row (w : FourPerm) : vertexRow (relabeledFour w) = 4 := by
  obtain ⟨j,rfl⟩ := vertex_bijective.2 w
  revert j
  decide +kernel

theorem relabeled_flip (c : CubeColors K) (w : FourPerm) :
    flips (relabeledFour w) c ↔ flips (cycleRep 4) (c ∘ ⇑(w⁻¹)) := by
  constructor
  · intro h
    funext i
    simpa [Function.comp_def,relabeledFour] using congrFun h (w⁻¹ i)
  · intro h
    funext i
    simpa [Function.comp_def,relabeledFour] using congrFun h (w i)

theorem weak_pattern (H : Subgroup FourPerm) (w : FourPerm)
    (he : H = Subgroup.zpowers (relabeledFour w))
    (r : CubeSign K) (hr : r ≠ unitColor K) :
    weakThree (coloredMap H (fourPattern r ∘ w)).val := by
  have ho := pattern_order H r hr w
  refine ⟨ho,(colored_obstruction H _ ho).mpr ⟨_,relabeled_row w,he,?_⟩⟩
  rw [relabeled_flip]
  have hc : (fourPattern r ∘ w) ∘ ⇑(w⁻¹) = fourPattern r := by funext i; simp
  rw [hc]
  exact pattern_flip r

theorem cyclic_example (r : CubeSign K) (hr : r ≠ unitColor K) :
    weakThree (coloredMap (Subgroup.zpowers (cycleRep 4)) (fourPattern r)).val :=
  weak_pattern _ 1 (by simp [relabeledFour]) r hr

theorem weak_diagonal (x : Effective H K) (hx : weakThree x) :
    ∃ c : CubeColors K, x = (coloredMap H c).val ∧ fourObstruction H c := by
  obtain ⟨ho,hr,hn⟩ := hx
  have hp : projection H K x = 1 := by
    by_contra ha
    let h := asThreeVertex (H := H) (K := K) ⟨x,ho,ha⟩
    let y : CubeFiber K h := ⟨x,rfl,projected_cube ho⟩
    exact hn ((strong_cycle y).mpr ((real_cycle y).mp hr))
  obtain ⟨c,he⟩ := (colored_bijective H K).2 ⟨x,projected_cube ho,hp⟩
  have hc : (coloredMap H c).val = x := congrArg Subtype.val he
  subst x
  exact ⟨c,rfl,(colored_obstruction H c ho).mp ⟨hr,hn⟩⟩

theorem weak_normal_form (x : Effective H K) :
    weakThree x ↔ ∃ (w : FourPerm) (r : CubeSign K), r ≠ unitColor K ∧
      H = Subgroup.zpowers (relabeledFour w) ∧ x = (coloredMap H (fourPattern r ∘ w)).val := by
  constructor
  · intro hx
    obtain ⟨c,rfl,s,hs,he,hf⟩ := weak_diagonal x hx
    obtain ⟨w,hw⟩ := row_conjugate s
    rw [hs] at hw
    have hsw : s = relabeledFour w := hw
    rw [hsw] at hf he
    let r := c (w⁻¹ 0)
    have hc : c ∘ ⇑(w⁻¹) = fourPattern r :=
      pattern_unique _ ((relabeled_flip _ _).mp hf)
    have ht : c = fourPattern r ∘ w := by
      rw [← hc]
      funext i
      simp
    refine ⟨w,r,?_,he,by rw [← ht]⟩
    intro hu
    rw [hu,pattern_unit] at ht
    have ho := hx.1
    rw [ht,unit_map,orderOf_one] at ho
    contradiction
  · rintro ⟨w,r,hr,he,rfl⟩
    exact weak_pattern H w he r hr

theorem weak_with_fixed_root (x : Effective H K) (r : CubeSign K) (hr : r ≠ unitColor K) :
    weakThree x ↔ ∃ w : FourPerm, H = Subgroup.zpowers (relabeledFour w) ∧
      (x = (coloredMap H (fourPattern r ∘ w)).val ∨
       x = (coloredMap H (fourPattern (invColor r) ∘ w)).val) := by
  rw [weak_normal_form]
  constructor
  · rintro ⟨w,t,ht,he,hx⟩
    refine ⟨w,he,?_⟩
    rcases color_pair r t hr ht with rfl|rfl
    · exact Or.inl hx
    · exact Or.inr hx
  · rintro ⟨w,he,hx|hx⟩
    · exact ⟨w,r,hr,he,hx⟩
    · refine ⟨w,invColor r,?_,he,hx⟩
      intro hu
      apply hr
      rw [← inv_color_twice r,hu]
      exact ((inv_color_fixed _).mpr rfl).symm

#print axioms relabeled_row
#print axioms relabeled_flip
#print axioms weak_pattern
#print axioms cyclic_example
#print axioms weak_diagonal
#print axioms weak_normal_form
#print axioms weak_with_fixed_root

end Effective
end ChebyshevLocal
