import CompatibleLines

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {x y : OrientedLift K h}
variable {e : Equiv.Perm (OrientedLift K h)}

abbrev JoinParameters (K : Type*) [Field K] :=
  Equiv.Perm (Fin 3) × ↥(productTriples K) × MulAut Kˣ

def parameterLines (p : JoinParameters K) : LinePermutations K :=
  (p.1,fun i => p.2.2.toEquiv.trans (Equiv.mulLeft (p.2.1.val i)))

theorem parameter_lines_apply (p : JoinParameters K) (i : Fin 3) (b : Kˣ) :
    (parameterLines p).2 i b = p.2.1.val i * p.2.2 b := rfl

theorem parameter_lines_injective :
    Function.Injective (parameterLines (K := K)) := by
  intro p q he
  have hw (i : Fin 3) (b : Kˣ) :
      p.2.1.val i * p.2.2 b = q.2.1.val i * q.2.2 b :=
    congrArg (fun t : LinePermutations K => t.2 i b) he
  have ha (i : Fin 3) : p.2.1.val i = q.2.1.val i := by simpa using hw i 1
  refine Prod.ext (congrArg (fun t : LinePermutations K => t.1) he) (Prod.ext (Subtype.ext (funext ha)) ?_)
  apply MulEquiv.ext
  intro b
  have ht := hw 0 b
  rw [ha] at ht
  exact mul_left_cancel ht

theorem unique_join_parameters [Fintype K] (hc : IsConj h.val h.val⁻¹)
    (hq : 5 ≤ Fintype.card K) (he : PreservesEdges e) :
    ∃! p : JoinParameters K, ∀ x i, weightAt (e x) (p.1 i) =
      p.2.1.val i * p.2.2 (weightAt x i) := by
  obtain ⟨t,ht,hu⟩ := intrinsic_permutations hc hq he
  obtain ⟨a,ψ,hψ⟩ := compatible_form (line_compatibility hc ht)
  let p : JoinParameters K := (t.1,a,ψ)
  have hp : MapsWeights e (parameterLines p) :=
    fun x i => (ht x i).trans (hψ i _)
  refine ⟨p,hp,fun q hq' => parameter_lines_injective ?_⟩
  exact (hu (parameterLines q) hq').trans (hu _ hp).symm

def parameterTriple (p : JoinParameters K) (x : OrientedLift K h) : ↥(productTriples K) := by
  let f := fun i => p.2.1.val i * p.2.2 (weightAt x i)
  refine ⟨fun j => f (p.1.symm j),?_⟩
  change (∏ j, f (p.1.symm j)) = 1
  rw [Equiv.prod_comp p.1.symm f]
  dsimp only [f]
  rw [Finset.prod_mul_distrib,← map_prod,weights_product,map_one,mul_one]
  exact p.2.1.property

def parameterVertex (hc : IsConj h.val h.val⁻¹) (p : JoinParameters K)
    (x : OrientedLift K h) : OrientedLift K h :=
  (weightChart K hc).symm (parameterTriple p x)

theorem parameter_vertex_weight (hc : IsConj h.val h.val⁻¹) (p : JoinParameters K)
    (x : OrientedLift K h) (i : Fin 3) :
    weightAt (parameterVertex hc p x) (p.1 i) = p.2.1.val i * p.2.2 (weightAt x i) := by
  rw [parameterVertex,weight_chart_inverse]
  simp only [parameterTriple,Equiv.symm_apply_apply]

theorem parameter_vertex_injective (hc : IsConj h.val h.val⁻¹) (p : JoinParameters K) :
    Function.Injective (parameterVertex (h := h) hc p) := by
  intro x y he
  have hw (i : Fin 3) : weightAt x i = weightAt y i := by
    have ht := parameter_vertex_weight hc p x i
    rw [he,parameter_vertex_weight] at ht
    exact p.2.2.injective (mul_left_cancel ht.symm)
  exact two_weights_determine (by decide : (0 : Fin 3) ≠ 1) (hw 0) (hw 1)

#print axioms parameter_lines_apply
#print axioms parameter_lines_injective
#print axioms unique_join_parameters
#print axioms parameter_vertex_weight
#print axioms parameter_vertex_injective

end Effective
end ChebyshevLocal
