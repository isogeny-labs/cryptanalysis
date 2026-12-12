import InteriorWalk

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {ι : Type*} {W : Matrix ι ι ℚ} {s t : Finset ι} {a i j : ι}

def WalkBetween (W : Matrix ι ι ℚ) (s x y : Finset ι) :=
  ∃ i ∈ x, ∃ j ∈ y, InteriorWalk W s i j

variable [DecidableEq ι] {x y : Finset ι}

theorem walk_between_add (u : Finset ι) (hu : u ⊆ x ∪ y) (hw : WalkBetween W s x y) :
    WalkBetween W (s ∪ u) x y := by
  induction u using Finset.induction_on with
  | empty => simpa using hw
  | @insert a u _ ih =>
    obtain ⟨i,hi,j,hj,hij⟩ := ih (fun _ h => hu (Finset.mem_insert_of_mem h))
    rw [Finset.union_insert]
    rcases walk_split a hij with h | ⟨hl,hr⟩
    · exact ⟨i,hi,j,hj,h⟩
    rcases Finset.mem_union.mp (hu (Finset.mem_insert_self a u)) with ha | ha
    · exact ⟨a,ha,j,hj,hr⟩
    · exact ⟨i,hi,a,ha,hl⟩

theorem walk_between_boundary :
    WalkBetween W (s ∩ t) (s \ t) (t \ s) ↔ WalkBetween W (s ∪ t) (s \ t) (t \ s) := by
  constructor
  · intro hw
    have he : (s ∩ t) ∪ ((s \ t) ∪ (t \ s)) = s ∪ t := by
      ext i
      simp only [Finset.mem_union,Finset.mem_inter,Finset.mem_sdiff]
      tauto
    rw [← he]
    exact walk_between_add _ (Finset.Subset.refl _) hw
  · rintro ⟨i,hi,j,hj,hij⟩
    have sub : s ∩ t ⊆ s ∪ t := Finset.Subset.trans Finset.inter_subset_left Finset.subset_union_left
    exact ⟨i,hi,j,hj,walk_restrict_boundary sub hij⟩

#print axioms walk_between_add
#print axioms walk_between_boundary

end Effective
end ChebyshevLocal
