import MaskPolynomial

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Polynomial

-- Keep the field size symbolic while enumerating the masks.
inductive MaskFactor where
  | one | unit | square | cube | plane
  deriving DecidableEq

def factorValue (t : ℕ) : MaskFactor → ℕ
  | .one => 1
  | .unit => t
  | .square => Nat.gcd 2 t
  | .cube => Nat.gcd 3 t
  | .plane => t^2

abbrev MaskTerm := MaskFactor × ℕ

def termValue (t : ℕ) (m : MaskTerm) : ℕ[X] := C (factorValue t m.1) * X^m.2

local instance (s : FourPerm) (S : EdgeSet) : Decidable (maskStable s S) := by
  unfold maskStable
  infer_instance

local instance (p : ThreePerm) (S : EdgeSet) : Decidable (pairsFixed p S) := by
  unfold pairsFixed
  infer_instance

def maskTerms (s : FourPerm) (p : ThreePerm) (S : EdgeSet) : List MaskTerm :=
  if maskStable s S then
    let f : MaskFactor :=
      if completePairs S ≤ 1 then .one
      else if completePairs S = 2 then (if pairsFixed p S then .unit else .square)
      else if matchingFixes p = 3 then .plane
      else if matchingFixes p = 1 then .unit else .cube
    [(f,S.card)]
  else []

theorem mask_terms_value (t : ℕ) (s : FourPerm) (p : ThreePerm) (S : EdgeSet) :
    ((maskTerms s p S).map (termValue t)).sum = C (maskNumber t s p S) * X^S.card := by
  unfold maskTerms maskNumber matchingNumber
  dsimp only
  split_ifs <;> simp [termValue,factorValue]

def bothBits (f : Bool → List MaskTerm) := f true ++ f false

def collectMasks (s : FourPerm) (p : ThreePerm) : List MaskTerm :=
  bothBits fun a => bothBits fun b => bothBits fun c =>
  bothBits fun d => bothBits fun e => bothBits fun f =>
    maskTerms s p (bitSet (a,b,c,d,e,f))

set_option maxHeartbeats 1600000 in
theorem collect_value (t : ℕ) (s : FourPerm) (p : ThreePerm) :
    ((collectMasks s p).map (termValue t)).sum =
      ∑ S : EdgeSet, C (maskNumber t s p S) * X^S.card := by
  rw [← Equiv.sum_comp maskEquiv (fun S => C (maskNumber t s p S) * X^S.card)]
  simp only [Fintype.sum_prod_type,Fintype.sum_bool,collectMasks,bothBits,List.map_append,
    List.sum_append,mask_terms_value]
  rfl

theorem collected_polynomial [Fintype K] {s : FourPerm} {p : ThreePerm}
    (h : realizes (edgeIndex s) p) :
    invariantPolynomial K s = ((collectMasks s p).map (termValue (Fintype.card K-1))).sum := by
  rw [mask_polynomial h,collect_value]

#print axioms mask_terms_value
#print axioms collect_value
#print axioms collected_polynomial

end ChebyshevLocal
