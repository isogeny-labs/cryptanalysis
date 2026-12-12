import JoinGraphMaps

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

abbrev LinePermutations (K : Type*) [Field K] :=
  Equiv.Perm (Fin 3) × (Fin 3 → Equiv.Perm Kˣ)

def MapsJoinLines (e : Equiv.Perm (OrientedLift K h)) (p : LinePermutations K) :=
  ∀ i a, e '' joinLine h i a = joinLine h (p.1 i) (p.2 i a)

def MapsWeights (e : Equiv.Perm (OrientedLift K h)) (p : LinePermutations K) :=
  ∀ x i, weightAt (e x) (p.1 i) = p.2 i (weightAt x i)

theorem maps_weights_iff (e : Equiv.Perm (OrientedLift K h)) (p : LinePermutations K) :
    MapsWeights e p ↔ MapsJoinLines e p := by
  constructor
  · intro hw i a
    ext y
    obtain ⟨x,rfl⟩ := e.surjective y
    rw [Equiv.image_eq_preimage_symm,Set.mem_preimage,e.symm_apply_apply]
    change weightAt x i = a ↔ weightAt (e x) (p.1 i) = p.2 i a
    rw [hw,(p.2 i).injective.eq_iff]
  · intro hl x i
    have hm : e x ∈ e '' joinLine h i (weightAt x i) := ⟨x,rfl,rfl⟩
    rw [hl] at hm
    exact hm

variable [Fintype K]

theorem image_parameters (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)
    (he : PreservesEdges e) :
    ∃ d : Fin 3 → Fin 3, ∃ v : Fin 3 → Kˣ → Kˣ,
      ∀ i a, e '' joinLine h i a = joinLine h (d i) (v i a) := by
  have hl (i : Fin 3) (a : Kˣ) : ∃ j b, e '' joinLine h i a = joinLine h j b :=
    (image_line_iff hc hq he).mpr ⟨i,a,rfl⟩
  choose d v hv using hl
  refine ⟨fun i => d i 1,v,?_⟩
  intro i a
  have hp := (image_parallel e (joinLine h i a) (joinLine h i 1)).mpr
    ((parallel_iff hc hq _ _ _ _).mpr rfl)
  rw [hv,hv,parallel_iff hc hq] at hp
  rw [hv,hp]

theorem line_permutations_exist (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)
    (he : PreservesEdges e) : ∃ p, MapsJoinLines e p := by
  obtain ⟨d,v,hv⟩ := image_parameters hc hq he
  have hd : Function.Injective d := by
    intro i j hij
    rw [← parallel_iff hc hq i j (1 : Kˣ) 1,← image_parallel e,hv,hv,parallel_iff hc hq]
    exact hij
  have hi (i : Fin 3) : Function.Injective (v i) := by
    intro a b hab
    have ht : e '' joinLine h i a = e '' joinLine h i b := by rw [hv,hv,hab]
    exact (line_parameters hc hq ((Set.image_eq_image e.injective).mp ht)).2
  exact ⟨(Equiv.ofBijective d ((Nat.bijective_iff_injective_and_card d).mpr ⟨hd,rfl⟩),
    fun i => Equiv.ofBijective (v i)
      ((Nat.bijective_iff_injective_and_card _).mpr ⟨hi i,rfl⟩)),hv⟩

theorem line_permutations_unique (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)
    {p q : LinePermutations K} (hp : MapsJoinLines e p) (hr : MapsJoinLines e q) : p = q := by
  have hv (i : Fin 3) (a : Kˣ) := line_parameters hc hq ((hp i a).symm.trans (hr i a))
  apply Prod.ext
  · exact Equiv.ext (fun i => (hv i 1).1)
  · exact funext (fun i => Equiv.ext (fun a => (hv i a).2))

theorem intrinsic_permutations (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)
    (he : PreservesEdges e) : ∃! p, MapsWeights e p := by
  obtain ⟨p,hp⟩ := line_permutations_exist hc hq he
  exact ⟨p,(maps_weights_iff e p).mpr hp,fun q hq' =>
    line_permutations_unique hc hq ((maps_weights_iff e q).mp hq') hp⟩

#print axioms maps_weights_iff
#print axioms image_parameters
#print axioms line_permutations_exist
#print axioms line_permutations_unique
#print axioms intrinsic_permutations

end Effective
end ChebyshevLocal
