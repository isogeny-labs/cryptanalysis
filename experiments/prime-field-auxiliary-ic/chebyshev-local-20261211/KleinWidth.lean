import MatchingVectors

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def partialPairs (S : EdgeSet) :=
  (univ.filter fun i : Fin 3 => (lo i ∈ S ∧ hi i ∉ S) ∨ (lo i ∉ S ∧ hi i ∈ S)).card

def kleinWidth (S : EdgeSet) :=
  if partialPairs S = 0 then 1 else if partialPairs S = 1 then 2 else 4

def kleinList : Fin 4 → FourPerm :=
  ![1, Equiv.swap 0 1 * Equiv.swap 2 3, Equiv.swap 0 2 * Equiv.swap 1 3,
    Equiv.swap 0 3 * Equiv.swap 1 2]

def enumerateKlein (i : Fin 4) : KleinPerm :=
  ⟨kleinList i, by rw [klein_mem]; fin_cases i <;> decide +kernel⟩

theorem enumerateKlein_bijective : Function.Bijective enumerateKlein := by
  rw [Fintype.bijective_iff_injective_and_card,klein_card,Fintype.card_fin]
  refine ⟨?_,rfl⟩
  intro i j h
  have he : ∀ i, kleinList i 0 = i := by decide +kernel
  exact (he i).symm.trans ((congrArg (fun s : KleinPerm => s.val 0) h).trans (he j))

theorem klein_stable_iff (q : Six K) (s : KleinPerm) :
    moveClass s.val (diagClass q) = diagClass q ↔ maskStable s.val (positions q) := by
  rw [fixed_products q (show realizes (edgeIndex s.val) 1 from s.property)]
  exact ⟨And.left,fun h => ⟨h,1,fun i => by simp⟩⟩

local instance (s : FourPerm) (S : EdgeSet) : Decidable (maskStable s S) := by
  unfold maskStable
  infer_instance

set_option maxHeartbeats 6000000 in
theorem klein_mask_product (S : EdgeSet) :
    kleinWidth S * (univ.filter fun i => maskStable (kleinList i) S).card = 4 := by
  obtain ⟨w,rfl⟩ := maskEquiv.surjective S
  change kleinWidth (bitSet w) * (univ.filter fun i => maskStable (kleinList i) (bitSet w)).card = 4
  revert w
  decide +kernel

theorem klein_width_product (q : Six K) :
    kleinWidth (positions q) * kleinStabilizer (diagClass q) = 4 := by
  rw [← klein_mask_product (positions q)]
  congr 1
  let e := Equiv.ofBijective _ enumerateKlein_bijective
  have h : Nat.card {i // maskStable (kleinList i) (positions q)} =
      kleinStabilizer (diagClass q) :=
    Nat.card_congr (Equiv.subtypeEquiv e (fun i => (klein_stable_iff q (enumerateKlein i)).symm))
  rw [← h,Nat.card_eq_fintype_card,Fintype.card_subtype]

theorem klein_image_source (x : Classes K) (y : KleinFiber (kleinClass x)) :
    Nat.card {s : KleinPerm // kleinImage x s = y} = kleinStabilizer x := by
  obtain ⟨u,hu⟩ := (klein_eq x y.val).mp y.property.symm
  symm
  apply Nat.card_congr
  refine Equiv.subtypeEquiv (Equiv.mulRight u) ?_
  intro s
  rw [Subtype.ext_iff]
  change moveClass s.val x = x ↔ moveClass (s.val * u.val) x = y.val
  have hi : Function.Injective (moveClass (K := K) u.val) := (diagPerm u.val).injective
  rw [← move_mul,← hu,hi.eq_iff]

theorem klein_width [Fintype K] (q : Six K) :
    Nat.card (KleinFiber (kleinClass (diagClass q))) = kleinWidth (positions q) := by
  have h := card_fibers (kleinImage (diagClass q)) _ (klein_image_source (diagClass q))
  rw [Nat.card_eq_fintype_card,klein_card] at h
  have hp := klein_width_product q
  have hn : 0 < kleinStabilizer (diagClass q) := Nat.pos_of_ne_zero (by
    intro he
    simp [he] at hp)
  exact Nat.eq_of_mul_eq_mul_right hn (h.symm.trans hp.symm)

#print axioms enumerateKlein_bijective
#print axioms klein_stable_iff
#print axioms klein_mask_product
#print axioms klein_width_product
#print axioms klein_image_source
#print axioms klein_width

end ChebyshevLocal
