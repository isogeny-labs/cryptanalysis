import EvenExtremeCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def keepsPairs (s : FourPerm) := realizes (edgeIndex s) 1

instance (s : FourPerm) : Decidable (keepsPairs s) := by unfold keepsPairs; infer_instance

theorem keeps_rows (s : FourPerm) :
    keepsPairs s ↔ vertexRow s = 0 ∨ vertexRow s = 2 := by
  obtain ⟨i,rfl⟩ := vertex_bijective.2 s
  exact (by decide +kernel : ∀ i, keepsPairs (vertexIndex i) ↔
    vertexRow (vertexIndex i) = 0 ∨ vertexRow (vertexIndex i) = 2) i

theorem keeps_cases (s : FourPerm) :
    keepsPairs s ↔ s = 1 ∨ s = Equiv.swap 0 1 * Equiv.swap 2 3 ∨
      s = Equiv.swap 0 2 * Equiv.swap 1 3 ∨ s = Equiv.swap 0 3 * Equiv.swap 1 2 := by
  obtain ⟨i,rfl⟩ := vertex_bijective.2 s
  simp only [Equiv.ext_iff]
  revert i
  decide +kernel

theorem keeps_mul {s u : FourPerm} (hs : keepsPairs s) (hu : keepsPairs u) :
    keepsPairs (s*u) := by
  intro i
  simp only [edgeIndex_mul,Equiv.Perm.one_apply]
  rcases hu i with ⟨a,b⟩|⟨a,b⟩
  · rw [a,b]; exact hs i
  · rw [a,b]
    rcases hs i with ⟨c,d⟩|⟨c,d⟩
    · exact Or.inr ⟨d,c⟩
    · exact Or.inl ⟨d,c⟩

def kleinSubgroup : Subgroup FourPerm where
  carrier := {s | keepsPairs s}
  one_mem' := by exact (keeps_cases 1).mpr (Or.inl rfl)
  mul_mem' := keeps_mul
  inv_mem' := by
    intro s
    obtain ⟨i,rfl⟩ := vertex_bijective.2 s
    exact (by decide +kernel : ∀ i, keepsPairs (vertexIndex i) → keepsPairs (vertexIndex i)⁻¹) i

abbrev KleinPerm := ↥kleinSubgroup

theorem klein_mem (s : FourPerm) : s ∈ kleinSubgroup ↔ keepsPairs s := Iff.rfl

theorem klein_even : kleinSubgroup ≤ evenSubgroup := by
  intro s hs
  rw [even_row_iff]
  rcases (keeps_rows s).mp hs with h|h <;> simp [evenRow,h]

open Polynomial

theorem klein_rows (f : Fin 5 → ℕ[X]) :
    ∑ s : KleinPerm, f (vertexRow s.val) = f 0 + 3*f 2 := by
  rw [← sum_subtype (univ.filter (fun s : FourPerm => s ∈ kleinSubgroup))
    (by simp) (fun s => f (vertexRow s)),sum_filter]
  simp only [klein_mem,keeps_rows]
  have h := row_multiplicities (fun i => if i = 0 ∨ i = 2 then f i else 0)
  simpa using h

theorem klein_card : Fintype.card KleinPerm = 4 := by
  have h := klein_rows (fun _ => 1)
  simp only [sum_const,card_univ,nsmul_eq_mul,mul_one] at h
  norm_num at h
  exact_mod_cast h

#print axioms keeps_rows
#print axioms keeps_cases
#print axioms keeps_mul
#print axioms klein_mem
#print axioms klein_even
#print axioms klein_rows
#print axioms klein_card

end ChebyshevLocal
