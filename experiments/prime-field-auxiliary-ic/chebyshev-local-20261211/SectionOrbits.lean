import SectionInverters

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G]

def centralRelated (x y z : G) :=
  ∃ a : Subgroup.centralizer ({x} : Set G), a.val*y*a.val⁻¹ = z

theorem central_related_iff (x y z : G) :
    centralRelated x y z ↔ ∃ a : G, a*x = x*a ∧ a*y = z*a := by
  constructor
  · rintro ⟨a,ha⟩
    exact ⟨a.val,Subgroup.mem_centralizer_singleton_iff.mp a.property,
      mul_inv_eq_iff_eq_mul.mp ha⟩
  · rintro ⟨a,ha,he⟩
    exact ⟨⟨a,Subgroup.mem_centralizer_singleton_iff.mpr ha⟩,mul_inv_eq_iff_eq_mul.mpr he⟩

theorem central_aut (f : MulAut G) (x y z : G) :
    centralRelated (f x) (f y) (f z) ↔ centralRelated x y z := by
  rw [central_related_iff,central_related_iff]
  constructor
  · rintro ⟨a,ha,he⟩
    obtain ⟨b,rfl⟩ := f.surjective a
    exact ⟨b,f.injective (by rw [map_mul,map_mul,ha]),f.injective (by rw [map_mul,map_mul,he])⟩
  · rintro ⟨a,ha,he⟩
    exact ⟨f a,by rw [← map_mul,← map_mul,ha],by rw [← map_mul,← map_mul,he]⟩

variable {h : ThreeVertex H}

theorem commuting_fixes (v : H) (hv : v*h.val = h.val*v)
    (d : DiagCoords K) (hd : transportDiag h.val d = d) : transportDiag v d = d := by
  rcases three_commuters h v hv with rfl|rfl|rfl
  · exact transport_one _
  · exact hd
  · have he := transport_comp h.val⁻¹ h.val d
    rw [inv_mul_cancel,transport_one,hd] at he
    exact he.symm

theorem section_orbits (h : ThreeVertex H)
    (y z : Inverters (sectionMap H K h.val)) :
    centralRelated (sectionMap H K h.val) y.val z.val ↔ diagonalPart y.val = diagonalPart z.val := by
  have hy := (section_inverter_iff h y.val).mp y.property
  have hz := (section_inverter_iff h z.val).mp z.property
  rw [central_related_iff]
  constructor
  · rintro ⟨a,ha,he⟩
    obtain ⟨hd,hv⟩ := (commutes_section _ _).mp ha.symm
    have hc := congrArg diagonalPart he
    rw [(product_coords _ _).1,(product_coords _ _).1,
      commuting_fixes (h := h) _ hv.symm _ hy.1.1,
      reverse_fixes (h := h) ⟨_,hz.2⟩ _ hd,mul_comm (diagonalPart a),mul_left_inj] at hc
    exact hc
  · intro hd
    obtain ⟨u,hu,he⟩ := vertex_reversers_transitive (h := h) ⟨_,hy.2⟩ ⟨_,hz.2⟩
    refine ⟨sectionMap H K u,by rw [← map_mul,← map_mul,hu],?_⟩
    apply mul_inv_eq_iff_eq_mul.mp
    change vertexConj u y.val = z.val
    apply (splitCoords H K).injective
    refine Prod.ext ?_ ?_
    · change diagonalPart (vertexConj _ _) = diagonalPart _
      rw [vertex_conj_diagonal]
      exact (commuting_fixes (h := h) u hu _ hy.1.1).trans hd
    · change projection H K (vertexConj _ _) = _
      rw [vertex_conj_projection]
      exact he

#print axioms central_related_iff
#print axioms central_aut
#print axioms commuting_fixes
#print axioms section_orbits

end Effective
end ChebyshevLocal
