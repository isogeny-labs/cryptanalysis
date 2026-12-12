import NeighborLines

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

variable {x y z : OrientedLift K h}

theorem adjacent_crossings (hne : x ≠ y) (ha : (jointInverters x.val y.val).Nonempty) :
    Nat.card (WithoutInverter x y) = 2 := by
  obtain ⟨i,hi⟩ := (weight_match x y).mp ha
  have hw (j : Fin 3) : weightAt x j ≠ weightAt y j ↔ j ≠ i :=
    not_congr ⟨fun he => weight_unique hne he hi,fun he => by rw [he]; exact hi⟩
  let A := {p : Fin 3 × Fin 3 // p.1 ≠ p.2 ∧ p.1 ≠ i ∧ p.2 ≠ i}
  have e : CrossIndices x y ≃ A := Equiv.subtypeEquivRight fun p =>
    and_congr Iff.rfl (and_congr (hw _) (hw _))
  rw [← Nat.card_congr (Equiv.ofBijective _ (crossing_bijective x y)),Nat.card_congr e]
  have hc (j : Fin 3) :
      Fintype.card {p : Fin 3 × Fin 3 // p.1 ≠ p.2 ∧ p.1 ≠ j ∧ p.2 ≠ j} = 2 := by
    fin_cases j <;> decide +kernel
  rw [Nat.card_eq_fintype_card]
  exact hc i

theorem nonadjacent_crossings (ha : ¬(jointInverters x.val y.val).Nonempty) :
    Nat.card (WithoutInverter x y) = 6 := by
  have hw (j : Fin 3) : weightAt x j ≠ weightAt y j :=
    fun he => ha ((weight_match x y).mpr ⟨j,he⟩)
  have e : CrossIndices x y ≃ {p : Fin 3 × Fin 3 // p.1 ≠ p.2} :=
    Equiv.subtypeEquivRight fun p => ⟨And.left,fun he => ⟨he,hw _,hw _⟩⟩
  rw [← Nat.card_congr (Equiv.ofBijective _ (crossing_bijective x y)),Nat.card_congr e,
    Nat.card_eq_fintype_card]
  decide +kernel

theorem nonadjacent_neighbors (ha : ¬(jointInverters x.val y.val).Nonempty) :
    IsEmpty (WithInverter x y) ∧ Nat.card (CommonNeighbors x y) = 6 := by
  have hn (u : CommonNeighbors x y) : ¬(tripleInverters x y u.val).Nonempty :=
    fun he => ha (Set.Nonempty.mono Set.inter_subset_left he)
  have e : WithoutInverter x y ≃ CommonNeighbors x y :=
    ⟨Subtype.val,fun u => ⟨u,hn u⟩,fun _ => rfl,fun _ => rfl⟩
  exact ⟨⟨fun u => hn u.val u.property⟩,(Nat.card_congr e).symm.trans
    (nonadjacent_crossings ha)⟩

variable [Fintype K]

theorem common_partition (x y : OrientedLift K h) :
    Nat.card (WithInverter x y) + Nat.card (WithoutInverter x y) =
      Nat.card (CommonNeighbors x y) := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  rw [← Nat.card_sum]
  exact Nat.card_congr (Equiv.sumCompl (fun u : CommonNeighbors x y =>
    (tripleInverters x y u.val).Nonempty))

theorem adjacent_neighbors (hne : x ≠ y) (ha : (jointInverters x.val y.val).Nonempty) :
    Nat.card (CommonNeighbors x y) = Fintype.card K - 1 ∧
    Nat.card (WithInverter x y) = Fintype.card K - 1 - 2 ∧
    Nat.card (WithoutInverter x y) = 2 := by
  have ht : 1 < Fintype.card Kˣ := by
    apply Fintype.one_lt_card_iff.mpr
    by_contra hn
    push Not at hn
    exact hne (lift_pair_injective (Prod.ext (hn _ _) (hn _ _)))
  rw [Fintype.card_units] at ht
  have hl := line_count hne ha
  have hc := adjacent_crossings hne ha
  exact ⟨by rw [← common_partition,hl,hc]; omega,hl,hc⟩

#print axioms adjacent_crossings
#print axioms nonadjacent_crossings
#print axioms nonadjacent_neighbors
#print axioms common_partition
#print axioms adjacent_neighbors

end Effective
end ChebyshevLocal
