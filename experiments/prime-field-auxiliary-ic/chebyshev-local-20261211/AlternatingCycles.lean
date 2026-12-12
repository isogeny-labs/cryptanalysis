import GeneratorPairs

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

-- On four vertices the odd cycle lengths are exactly the divisors of three.
def evenSite (s : FourPerm) (i : Idx) := s (s (s i)) ≠ i

def evenRoot (s : FourPerm) (i : Idx) := leastVertex s i = i ∧ evenSite s i

def evenStep (s : FourPerm) (i : Idx) := leastVertex s i = i ∨ leastVertex s i = s (s i)

instance (s : FourPerm) (i : Idx) : Decidable (evenSite s i) := by unfold evenSite; infer_instance
instance (s : FourPerm) (i : Idx) : Decidable (evenRoot s i) := by unfold evenRoot; infer_instance
instance (s : FourPerm) (i : Idx) : Decidable (evenStep s i) := by unfold evenStep; infer_instance

def evenCycles : Fin 5 → ℕ := ![0,1,2,0,1]

set_option maxHeartbeats 3000000 in
theorem even_cycle_table (s : FourPerm) :
    (univ.filter (evenRoot s)).card = evenCycles (vertexRow s) ∧
    ∀ i, (evenRoot s (leastVertex s i) ↔ evenSite s i) ∧
      (evenSite s i → (evenStep s (s i) ↔ ¬ evenStep s i)) ∧
      (¬ evenStep s i → leastVertex s i = s i ∨ leastVertex s i = s (s (s i))) := by
  obtain ⟨j,rfl⟩ := vertex_bijective.2 s
  revert j
  decide +kernel

abbrev Alternating (K : Type*) [Field K] (s : FourPerm) :=
  {c : CubeColors K // c ∘ s = invColor ∘ c}

def alternate (s : FourPerm) (b : {i // evenRoot s i} → CubeSign K) (i : Idx) :=
  if h : evenRoot s (leastVertex s i) then
    let r := b ⟨leastVertex s i,h⟩
    if evenStep s i then r else invColor r
  else unitColor K

theorem alternate_step (s : FourPerm) (b : {i // evenRoot s i} → CubeSign K) (i : Idx) :
    alternate s b (s i) = invColor (alternate s b i) := by
  unfold alternate
  simp only [(least_vertex_table s).1]
  by_cases h : evenRoot s (leastVertex s i)
  · have ht := (even_cycle_table s).2 i
    have he := ht.2.1 (ht.1.mp h)
    simp only [dite_eq_left h,he]
    by_cases hs : evenStep s i <;> simp [hs,inv_color_twice]
  · simp only [dite_eq_right h]
    exact (inv_color_fixed _).mpr rfl

theorem alternate_read (s : FourPerm) (c : Alternating K s) (i : Idx) :
    alternate s (fun j => c.val j.val) i = c.val i := by
  have h (j : Idx) : c.val (s j) = invColor (c.val j) := congrFun c.property j
  have h2 (j : Idx) : c.val (s (s j)) = c.val j := by rw [h,h,inv_color_twice]
  have h3 : c.val (s (s (s i))) = invColor (c.val i) := by rw [h2,h]
  unfold alternate
  split
  · dsimp only
    split
    · rename_i he
      rcases he with e|e
      · rw [e]
      · rw [e,h2]
    · rename_i he
      rcases ((even_cycle_table s).2 i).2.2 he with e|e
      · rw [e,h,inv_color_twice]
      · rw [e,h3,inv_color_twice]
  · rename_i he
    have heq := not_not.mp (mt ((even_cycle_table s).2 i).1.mpr he : ¬ s (s (s i)) ≠ i)
    rw [heq] at h3
    exact ((inv_color_fixed _).mp h3).symm

def alternatingEquiv (K : Type*) [Field K] (s : FourPerm) :
    Alternating K s ≃ ({i // evenRoot s i} → CubeSign K) where
  toFun c j := c.val j.val
  invFun b := ⟨alternate s b,funext (alternate_step s b)⟩
  left_inv c := Subtype.ext (funext (alternate_read s c))
  right_inv b := by
    funext j
    change alternate s b j.val = b j
    have he : evenStep s j.val := Or.inl j.property.1
    have hr : evenRoot s (leastVertex s j.val) := ((even_cycle_table s).2 _).1.mpr j.property.2
    simp only [alternate,dite_eq_left hr,ite_eq_left he]
    exact congrArg b (Subtype.ext j.property.1)

theorem alternating_count [Fintype K] (s : FourPerm) :
    Nat.card (Alternating K s) = Nat.gcd 3 (Fintype.card K-1) ^ evenCycles (vertexRow s) := by
  rw [Nat.card_congr (alternatingEquiv K s),Nat.card_eq_fintype_card,Fintype.card_fun,
    Fintype.card_subtype (evenRoot s),(even_cycle_table s).1,← Nat.card_eq_fintype_card,cube_signs_card]

#print axioms even_cycle_table
#print axioms alternate_step
#print axioms alternate_read
#print axioms alternating_count

end Effective
end ChebyshevLocal
