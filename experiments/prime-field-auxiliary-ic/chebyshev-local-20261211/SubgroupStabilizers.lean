import MatchingSizes

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

abbrev GroupTuples (H : Subgroup FourPerm) (K : Type*) [Field K] := ↥H × Scales K

variable {H : Subgroup FourPerm}

def liftTuple (p : GroupTuples H K) : Transforms K := (p.1.val,p.2)

def groupFixers (H : Subgroup FourPerm) (q : Six K) :=
  Nat.card {p : GroupTuples H K // applyTuple (liftTuple p) q = q}

def postSubgroup (p : GroupTuples H K) : GroupTuples H K ≃ GroupTuples H K :=
  Equiv.prodCongr (Equiv.mulRight p.1) ((moveScales p.1.val).trans (Equiv.mulLeft p.2))

theorem subgroup_apply (p h : GroupTuples H K) (q : Six K) :
    applyTuple (liftTuple (postSubgroup p h)) q =
      applyTuple (liftTuple p) (applyTuple (liftTuple h) q) :=
  post_apply (liftTuple p) (liftTuple h) q

theorem subgroup_fiber (q r : Six K) (p : GroupTuples H K)
    (hp : applyTuple (liftTuple p) q = r) :
    Nat.card {h : GroupTuples H K // applyTuple (liftTuple h) q = r} = groupFixers H q := by
  subst r
  symm
  apply Nat.card_congr
  refine Equiv.subtypeEquiv (postSubgroup p) ?_
  intro h
  rw [subgroup_apply,(applyTuple_injective (liftTuple p)).eq_iff]

variable [Fintype K]

theorem subgroup_product (H : Subgroup FourPerm) (q : Six K) {Y : Type*} (f : Six K → Y)
    (hf : ∀ r, f q = f r ↔
      ∃ s : FourPerm, s ∈ H ∧ ∃ g : Scales K, rescale g (permSix s q) = r) :
    Nat.card {r // f r = f q} * groupFixers H q = Fintype.card ↥H * (Fintype.card K-1)^5 := by
  let imageOf : GroupTuples H K → {r // f r = f q} := fun p =>
    ⟨applyTuple (liftTuple p) q, ((hf _).mpr ⟨p.1.val,p.1.property,p.2,rfl⟩).symm⟩
  have h (y : {r // f r = f q}) :
      Nat.card {p // imageOf p = y} = groupFixers H q := by
    obtain ⟨s,hs,g,hg⟩ := (hf _).mp y.property.symm
    rw [← subgroup_fiber q y.val ((⟨s,hs⟩,g) : GroupTuples H K) hg]
    exact Nat.card_congr (Equiv.subtypeEquivRight (fun _ => Subtype.ext_iff))
  rw [← card_fibers imageOf _ h,Nat.card_eq_fintype_card]
  simp [GroupTuples,Scales,Four,Idx,Fintype.card_units]
  ring

theorem klein_stabilizer (q : Six K) :
    kleinSize q * groupFixers kleinSubgroup q = 4 * (Fintype.card K-1)^5 := by
  rw [← klein_card]
  exact subgroup_product kleinSubgroup q kleinOf (klein_vector_iff q)

theorem matching_stabilizer (q : Six K) :
    matchingSize q * groupFixers matchingSubgroup q = 8 * (Fintype.card K-1)^5 := by
  rw [← matching_card]
  exact subgroup_product matchingSubgroup q matchingOf (matching_vector_iff q)

theorem klein_size_pos (q : Six K) : 0 < kleinSize q := by
  let _ : Nonempty (KleinVectors (kleinOf q)) := ⟨q,rfl⟩
  exact Nat.card_pos

theorem matching_size_pos (q : Six K) : 0 < matchingSize q := by
  let _ : Nonempty {r // matchingOf r = matchingOf q} := ⟨q,rfl⟩
  exact Nat.card_pos

theorem klein_fixers (q : Six K) :
    groupFixers kleinSubgroup q =
      4 * (Fintype.card K-1)^5 / kleinSizeAt (Fintype.card K-1) (positions q) := by
  rw [← klein_size,← klein_stabilizer q,Nat.mul_div_cancel_left _ (klein_size_pos q)]

theorem matching_fixers [DecidableEq K] (q : Six K) :
    groupFixers matchingSubgroup q =
      8 * (Fintype.card K-1)^5 /
        (kleinSizeAt (Fintype.card K-1) (positions q) * directMatching q) := by
  rw [← matching_size_direct,← matching_stabilizer q,Nat.mul_div_cancel_left _ (matching_size_pos q)]

#print axioms subgroup_apply
#print axioms subgroup_fiber
#print axioms subgroup_product
#print axioms klein_stabilizer
#print axioms matching_stabilizer
#print axioms klein_size_pos
#print axioms matching_size_pos
#print axioms klein_fixers
#print axioms matching_fixers

end ChebyshevLocal
