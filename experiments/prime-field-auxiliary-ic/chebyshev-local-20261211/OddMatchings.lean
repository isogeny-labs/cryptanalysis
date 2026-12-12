import SplitPolynomial

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Equiv.Perm

theorem odd_row (s : FourPerm) :
    sign s = -1 ↔ ¬ evenRow (vertexRow s) := by
  rw [← even_row_iff,even_mem]
  rcases Int.units_eq_one_or (sign s) with h|h <;> rw [h] <;> decide

local instance (r : Fin 5) : Decidable (evenRow r) := by
  unfold evenRow; infer_instance

local instance (s : FourPerm) (S : EdgeSet) : Decidable (maskStable s S) := by
  unfold maskStable; infer_instance

-- A three-edge path has one complete pair (its disjoint end edges).
def pathMask (S : EdgeSet) : Prop := S.card = 3 ∧ completePairs S = 1

theorem path_shape (q : Six K) :
    pathMask (positions q) ↔ vectorShape q = 6 := by
  have h : ∀ w : Pattern6, ((bitSet w).card = 3 ∧ completePairs (bitSet w) = 1) ↔
      shape w = 6 := by decide +kernel
  simpa only [bits_set,pathMask,vectorShape] using h (vectorBits q)

set_option maxHeartbeats 10000000 in
theorem sparse_symmetry (S : EdgeSet) (hk : completePairs S ≤ 1) :
    (∃ s : FourPerm, sign s = -1 ∧ maskStable s S) ↔ ¬ pathMask S := by
  have key : ∀ w : Pattern6, completePairs (bitSet w) ≤ 1 →
      ((∃ n : Fin 4 × Fin 6, ¬ evenRow (vertexRow (vertexIndex n)) ∧
        maskStable (vertexIndex n) (bitSet w)) ↔
        ¬ ((bitSet w).card = 3 ∧ completePairs (bitSet w) = 1)) := by
    decide +kernel
  obtain ⟨w,hw⟩ := maskEquiv.surjective S
  change bitSet w = S at hw
  subst S
  rw [pathMask,← key w hk]
  constructor
  · rintro ⟨s,hs,hm⟩
    obtain ⟨n,rfl⟩ := vertex_bijective.2 s
    exact ⟨n,(odd_row _).mp hs,hm⟩
  · rintro ⟨n,hn,hm⟩
    exact ⟨_,(odd_row _).mpr hn,hm⟩

theorem odd_matching {s : FourPerm} {p : ThreePerm} (h : realizes (edgeIndex s) p)
    (hs : sign s = -1) : ∃ i j : Fin 3, i ≠ j ∧ p = Equiv.swap i j := by
  have hrow := (odd_row s).mp hs
  have hk := vertex_cycle_table s p h
  rw [row_signature] at hk
  have hn : matchingFixes p = 1 := by
    generalize vertexRow s = r at hrow hk
    fin_cases r <;> simp [evenRow,cycleRow] at hrow hk <;> assumption
  obtain ⟨n,rfl⟩ := perm_bijective.2 p
  have key : ∀ m, matchingFixes (permList m) = 1 →
      ∃ i j : Fin 3, i ≠ j ∧ ∀ k, permList m k = Equiv.swap i j k := by decide +kernel
  obtain ⟨i,j,hd,he⟩ := key n hn
  exact ⟨i,j,hd,Equiv.ext he⟩

-- Lift a swap of two pairs while leaving each edge of the third pair alone.
set_option maxHeartbeats 3000000 in
theorem odd_lift (i j : Fin 3) (hne : i ≠ j) :
    ∃ s : FourPerm, sign s = -1 ∧ realizes (edgeIndex s) (Equiv.swap i j) ∧
      ∀ k, edgeIndex s (hi k) = hi (Equiv.swap i j k) ∧
        edgeIndex s (lo k) = lo (Equiv.swap i j k) := by
  have key : ∀ a b : Fin 3, a ≠ b → ∃ n : Fin 6, ¬ evenRow (vertexRow (liftsList n)) ∧
      ∀ k, edgeIndex (liftsList n) (hi k) = hi (Equiv.swap a b k) ∧
        edgeIndex (liftsList n) (lo k) = lo (Equiv.swap a b k) := by decide +kernel
  obtain ⟨n,hn,h⟩ := key i j hne
  exact ⟨_,(odd_row _).mpr hn,fun k => Or.inl (h k),h⟩

theorem odd_lift_live {S : EdgeSet} {i j : Fin 3} (hne : i ≠ j)
    (hi' : i ∈ livePairs S) (hj' : j ∈ livePairs S) :
    ∃ s : FourPerm, sign s = -1 ∧ realizes (edgeIndex s) (Equiv.swap i j) ∧ maskStable s S := by
  obtain ⟨s,hs,h,he⟩ := odd_lift i j hne
  refine ⟨s,hs,h,?_⟩
  have ha := (mem_filter.mp hi').2
  have hb := (mem_filter.mp hj').2
  have stable (k : Fin 3) :
      (edgeIndex s (hi k) ∈ S ↔ hi k ∈ S) ∧ (edgeIndex s (lo k) ∈ S ↔ lo k ∈ S) := by
    rw [(he k).1,(he k).2]
    by_cases hi : k = i
    · subst k; simp [ha,hb]
    by_cases hj : k = j
    · subst k; simp [ha,hb]
    rw [Equiv.swap_apply_of_ne_of_ne hi hj]
    exact ⟨Iff.rfl,Iff.rfl⟩
  intro e
  fin_cases e
  · exact (stable 0).2
  · exact (stable 1).2
  · exact (stable 2).2
  · exact (stable 2).1
  · exact (stable 1).1
  · exact (stable 0).1

theorem odd_two_swap {s : FourPerm} {p : ThreePerm} {S : EdgeSet} {i j : Fin 3}
    (h : realizes (edgeIndex s) p) (ho : sign s = -1) (hs : maskStable s S)
    (hne : i ≠ j) (hp : livePairs S = {i,j}) : p i = j ∧ p j = i := by
  apply pair_exchange h hs hne hp
  intro hf
  have ha := hf i (by simp [hp])
  have hb := hf j (by simp [hp])
  obtain ⟨a,b,hd,rfl⟩ := odd_matching h ho
  have key : ∀ a b i j : Fin 3, a ≠ b → i ≠ j → Equiv.swap a b i = i →
      Equiv.swap a b j = j → False := by decide +kernel
  exact key a b i j hd hne ha hb

#print axioms odd_row
#print axioms path_shape
#print axioms sparse_symmetry
#print axioms odd_matching
#print axioms odd_lift
#print axioms odd_lift_live
#print axioms odd_two_swap

end ChebyshevLocal
