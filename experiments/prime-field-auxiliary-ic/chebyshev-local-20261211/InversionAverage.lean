import AlternatingCycles

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev RealCubes (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {C : KernelCubes H K // realClass C.val}

theorem colored_same (a c : CubeColors K) :
    coloredClass H a = coloredClass H c ↔ ∃ w : H, a ∘ w.val = c := by
  rw [Subtype.ext_iff]
  exact ConjClasses.mk_eq_mk_iff_isConj.trans (color_conjugate a c)

theorem colored_surj (H : Subgroup FourPerm) (K : Type*) [Field K] :
    Function.Surjective (coloredClass (K := K) H) := by
  rintro ⟨_,x,hx,hp,rfl⟩
  obtain ⟨c,hc⟩ := (colored_bijective H K).2 ⟨x,hx,hp⟩
  exact ⟨c,Subtype.ext (congrArg ConjClasses.mk (congrArg Subtype.val hc))⟩

def inverters (H : Subgroup FourPerm) (c : CubeColors K) :=
  Nat.card {w : H // c ∘ w.val = invColor ∘ c}

theorem inverter_fiber (a c : CubeColors K) (he : coloredClass H a = coloredClass H c)
    (hr : realClass (coloredClass H c).val) :
    inverters H c = Nat.card {w : H // a ∘ w.val = c} := by
  obtain ⟨v,hv⟩ := (colored_same a c).mp he
  obtain ⟨t,ht⟩ := (real_colored H c).mp hr
  symm
  apply Nat.card_congr
  apply Equiv.subtypeEquiv ((Equiv.mulLeft v⁻¹).trans (Equiv.mulRight t))
  intro w
  have ha : c ∘ ⇑(v.val⁻¹) = a := by
    rw [← hv]
    funext i
    simp
  change a ∘ w.val = c ↔ c ∘ ⇑(v.val⁻¹*w.val*t.val) = invColor ∘ c
  rw [← ht]
  change _ ↔ ((c ∘ ⇑(v.val⁻¹)) ∘ w.val) ∘ t.val = c ∘ t.val
  rw [ha]
  exact ⟨fun h => by rw [h],fun h => t.val.surjective.injective_comp_right h⟩

variable [Fintype K]

theorem inverter_mass (H : Subgroup FourPerm) (C : KernelCubes H K) :
    (∑ c : CubeColors K, if coloredClass H c = C then inverters H c else 0) =
      if realClass C.val then Nat.card H else 0 := by
  by_cases hr : realClass C.val
  · rw [ite_eq_left hr]
    obtain ⟨a,rfl⟩ := colored_surj H K C
    have ht (c : CubeColors K) :
        (if coloredClass H c = coloredClass H a then inverters H c else 0) =
          ∑ w : H, if a ∘ w.val = c then 1 else 0 := by
      rw [← predicate_card]
      split
      · rename_i he
        exact inverter_fiber a c he.symm (he.symm ▸ hr)
      · rename_i he
        have : IsEmpty {w : H // a ∘ w.val = c} :=
          ⟨fun w => he ((colored_same a c).mpr ⟨w.val,w.property⟩).symm⟩
        simp
    simp only [ht]
    rw [sum_comm]
    simp [Nat.card_eq_fintype_card]
  · rw [ite_eq_right hr]
    apply sum_eq_zero
    intro c _
    split
    · rename_i he
      have : IsEmpty {w : H // c ∘ w.val = invColor ∘ c} :=
        ⟨fun w => hr (he ▸ (real_colored H c).mpr ⟨w.val,w.property⟩)⟩
      simp [inverters]
    · rfl

theorem inverter_average (H : Subgroup FourPerm) :
    Nat.card (RealCubes H K) * Nat.card H =
      ∑ w : H, Nat.gcd 3 (Fintype.card K-1) ^ evenCycles (vertexRow w.val) := by
  let _ := Fintype.ofSurjective _ (colored_surj H K)
  have he (w : H) :
      (∑ c : CubeColors K, if c ∘ w.val = invColor ∘ c then 1 else 0) =
        Nat.gcd 3 (Fintype.card K-1) ^ evenCycles (vertexRow w.val) := by
    rw [← predicate_card]
    exact alternating_count w.val
  rw [predicate_card,sum_mul]
  simp only [ite_mul,one_mul,zero_mul,← inverter_mass]
  rw [sum_comm]
  simp only [sum_ite_eq,mem_univ,ite_true]
  simp only [inverters,predicate_card]
  rw [sum_comm]
  exact sum_congr rfl (fun w _ => he w)

#print axioms colored_same
#print axioms colored_surj
#print axioms inverter_fiber
#print axioms inverter_mass
#print axioms inverter_average

end Effective
end ChebyshevLocal
