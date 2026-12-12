import FanoRestriction

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}

abbrev DirectionKernel (u : CubeFiber K h) (S : ThroughSix u.val) :=
  ↥(cyclicRestriction u S).ker

theorem kernel_direction (hc : ringChar K ≠ 2) (g : DirectionKernel u S)
    (P : FiberPair u.val) :
    directionPoint u S (movePair g.val.val.1 P) = directionPoint u S P := by
  have ht : g.val.val.2.1 = 1 := g.property
  have he := aut_on_direction hc g.val P
  rw [ht] at he
  exact congrArg Subtype.val he.symm

theorem kernel_overlap (hc : ringChar K ≠ 2) (g f : DirectionKernel u S)
    (P : FiberPair u.val) (U : ThroughSix u.val) (hg : U ∈ (movePair g.val.val.1 P).val)
    (hf : U ∈ (movePair f.val.val.1 P).val) :
    movePair g.val.val.1 P = movePair f.val.val.1 P := by
  by_contra hn
  have he := (kernel_direction hc g P).trans (kernel_direction hc f P).symm
  exact Finset.disjoint_left.mp ((shared_direction u S hc _ _ hn).mp he) hg hf

theorem kernel_eval_injective (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2)
    (U : ThroughSix u.val) :
    Function.Injective (fun g : DirectionKernel u S => g.val.val.1 U) := by
  intro g f he
  change g.val.val.1 U = f.val.val.1 U at he
  apply Subtype.ext
  apply (affine_bijective u S hc).injective
  apply Equiv.ext
  intro V
  change g.val.val.1 V = f.val.val.1 V
  by_cases hv : U = V
  · rwa [← hv]
  let P : FiberPair u.val := ⟨{U,V},by simp [hv]⟩
  have hu : U ∈ P.val := by simp [P]
  have hm := kernel_overlap hc g f P (g.val.val.1 U) ((move_pair_mem _ _ _).mpr hu)
    (by rw [he]; exact (move_pair_mem _ _ _).mpr hu)
  have ht : g.val.val.1 V ∈ (movePair f.val.val.1 P).val := by
    rw [← hm,move_pair_mem]
    simp [P]
  have hn : g.val.val.1 V ≠ f.val.val.1 U := by rw [← he]; exact g.val.val.1.injective.ne (Ne.symm hv)
  simpa [movePair,P,hn] using ht

theorem kernel_square (hc : ringChar K ≠ 2) (g : DirectionKernel u S) : g^2 = 1 := by
  apply Subtype.ext
  apply (affine_bijective u S hc).injective
  apply Equiv.ext
  intro U
  let σ := g.val.val.1
  change σ (σ U) = U
  by_cases hu : U = σ U
  · rw [← hu,← hu]
  let P : FiberPair u.val := ⟨{U,σ U},by simp [hu]⟩
  have hm : movePair σ P = P := by
    by_contra hn
    have hd := (shared_direction u S hc _ _ hn).mp (kernel_direction hc g P)
    exact Finset.disjoint_left.mp hd ((move_pair_mem σ P U).mpr (by simp [P])) (by simp [P])
  have ht := (move_pair_mem σ P (σ U)).mpr (by simp [P])
  rw [hm] at ht
  have hn := σ.injective.ne (Ne.symm hu)
  simpa [P,hn] using ht

#print axioms kernel_direction
#print axioms kernel_overlap
#print axioms kernel_eval_injective
#print axioms kernel_square

end Effective
end ChebyshevLocal
