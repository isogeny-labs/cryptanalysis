import EqualityFamilies

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {ι : Type*} {W : Matrix ι ι ℚ} {s t : Finset ι} {a i j : ι}

inductive InteriorWalk (W : Matrix ι ι ℚ) (s : Finset ι) : ι → ι → Prop where
  | edge {i j : ι} (hw : 0 < W i j) : InteriorWalk W s i j
  | via {i k j : ι} (hk : k ∉ s) (left : InteriorWalk W s i k)
      (right : InteriorWalk W s k j) : InteriorWalk W s i j

theorem walk_restrict_boundary (hst : s ⊆ t) (hw : InteriorWalk W t i j) :
    InteriorWalk W s i j := by
  induction hw with
  | edge h => exact .edge h
  | via hk _ _ hl hr => exact .via (fun h => hk (hst h)) hl hr

theorem walk_full : InteriorWalk W s i j → (∀ k, k ∈ s) → 0 < W i j := by
  intro hw hall
  cases hw with
  | edge h => exact h
  | via hk _ _ => exact False.elim (hk (hall _))

variable [DecidableEq ι]

theorem walk_split (a : ι) (hw : InteriorWalk W s i j) :
    InteriorWalk W (insert a s) i j ∨
      (InteriorWalk W (insert a s) i a ∧ InteriorWalk W (insert a s) a j) := by
  induction hw with
  | edge h => exact Or.inl (.edge h)
  | @via i k j hk _ _ hl hr =>
    by_cases he : k = a
    · subst k
      exact Or.inr ⟨hl.elim id And.left,hr.elim id And.right⟩
    have hn : k ∉ insert a s := by simp [he,hk]
    rcases hl with h | ⟨x,y⟩ <;> rcases hr with h' | ⟨x',y'⟩
    · exact Or.inl (.via hn h h')
    · exact Or.inr ⟨.via hn h x',y'⟩
    · exact Or.inr ⟨x,.via hn y h'⟩
    · exact Or.inr ⟨x,y'⟩

theorem walk_insert (ha : a ∉ s) :
    InteriorWalk W s i j ↔ InteriorWalk W (insert a s) i j ∨
      (InteriorWalk W (insert a s) i a ∧ InteriorWalk W (insert a s) a j) := by
  refine ⟨walk_split a,?_⟩
  have sub : s ⊆ insert a s := Finset.subset_insert a s
  rintro (hw | ⟨hl,hr⟩)
  · exact walk_restrict_boundary sub hw
  · exact .via ha (walk_restrict_boundary sub hl) (walk_restrict_boundary sub hr)

#print axioms walk_restrict_boundary
#print axioms walk_full
#print axioms walk_split
#print axioms walk_insert

end Effective
end ChebyshevLocal
