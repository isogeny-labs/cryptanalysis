import InequalityFamilies

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {D S : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable (hc : IsConj h.val h.val⁻¹) {g : ℕ} [Fintype K]

open WalkMode

variable (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2)
variable {i j : WalkMode}

variable {s t : Finset (TargetBlock h U)} {a b : TargetBlock h U}

include hc hr hu in
theorem set_flux_symmetric (hs : s.Nonempty) (a b : TargetBlock h U) :
    setFlux s a b = setFlux s b a := by
  obtain ⟨i,hi⟩ := hs
  exact congrArg (fun A => A b a) (flux_symmetric hc hr hu (p := fun j => j ∈ s) hi)

include hc hr hu in
theorem set_flux_nonpos (hs : s.Nonempty) (hne : a ≠ b) :
    setFlux s a b ≤ 0 := by
  obtain ⟨i,hi⟩ := hs
  exact flux_offdiag hc hr hu (p := fun j => j ∈ s) hi a b hne

include hc hr hu in
theorem insert_pivot_equality (hst : s ⊆ t) (ha : a ∉ t) :
    insertPivot s a = insertPivot t a ↔
      ∀ j ∈ t \ s, setFlux (insert a t) a j = 0 := by
  have he := flux_energy_iff_zero_new hc hr hu (p := fun i => i ∈ insert a s)
    (q := fun i => i ∈ insert a t) (mem_insert_self a s)
    (fun _ hi => Finset.insert_subset_insert a hst hi) (Pi.single a 1)
  have he' : insertPivot t a = insertPivot s a ↔
      ∀ i, i ∈ insert a t → i ∉ insert a s → setFlux (insert a t) i a = 0 := by
    simpa [insertPivot,setFlux,single_dotProduct,Matrix.mulVec_single] using he
  rw [eq_comm,he']
  have hs := Finset.insert_nonempty a t
  constructor
  · intro hz j hj
    obtain ⟨hjt,hjs⟩ := Finset.mem_sdiff.mp hj
    have hne : j ≠ a := by rintro rfl; exact ha hjt
    rw [set_flux_symmetric hc hr hu hs a j]
    exact hz j (mem_insert_of_mem hjt) (by simp [hne,hjs])
  · intro hz i hit his
    have hne : i ≠ a := fun h => his (Finset.mem_insert.mpr (.inl h))
    rw [set_flux_symmetric hc hr hu hs i a]
    exact hz i (Finset.mem_sdiff.mpr ⟨(mem_insert.mp hit).resolve_left hne,
      fun hi => his (mem_insert_of_mem hi)⟩)

#print axioms set_flux_symmetric
#print axioms set_flux_nonpos
#print axioms insert_pivot_equality

end Effective
end ChebyshevLocal
