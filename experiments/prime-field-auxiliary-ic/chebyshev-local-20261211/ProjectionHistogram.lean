import KernelHistogram

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {m : ℕ}

def vertexEntry (P : FourPerm → Prop) (hm : ∀ s, s ∈ H ↔ P s)
    (r : Fin m → FourPerm) (hr : vertexTransversal P r) (i : Fin m) : VertexTwos H :=
  vertexTwo (h := ⟨r i,(hm _).mpr (hr.1 i).1⟩) (Subtype.ext (hr.1 i).2.1)
    (fun he => (hr.1 i).2.2 (congrArg Subtype.val he))

theorem vertex_entry_bijective (P : FourPerm → Prop) (hm : ∀ s, s ∈ H ↔ P s)
    (r : Fin m → FourPerm) (hr : vertexTransversal P r) :
    Function.Bijective (vertexEntry P hm r hr) := by
  rw [Nat.bijective_iff_surjective_and_card,transversal_count P hm r hr,Nat.card_fin]
  refine ⟨?_,rfl⟩
  rintro ⟨_,h,hs,hn,rfl⟩
  obtain ⟨k,hk⟩ := vertex_bijective.2 h.val
  have hc := hr.2.2 k
  rw [hk] at hc
  obtain ⟨i,l,hl,he⟩ := hc ((hm _).mp h.property) (congrArg Subtype.val hs)
    (fun hv => hn (Subtype.ext hv))
  refine ⟨i,Subtype.ext (ConjClasses.mk_eq_mk_iff_isConj.mpr (isConj_iff.mpr ?_))⟩
  exact ⟨⟨vertexIndex l,(hm _).mpr hl⟩,mul_inv_eq_iff_eq_mul.mpr (Subtype.ext he)⟩

variable [Fintype K]

theorem projected_carrier_size {h : H} (hs : h*h = 1) (hn : h ≠ 1)
    (C : {C : ProjectedTwos H K // classProjection C = vertexTwo hs hn}) :
    Nat.card C.val.val.carrier =
      conjSize h * orbitTable (Fintype.card K-1) (vertexRow h.val) := by
  obtain ⟨l,rfl⟩ := (labelToClass_bijective hs hn).2 C
  change Nat.card (ConjClasses.mk (liftRep h l).val).carrier = _
  rw [carrier_size,projected_class_size hn]

theorem projected_hist_rows (P : FourPerm → Prop) [DecidablePred P]
    (hm : ∀ s, s ∈ H ↔ P s) (r : Fin m → FourPerm) (hr : vertexTransversal P r) (n : ℕ) :
    projectedHistogram H K n =
      ∑ i, (Nat.gcd 2 (Fintype.card K-1))^2 * sizeHit n
        (Nat.card H / vertexCommuters P (r i) *
          orbitTable (Fintype.card K-1) (vertexRow (r i))) := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  let _ : Finite (ConjClasses (Effective H K)) := Finite.of_surjective _ ConjClasses.mk_surjective
  let _ : Finite (ConjClasses H) := Finite.of_surjective _ ConjClasses.mk_surjective
  let _ := Fintype.ofFinite (ProjectedTwos H K)
  let _ := Fintype.ofFinite (VertexTwos H)
  rw [projectedHistogram,tally_sum,← Fintype.sum_fiberwise classProjection]
  symm
  apply Fintype.sum_bijective _ (vertex_entry_bijective P hm r hr)
  intro i
  let h : H := ⟨r i,(hm _).mpr (hr.1 i).1⟩
  have hs : h*h = 1 := Subtype.ext (hr.1 i).2.1
  have hn : h ≠ 1 := fun he => (hr.1 i).2.2 (congrArg Subtype.val he)
  have hc (C : {C : ProjectedTwos H K // classProjection C = vertexEntry P hm r hr i}) :
      Nat.card C.val.val.carrier = Nat.card H / vertexCommuters P (r i) *
          orbitTable (Fintype.card K-1) (vertexRow (r i)) := by
    have he := projected_carrier_size hs hn C
    rw [class_formula,vertex_commuters P hm] at he
    exact he
  simp only [hc,sum_const,card_univ,smul_eq_mul,← Nat.card_eq_fintype_card,
    projection_class_count]

#print axioms vertex_entry_bijective
#print axioms projected_carrier_size
#print axioms projected_hist_rows

end Effective
end ChebyshevLocal
