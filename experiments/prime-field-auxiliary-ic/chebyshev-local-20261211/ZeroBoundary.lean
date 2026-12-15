import EnergyKernel

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {ι : Type*} [Fintype ι] {p : ι → Prop} [DecidablePred p]

def extendZero (p : ι → Prop) [DecidablePred p] (x : {i // ¬p i} → ℚ) (i : ι) : ℚ :=
  if hi : ¬p i then x ⟨i,hi⟩ else 0

theorem sum_off_boundary (f : ι → ℚ) (hf : ∀ i, p i → f i = 0) :
    ∑ i, f i = ∑ i : {i // ¬p i}, f i.val := by
  let t := Finset.univ.filter (fun i => ¬p i)
  have ht (i : ι) : i ∈ t ↔ ¬p i := by simp [t]
  rw [← Finset.sum_subtype t ht f]
  symm
  apply Finset.sum_subset (Finset.subset_univ _)
  intro i _ hi
  exact hf i (by simpa [ht] using hi)

theorem principal_energy (A : Matrix ι ι ℚ) (x : {i // ¬p i} → ℚ) :
    dotProduct (extendZero p x) (A.mulVec (extendZero p x)) =
      dotProduct x ((principalDeletion A p).mulVec x) := by
  unfold dotProduct
  rw [sum_off_boundary (p := p) _ (by intro i hi; simp [extendZero,hi])]
  apply Finset.sum_congr rfl
  intro i _
  have hx (t : {i // ¬p i}) : extendZero p x t.val = x t := by
    simp [extendZero,t.property]
  rw [hx]
  congr 1
  unfold Matrix.mulVec dotProduct
  rw [sum_off_boundary (p := p) _ (by intro j hj; simp [extendZero,hj])]
  apply Finset.sum_congr rfl
  intro j _
  rw [hx]
  rfl

omit [Fintype ι] in
theorem extend_nonconstant {b : ι} (hb : p b) {x : {i // ¬p i} → ℚ} (hx : x ≠ 0) :
    ¬ ∃ c : ℚ, ∀ i, extendZero p x i = c := by
  rintro ⟨c,hc⟩
  have hz : 0 = c := by simpa [extendZero,hb] using hc b
  apply hx
  funext i
  simpa [extendZero,i.property,← hz] using hc i.val

#print axioms sum_off_boundary
#print axioms principal_energy
#print axioms extend_nonconstant

end Effective
end ChebyshevLocal
