import Std

namespace Round
open Lean.Grind

-- Coordinates may be taken in the monomial basis. Reduce is the linear
-- grid normal form. Grid and products are the two truncated subspaces.
variable {K : Type} [CommRing K]

def expanded (grid products : K → Prop) (x : K) :=
  ∃ g p, grid g ∧ products p ∧ x = g + p

theorem image (grid products low : K → Prop) (reduce : K → K)
    (linear : ∀ g p, reduce (g+p) = reduce g + reduce p)
    (kill : ∀ g, grid g → reduce g = 0)
    (fixLow : ∀ x, low x → reduce x = x)
    (rangeLow : ∀ p, products p → low (reduce p))
    (liftGrid : ∀ p, products p → grid (reduce p - p))
    (x : K) :
    low x ∧ expanded grid products x ↔ ∃ p, products p ∧ x = reduce p := by
  constructor
  · rintro ⟨hx,g,p,hg,hp,he⟩
    refine ⟨p,hp,?_⟩
    have h := fixLow x hx
    rw [he,linear,kill g hg] at h
    grind
  · rintro ⟨p,hp,rfl⟩
    exact ⟨rangeLow p hp,reduce p-p,p,liftGrid p hp,hp,by grind⟩

theorem below (grid products low : K → Prop) (reduce : K → K)
    (linear : ∀ g p, reduce (g+p) = reduce g + reduce p)
    (kill : ∀ g, grid g → reduce g = 0)
    (fixLow : ∀ x, low x → reduce x = x)
    (zero : grid 0) (small : ∀ p, products p → low p) (x : K) :
    low x ∧ expanded grid products x ↔ products x := by
  constructor
  · rintro ⟨hx,g,p,hg,hp,he⟩
    have h := fixLow x hx
    rw [he,linear,kill g hg,fixLow p (small p hp)] at h
    have : x = p := by grind
    rwa [this]
  · intro h
    exact ⟨small x h,0,x,zero,h,by grind⟩

end Round
#print axioms Round.image
#print axioms Round.below
