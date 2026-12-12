import CubeClassCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

theorem no_matching_three (h : ThreeVertex matchingSubgroup) : False := by
  have he : ∀ i, preservesFirst (vertexIndex i) → vertexRow (vertexIndex i) ≠ 3 := by
    decide +kernel
  obtain ⟨i,hi⟩ := vertex_bijective.2 h.val.val
  have ht := he i
  rw [hi] at ht
  exact ht ((matching_mem _).mp h.val.property) (three_vertex_row h)

theorem no_klein_three (h : ThreeVertex kleinSubgroup) : False := by
  have hr := (keeps_rows _).mp ((klein_mem _).mp h.val.property)
  rw [three_vertex_row h] at hr
  exact (by decide +kernel : ¬ ((3 : Fin 5) = 0 ∨ (3 : Fin 5) = 2)) hr

def standardThree : ThreeVertex ⊤ :=
  ⟨⟨cycleRep 3,Subgroup.mem_top _⟩,Subtype.ext
    (((three_row _).mpr (by decide +kernel : vertexRow (cycleRep 3) = 3)).1),
    fun he => ((three_row _).mpr (by decide +kernel : vertexRow (cycleRep 3) = 3)).2
      (congrArg Subtype.val he)⟩

theorem full_three_vertex_count : Nat.card (VertexThrees ⊤) = 1 := by
  refine Nat.card_eq_one_iff_unique.mpr ⟨?_,⟨vertexThree standardThree⟩⟩
  have ha (C : VertexThrees ⊤) : C = vertexThree standardThree := by
    obtain ⟨_,h,rfl⟩ := C
    obtain ⟨w,hw⟩ := three_change _ (three_vertex_row h)
    exact Subtype.ext (ConjClasses.mk_eq_mk_iff_isConj.mpr
      (isConj_iff.mpr ⟨⟨w,Subgroup.mem_top _⟩,Subtype.ext hw⟩))
  exact ⟨fun a b => (ha a).trans (ha b).symm⟩

theorem full_three_vertex_size (h : ThreeVertex ⊤) : conjSize h.val = 8 := by
  have ht : ∀ i, vertexRow (vertexIndex i) = 3 →
      vertexCommuters (fun _ => True) (vertexIndex i) = 3 := by decide +kernel
  obtain ⟨i,hi⟩ := vertex_bijective.2 h.val.val
  have he := ht i
  rw [hi] at he
  rw [class_formula,all_vertex_order,vertex_commuters (fun _ => True)
    (fun _ => iff_of_true (Subgroup.mem_top _) trivial),he (three_vertex_row h)]

variable [Fintype K]

theorem klein_three_classes : Nat.card (ProjectedThrees kleinSubgroup K) = 0 := by
  rw [projected_three_total]
  have he : IsEmpty (VertexThrees kleinSubgroup) := ⟨fun ⟨_,h,_⟩ => no_klein_three h⟩
  simp

theorem matching_three_classes : Nat.card (ProjectedThrees matchingSubgroup K) = 0 := by
  rw [projected_three_total]
  have he : IsEmpty (VertexThrees matchingSubgroup) := ⟨fun ⟨_,h,_⟩ => no_matching_three h⟩
  simp

theorem full_three_classes :
    Nat.card (ProjectedThrees ⊤ K) = Nat.gcd 3 (Fintype.card K-1) := by
  rw [projected_three_total,full_three_vertex_count,one_mul]

theorem full_three_size (C : ProjectedThrees ⊤ K) :
    Nat.card C.val.carrier = 8*(Fintype.card K-1)^2 := by
  obtain ⟨h,hh⟩ := (threeProjection C).property
  have he : threeProjection C = vertexThree h := Subtype.ext hh.symm
  exact (cube_class_carrier h ⟨C,he⟩).trans (by rw [full_three_vertex_size])

theorem full_three_char_three (hc : ringChar K = 3) :
    Nat.card (ProjectedThrees ⊤ K) = 1 := by
  have : CharP K 3 := ringChar.eq_iff.mp hc
  obtain ⟨n,_,hn⟩ := FiniteField.card K 3
  have hd : 3 ∣ Fintype.card K := by
    rw [hn]
    exact dvd_pow (dvd_refl _) n.ne_zero
  have hp : 1 < Fintype.card K := Fintype.one_lt_card
  have hm : (Fintype.card K-1) % 3 = 2 := by omega
  rw [full_three_classes,Nat.gcd_rec,hm]
  decide

theorem full_three_power_two (n : ℕ) (hn : Fintype.card K = 2^n) :
    Nat.card (ProjectedThrees ⊤ K) = if n%2 = 0 then 3 else 1 := by
  have hm (m : ℕ) : 2^m % 3 = if m%2 = 0 then 1 else 2 := by
    induction m with
    | zero => decide
    | succ m ih =>
      rw [pow_succ,Nat.mul_mod,ih]
      split <;> split <;> omega
  have hp : 1 < Fintype.card K := Fintype.one_lt_card
  have he := hm n
  rw [← hn] at he
  rw [full_three_classes,Nat.gcd_rec]
  split at he
  · rw [ite_eq_left (by assumption),show (Fintype.card K-1)%3 = 0 by omega]
    decide
  · rw [ite_eq_right (by assumption),show (Fintype.card K-1)%3 = 1 by omega]
    decide

#print axioms no_matching_three
#print axioms no_klein_three
#print axioms full_three_vertex_count
#print axioms full_three_vertex_size
#print axioms klein_three_classes
#print axioms matching_three_classes
#print axioms full_three_classes
#print axioms full_three_size
#print axioms full_three_char_three
#print axioms full_three_power_two

end Effective
end ChebyshevLocal
