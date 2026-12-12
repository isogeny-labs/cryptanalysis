import MiddleRank

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

abbrev EdgePair (K : Type*) := K × K
abbrev Edges (K : Type*) := EdgePair K × EdgePair K × EdgePair K

def packEdges : Edges K ≃ Six K where
  toFun w := ![w.1.2, w.2.1.2, w.2.2.2, w.2.2.1, w.2.1.1, w.1.1]
  invFun q := ((q 5,q 0),(q 4,q 1),(q 3,q 2))
  left_inv _ := rfl
  right_inv q := by funext i; fin_cases i <;> rfl

def ep (x : EdgePair K) := x.1 * x.2
def onProd (u : K) (x : EdgePair K) := ep x = u
def offPair (x : EdgePair K) := x.1 = 0 ∧ x.2 = 0
def fstEdge (x : EdgePair K) := x.1 ≠ 0 ∧ x.2 = 0
def sndEdge (x : EdgePair K) := x.1 = 0 ∧ x.2 ≠ 0

def tick (P : Prop) : ℕ := if P then 1 else 0
def tally {X : Type*} [Fintype X] (p : X → Prop) := ∑ x, tick (p x)
def box (p q r : EdgePair K → Prop) (w : Edges K) :=
  tick (p w.1) * tick (q w.2.1) * tick (r w.2.2)

theorem tick_mul (p q : Prop) : tick (p ∧ q) = tick p * tick q := by
  by_cases hp : p <;> simp [tick, hp]

theorem tally_card {X : Type*} [Fintype X] (p : X → Prop) :
    tally p = (univ.filter p).card := by
  simp [tally, tick]

variable [Fintype K]

omit [Field K] in
theorem sum_box (p q r : EdgePair K → Prop) :
    ∑ w, box p q r w = tally p * tally q * tally r := by
  simp only [box, tally, Fintype.sum_prod_type, ← mul_sum, ← sum_mul]

omit [Field K] in
theorem count_ne (a : K) :
    ∑ x : K, tick (x ≠ a) = Fintype.card K - 1 := by
  have h (x : K) : tick (x ≠ a) + tick (x = a) = 1 := by
    by_cases hx : x = a <;> simp [tick, hx]
  have he := sum_congr (s₁ := univ) rfl (fun x _ => h x)
  rw [sum_add_distrib] at he
  have hs : ∑ x : K, tick (x = a) = 1 := by simp [tick]
  rw [hs, sum_const, card_univ, smul_eq_mul, mul_one] at he
  omega

theorem count_ratio :
    ∑ x : K, tick (x ≠ 0 ∧ x ≠ -1) = Fintype.card K - 2 := by
  have h (x : K) : tick (x ≠ 0 ∧ x ≠ -1) + tick (x = -1) = tick (x ≠ 0) := by
    by_cases hx : x = -1 <;> simp [tick, hx]
  have he := sum_congr (s₁ := univ) rfl (fun x _ => h x)
  have hs : ∑ x : K, tick (x = -1) = 1 := by simp [tick]
  rw [sum_add_distrib, hs, count_ne] at he
  omega

theorem pair_counts :
    tally (@offPair K _) = 1 ∧
    tally (@fstEdge K _) = Fintype.card K - 1 ∧
    tally (@sndEdge K _) = Fintype.card K - 1 := by
  simp only [tally, Fintype.sum_prod_type, offPair, fstEdge, sndEdge, tick_mul,
    ← mul_sum, ← sum_mul, count_ne]
  simp [tick]

theorem zero_product_count :
    tally (onProd (0 : K)) = 1 + 2 * (Fintype.card K - 1) := by
  have h (x : EdgePair K) : tick (onProd 0 x) =
      tick (offPair x) + tick (fstEdge x) + tick (sndEdge x) := by
    by_cases ha : x.1 = 0 <;> by_cases hb : x.2 = 0 <;>
      simp [onProd, ep, tick, offPair, fstEdge, sndEdge, ha, hb]
  unfold tally
  simp_rw [h, sum_add_distrib]
  obtain ⟨h1,h2,h3⟩ := pair_counts (K := K)
  unfold tally at h1 h2 h3
  omega

theorem product_count (a : K) (ha : a ≠ 0) :
    tally (onProd a) = Fintype.card K - 1 := by
  unfold tally
  rw [Fintype.sum_prod_type, ← count_ne (0 : K)]
  apply sum_congr rfl
  intro x _
  by_cases hx : x = 0
  · simp [tick, onProd, ep, hx, Ne.symm ha]
  · simp [tick, onProd, ep, hx, mul_comm x, ← eq_div_iff hx]

-- Each of the three one-zero strata has a common nonzero product on the other pairs.
def lines (p : EdgePair K → Prop) (w : Edges K) :=
  ∑ u : K, tick (u ≠ 0) * (box p (onProd u) (onProd u) w +
    box (onProd u) p (onProd u) w + box (onProd u) (onProd u) p w)

theorem sum_lines (p : EdgePair K → Prop) :
    ∑ w, lines p w = 3 * tally p * (Fintype.card K - 1)^3 := by
  unfold lines
  rw [sum_comm]
  simp_rw [← mul_sum, sum_add_distrib, sum_box]
  have hh : 3 * tally p * (Fintype.card K - 1)^3 =
      (∑ u : K, tick (u ≠ 0)) * (3 * tally p * (Fintype.card K - 1)^2) := by
    rw [count_ne]; ring
  rw [hh, sum_mul]
  apply sum_congr rfl
  intro u _
  by_cases hu : u = 0
  · simp [tick, hu]
  · rw [product_count u hu]; ring

def singleLine (P : Prop) (b c : K) := tick (P ∧ b ≠ 0 ∧ c = b)

theorem eval_lines (p : EdgePair K → Prop) (x y z : EdgePair K) :
    lines p (x,y,z) = singleLine (p x) (ep y) (ep z) +
      singleLine (p y) (ep x) (ep z) + singleLine (p z) (ep x) (ep y) := by
  have h (P : Prop) (b c : K) : singleLine P b c =
      ∑ u : K, tick (u ≠ 0) * (tick P * tick (b = u) * tick (c = u)) := by
    rw [sum_eq_single b]
    · simp only [singleLine, tick_mul, show tick True = 1 by simp [tick], mul_one]
      ring
    · intro u _ hu; simp [tick, Ne.symm hu]
    · simp
  simp only [lines, h, box, onProd, mul_add, sum_add_distrib]
  congr 1
  · congr 1; apply sum_congr rfl; intros; ring
  · apply sum_congr rfl; intros; ring

#print axioms tick_mul
#print axioms tally_card
#print axioms sum_box
#print axioms count_ne
#print axioms count_ratio
#print axioms pair_counts
#print axioms zero_product_count
#print axioms product_count
#print axioms sum_lines
#print axioms eval_lines

end ChebyshevLocal
