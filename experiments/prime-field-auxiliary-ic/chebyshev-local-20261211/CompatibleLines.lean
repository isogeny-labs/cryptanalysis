import ProductTriples

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {x y : OrientedLift K h}
variable {e : Equiv.Perm (OrientedLift K h)}

def ProductCompatible (v : Fin 3 → Equiv.Perm Kˣ) :=
  ∀ a b c, a * b * c = 1 → v 0 a * v 1 b * v 2 c = 1

theorem line_compatibility (hc : IsConj h.val h.val⁻¹) {p : LinePermutations K}
    (hp : MapsWeights e p) : ProductCompatible p.2 := by
  intro a b c habc
  let t : ↥(productTriples K) := ⟨![a,b,c],(product_triple_iff _).mpr habc⟩
  let x := (weightChart K hc).symm t
  have hw : (∏ i, weightAt (e x) (p.1 i)) = 1 :=
    (Equiv.prod_comp p.1 (weightAt (e x))).trans (weights_product _)
  rw [Fin.prod_univ_three,hp,hp,hp] at hw
  have ht (i : Fin 3) : weightAt x i = t.val i := weight_chart_inverse hc t i
  rw [ht,ht,ht] at hw
  exact hw

variable {v : Fin 3 → Equiv.Perm Kˣ}

def normalizedLines (v : Fin 3 → Equiv.Perm Kˣ) (i : Fin 3) : Equiv.Perm Kˣ :=
  (v i).trans (Equiv.mulLeft ((v i 1)⁻¹))

theorem normalized_one (v : Fin 3 → Equiv.Perm Kˣ) (i : Fin 3) :
    normalizedLines v i 1 = 1 := inv_mul_cancel _

theorem normalized_compatible (hv : ProductCompatible v) :
    ProductCompatible (normalizedLines v) := by
  intro a b c habc
  change (v 0 1)⁻¹ * v 0 a * ((v 1 1)⁻¹ * v 1 b) * ((v 2 1)⁻¹ * v 2 c) = 1
  calc
    _ = (v 0 1 * v 1 1 * v 2 1)⁻¹ * (v 0 a * v 1 b * v 2 c) := by
      simp only [mul_inv_rev]
      ac_rfl
    _ = 1 := by rw [hv 1 1 1 (by simp),hv a b c habc,inv_one,mul_one]

theorem common_mul_aut (hv : ProductCompatible v) (h1 : ∀ i, v i 1 = 1) :
    ∃ ψ : MulAut Kˣ, ∀ i b, v i b = ψ b := by
  have h02 (b : Kˣ) : v 0 b * v 2 b⁻¹ = 1 := by
    simpa only [h1,mul_one] using hv b 1 b⁻¹ (by simp)
  have h10 (b : Kˣ) : v 1 b = v 0 b := by
    apply mul_right_cancel (b := v 2 b⁻¹)
    rw [h02]
    simpa only [h1,one_mul] using hv 1 b b⁻¹ (by simp)
  have hm (a b : Kˣ) : v 0 (a*b) = v 0 a * v 0 b := by
    have ht := hv a b (a*b)⁻¹ (by simp)
    rw [h10] at ht
    exact mul_right_cancel ((h02 _).trans ht.symm)
  let ψ : MulAut Kˣ := ⟨v 0,hm⟩
  refine ⟨ψ,fun i b => ?_⟩
  fin_cases i
  · rfl
  · exact h10 b
  · have ht := h02 b⁻¹
    rw [inv_inv] at ht
    change ψ b⁻¹ * v 2 b = 1 at ht
    rw [map_inv] at ht
    exact mul_left_cancel (ht.trans (inv_mul_cancel (ψ b)).symm)

theorem compatible_form (hv : ProductCompatible v) :
    ∃ (a : ↥(productTriples K)) (ψ : MulAut Kˣ), ∀ i b, v i b = a.val i * ψ b := by
  obtain ⟨ψ,hψ⟩ := common_mul_aut (normalized_compatible hv) (normalized_one v)
  refine ⟨⟨fun i => v i 1,(product_triple_iff _).mpr (hv 1 1 1 (by simp))⟩,ψ,?_⟩
  intro i b
  rw [← hψ]
  exact (mul_inv_cancel_left (v i 1) (v i b)).symm

#print axioms line_compatibility
#print axioms normalized_one
#print axioms normalized_compatible
#print axioms common_mul_aut
#print axioms compatible_form

end Effective
end ChebyshevLocal
