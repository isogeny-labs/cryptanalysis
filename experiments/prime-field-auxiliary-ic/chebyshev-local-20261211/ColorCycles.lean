import CubeColors

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

-- The least vertex in the cycle through i. Four visits suffice on four vertices.
def leastVertex (s : FourPerm) (i : Idx) :=
  min i (min (s i) (min (s (s i)) (s (s (s i)))))

def colorCycles : Fin 5 → ℕ := ![4,3,2,2,1]

theorem least_vertex_table (s : FourPerm) :
    (∀ i, leastVertex s (s i) = leastVertex s i) ∧
    (∀ i, leastVertex s (leastVertex s i) = leastVertex s i) ∧
    (univ.filter (fun i => leastVertex s i = i)).card = colorCycles (vertexRow s) := by
  obtain ⟨j,rfl⟩ := vertex_bijective.2 s
  revert j
  decide +kernel

abbrev ColorReps (s : FourPerm) := {i // leastVertex s i = i}

theorem least_vertex_color {A : Type*} (s : FourPerm) (c : Idx → A)
    (hc : c ∘ s = c) (i : Idx) : c (leastVertex s i) = c i := by
  have h (j : Idx) : c (s j) = c j := congrFun hc j
  have he : leastVertex s i = i ∨ leastVertex s i = s i ∨ leastVertex s i = s (s i) ∨
      leastVertex s i = s (s (s i)) := by
    unfold leastVertex
    simp only [min_def]
    split_ifs <;> simp
  rcases he with e|e|e|e <;> rw [e] <;> simp only [h]

def fixedColorsEquiv (A : Type*) (s : FourPerm) :
    {c : Idx → A // c ∘ s = c} ≃ (ColorReps s → A) where
  toFun c i := c.val i.val
  invFun b := ⟨fun i => b ⟨leastVertex s i,(least_vertex_table s).2.1 i⟩,by
    funext i
    simp only [Function.comp_apply,(least_vertex_table s).1]⟩
  left_inv c := Subtype.ext (funext (least_vertex_color s c.val c.property))
  right_inv b := funext fun i => congrArg b (Subtype.ext i.property)

theorem fixed_colors_count (A : Type*) [Fintype A] (s : FourPerm) :
    Nat.card {c : Idx → A // c ∘ s = c} = Nat.card A ^ colorCycles (vertexRow s) := by
  rw [Nat.card_congr (fixedColorsEquiv A s),Nat.card_eq_fintype_card,Fintype.card_fun,
    Fintype.card_subtype,(least_vertex_table s).2.2,Nat.card_eq_fintype_card]

#print axioms least_vertex_table
#print axioms least_vertex_color
#print axioms fixed_colors_count

end Effective
end ChebyshevLocal
