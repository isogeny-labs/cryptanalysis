import SixDirectProduct

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

def fixedCycleUnits (K : Type*) [Field K] (h : ThreeVertex H) :
    Kˣ × Kˣ ≃* ↥(fixedDiagonal K h.val.val) := by
  let w := Classical.choose (row_conjugate h.val.val)
  have hw : h.val.val = w⁻¹ * cycleRep (vertexRow h.val.val) * w :=
    Classical.choose_spec (row_conjugate h.val.val)
  rw [three_vertex_row h] at hw
  rw [hw]
  let e : Kˣ × Kˣ ≃* ↥(fixedDiagonal K (cycleRep 3)) :=
    { toEquiv := cycleFixedEquiv K
      map_mul' := fun _ _ => rfl }
  exact e.trans {
    toEquiv := fixedTransport K (cycleRep 3) w
    map_mul' := fun a b => Subtype.ext (map_mul (relabelDiag K w⁻¹) a.val b.val) }

def sixCentralUnits (u : CubeFiber K h) (S : ThroughSix u.val) :
    Kˣ × Kˣ ≃* ↥(subCentral S.val) := by
  rw [six_central_map u S]
  exact (fixedCycleUnits K h).trans
    ((fixedDiagonal K h.val.val).equivMapOfInjective _ diagonal_injective)

def normalStructure (u : CubeFiber K h) (S : ThroughSix u.val) :
    DihedralGroup 3 × (Kˣ × Kˣ) ≃* ↥(subNormal S.val) :=
  (MulEquiv.prodCongr (sixDihedral (cube_order u) S) (sixCentralUnits u S)).trans
    (normalSplit (cube_order u) S)

theorem normal_center_iff (u : CubeFiber K h) (S : ThroughSix u.val) (a : subNormal S.val) :
    a ∈ Subgroup.center ↥(subNormal S.val) ↔ a.val ∈ subCentral S.val := by
  rw [Subgroup.mem_center_iff]
  constructor
  · intro ha
    exact Subgroup.mem_centralizer_iff.mpr fun b hb =>
      congrArg Subtype.val (ha ⟨b,Subgroup.le_normalizer hb⟩)
  · intro ha b
    obtain ⟨p,hp,_⟩ := normal_factor_unique (cube_order u) S b
    have hs := Subgroup.mem_centralizer_iff.mp ha p.1.val p.1.property
    have hc : p.2.val*a.val = a.val*p.2.val := by
      let e := (sixCentralUnits u S).symm
      have he : p.2 * (⟨a.val,ha⟩ : subCentral S.val) = ⟨a.val,ha⟩ * p.2 := by
        apply e.injective
        rw [map_mul,map_mul,mul_comm]
      exact congrArg Subtype.val he
    apply Subtype.ext
    change b.val*a.val = a.val*b.val
    rw [← hp,mul_assoc,hc,← mul_assoc,hs,mul_assoc]

theorem normal_center_map (u : CubeFiber K h) (S : ThroughSix u.val) :
    (Subgroup.center ↥(subNormal S.val)).map (subNormal S.val).subtype =
      subCentral S.val := by
  ext a
  rw [Subgroup.mem_map]
  constructor
  · rintro ⟨b,hb,rfl⟩
    exact (normal_center_iff u S b).mp hb
  · intro ha
    let b : subNormal S.val := ⟨a,Subgroup.centralizer_le_normalizer _ ha⟩
    exact ⟨b,(normal_center_iff u S b).mpr ha,rfl⟩

#print axioms fixedCycleUnits
#print axioms sixCentralUnits
#print axioms normalStructure

#print axioms normal_center_iff
#print axioms normal_center_map

end Effective
end ChebyshevLocal
