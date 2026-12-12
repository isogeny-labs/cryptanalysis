import DirectionMaps

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {x y z w : OrientedLift K h}
variable {i j k : Fin 3}

variable {A B : Set (OrientedLift K h)}

variable {a b : Kˣ}

variable {e : Equiv.Perm (OrientedLift K h)}

theorem weight_action_preserves {p : LinePermutations K} (hp : MapsWeights e p) :
    PreservesEdges e := by
  intro x y
  rw [edge_match,edge_match,ne_eq,ne_eq,e.injective.eq_iff]
  refine and_congr Iff.rfl ⟨?_,?_⟩
  · rintro ⟨l,hl⟩
    obtain ⟨m,rfl⟩ := p.1.surjective l
    rw [hp,hp,(p.2 m).injective.eq_iff] at hl
    exact ⟨m,hl⟩
  · rintro ⟨m,hm⟩
    exact ⟨p.1 m,by rw [hp,hp,hm]⟩

theorem weight_action_faithful {p : LinePermutations K} {d : Equiv.Perm (OrientedLift K h)}
    (hp : MapsWeights e p) (hd : MapsWeights d p) : e = d := by
  apply Equiv.ext
  intro x
  apply two_weights_determine (p.1.injective.ne (by decide : (0 : Fin 3) ≠ 1))
  · rw [hp,hd]
  · rw [hp,hd]

theorem edge_iff_unique_action [Fintype K] (hc : IsConj h.val h.val⁻¹)
    (hq : 5 ≤ Fintype.card K) : PreservesEdges e ↔ ∃! p, MapsWeights e p := by
  refine ⟨intrinsic_permutations hc hq,?_⟩
  rintro ⟨p,hp,_⟩
  exact weight_action_preserves hp

#print axioms weight_action_preserves
#print axioms weight_action_faithful
#print axioms edge_iff_unique_action

end Effective
end ChebyshevLocal
