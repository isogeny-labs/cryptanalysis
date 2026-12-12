import ProjectionFibers

noncomputable section
namespace ChebyshevLocal
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def vertexTransversal {n : ℕ} (P : FourPerm → Prop) (r : Fin n → FourPerm) :=
  (∀ i, P (r i) ∧ r i * r i = 1 ∧ r i ≠ 1) ∧
  (∀ i j k, P (vertexIndex k) → vertexIndex k * r i = r j * vertexIndex k → i = j) ∧
  (∀ k, P (vertexIndex k) → vertexIndex k * vertexIndex k = 1 → vertexIndex k ≠ 1 →
    ∃ i l, P (vertexIndex l) ∧ vertexIndex l * r i = vertexIndex k * vertexIndex l)

theorem transversal_count {n : ℕ} (P : FourPerm → Prop) (hm : ∀ s, s ∈ H ↔ P s)
    (r : Fin n → FourPerm) (hr : vertexTransversal P r) :
    Nat.card (VertexTwos H) = n := by
  let a (i : Fin n) : H := ⟨r i,(hm _).mpr (hr.1 i).1⟩
  let f (i : Fin n) : VertexTwos H :=
    vertexTwo (h := a i) (Subtype.ext (hr.1 i).2.1)
      (fun he => (hr.1 i).2.2 (congrArg Subtype.val he))
  have hb : Function.Bijective f := by
    constructor
    · intro i j he
      have he' : ConjClasses.mk (a i) = ConjClasses.mk (a j) := congrArg Subtype.val he
      obtain ⟨w,hw⟩ := isConj_iff.mp (ConjClasses.mk_eq_mk_iff_isConj.mp he')
      obtain ⟨k,hk⟩ := vertex_bijective.2 w.val
      apply hr.2.1 i j k
      · rw [hk]
        exact (hm _).mp w.property
      rw [hk]
      exact congrArg Subtype.val (mul_inv_eq_iff_eq_mul.mp hw)
    · rintro ⟨_,h,hs,hn,rfl⟩
      obtain ⟨k,hk⟩ := vertex_bijective.2 h.val
      have hc := hr.2.2 k
      rw [hk] at hc
      obtain ⟨i,l,hl,he⟩ := hc ((hm _).mp h.property) (congrArg Subtype.val hs)
        (fun hv => hn (Subtype.ext hv))
      refine ⟨i,Subtype.ext (ConjClasses.mk_eq_mk_iff_isConj.mpr (isConj_iff.mpr ?_))⟩
      exact ⟨⟨vertexIndex l,(hm _).mpr hl⟩,mul_inv_eq_iff_eq_mul.mpr (Subtype.ext he)⟩
  rw [← Nat.card_congr (Equiv.ofBijective f hb),Nat.card_fin]

def crossSwap : FourPerm := Equiv.swap 0 2 * Equiv.swap 1 3

set_option maxHeartbeats 3000000 in
theorem klein_vertex_twos : Nat.card (VertexTwos kleinSubgroup) = 3 := by
  apply transversal_count keepsPairs klein_mem ![doubleSwap,crossSwap,cycleRep 2]
  simp only [vertexTransversal,ne_eq,Equiv.ext_iff]
  refine ⟨?_,?_,?_⟩ <;> decide +kernel

set_option maxHeartbeats 3000000 in
theorem matching_vertex_twos : Nat.card (VertexTwos matchingSubgroup) = 3 := by
  apply transversal_count preservesFirst matching_mem ![doubleSwap,crossSwap,Equiv.swap 0 1]
  simp only [vertexTransversal,ne_eq,Equiv.ext_iff]
  refine ⟨?_,?_,?_⟩ <;> decide +kernel

set_option maxHeartbeats 3000000 in
theorem full_vertex_twos : Nat.card (VertexTwos ⊤) = 2 := by
  apply transversal_count (fun _ => True) (fun _ => iff_of_true (Subgroup.mem_top _) trivial)
    ![doubleSwap,Equiv.swap 0 1]
  simp only [vertexTransversal,ne_eq,Equiv.ext_iff]
  refine ⟨?_,?_,?_⟩ <;> decide +kernel

#print axioms transversal_count
#print axioms klein_vertex_twos
#print axioms matching_vertex_twos
#print axioms full_vertex_twos

end Effective
end ChebyshevLocal
