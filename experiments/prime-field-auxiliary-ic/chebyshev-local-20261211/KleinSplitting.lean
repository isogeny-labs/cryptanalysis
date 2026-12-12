import KleinRotation

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def kleinPart (n k : ℕ) (a : EvenClasses K) : Prop :=
  evenWeight a = n ∧ kleinMultiplicity a = k

def kleinPartCount (K : Type*) [Field K] (n k : ℕ) :=
  Nat.card {a : EvenClasses K // kleinPart n k a}

theorem klein_partition {X : Type*} [Fintype X] (f : X → EvenClasses K) (n : ℕ) :
    Nat.card {x // evenWeight (f x) = n} =
      Nat.card {x // kleinPart n 1 (f x)} + Nat.card {x // kleinPart n 3 (f x)} := by
  have hd : ∀ x, kleinPart n 1 (f x) → kleinPart n 3 (f x) → False :=
    fun _ h g => (by decide : (1 : ℕ) ≠ 3) (h.2.symm.trans g.2)
  rw [← disjoint_count _ _ hd]
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro x
  rw [kleinPart,kleinPart,← and_or_left]
  simp only [klein_one_or_three,and_true]

variable [Fintype K]

theorem klein_even_partition (n : ℕ) :
    evenCount K n = kleinPartCount K n 1 + kleinPartCount K n 3 :=
  klein_partition id n

theorem klein_weighted_partition (n : ℕ) :
    kleinCount K n = kleinPartCount K n 1 + 3 * kleinPartCount K n 3 := by
  have he (k : ℕ) := selected_fibers (forgetKlein (K := K)) (kleinPart n k) k
    (fun _ h => h.2)
  have h := klein_partition (forgetKlein (K := K)) n
  simp only [forget_klein_weight,he,mul_one] at h
  rw [mul_comm 3]
  exact h

def singleEntries (t : ℕ) : Fin 7 → ℕ := ![1,0,0,2,0,0,Nat.gcd 3 t]
def tripleEntries (t : ℕ) : Fin 7 → ℕ := ![0,1,2,2,1+t,t,(t^2-Nat.gcd 3 t)/3]

theorem klein_entries_solve (t : ℕ) (i : Fin 7) (u v : ℕ)
    (he : evenEntries t i = u + v) (hk : kleinEntries t i = u + 3*v) :
    u = singleEntries t i ∧ v = tripleEntries t i := by
  have hf := triple_evenFull t
  fin_cases i <;> simp [evenEntries,kleinEntries,singleEntries,tripleEntries] at he hk ⊢ <;>
    omega

theorem klein_split_histogram (n : ℕ) :
    kleinPartCount K n 1 = (if h : n < 7 then singleEntries (Fintype.card K-1) ⟨n,h⟩ else 0) ∧
    kleinPartCount K n 3 = (if h : n < 7 then tripleEntries (Fintype.card K-1) ⟨n,h⟩ else 0) := by
  have he := klein_even_partition (K := K) n
  have hk := klein_weighted_partition (K := K) n
  rw [even_histogram] at he
  rw [klein_histogram] at hk
  by_cases h : n < 7
  · simp only [dite_eq_left h] at he hk ⊢
    exact klein_entries_solve _ _ _ _ he hk
  · simp only [dite_eq_right h] at he ⊢
    omega

#print axioms klein_partition
#print axioms klein_even_partition
#print axioms klein_weighted_partition
#print axioms klein_entries_solve
#print axioms klein_split_histogram

end ChebyshevLocal
