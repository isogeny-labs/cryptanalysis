import EffectiveCenter

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

theorem fixed_by_orbits (d : DiagCoords K) (P : FourPerm → Prop)
    (mem : ∀ s, s ∈ H ↔ P s) (r : Fin 6 → Fin 6)
    (constant : ∀ j, P (vertexIndex j) → ∀ i, r (edgeIndex (vertexIndex j) i) = r i)
    (reach : ∀ i, ∃ j, P (vertexIndex j) ∧ edgeIndex (vertexIndex j) i = r i) :
    fixedDiag H d ↔ ∀ i, diagWeight d (r i) = diagWeight d i := by
  constructor
  · intro h i
    obtain ⟨j,hp,he⟩ := reach i
    let s : H := ⟨vertexIndex j,(mem _).mpr hp⟩
    have hw := (fixed_edges s⁻¹ d).mp (h s⁻¹) i
    rw [Subgroup.coe_inv,inv_inv] at hw
    rw [← he]
    exact hw
  · intro h g
    apply (fixed_edges g d).mpr
    intro i
    have hg := (mem _).mp (H.inv_mem g.property)
    obtain ⟨j,hj⟩ := vertex_bijective.2 g.val⁻¹
    rw [← hj] at hg ⊢
    exact (h _).symm.trans ((congrArg (diagWeight d) (constant j hg i)).trans (h i))

theorem klein_edges (d : DiagCoords K) :
    fixedDiag kleinSubgroup d ↔
      diagWeight d 0 = diagWeight d 5 ∧ diagWeight d 1 = diagWeight d 4 ∧
      diagWeight d 2 = diagWeight d 3 := by
  rw [fixed_by_orbits d keepsPairs klein_mem ![0,1,2,2,1,0]
    (by decide +kernel) (by decide +kernel)]
  constructor
  · intro h
    exact ⟨h 5,h 4,h 3⟩
  · rintro ⟨a,b,c⟩ i
    fin_cases i <;> first | rfl | exact a | exact b | exact c

theorem matching_edges (d : DiagCoords K) :
    fixedDiag matchingSubgroup d ↔
      fixedDiag kleinSubgroup d ∧ diagWeight d 1 = diagWeight d 2 := by
  rw [fixed_by_orbits d preservesFirst matching_mem ![0,1,1,1,1,0]
    (by decide +kernel) (by decide +kernel),klein_edges]
  constructor
  · intro h
    exact ⟨⟨h 5,h 4,(h 2).symm.trans (h 3)⟩,h 2⟩
  · rintro ⟨⟨a,b,c⟩,e⟩ i
    fin_cases i <;> first | rfl | exact a | exact b | exact e | exact e.trans c

theorem full_edges (d : DiagCoords K) :
    fixedDiag ⊤ d ↔ fixedDiag matchingSubgroup d ∧ diagWeight d 0 = diagWeight d 1 := by
  rw [fixed_by_orbits d (fun _ => True) (fun _ => iff_of_true (Subgroup.mem_top _) trivial)
    (fun _ => 0) (by decide +kernel) (by decide +kernel),matching_edges,klein_edges]
  constructor
  · intro h
    exact ⟨⟨⟨h 5,(h 1).symm.trans (h 4),(h 2).symm.trans (h 3)⟩,(h 1).symm.trans (h 2)⟩,h 1⟩
  · rintro ⟨⟨⟨a,b,c⟩,e⟩,f⟩ i
    fin_cases i
    · rfl
    · exact f
    · exact f.trans e
    · exact (f.trans e).trans c
    · exact f.trans b
    · exact a

theorem klein_scales (u a b c : Kˣ) :
    fixedDiag kleinSubgroup (u,a,b,c) ↔ a^2 = 1 ∧ b^2 = 1 ∧ c = a*b := by
  rw [klein_edges]
  simp [diagWeight,edgeWeights,expandDiag,mul_assoc]
  constructor
  · rintro ⟨ha,hb,rfl⟩
    have h1 : a = a*b^2 := ha.trans (by rw [pow_two]; ac_rfl)
    have h2 : b = b*a^2 := hb.trans (by rw [pow_two]; ac_rfl)
    exact ⟨mul_left_cancel (h2.symm.trans (mul_one b).symm),
      mul_left_cancel (h1.symm.trans (mul_one a).symm),rfl⟩
  · rintro ⟨ha,hb,rfl⟩
    exact ⟨by rw [mul_left_comm b,← pow_two,hb,mul_one],
      by rw [← mul_assoc,← pow_two,ha,one_mul],rfl⟩

theorem matching_scales (u a b c : Kˣ) :
    fixedDiag matchingSubgroup (u,a,b,c) ↔ a = 1 ∧ b^2 = 1 ∧ c = b := by
  rw [matching_edges,klein_scales]
  have he : diagWeight (u,a,b,c) 1 = diagWeight (u,a,b,c) 2 ↔ b = c := by
    simp [diagWeight,edgeWeights,expandDiag]
  rw [he]
  constructor
  · rintro ⟨⟨_,hb,hc⟩,rfl⟩
    exact ⟨mul_right_cancel (hc.symm.trans (one_mul b).symm),hb,rfl⟩
  · rintro ⟨rfl,hb,rfl⟩
    simp [hb]

theorem full_scales (u a b c : Kˣ) :
    fixedDiag ⊤ (u,a,b,c) ↔ a = 1 ∧ b = 1 ∧ c = 1 := by
  rw [full_edges,matching_scales]
  have he : diagWeight (u,a,b,c) 0 = diagWeight (u,a,b,c) 1 ↔ a = b := by
    simp [diagWeight,edgeWeights,expandDiag]
  rw [he]
  constructor
  · rintro ⟨⟨rfl,_,rfl⟩,rfl⟩
    exact ⟨rfl,rfl,rfl⟩
  · rintro ⟨rfl,rfl,rfl⟩
    simp

#print axioms fixed_by_orbits
#print axioms klein_edges
#print axioms matching_edges
#print axioms full_edges
#print axioms klein_scales
#print axioms matching_scales
#print axioms full_scales

end Effective
end ChebyshevLocal
