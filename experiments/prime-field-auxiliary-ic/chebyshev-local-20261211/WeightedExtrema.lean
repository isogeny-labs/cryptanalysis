import ReachableBoundary

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {ι : Type*} {r : Finset ι} {w : ι → ℚ}

def LocalExtrema (r : Finset ι) (f : ι → ℚ) (x : ℚ) :=
  ∃ hr : r.Nonempty,
    let l := (r.image f).min' (hr.image f)
    let u := (r.image f).max' (hr.image f)
    let fixed := ∃ c : ℚ, ∀ i ∈ r, f i = c
    l ≤ x ∧ x ≤ u ∧ (x = l ↔ fixed) ∧ (x = u ↔ fixed) ∧ (¬ fixed → l < x ∧ x < u)

theorem weighted_extrema (hr : r.Nonempty) (hp : ∀ i ∈ r, 0 < w i)
    (hw : ∑ i ∈ r, w i = 1) (f : ι → ℚ) :
    LocalExtrema r f (∑ i ∈ r, w i * f i) := by
  let l := (r.image f).min' (hr.image f)
  let u := (r.image f).max' (hr.image f)
  let x := ∑ i ∈ r, w i * f i
  have hlo (i) (hi : i ∈ r) : w i * l ≤ w i * f i :=
    mul_le_mul_of_nonneg_left (Finset.min'_le _ _ (Finset.mem_image_of_mem f hi)) (hp i hi).le
  have hup (i) (hi : i ∈ r) : w i * f i ≤ w i * u :=
    mul_le_mul_of_nonneg_left (Finset.le_max' _ _ (Finset.mem_image_of_mem f hi)) (hp i hi).le
  have hl := Finset.sum_le_sum hlo
  have hu := Finset.sum_le_sum hup
  have hel := Finset.sum_eq_sum_iff_of_le hlo
  have heu := Finset.sum_eq_sum_iff_of_le hup
  rw [← Finset.sum_mul,hw,one_mul] at hl hu hel heu
  have eqend (z : ℚ) (hz : z ∈ r.image f) (hc : ∃ c : ℚ, ∀ i ∈ r, f i = c) : x = z := by
    obtain ⟨c,hc⟩ := hc
    obtain ⟨j,hj,rfl⟩ := Finset.mem_image.mp hz
    calc
      x = ∑ i ∈ r, w i * c := Finset.sum_congr rfl (fun i hi => by rw [hc i hi])
      _ = f j := by rw [← Finset.sum_mul,hw,one_mul,hc j hj]
  have hmin : x = l ↔ ∃ c : ℚ, ∀ i ∈ r, f i = c :=
    ⟨fun he => ⟨l,fun i hi => mul_left_cancel₀ (hp i hi).ne' (hel.mp he.symm i hi).symm⟩,
      eqend l (Finset.min'_mem _ _)⟩
  have hmax : x = u ↔ ∃ c : ℚ, ∀ i ∈ r, f i = c :=
    ⟨fun he => ⟨u,fun i hi => mul_left_cancel₀ (hp i hi).ne' (heu.mp he i hi)⟩,
      eqend u (Finset.max'_mem _ _)⟩
  exact ⟨hr,hl,hu,hmin,hmax,fun hn =>
    ⟨lt_of_le_of_ne hl (Ne.symm (mt hmin.mp hn)),lt_of_le_of_ne hu (mt hmax.mp hn)⟩⟩

#print axioms weighted_extrema

end Effective
end ChebyshevLocal
