import BlockHistograms

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {R : OrientedLift K h → OrientedLift K h → Prop}
variable {D S : Subgroup Kˣ} {U V : Subgroup ↥(productTriples K)}
variable {x x' y y' : OrientedLift K h} {i : Fin 3}
variable (hc : IsConj h.val h.val⁻¹)

variable {g : ℕ}

abbrev ResidueTriple (S : Subgroup Kˣ) :=
  {a : Fin 3 → Kˣ ⧸ S // a 0 * a 1 * a 2 = 1}

def residueWeights (S : Subgroup Kˣ) (x : OrientedLift K h) : ResidueTriple S :=
  ⟨fun i => QuotientGroup.mk' S (weightAt x i), by
    have he := congrArg (QuotientGroup.mk' S) ((product_triple_iff _).mp (vertexWeights x).property)
    rw [map_mul,map_mul,map_one] at he
    exact he⟩

theorem residue_equal :
    residueWeights S x = residueWeights S y ↔ blockRelation h (smallBlock S) x y := by
  constructor
  · intro he i
    exact QuotientGroup.eq_iff_div_mem.mp (congrFun (congrArg Subtype.val he) i)
  · intro hr
    apply Subtype.ext
    funext i
    exact QuotientGroup.eq_iff_div_mem.mpr (small_block_iff.mp hr i)

def blockProjection (hr : CoordinateRule U D S) : TargetBlock h U → ResidueTriple S :=
  Quotient.lift (residueWeights S) (fun _ _ e => residue_equal.mpr (coarse_le hr e))

theorem projection_out (hr : CoordinateRule U D S) (b : TargetBlock h U) :
    blockProjection hr b = residueWeights S b.out :=
  congrArg (blockProjection hr) (Quotient.out_eq b).symm

theorem same_projection (hr : CoordinateRule U D S) (a b : TargetBlock h U) :
    blockProjection hr a = blockProjection hr b ↔ inCoarse (smallBlock S) a.out b := by
  rw [projection_out,projection_out,residue_equal]
  rfl

include hc in
theorem residue_onto (S : Subgroup Kˣ) :
    Function.Surjective (residueWeights (h := h) S) := by
  intro a
  obtain ⟨u,hu⟩ := QuotientGroup.mk'_surjective S (a.val 0)
  obtain ⟨v,hv⟩ := QuotientGroup.mk'_surjective S (a.val 1)
  let t : ↥(productTriples K) :=
    ⟨![u,v,(u*v)⁻¹],(product_triple_iff _).mpr (mul_inv_cancel _)⟩
  obtain ⟨x,hx⟩ := (vertex_weights_bijective K hc).2 t
  refine ⟨x,Subtype.ext ?_⟩
  funext i
  change QuotientGroup.mk' S ((vertexWeights x).val i) = a.val i
  rw [hx]
  fin_cases i
  · exact hu
  · exact hv
  · change QuotientGroup.mk' S (u*v)⁻¹ = a.val 2
    rw [map_inv,map_mul,hu,hv]
    exact inv_eq_of_mul_eq_one_right a.property

include hc in
theorem block_projection_onto (hr : CoordinateRule U D S) :
    Function.Surjective (blockProjection (h := h) hr) := by
  intro a
  obtain ⟨x,hx⟩ := residue_onto hc S a
  exact ⟨targetOf U x,hx⟩

#print axioms residue_equal
#print axioms projection_out
#print axioms same_projection
#print axioms residue_onto
#print axioms block_projection_onto

end Effective
end ChebyshevLocal
