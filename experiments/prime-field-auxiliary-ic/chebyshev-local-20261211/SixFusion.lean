import SixExhaustion

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {x : G}

theorem common_target {z w y a b : G}
    (ha : a*x*a⁻¹ = x) (hb : b*x*b⁻¹ = x)
    (hz : a*z*a⁻¹ = y) (hw : b*w*b⁻¹ = y) : centralRelated x z w := by
  have ht (u v : G) (hu : a*u*a⁻¹ = b*v*b⁻¹) : b⁻¹*a*u*(b⁻¹*a)⁻¹ = v := by
    calc
      _ = b⁻¹*(a*u*a⁻¹)*b := by simp [mul_assoc]
      _ = _ := by rw [hu]; simp [mul_assoc]
  exact (central_related_iff _ _ _).mpr ⟨b⁻¹*a,
    mul_inv_eq_iff_eq_mul.mp (ht x x (ha.trans hb.symm)),
    mul_inv_eq_iff_eq_mul.mp (ht z w (hz.trans hw.symm))⟩

-- A conjugator may exchange the two generators. Correct it inside the source.
theorem six_conjugate_related (hx : orderOf x = 3) (z w : Inverters x) (a : G)
    (he : (sixGroup x z.val).map (MulAut.conj a).toMonoidHom = sixGroup x w.val) :
    centralRelated x z.val w.val := by
  have hm (u : G) (hu : u ∈ sixGroup x z.val) : a*u*a⁻¹ ∈ sixGroup x w.val := by
    rw [← he]
    exact ⟨u,hu,rfl⟩
  have ho (u : G) : orderOf (a*u*a⁻¹) = orderOf u := MulEquiv.orderOf_eq (MulAut.conj a) _
  obtain ⟨hp,hq⟩ := six_members x z.val
  have ht := (six_threes hx w _).mp ⟨hm _ hp,(ho _).trans hx⟩
  have hy := (six_twos hx w _).mp ⟨hm _ hq,(ho _).trans z.property.1⟩
  obtain ⟨b,hb,hw⟩ := reflection_conjugator hx w hy
  rcases ht with ht|ht
  · exact common_target ht hb rfl hw
  · have ha : a*z.val*x*(a*z.val)⁻¹ = x := by
      calc
        _ = a*(z.val*x*z.val⁻¹)*a⁻¹ := by simp [mul_assoc]
        _ = (a*x*a⁻¹)⁻¹ := by rw [z.property.2]; simp [mul_assoc]
        _ = x := by rw [ht,inv_inv]
    exact common_target ha hb (by simp [mul_assoc]) hw

variable {h : ThreeVertex H}

theorem reflections_are_orbit (u : CubeFiber K h) (z : Inverters u.val) :
    reflectionSet u.val z.val = Subtype.val '' inverterOrbit u.val z := by
  have hc : (Subtype.val '' inverterOrbit u.val z).ncard = 3 := by
    rw [Set.ncard_image_of_injective _ Subtype.val_injective]
    exact inverter_orbit_size u z
  apply Set.eq_of_subset_of_ncard_le _ (by rw [hc,reflection_count (cube_order u) z])
    (Set.finite_of_ncard_pos (by rw [hc]; decide))
  intro y hy
  obtain ⟨a,ha,he⟩ := reflection_conjugator (cube_order u) z hy
  refine ⟨⟨y,reflection_inverts (cube_order u) z hy⟩,?_,rfl⟩
  exact (central_related_iff _ _ _).mpr
    ⟨a,mul_inv_eq_iff_eq_mul.mp ha,mul_inv_eq_iff_eq_mul.mp he⟩

theorem six_eq_iff_related (u : CubeFiber K h) (z w : Inverters u.val) :
    generatedSix (cube_order u) z = generatedSix (cube_order u) w ↔
      centralRelated u.val z.val w.val := by
  rw [generated_six_eq,reflections_are_orbit u]
  constructor
  · rintro ⟨v,hv,he⟩
    obtain rfl : v = w := Subtype.ext he
    exact hv
  · exact fun hw => ⟨w,hw,rfl⟩

theorem six_signs (u : CubeFiber K h) (hr : cycleLabel u = unitColor K)
    (z w : Inverters u.val) :
    sixGroup u.val z.val = sixGroup u.val w.val ↔
      (inverterCoords u hr z).1 = (inverterCoords u hr w).1 := by
  rw [← inverter_orbits,← six_eq_iff_related]
  symm
  exact Subtype.ext_iff

theorem six_no_fusion (u : CubeFiber K h) (S T : ThroughSix u.val) :
    T.val ∈ subgroupClass S.val ↔ S = T := by
  obtain ⟨z,rfl⟩ := generated_six_surjective (cube_order u) S
  obtain ⟨w,rfl⟩ := generated_six_surjective (cube_order u) T
  constructor
  · rintro ⟨a,ha⟩
    exact (six_eq_iff_related u z w).mpr (six_conjugate_related (cube_order u) z w a ha)
  · intro he
    rw [he]
    exact subgroup_mem_class _

#print axioms common_target
#print axioms six_conjugate_related
#print axioms reflections_are_orbit
#print axioms six_eq_iff_related
#print axioms six_signs
#print axioms six_no_fusion

end Effective
end ChebyshevLocal
