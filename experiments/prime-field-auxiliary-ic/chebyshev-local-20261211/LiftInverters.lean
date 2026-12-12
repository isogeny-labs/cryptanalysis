import SectionOrbits

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G]

def carryInverters (f : MulAut G) {x y : G} (he : f x = y) :
    Inverters x ≃ Inverters y := by
  refine Equiv.subtypeEquiv f.toEquiv ?_
  intro z
  change _ ↔ orderOf (f z) = 2 ∧ f z * y * (f z)⁻¹ = y⁻¹
  rw [← he,MulEquiv.orderOf_eq,← map_mul,← map_inv,← map_mul,← map_inv,f.injective.eq_iff]

theorem carry_related (f : MulAut G) {x y : G} (he : f x = y) (a b : Inverters x) :
    centralRelated y (carryInverters f he a).val (carryInverters f he b).val ↔
      centralRelated x a.val b.val := by
  change centralRelated y (f a.val) (f b.val) ↔ _
  rw [← he,central_aut]

variable {h : ThreeVertex H}

theorem inverters_nonempty (x : CubeFiber K h) :
    Nonempty (Inverters x.val) ↔ IsConj h.val h.val⁻¹ ∧ cycleLabel x = unitColor K := by
  rw [← strong_cycle]
  exact ⟨fun ⟨z⟩ => ⟨z.val,z.property⟩,fun ⟨z,hz⟩ => ⟨⟨z,hz⟩⟩⟩

theorem no_inverters (x : CubeFiber K h)
    (he : ¬ IsConj h.val h.val⁻¹ ∨ cycleLabel x ≠ unitColor K) :
    IsEmpty (Inverters x.val) := by
  refine ⟨fun z => ?_⟩
  obtain ⟨hp,hr⟩ := (inverters_nonempty x).mp ⟨z⟩
  exact he.elim (fun hn => hn hp) (fun hn => hn hr)

def liftConj (x : CubeFiber K h) := MulAut.conj (diagonalMap H K (cycleWitness x))

theorem section_lift (x : CubeFiber K h) (hr : cycleLabel x = unitColor K) :
    liftConj x (sectionMap H K h.val) = x.val := by
  have hm : cubeModel h (cycleLabel x) = sectionMap H K h.val := by
    rw [hr]
    change diagonalMap H K 1 * sectionMap H K h.val = _
    rw [map_one,one_mul]
  have hw := cycle_witness x
  rw [hm] at hw
  exact hw

def inverterCoords (x : CubeFiber K h) (hr : cycleLabel x = unitColor K) :
    Inverters x.val ≃ CycleSigns K × VertexReversers h :=
  (carryInverters (liftConj x) (section_lift x hr)).symm.trans
    ((sectionPair K h).trans (Equiv.prodCongr (reverserSigns K h) (Equiv.refl _)))

theorem inverter_witness (x : CubeFiber K h) (hr : cycleLabel x = unitColor K)
    (r : CycleSigns K) (w : VertexReversers h) :
    ((inverterCoords x hr).symm (r,w)).val =
      liftConj x (diagonalMap H K ((reverserSigns K h).symm r).val * sectionMap H K w.val) := rfl

theorem inverter_orbits (x : CubeFiber K h) (hr : cycleLabel x = unitColor K)
    (y z : Inverters x.val) :
    centralRelated x.val y.val z.val ↔ (inverterCoords x hr y).1 = (inverterCoords x hr z).1 := by
  let f := carryInverters (liftConj x) (section_lift x hr)
  obtain ⟨a,rfl⟩ := f.surjective y
  obtain ⟨b,rfl⟩ := f.surjective z
  have he (u : Inverters (sectionMap H K h.val)) :
      (inverterCoords x hr (f u)).1 = reverserSigns K h (sectionPair K h u).1 := by
    change reverserSigns K h (sectionPair K h (f.symm (f u))).1 = _
    rw [Equiv.symm_apply_apply]
  rw [he,he,(reverserSigns K h).injective.eq_iff,Subtype.ext_iff]
  exact (carry_related _ (section_lift x hr) a b).trans (section_orbits h a b)

#print axioms carry_related
#print axioms inverters_nonempty
#print axioms no_inverters
#print axioms section_lift
#print axioms inverter_witness
#print axioms inverter_orbits

end Effective
end ChebyshevLocal
