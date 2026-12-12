import CentralScales

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def vertexCentral (P : FourPerm → Prop) (s : FourPerm) :=
  ∀ j, P (vertexIndex j) → ∀ i, (vertexIndex j) (s i) = s (vertexIndex j i)

instance (P : FourPerm → Prop) [DecidablePred P] (s : FourPerm) :
    Decidable (vertexCentral P s) := by
  unfold vertexCentral
  infer_instance

theorem vertex_center_iff (P : FourPerm → Prop) (mem : ∀ s, s ∈ H ↔ P s) (h : H) :
    h ∈ Subgroup.center H ↔ vertexCentral P h.val := by
  rw [Subgroup.mem_center_iff]
  constructor
  · intro hc j hp i
    exact DFunLike.congr_fun (congrArg Subtype.val (hc ⟨vertexIndex j,(mem _).mpr hp⟩)) i
  · intro hc g
    apply Subtype.ext
    apply Equiv.ext
    intro i
    obtain ⟨j,hj⟩ := vertex_bijective.2 g.val
    have he := hc j ((mem _).mp (hj.symm ▸ g.property)) i
    rw [hj] at he
    exact he

def doubleSwap : FourPerm := Equiv.swap 0 1 * Equiv.swap 2 3

theorem klein_vertex_center (h : KleinPerm) : h ∈ Subgroup.center KleinPerm := by
  rw [vertex_center_iff keepsPairs klein_mem]
  have he : ∀ j, keepsPairs (vertexIndex j) → vertexCentral keepsPairs (vertexIndex j) :=
    by decide +kernel
  obtain ⟨j,hj⟩ := vertex_bijective.2 h.val
  rw [← hj]
  exact he j (hj.symm ▸ (klein_mem _).mp h.property)

theorem matching_vertex_center (h : MatchingPerm) :
    h ∈ Subgroup.center MatchingPerm ↔ h.val = 1 ∨ h.val = doubleSwap := by
  rw [vertex_center_iff preservesFirst matching_mem]
  have he : ∀ j, preservesFirst (vertexIndex j) → (vertexCentral preservesFirst (vertexIndex j) ↔
      vertexIndex j = 1 ∨ vertexIndex j = doubleSwap) := by
    simp only [Equiv.ext_iff]
    decide +kernel
  obtain ⟨j,hj⟩ := vertex_bijective.2 h.val
  rw [← hj]
  exact he j (hj.symm ▸ (matching_mem _).mp h.property)

theorem full_vertex_center (h : ↥(⊤ : Subgroup FourPerm)) :
    h ∈ Subgroup.center ↥(⊤ : Subgroup FourPerm) ↔ h = 1 := by
  rw [vertex_center_iff (fun _ => True) (fun _ => iff_of_true (Subgroup.mem_top _) trivial),
    Subtype.ext_iff]
  change vertexCentral _ h.val ↔ h.val = 1
  obtain ⟨j,hj⟩ := vertex_bijective.2 h.val
  rw [← hj]
  simp only [Equiv.ext_iff]
  clear hj
  revert j
  decide +kernel

theorem klein_vertex_count : Nat.card ↥(Subgroup.center KleinPerm) = 4 := by
  have he : Subgroup.center KleinPerm = ⊤ := top_unique (fun g _ => klein_vertex_center g)
  rw [he,Nat.card_congr Subgroup.topEquiv.toEquiv,Nat.card_eq_fintype_card,klein_card]

theorem matching_vertex_count : Nat.card ↥(Subgroup.center MatchingPerm) = 2 := by
  let x : MatchingPerm := ⟨doubleSwap,(matching_mem _).mpr (by decide +kernel)⟩
  have hn : (1 : MatchingPerm) ≠ x := by
    intro he
    have h := congrArg (fun s : MatchingPerm => s.val 0) he
    exact (by decide : (0 : Fin 4) ≠ 1) h
  let S : Finset MatchingPerm := {1,x}
  have hs (h : MatchingPerm) : h ∈ Subgroup.center MatchingPerm ↔ h ∈ S := by
    rw [matching_vertex_center]
    simp only [S,mem_insert,mem_singleton,Subtype.ext_iff]
    rfl
  rw [Nat.card_congr (Equiv.subtypeEquivRight hs),Nat.card_eq_fintype_card,Fintype.card_coe]
  simp [S,hn]

theorem full_vertex_count : Nat.card ↥(Subgroup.center ↥(⊤ : Subgroup FourPerm)) = 1 := by
  let S : Finset ↥(⊤ : Subgroup FourPerm) := {1}
  have hs (h : ↥(⊤ : Subgroup FourPerm)) :
      h ∈ Subgroup.center ↥(⊤ : Subgroup FourPerm) ↔ h ∈ S :=
    (full_vertex_center h).trans mem_singleton.symm
  rw [Nat.card_congr (Equiv.subtypeEquivRight hs),Nat.card_eq_fintype_card,Fintype.card_coe]
  exact card_singleton _

variable [Fintype K]

theorem binary_units (hQ : Fintype.card K = 2) : Subsingleton Kˣ :=
  Fintype.card_le_one_iff_subsingleton.mp (by rw [Fintype.card_units,hQ])

def binaryIso (hQ : Fintype.card K = 2) (H : Subgroup FourPerm) : Effective H K ≃* ↥H :=
  MulEquiv.ofBijective (projection H K) (by
    refine ⟨?_,projection_surjective⟩
    intro x y he
    let _ := binary_units hQ
    exact (splitCoords H K).injective (Prod.ext (Subsingleton.elim _ _) he))

theorem binary_center (hQ : Fintype.card K = 2) (x : Effective H K) :
    x ∈ Subgroup.center (Effective H K) ↔ projection H K x ∈ Subgroup.center H := by
  let _ := binary_units hQ
  rw [center_iff]
  exact ⟨And.left,fun h => ⟨h,fun _ => Subsingleton.elim _ _,fun _ => Subsingleton.elim _ _⟩⟩

theorem binary_center_count (hQ : Fintype.card K = 2) (H : Subgroup FourPerm) :
    Nat.card ↥(Subgroup.center (Effective H K)) = Nat.card ↥(Subgroup.center H) :=
  Nat.card_congr (Equiv.subtypeEquiv (binaryIso hQ H).toEquiv (binary_center hQ))

#print axioms vertex_center_iff
#print axioms klein_vertex_center
#print axioms matching_vertex_center
#print axioms full_vertex_center
#print axioms klein_vertex_count
#print axioms matching_vertex_count
#print axioms full_vertex_count
#print axioms binary_units
#print axioms binaryIso
#print axioms binary_center
#print axioms binary_center_count

end Effective
end ChebyshevLocal
