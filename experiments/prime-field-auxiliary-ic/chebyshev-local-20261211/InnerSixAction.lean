import SixCentralizer

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {x : G}

theorem internal_reflection (hx : orderOf x = 3) (z : Inverters x) {y : G}
    (hy : y ∈ reflectionSet x z.val) :
    ∃ b ∈ sixGroup x z.val, b*x*b⁻¹ = x ∧ b*z.val*b⁻¹ = y := by
  have hm := (six_members x z.val).1
  rcases (show y = z.val ∨ y = z.val*x ∨ y = z.val*x⁻¹ from hy) with rfl|rfl|rfl
  · exact ⟨1,Subgroup.one_mem _,by simp,by simp⟩
  · exact ⟨x,hm,by simp,(reflect_turn hx z).1⟩
  · exact ⟨x⁻¹,Subgroup.inv_mem _ hm,by simp,by rw [inv_inv]; exact (reflect_turn hx z).2⟩

theorem match_central (x z a b : G) (hx : a*x*a⁻¹ = b*x*b⁻¹)
    (hz : a*z*a⁻¹ = b*z*b⁻¹) : b⁻¹*a ∈ subCentral (sixGroup x z) := by
  have ht (u : G) (hu : a*u*a⁻¹ = b*u*b⁻¹) : b⁻¹*a*u*(b⁻¹*a)⁻¹ = u := by
    calc
      _ = b⁻¹*(a*u*a⁻¹)*b := by simp [mul_assoc]
      _ = _ := by rw [hu]; simp [mul_assoc]
  exact (six_central_iff _ _ _).mpr
    ⟨mul_inv_eq_iff_eq_mul.mp (ht x hx),mul_inv_eq_iff_eq_mul.mp (ht z hz)⟩

theorem inner_six (hx : orderOf x = 3) (z : Inverters x) (a : G)
    (ha : a ∈ subNormal (sixGroup x z.val)) :
    ∃ b ∈ sixGroup x z.val, b⁻¹*a ∈ subCentral (sixGroup x z.val) := by
  have hm (u : G) (hu : u ∈ sixGroup x z.val) : a*u*a⁻¹ ∈ sixGroup x z.val :=
    (Subgroup.mem_normalizer_iff.mp ha u).mp hu
  have ho (u : G) : orderOf (a*u*a⁻¹) = orderOf u := MulEquiv.orderOf_eq (MulAut.conj a) _
  obtain ⟨hp,hq⟩ := six_members x z.val
  have ht := (six_threes hx z _).mp ⟨hm _ hp,(ho _).trans hx⟩
  have hy := (six_twos hx z _).mp ⟨hm _ hq,(ho _).trans z.property.1⟩
  obtain ⟨b,hm',hb,hw⟩ := internal_reflection hx z hy
  rcases ht with ht|ht
  · exact ⟨b,hm',match_central _ _ _ _ (ht.trans hb.symm) hw.symm⟩
  · have he : b*z.val*x*(b*z.val)⁻¹ = x⁻¹ := by
      calc
        _ = b*(z.val*x*z.val⁻¹)*b⁻¹ := by simp [mul_assoc]
        _ = (b*x*b⁻¹)⁻¹ := by rw [z.property.2]; simp [mul_assoc]
        _ = x⁻¹ := by rw [hb]
    exact ⟨b*z.val,Subgroup.mul_mem _ hm' hq,
      match_central _ _ _ _ (ht.trans he.symm) (by simpa [mul_assoc] using hw.symm)⟩

#print axioms internal_reflection
#print axioms match_central
#print axioms inner_six

end Effective
end ChebyshevLocal
