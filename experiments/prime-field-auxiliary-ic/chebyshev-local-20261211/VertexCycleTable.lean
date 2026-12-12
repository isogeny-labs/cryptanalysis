import FixedFullCounts

noncomputable section
namespace ChebyshevLocal
open Finset
variable {K : Type*} [Field K]

def vertexFixes (f : Idx → Idx) : ℕ :=
  (if f 0 = 0 then 1 else 0) + (if f 1 = 1 then 1 else 0) +
  (if f 2 = 2 then 1 else 0) + (if f 3 = 3 then 1 else 0)

-- The pair counts fixed vertices of the permutation and of its square.
def cycleSignature (f : Idx → Idx) := (vertexFixes f, vertexFixes (f ∘ f))

def cycleRow (a : ℕ × ℕ) (k : ℕ) : Prop :=
  (a = (4,4) ∧ k = 3) ∨ (a = (2,4) ∧ k = 1) ∨ (a = (0,4) ∧ k = 3) ∨
  (a = (1,1) ∧ k = 0) ∨ (a = (0,0) ∧ k = 1)

instance (a : ℕ × ℕ) (k : ℕ) : Decidable (cycleRow a k) := by
  unfold cycleRow
  infer_instance

local instance (f : Fin 6 → Fin 6) (p : ThreePerm) : Decidable (realizes f p) := by
  unfold realizes
  infer_instance

set_option maxHeartbeats 5000000 in
theorem vertex_cycle_table (s : FourPerm) (p : ThreePerm) (h : realizes (edgeIndex s) p) :
    cycleRow (cycleSignature s) (matchingFixes p) := by
  have key : ∀ i j k l : Idx, i ≠ j → i ≠ k → i ≠ l → j ≠ k → j ≠ l → k ≠ l →
      ∀ n, realizes (reindex i j k l) (permList n) →
      cycleRow (cycleSignature ![i,j,k,l]) (matchingFixes (permList n)) := by
    decide +kernel
  have hs : ![s 0,s 1,s 2,s 3] = (s : Idx → Idx) := by funext i; fin_cases i <;> rfl
  obtain ⟨n,rfl⟩ := perm_bijective.2 p
  rw [← hs]
  exact key (s 0) (s 1) (s 2) (s 3)
    (s.injective.ne (by decide)) (s.injective.ne (by decide)) (s.injective.ne (by decide))
    (s.injective.ne (by decide)) (s.injective.ne (by decide)) (s.injective.ne (by decide)) n h

def vertexNumber (t : ℕ) (a : ℕ × ℕ) :=
  if a = (4,4) ∨ a = (0,4) then t^2 else if a = (1,1) then Nat.gcd 3 t else t

theorem vertex_matching_number (s : FourPerm) (p : ThreePerm) (h : realizes (edgeIndex s) p)
    (t : ℕ) : vertexNumber t (cycleSignature s) = matchingNumber t (matchingFixes p) := by
  rcases vertex_cycle_table s p h with ⟨ha,hk⟩ | ⟨ha,hk⟩ | ⟨ha,hk⟩ | ⟨ha,hk⟩ | ⟨ha,hk⟩ <;>
    rw [ha,hk] <;> rfl

variable [Fintype K]

theorem full_coeff_vertex (s : FourPerm) :
    (invariantPolynomial K s).coeff 6 =
      vertexNumber (Fintype.card K-1) (cycleSignature s) := by
  obtain ⟨p,h⟩ := induced_perm s
  rw [full_coeff_matching s p h,vertex_matching_number s p h]

theorem vertex_average :
    (∑ s : FourPerm, vertexNumber (Fintype.card K-1) (cycleSignature s)) / 24 =
      fullNumber (Fintype.card K-1) := by
  simp_rw [← full_coeff_vertex (K := K)]
  rw [full_coeff_average,Nat.mul_div_cancel_left _ (by decide)]

#print axioms vertex_cycle_table
#print axioms vertex_matching_number
#print axioms full_coeff_vertex
#print axioms vertex_average

end ChebyshevLocal
