import PairCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def conic (a b c : K) := (a - b - c)^2 - 4*b*c
def singularEdges (w : Edges K) := conic (ep w.1) (ep w.2.1) (ep w.2.2) = 0
def interior (a b c : K) := a ≠ 0 ∧ b ≠ 0 ∧ c ≠ 0 ∧ conic a b c = 0

theorem conic_pack (w : Edges K) : discriminant (packEdges w) =
    conic (ep w.1) (ep w.2.1) (ep w.2.2) := by
  change (ep w.1 - ep w.2.1 - ep w.2.2)^2 -
    4*(w.2.1.1*w.2.2.2)*(w.2.2.1*w.2.1.2) = _
  unfold conic ep
  ring

theorem conic_ratio (h₂ : (2 : K) ≠ 0) (a b c r : K) :
    (interior a b c ∧ r = (a-b-c)/(2*b)) ↔
    (r ≠ 0 ∧ r ≠ -1 ∧ b ≠ 0 ∧ a = b*(r+1)^2 ∧ c = b*r^2) := by
  constructor
  · rintro ⟨⟨ha,hb,hc,hd⟩,hr⟩
    have h := (eq_div_iff (mul_ne_zero h₂ hb)).mp hr
    have he : c = b*r^2 := by
      apply mul_left_cancel₀ (show 4*b ≠ 0 by
        rw [show (4 : K) = 2*2 by ring]; exact mul_ne_zero (mul_ne_zero h₂ h₂) hb)
      unfold conic at hd
      rw [← h] at hd
      linear_combination -hd
    have hf : a = b*(r+1)^2 := by linear_combination -h + he
    exact ⟨fun h0 => hc (by rw [he,h0]; ring), fun h1 => ha (by rw [hf,h1]; ring),
      hb,hf,he⟩
  · rintro ⟨hr,hs,hb,rfl,rfl⟩
    refine ⟨⟨mul_ne_zero hb (pow_ne_zero _ (mt eq_neg_of_add_eq_zero_left hs)),
      hb,mul_ne_zero hb (pow_ne_zero _ hr),?_⟩,?_⟩
    · unfold conic; ring
    · rw [eq_div_iff (mul_ne_zero h₂ hb)]; ring

variable [Fintype K]

def denseBoxes (w : Edges K) :=
  ∑ r : K, ∑ b : K, tick (r ≠ 0 ∧ r ≠ -1 ∧ b ≠ 0) *
    box (onProd (b*(r+1)^2)) (onProd b) (onProd (b*r^2)) w

theorem eval_dense (h₂ : (2 : K) ≠ 0) (x y z : EdgePair K) :
    denseBoxes (x,y,z) = tick (interior (ep x) (ep y) (ep z)) := by
  unfold denseBoxes
  have h (r : K) :
      (∑ b : K, tick (r ≠ 0 ∧ r ≠ -1 ∧ b ≠ 0) *
        box (onProd (b*(r+1)^2)) (onProd b) (onProd (b*r^2)) (x,y,z)) =
      tick (interior (ep x) (ep y) (ep z) ∧ r = (ep x-ep y-ep z)/(2*ep y)) := by
    rw [sum_eq_single (ep y), conic_ratio h₂]
    · simp only [box, onProd, tick_mul, show tick True = 1 by simp [tick], mul_one, mul_assoc]
    · intro b _ hb; simp [box, onProd, tick, Ne.symm hb]
    · simp
  simp_rw [h, tick_mul, ← mul_sum]
  simp [tick]

theorem sum_dense :
    ∑ w : Edges K, denseBoxes w = (Fintype.card K - 1)^4 * (Fintype.card K - 2) := by
  unfold denseBoxes
  rw [sum_comm]
  have hh : (Fintype.card K - 1)^4 * (Fintype.card K - 2) =
      ∑ r : K, ∑ b : K, tick (r ≠ 0 ∧ r ≠ -1 ∧ b ≠ 0) * (Fintype.card K - 1)^3 := by
    simp_rw [← and_assoc, tick_mul ( _ ∧ _), ← sum_mul, ← mul_sum, count_ne, ← sum_mul, count_ratio]
    ring
  rw [hh]
  apply sum_congr rfl
  intro r _
  rw [sum_comm]
  apply sum_congr rfl
  intro b _
  rw [← mul_sum, sum_box]
  by_cases ht : r ≠ 0 ∧ r ≠ -1 ∧ b ≠ 0
  · obtain ⟨hr,hs,hb⟩ := ht
    rw [product_count b hb, product_count _ (mul_ne_zero hb (pow_ne_zero 2 hr)),
      product_count _ (mul_ne_zero hb (pow_ne_zero 2 (mt eq_neg_of_add_eq_zero_left hs)))]
    ring
  · simp [tick,ht]

omit [Fintype K] in
theorem conic_boundary (a b c : K) :
    tick (conic a b c = 0) =
      tick (a = 0) * tick (b = 0) * tick (c = 0) +
      (singleLine (a = 0) b c + singleLine (b = 0) a c + singleLine (c = 0) a b) +
      tick (interior a b c) := by
  have ha (b c : K) : conic 0 b c = (c-b)^2 := by unfold conic; ring
  have hb (a c : K) : conic a 0 c = (c-a)^2 := by unfold conic; ring
  have hc (a b : K) : conic a b 0 = (b-a)^2 := by unfold conic; ring
  by_cases hx : a = 0 <;> by_cases hy : b = 0 <;> by_cases hz : c = 0 <;>
    simp [singleLine, interior, tick, hx, hy, hz, ha, hb, hc, sub_eq_zero] <;> grind

def singularTotal (Q : ℕ) :=
  let t := Q - 1
  let z := 1 + 2*t
  z^3 + 3*z*t^3 + t^4*(Q-2)

theorem singular_count (h₂ : (2 : K) ≠ 0) :
    tally (@singularEdges K _) = singularTotal (Fintype.card K) := by
  have h (w : Edges K) : tick (singularEdges w) =
      box (onProd 0) (onProd 0) (onProd 0) w + lines (onProd 0) w + denseBoxes w := by
    obtain ⟨x,y,z⟩ := w
    rw [eval_lines, eval_dense h₂]
    exact conic_boundary (ep x) (ep y) (ep z)
  unfold tally
  simp_rw [h, sum_add_distrib, sum_box, sum_lines, sum_dense, zero_product_count]
  unfold singularTotal
  ring

#print axioms conic_pack
#print axioms conic_ratio
#print axioms eval_dense
#print axioms sum_dense
#print axioms conic_boundary
#print axioms singular_count

end ChebyshevLocal
