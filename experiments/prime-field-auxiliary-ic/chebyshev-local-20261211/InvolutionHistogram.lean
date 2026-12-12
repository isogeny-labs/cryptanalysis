import InvolutionCentralizers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {A : Type*}

def sizeHit (n m : ℕ) : ℕ := if n = m then 1 else 0

def classTally (f : A → ConjClasses G) (n : ℕ) :=
  Nat.card {a : A // n = Nat.card (f a).carrier}

def involutionHistogram (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  classTally (fun a : AllTwos H K => a.val)

def kernelHistogram (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  classTally (fun a : KernelTwos H K => a.val.val)

def projectedHistogram (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  classTally (fun a : ProjectedTwos H K => a.val)

theorem carrier_size (x : G) : Nat.card (ConjClasses.mk x).carrier = conjSize x := by
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro y
  rw [ConjClasses.mem_carrier_iff_mk_eq,ConjClasses.mk_eq_mk_iff_isConj]
  exact ⟨IsConj.symm,IsConj.symm⟩

theorem tally_sum [Fintype A] (f : A → ConjClasses G) (n : ℕ) :
    classTally f n = ∑ a, sizeHit n (Nat.card (f a).carrier) := by
  simp only [classTally,Nat.card_eq_fintype_card,Fintype.card_subtype,sizeHit,
    Finset.sum_boole,Nat.cast_id]

theorem tally_bijective {B : Type*} [Fintype B] (f : A → ConjClasses G) (n : ℕ)
    (e : B → A) (he : Function.Bijective e) :
    classTally f n = ∑ b, sizeHit n (Nat.card (f (e b)).carrier) := by
  rw [← tally_sum (fun b => f (e b))]
  exact Nat.card_congr (Equiv.subtypeEquiv (Equiv.ofBijective _ he) (fun _ => Iff.rfl)).symm

theorem histogram_split [Fintype K] (H : Subgroup FourPerm) (n : ℕ) :
    involutionHistogram H K n = kernelHistogram H K n + projectedHistogram H K n := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  let _ : Finite (ConjClasses (Effective H K)) := Finite.of_surjective _ ConjClasses.mk_surjective
  let _ := Fintype.ofFinite (KernelTwos H K)
  let _ := Fintype.ofFinite (ProjectedTwos H K)
  rw [involutionHistogram,tally_bijective _ n (twosEquiv H K) (twosEquiv H K).bijective,
    Fintype.sum_sum_type,kernelHistogram,projectedHistogram,tally_sum,tally_sum]
  rfl

#print axioms carrier_size
#print axioms tally_sum
#print axioms tally_bijective
#print axioms histogram_split

end Effective
end ChebyshevLocal
