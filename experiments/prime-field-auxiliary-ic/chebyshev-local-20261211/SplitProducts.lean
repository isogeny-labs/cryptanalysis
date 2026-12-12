import OddMatchings

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Equiv.Perm

theorem product_live (q : Six K) (i : Fin 3) :
    i ∈ livePairs (positions q) ↔ opp q i ≠ 0 := by
  simp [livePairs,positions,opp]

theorem split_no_odd (q : Six K) :
    splitsOrbit (jointClass q) ↔ ¬ oddFixes (diagClass q) := split_iff (diagClass q)

theorem fixed_products (q : Six K) {s : FourPerm} {p : ThreePerm}
    (h : realizes (edgeIndex s) p) :
    moveClass s (diagClass q) = diagClass q ↔
      maskStable s (positions q) ∧ ∃ c : Kˣ, ∀ i, opp q (p i) = ↑c * opp q i := by
  have hz : sameZeros q (permSix s q) ↔ maskStable s (positions q) := by
    simp only [sameZeros,maskStable,positions,mem_filter,mem_univ,true_and,
      permSix,Function.comp_apply,ne_eq,not_iff_not]
  rw [eq_comm,move_mk,diag_eq,orbit_iff,hz]
  simp only [opp_iff,opp_perm h]

theorem sparse_fixed (q : Six K) (hk : completePairs (positions q) ≤ 1) (s : FourPerm) :
    moveClass s (diagClass q) = diagClass q ↔ maskStable s (positions q) := by
  obtain ⟨p,h⟩ := induced_perm s
  rw [fixed_products q h]
  refine ⟨And.left,fun hs => ⟨hs,1,?_⟩⟩
  intro i
  have hm := live_stable h hs i
  by_cases hi : i ∈ livePairs (positions q)
  · rw [← live_card] at hk
    have he := card_le_one.mp hk (p i) (hm.mpr hi) i hi
    simp [he]
  · have hz : opp q i = 0 := not_ne_iff.mp (mt (product_live q i).mpr hi)
    have hw : opp q (p i) = 0 := not_ne_iff.mp (mt (product_live q (p i)).mpr (mt hm.mp hi))
    simp [hz,hw]

theorem split_sparse (q : Six K) (hk : completePairs (positions q) ≤ 1) :
    splitsOrbit (jointClass q) ↔ pathMask (positions q) := by
  rw [split_no_odd,oddFixes]
  simp only [sparse_fixed q hk,sparse_symmetry _ hk,not_not]

theorem split_two_products (q : Six K) {i j : Fin 3} (hne : i ≠ j)
    (hp : livePairs (positions q) = {i,j}) :
    splitsOrbit (jointClass q) ↔ (opp q i)^2 ≠ (opp q j)^2 := by
  have hi : i ∈ livePairs (positions q) := by simp [hp]
  have hj : j ∈ livePairs (positions q) := by simp [hp]
  have ha := (product_live q i).mp hi
  have hb := (product_live q j).mp hj
  rw [split_no_odd,ne_eq]
  apply not_congr
  constructor
  · rintro ⟨s,ho,hs⟩
    obtain ⟨p,h⟩ := induced_perm s
    obtain ⟨hm,c,hc⟩ := (fixed_products q h).mp hs
    obtain ⟨ei,ej⟩ := odd_two_swap h ho hm hne hp
    have hi' := hc i
    have hj' := hc j
    rw [ei] at hi'
    rw [ej] at hj'
    calc
      _ = (↑c : K) * opp q j * opp q i := by rw [← hj',sq]
      _ = _ := by rw [mul_right_comm,← hi',sq]
  · intro he
    obtain ⟨s,ho,h,hm⟩ := odd_lift_live hne hi hj
    let c := Units.mk0 (opp q j / opp q i) (div_ne_zero hb ha)
    refine ⟨s,ho,(fixed_products q h).mpr ⟨hm,c,?_⟩⟩
    intro k
    change opp q (Equiv.swap i j k) = opp q j / opp q i * opp q k
    by_cases hki : k = i
    · subst k; rw [Equiv.swap_apply_left,div_mul_cancel₀ _ ha]
    by_cases hkj : k = j
    · subst k
      rw [Equiv.swap_apply_right,div_mul_eq_mul_div,eq_div_iff ha,← sq,← sq,he]
    have hz : opp q k = 0 := by
      by_contra hne'
      have hw := (product_live q k).mpr hne'
      simp [hp,hki,hkj] at hw
    rw [Equiv.swap_apply_of_ne_of_ne hki hkj,hz,mul_zero]

theorem split_three_products (q : Six K) (hk : 3 ≤ completePairs (positions q)) :
    splitsOrbit (jointClass q) ↔ Function.Injective (opp q) := by
  have hall (i : Fin 3) : i ∈ livePairs (positions q) := by
    simp [all_pairs _ hk,livePairs]
  rw [split_no_odd]
  constructor
  · intro hn i j he
    by_contra hne
    obtain ⟨s,ho,h,hm⟩ := odd_lift_live hne (hall i) (hall j)
    refine hn ⟨s,ho,(fixed_products q h).mpr ⟨hm,1,?_⟩⟩
    intro k
    by_cases hki : k = i
    · subst k; simp [he]
    by_cases hkj : k = j
    · subst k; simp [he]
    simp [Equiv.swap_apply_of_ne_of_ne hki hkj]
  · rintro hinj ⟨s,ho,hs⟩
    obtain ⟨p,h⟩ := induced_perm s
    obtain ⟨i,j,hne,rfl⟩ := odd_matching h ho
    obtain ⟨_,c,hc⟩ := (fixed_products q h).mp hs
    have key : ∀ a b : Fin 3, ∃ k, k ≠ a ∧ k ≠ b := by decide +kernel
    obtain ⟨k,hki,hkj⟩ := key i j
    have hw := hc k
    rw [Equiv.swap_apply_of_ne_of_ne hki hkj] at hw
    have hu : (c : K) = 1 := mul_right_cancel₀ ((product_live q k).mp (hall k))
      (hw.symm.trans (one_mul _).symm)
    have he := hc i
    rw [Equiv.swap_apply_left,hu,one_mul] at he
    exact hne (hinj he.symm)

#print axioms product_live
#print axioms split_no_odd
#print axioms fixed_products
#print axioms sparse_fixed
#print axioms split_sparse
#print axioms split_two_products
#print axioms split_three_products

end ChebyshevLocal
