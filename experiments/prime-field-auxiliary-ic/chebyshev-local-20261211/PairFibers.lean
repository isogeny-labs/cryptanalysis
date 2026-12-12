import FullOrbits

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K] [DecidableEq K]

abbrev EdgeSet := Finset (Fin 6)

def completePairs (S : EdgeSet) : ℕ :=
  (if 5 ∈ S ∧ 0 ∈ S then 1 else 0) + (if 4 ∈ S ∧ 1 ∈ S then 1 else 0) +
    (if 3 ∈ S ∧ 2 ∈ S then 1 else 0)

def orbitExponent (S : EdgeSet) := completePairs S - 1

def usedPair (x : EdgePair K) : ℕ := if x.1 = 0 ∧ x.2 = 0 then 0 else 1
def ends (q : Six K) (i j : Fin 6) := (q i,q j)

theorem pair_budget (q : Six K) :
    usedPair (ends q 5 0) + usedPair (ends q 4 1) + usedPair (ends q 3 2) +
      completePairs (positions q) = (positions q).card := by
  have h (x y : K) : usedPair (x,y) + (if x ≠ 0 ∧ y ≠ 0 then 1 else 0) =
      tick (x ≠ 0) + tick (y ≠ 0) := by
    by_cases hx : x = 0 <;> by_cases hy : y = 0 <;> simp [usedPair,tick,hx,hy]
  have he : (positions q).card = ∑ i, tick (q i ≠ 0) := by
    change _ = tally (fun i => q i ≠ 0)
    rw [tally_card]
    congr 1
    ext i; simp [positions]
  rw [he, Fin.sum_univ_succ, Fin.sum_univ_succ, Fin.sum_univ_succ,
    Fin.sum_univ_succ, Fin.sum_univ_succ, Fin.sum_univ_succ]
  simp only [completePairs, positions, mem_filter, mem_univ, true_and, ends]
  have ha := h (q 5) (q 0)
  have hb := h (q 4) (q 1)
  have hc := h (q 3) (q 2)
  simp at ha hb hc ⊢
  omega

theorem common_unique (q r : Six K) (hm : completePairs (positions q) ≠ 0)
    {a b : Kˣ} (ha : proportional q r a) (hb : proportional q r b) : a = b := by
  have he : q 5*q 0 ≠ 0 ∨ q 4*q 1 ≠ 0 ∨ q 3*q 2 ≠ 0 := by
    simp only [completePairs, positions, mem_filter, mem_univ, true_and] at hm
    simp only [mul_ne_zero_iff]
    grind
  apply Units.ext
  rcases he with h|h|h
  · exact mul_right_cancel₀ h (ha.1.symm.trans hb.1)
  · exact mul_right_cancel₀ h (ha.2.1.symm.trans hb.2.1)
  · exact mul_right_cancel₀ h (ha.2.2.symm.trans hb.2.2)

theorem no_products (q : Six K) (hm : completePairs (positions q) = 0) :
    q 5*q 0 = 0 ∧ q 4*q 1 = 0 ∧ q 3*q 2 = 0 := by
  simp only [completePairs, positions, mem_filter, mem_univ, true_and] at hm
  simp only [mul_eq_zero]
  grind

def pairFiber (t : Kˣ) (x y : EdgePair K) :=
  (y.1 = 0 ↔ x.1 = 0) ∧ (y.2 = 0 ↔ x.2 = 0) ∧ ep y = ↑t * ep x

variable [Fintype K]

theorem fiber_count (t : Kˣ) (x : EdgePair K) :
    tally (pairFiber t x) = (Fintype.card K - 1)^usedPair x := by
  by_cases ha : x.1 = 0
  · by_cases hb : x.2 = 0
    · have he : pairFiber t x = offPair := by
        funext y; simp [pairFiber, offPair, ha,hb,ep]; grind
      rw [he,(pair_counts (K := K)).1]
      simp [usedPair,ha,hb]
    · have he : pairFiber t x = sndEdge := by
        funext y; simp [pairFiber,sndEdge,ha,hb,ep]; grind
      rw [he,(pair_counts (K := K)).2.2]
      simp [usedPair,ha,hb]
  · by_cases hb : x.2 = 0
    · have he : pairFiber t x = fstEdge := by
        funext y; simp [pairFiber,fstEdge,ha,hb,ep]; grind
      rw [he,(pair_counts (K := K)).2.1]
      simp [usedPair,ha,hb]
    · have hn : (t : K)*ep x ≠ 0 := mul_ne_zero t.ne_zero (mul_ne_zero ha hb)
      have he : pairFiber t x = onProd ((t : K)*ep x) := by
        funext y
        apply propext
        refine ⟨fun h => h.2.2, fun hy => ?_⟩
        have hz : y.1*y.2 ≠ 0 := fun h => hn (hy.symm.trans h)
        exact ⟨iff_of_false (left_ne_zero_of_mul hz) ha,iff_of_false (right_ne_zero_of_mul hz) hb,hy⟩
      rw [he,product_count _ hn]
      simp [usedPair,ha]

def exactScale (q : Six K) (t : Kˣ) (r : Six K) := sameZeros q r ∧ proportional q r t

theorem exact_count (q : Six K) (t : Kˣ) :
    tally (exactScale q t) =
    (Fintype.card K-1)^((positions q).card - completePairs (positions q)) := by
  have he (w : Edges K) : tick (exactScale q t (packEdges w)) =
      box (pairFiber t (ends q 5 0)) (pairFiber t (ends q 4 1)) (pairFiber t (ends q 3 2)) w := by
    rw [box, ← tick_mul, ← tick_mul]
    congr 1
    apply propext
    constructor
    · rintro ⟨hz,ha,hb,hc⟩
      exact ⟨⟨⟨hz 5,hz 0,ha⟩,⟨hz 4,hz 1,hb⟩⟩,⟨hz 3,hz 2,hc⟩⟩
    · rintro ⟨⟨⟨h5,h0,ha⟩,⟨h4,h1,hb⟩⟩,⟨h3,h2,hc⟩⟩
      refine ⟨?_,ha,hb,hc⟩
      intro i
      fin_cases i
      · exact h0
      · exact h1
      · exact h2
      · exact h3
      · exact h4
      · exact h5
  unfold tally
  rw [← Equiv.sum_comp packEdges (fun r => tick (exactScale q t r))]
  simp_rw [he,sum_box,fiber_count,← pow_add,← pair_budget q]
  rw [Nat.add_sub_cancel]

theorem orbit_choices (q : Six K) :
    tally (related q) =
      (Fintype.card K-1)^((positions q).card - orbitExponent (positions q)) := by
  by_cases hm : completePairs (positions q) = 0
  · have he : related q = exactScale q 1 := by
      funext r; apply propext
      rw [orbit_iff]
      obtain ⟨ha,hb,hc⟩ := no_products q hm
      simp [exactScale,proportional,ha,hb,hc]
    rw [he, exact_count, orbitExponent, hm]
  have hu (r : Six K) : tick (related q r) = ∑ t : Kˣ, tick (exactScale q t r) := by
    by_cases hr : related q r
    · obtain ⟨hz,t,hp⟩ := (orbit_iff q r).mp hr
      rw [sum_eq_single t]
      · simp [tick,hr,exactScale,hz,hp]
      · intro u _ hn
        have hf : ¬ proportional q r u := fun h => hn (common_unique q r hm h hp)
        simp [tick,exactScale,hf]
      · simp
    · have hn (t : Kˣ) : ¬ exactScale q t r :=
        fun h => hr ((orbit_iff q r).mpr ⟨h.1,t,h.2⟩)
      simp [hr,hn,tick]
  unfold tally
  simp_rw [hu]
  rw [sum_comm]
  have he (t : Kˣ) := exact_count q t
  unfold tally at he
  simp_rw [he, sum_const, card_univ, Fintype.card_units, smul_eq_mul]
  have h := pair_budget q
  have hpow : (positions q).card - orbitExponent (positions q) =
      1 + ((positions q).card - completePairs (positions q)) := by
    unfold orbitExponent; omega
  rw [hpow,pow_add,pow_one]

#print axioms pair_budget
#print axioms common_unique
#print axioms no_products
#print axioms fiber_count
#print axioms exact_count
#print axioms orbit_choices

end ChebyshevLocal
