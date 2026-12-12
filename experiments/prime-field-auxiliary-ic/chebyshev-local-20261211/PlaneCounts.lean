import SquareOperator
import ThirdRoots

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def balanced (w : Edges K) := ep w.1 + ep w.2.1 + ep w.2.2 = 0
def originBox (w : Edges K) := box (onProd 0) (onProd 0) (onProd 0) w

-- The section A+B+C=0, parametrized by B,C. At B ≠ 0 use r=C/B.
theorem section_conic (b r : K) :
    conic (-b-b*r) b (b*r) = 4*b^2*third r := by
  unfold conic third
  ring

theorem scaled_conic (h₂ : (2 : K) ≠ 0) (b r : K) (hb : b ≠ 0) :
    conic (-b-b*r) b (b*r) = 0 ↔ third r = 0 := by
  have h4 : (4 : K) ≠ 0 := by rw [show (4 : K) = 2*2 by ring]; exact mul_ne_zero h₂ h₂
  simp [section_conic,h4,hb]

variable [Fintype K]

def lifts (b c : K) :=
  tally (onProd (-b-c)) * tally (onProd b) * tally (onProd c)

theorem plane_sum (F : K → K → K → ℕ) :
    ∑ w : Edges K, tick (balanced w)*F (ep w.1) (ep w.2.1) (ep w.2.2) =
      ∑ b : K, ∑ c : K, lifts b c * F (-b-c) b c := by
  have h (w : Edges K) : tick (balanced w)*F (ep w.1) (ep w.2.1) (ep w.2.2) =
      ∑ b : K, ∑ c : K, box (onProd (-b-c)) (onProd b) (onProd c) w * F (-b-c) b c := by
    rw [sum_eq_single (ep w.2.1)]
    · rw [sum_eq_single (ep w.2.2)]
      · have he : balanced w ↔ ep w.1 = -ep w.2.1 - ep w.2.2 := by
          unfold balanced; constructor <;> intro he <;> linear_combination he
        rw [he]
        by_cases h0 : ep w.1 = -ep w.2.1 - ep w.2.2 <;> simp [tick, box, onProd, h0]
      · intro c _ hc; simp [tick, box, onProd, Ne.symm hc]
      · simp
    · intro b _ hb; simp [tick, box, onProd, Ne.symm hb]
    · simp
  simp_rw [h]
  rw [sum_comm]
  apply sum_congr rfl
  intro b _
  rw [sum_comm]
  simp only [← sum_mul, sum_box, lifts]

theorem split_scale (g : K → ℕ) :
    ∑ b, g b = g 0 + ∑ b, tick (b ≠ 0)*g b := by
  have h (b : K) : g b = tick (b = 0)*g 0 + tick (b ≠ 0)*g b := by
    by_cases hb : b = 0 <;> simp [tick,hb]
  exact (sum_congr (s₁ := univ) rfl (fun b _ => h b)).trans (by
    rw [sum_add_distrib, ← sum_mul]
    have hz : ∑ b : K, tick (b = 0) = 1 := by simp [tick]
    rw [hz,one_mul])

theorem sum_scales (g : K → ℕ) (n : ℕ) (h : ∀ b, b ≠ 0 → g b = n) :
    ∑ b, g b = g 0 + (Fintype.card K-1)*n := by
  rw [split_scale, ← count_ne (0 : K), sum_mul]
  congr 1
  apply sum_congr rfl
  intro b _
  by_cases hb : b = 0
  · simp [hb, tick]
  · rw [h b hb]

theorem lifts_inside (b r : K) (hb : b ≠ 0) (hr : r ≠ 0) (hs : r ≠ -1) :
    lifts b (b*r) = (Fintype.card K - 1)^3 := by
  have ha : -b-b*r ≠ 0 := by
    rw [show -b-b*r = -b*(r+1) by ring]
    exact mul_ne_zero (neg_ne_zero.mpr hb) (mt eq_neg_of_add_eq_zero_left hs)
  rw [lifts, product_count _ ha, product_count _ hb, product_count _ (mul_ne_zero hb hr)]
  ring

theorem scale_total (b : K) (hb : b ≠ 0) :
    ∑ c : K, lifts b c =
      let t := Fintype.card K-1
      2*(1+2*t)*t^2 + (Fintype.card K-2)*t^3 := by
  let t := Fintype.card K-1
  have h (r : K) : lifts b (b*r) =
      (tick (r = 0)+tick (r = -1))*((1+2*t)*t^2) + tick (r ≠ 0 ∧ r ≠ -1)*t^3 := by
    by_cases hr : r = 0
    · simp [hr, lifts, tick, product_count b hb, product_count (-b) (neg_ne_zero.mpr hb),
        zero_product_count, t]
      ring
    by_cases hs : r = -1
    · simp [hs, lifts, tick, product_count b hb, product_count (-b) (neg_ne_zero.mpr hb),
        zero_product_count, t]
      ring
    simp [lifts_inside b r hb hr hs, hr, hs, tick, t]
  rw [← Equiv.sum_comp (Equiv.mulLeft₀ b hb) (lifts b)]
  change ∑ r, lifts b (b*r) = _
  simp_rw [h, sum_add_distrib, ← sum_mul, sum_add_distrib, count_ratio]
  simp [tick,t]
  ring


theorem balanced_total :
    ∑ w : Edges K, tick (balanced w) = singularTotal (Fintype.card K) := by
  have he := plane_sum (fun _ _ _ : K => 1)
  simp only [mul_one] at he
  let t := Fintype.card K-1
  let z := 1+2*t
  have h (c : K) (hc : c ≠ 0) : lifts 0 c = z*t^2 := by
    simp [lifts, product_count c hc, product_count (-c) (neg_ne_zero.mpr hc),
      zero_product_count, z, t]
    ring
  rw [he, sum_scales _ _ (fun b hb => scale_total b hb), sum_scales _ _ h]
  simp only [lifts, neg_zero, sub_zero, zero_product_count, singularTotal, z, t]
  ring

theorem scale_singular (h₂ : (2 : K) ≠ 0) (b : K) (hb : b ≠ 0) :
    ∑ c : K, lifts b c * tick (conic (-b-c) b c = 0) =
    (Fintype.card K-1)^3 * rootCount K := by
  rw [← Equiv.sum_comp (Equiv.mulLeft₀ b hb) (fun c => lifts b c * tick (conic (-b-c) b c = 0))]
  unfold rootCount tally
  rw [mul_sum]
  apply sum_congr rfl
  intro r _
  change lifts b (b*r) * tick (conic (-b-b*r) b (b*r) = 0) = _
  rw [scaled_conic h₂ b r hb]
  by_cases hr : third r = 0
  · obtain ⟨h0,h1⟩ := third_nonzero r hr
    rw [lifts_inside b r hb h0 h1]
  · simp [tick,hr]

omit [Fintype K] in
theorem zero_scale (h₂ : (2 : K) ≠ 0) (c : K) (hc : c ≠ 0) :
    conic (-0-c) 0 c ≠ 0 := by
  rw [show conic (-0-c) 0 c = (2*c)^2 by unfold conic; ring]
  exact pow_ne_zero _ (mul_ne_zero h₂ hc)

theorem balanced_singular (h₂ : (2 : K) ≠ 0) :
    ∑ w : Edges K, tick (balanced w)*tick (singularEdges w) =
      let t := Fintype.card K-1
      (1+2*t)^3 + rootCount K*t^4 := by
  have he := plane_sum (fun a b c : K => tick (conic a b c = 0))
  unfold singularEdges
  rw [he, sum_scales _ _ (fun b hb => scale_singular h₂ b hb), sum_eq_single (0 : K)]
  · simp [lifts, zero_product_count, conic, tick]
    ring
  · intro c _ hc
    simp only [show tick (conic (-0-c) 0 c = 0) = 0 from ite_eq_right (zero_scale h₂ c hc), mul_zero]
  · simp

theorem no_line (h₂ : (2 : K) ≠ 0) (w : Edges K) (h : balanced w) :
    lines offPair w = 0 := by
  obtain ⟨x,y,z⟩ := w
  rw [eval_lines]
  change ep x + ep y + ep z = 0 at h
  have ho (p : EdgePair K) (hp : offPair p) : ep p = 0 := by simp [ep, hp.1]
  have ha : ¬ (offPair x ∧ ep y ≠ 0 ∧ ep z = ep y) := by
    rintro ⟨hx,hy,hz⟩
    exact mul_ne_zero h₂ hy (by linear_combination h - ho x hx - hz)
  have hb : ¬ (offPair y ∧ ep x ≠ 0 ∧ ep z = ep x) := by
    rintro ⟨hy,hx,hz⟩
    exact mul_ne_zero h₂ hx (by linear_combination h - ho y hy - hz)
  have hc : ¬ (offPair z ∧ ep x ≠ 0 ∧ ep y = ep x) := by
    rintro ⟨hz,hx,hy⟩
    exact mul_ne_zero h₂ hx (by linear_combination h - ho z hz - hy)
  simp only [singleLine, tick, ite_eq_right ha, ite_eq_right hb, ite_eq_right hc, add_zero]

theorem plane_low_point (h₂ : (2 : K) ≠ 0) (w : Edges K) :
    tick (balanced w)*tick (lowEdges w) + corners w = originBox w := by
  by_cases h : balanced w
  · have he := low_identity w
    rw [no_line h₂ w h, add_zero] at he
    rw [show tick (balanced w) = 1 from ite_eq_left h, one_mul]
    exact he
  · have he : originBox w = 0 := by
      unfold balanced at h
      unfold originBox box onProd tick
      split_ifs <;> simp_all
    have hc := corner_identity w
    unfold originBox at he
    rw [he, zero_mul, zero_add] at hc
    simp [h, tick, hc, originBox, he]

theorem balanced_low (h₂ : (2 : K) ≠ 0) :
    (∑ w : Edges K, tick (balanced w)*tick (lowEdges w)) +
      4*(Fintype.card K-1)^3 = (1+2*(Fintype.card K-1))^3 := by
  have h := sum_congr (s₁ := univ) rfl (fun w _ => plane_low_point h₂ w)
  obtain ⟨_,hf,hs⟩ := pair_counts (K := K)
  unfold originBox at h
  simp only [corners, sum_add_distrib, sum_box, hf, hs, zero_product_count] at h
  linear_combination (norm := ring) h

#print axioms section_conic
#print axioms scaled_conic
#print axioms plane_sum
#print axioms split_scale
#print axioms sum_scales
#print axioms lifts_inside
#print axioms scale_total
#print axioms balanced_total
#print axioms scale_singular
#print axioms zero_scale
#print axioms balanced_singular
#print axioms no_line
#print axioms plane_low_point
#print axioms balanced_low

end ChebyshevLocal
