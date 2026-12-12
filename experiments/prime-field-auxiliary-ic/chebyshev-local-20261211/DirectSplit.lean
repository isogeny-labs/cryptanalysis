import SplitProducts

namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def unequalSquares [DecidableEq K] (a b c : K) : Bool :=
  if a = 0 then decide (b^2 ≠ c^2)
  else if b = 0 then decide (a^2 ≠ c^2)
  else decide (a^2 ≠ b^2)

def distinctProducts [DecidableEq K] (a b c : K) : Bool :=
  decide (a ≠ b ∧ a ≠ c ∧ b ≠ c)

def directSplit [DecidableEq K] (q : Six K) : Bool :=
  let S := positions q
  let k := completePairs S
  let a := q 5 * q 0
  let b := q 4 * q 1
  let c := q 3 * q 2
  if k ≤ 1 then decide (S.card = 3 ∧ k = 1)
  else if k = 2 then unequalSquares a b c
  else distinctProducts a b c

theorem distinct_test (q : Six K) :
    distinctProducts (opp q 0) (opp q 1) (opp q 2) = true ↔ Function.Injective (opp q) := by
  rw [distinctProducts,decide_eq_true_eq]
  constructor
  · rintro ⟨ha,hb,hc⟩ i j he
    fin_cases i <;> fin_cases j <;>
      first
      | rfl
      | exact (ha he).elim
      | exact (ha he.symm).elim
      | exact (hb he).elim
      | exact (hb he.symm).elim
      | exact (hc he).elim
      | exact (hc he.symm).elim
  · intro h
    exact ⟨h.ne (by decide),h.ne (by decide),h.ne (by decide)⟩

theorem squares_test (q : Six K) {i j : Fin 3} (hne : i ≠ j)
    (hp : livePairs (positions q) = {i,j}) :
    unequalSquares (opp q 0) (opp q 1) (opp q 2) = true ↔ (opp q i)^2 ≠ (opp q j)^2 := by
  have ha (k : Fin 3) : opp q k = 0 ↔ k ≠ i ∧ k ≠ j := by
    have h := product_live q k
    rw [hp,mem_insert,mem_singleton] at h
    exact (not_ne_iff.symm.trans (not_congr h.symm)).trans not_or
  unfold unequalSquares
  fin_cases i <;> fin_cases j <;> simp [ha] at hne ⊢ <;> exact ne_comm

theorem split_check (q : Six K) :
    directSplit q = true ↔ splitsOrbit (jointClass q) := by
  let k := completePairs (positions q)
  change (if k ≤ 1 then decide ((positions q).card = 3 ∧ k = 1)
    else if k = 2 then unequalSquares (opp q 0) (opp q 1) (opp q 2)
    else distinctProducts (opp q 0) (opp q 1) (opp q 2)) = true ↔ _
  split
  next hk => rw [decide_eq_true_eq,split_sparse q hk]; rfl
  next hk =>
    split
    next he =>
      have hc : (livePairs (positions q)).card = 2 := (live_card _).trans he
      obtain ⟨i,j,hne,hp⟩ := card_eq_two.mp hc
      rw [squares_test q hne hp,split_two_products q hne hp]
    next he =>
      have hl : 3 ≤ k := by omega
      rw [distinct_test,split_three_products q hl]

theorem direct_split_iff [inst : DecidableEq K] (q : Six K) :
    directSplit q = true ↔ splitsOrbit (jointClass q) := by
  have h : inst = Classical.typeDecidableEq K := Subsingleton.elim _ _
  subst inst
  exact split_check q

-- The reference path is 0--1--2--3, with edge indices 0, 3 and 5.
set_option maxHeartbeats 10000000 in
theorem path_relabelling (S : EdgeSet) :
    pathMask S ↔ ∃ s : FourPerm,
      ∀ e : Fin 6, edgeIndex s e ∈ S ↔ e = 0 ∨ e = 3 ∨ e = 5 := by
  have h : ∀ w : Pattern6, ((bitSet w).card = 3 ∧ completePairs (bitSet w) = 1) ↔
      ∃ n : Fin 4 × Fin 6, ∀ e : Fin 6, edgeIndex (vertexIndex n) e ∈ bitSet w ↔
        e = 0 ∨ e = 3 ∨ e = 5 := by decide +kernel
  obtain ⟨w,hw⟩ := maskEquiv.surjective S
  change bitSet w = S at hw
  subst S
  rw [pathMask,h]
  constructor
  · rintro ⟨n,hn⟩; exact ⟨vertexIndex n,hn⟩
  · rintro ⟨s,hs⟩
    obtain ⟨n,rfl⟩ := vertex_bijective.2 s
    exact ⟨n,hs⟩

#print axioms distinct_test
#print axioms squares_test
#print axioms split_check
#print axioms direct_split_iff
#print axioms path_relabelling

end ChebyshevLocal
