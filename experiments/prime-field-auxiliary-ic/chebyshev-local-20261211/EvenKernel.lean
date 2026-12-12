import EvenSharp

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def evenKernel (p : Transforms K) : Prop := ∀ q : Six K, evenFixesTuple q p

theorem even_kernel_trivial (p : Transforms K) : evenKernel p ↔ trivialTuple p := by
  refine ⟨fun h q => (h q).2,fun h q => ⟨?_,h q⟩⟩
  rw [trivial_indices h,map_one]

theorem even_kernel_iff (p : Transforms K) :
    evenKernel p ↔ ∃ c : Kˣ, p = centralTuple c :=
  (even_kernel_trivial p).trans (kernel_iff p)

variable [Fintype K]

theorem even_kernel_count :
    Nat.card {p : Transforms K // evenKernel p} = Fintype.card K - 1 := by
  rw [← kernel_count (K := K)]
  exact Nat.card_congr (Equiv.subtypeEquivRight even_kernel_trivial)

theorem even_minimal_kernel (q : Six K) :
    evenFixCount q = Fintype.card K - 1 ↔
      ∀ p : Transforms K, evenFixesTuple q p ↔ evenKernel p := by
  rw [← even_kernel_count (K := K)]
  constructor
  · intro h
    let f : {p : Transforms K // evenKernel p} → {p // evenFixesTuple q p} :=
      fun p => ⟨p.val,p.property q⟩
    have hi : Function.Injective f := by
      intro a b he
      apply Subtype.ext
      exact congrArg (fun x : {p // evenFixesTuple q p} => x.val) he
    have hb : Function.Bijective f := by
      rw [Fintype.bijective_iff_injective_and_card]
      refine ⟨hi,?_⟩
      simpa only [evenFixCount,Nat.card_eq_fintype_card] using h.symm
    intro p
    refine ⟨fun hp => ?_,fun hp => hp q⟩
    obtain ⟨u,hu⟩ := hb.2 ⟨p,hp⟩
    have he : u.val = p := congrArg Subtype.val hu
    exact he ▸ u.property
  · intro h
    exact Nat.card_congr (Equiv.subtypeEquivRight h)

theorem even_fixing_sharp (q : Six K) :
    let t := Fintype.card K - 1
    t ≤ evenFixCount q ∧ (evenFixCount q = t ↔ evenVectorSize q = 12*t^4) := by
  let t := Fintype.card K - 1
  have ht : 0 < t := Nat.sub_pos_of_lt Fintype.one_lt_card
  have hm : evenVectorSize q * evenFixCount q = 12*t^4*t := by
    rw [even_stabilizer]
    unfold t
    ring
  have hp : 0 < evenVectorSize q := by
    have : Nonempty (EvenVectors (evenOf q)) := ⟨q,rfl⟩
    exact Nat.card_pos
  constructor
  · apply Nat.le_of_mul_le_mul_left _ hp
    rw [hm]
    exact Nat.mul_le_mul_right _ (even_sharp q).1
  · constructor
    · intro h
      rw [h] at hm
      exact Nat.eq_of_mul_eq_mul_right ht hm
    · intro h
      apply Nat.eq_of_mul_eq_mul_left hp
      rw [hm,h]

theorem even_extreme_kernel (q : Six K) :
    evenVectorSize q = 12*(Fintype.card K-1)^4 ↔
      ∀ p : Transforms K, evenFixesTuple q p ↔ evenKernel p :=
  (even_fixing_sharp q).2.symm.trans (even_minimal_kernel q)

theorem even_extreme_attained :
    ∃ q : Six K, evenVectorSize q = 12*(Fintype.card K-1)^4 ∧
      evenFixCount q = Fintype.card K - 1 := by
  let q := fillSupport (K := K) (bitSet (graphBits 7)) 1
  have hq : vectorBits q = graphBits 7 := (bits_iff _ _).mpr (fill_positions _ _)
  have he := (even_extreme_cases q).mpr (Or.inl (shape_of_bits hq))
  exact ⟨q,he,(even_fixing_sharp q).2.mpr he⟩

#print axioms even_kernel_trivial
#print axioms even_kernel_iff
#print axioms even_kernel_count
#print axioms even_minimal_kernel
#print axioms even_fixing_sharp
#print axioms even_extreme_kernel
#print axioms even_extreme_attained

end ChebyshevLocal
