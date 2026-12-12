import KernelSigns

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

-- Empty, the four singletons, then the pairs containing vertex zero.
def signWord : Fin 8 → Idx → Bool :=
  ![![false,false,false,false],![true,false,false,false],![false,true,false,false],
    ![false,false,true,false],![false,false,false,true],
    ![true,true,false,false],![true,false,true,false],![true,false,false,true]]

def normWord (p : Fin 8) (i : Idx) := signWord p i ^^ signWord p 0

theorem word_coverage (a b c : Bool) :
    ∃ p, normWord p 1 = a ∧ normWord p 2 = b ∧ normWord p 3 = c := by
  revert a b c
  decide +kernel

theorem word_unique (v : Idx → Bool) :
    ∃! p, ∃ t : Bool, ∀ i, v i = (signWord p i ^^ t) := by
  have ht : ∀ a b c d : Bool, ∃ p : Fin 8,
      (∃ t : Bool, ∀ i : Idx, ![a,b,c,d] i = (signWord p i ^^ t)) ∧
      ∀ q : Fin 8, (∃ t : Bool, ∀ i : Idx, ![a,b,c,d] i = (signWord q i ^^ t)) → q = p := by
    decide +kernel
  have he : v = ![v 0,v 1,v 2,v 3] := by funext i; fin_cases i <;> rfl
  rw [he]
  exact ht _ _ _ _

def wordAction (p q : Fin 8) (w : FourPerm) :=
  ∃ t : Bool, ∀ i, signWord q i = (signWord p (w i) ^^ t)

instance (p q : Fin 8) (w : FourPerm) : Decidable (wordAction p q w) := by
  unfold wordAction
  infer_instance

theorem word_action_iff (p q : Fin 8) (w : FourPerm) :
    wordAction p q w ↔ ∀ i, (normWord p (w i) ^^ normWord p (w 0)) = normWord q i := by
  constructor
  · rintro ⟨t,ht⟩ i
    unfold normWord
    rw [ht,ht]
    exact (by decide +kernel : ∀ a b c d : Bool,
      (a ^^ b ^^ (c ^^ b)) = (a ^^ d ^^ (c ^^ d))) _ _ _ _
  · intro he
    refine ⟨signWord p (w 0) ^^ signWord q 0,fun i => ?_⟩
    exact (by decide +kernel : ∀ a b c d e : Bool,
      (a ^^ b ^^ (c ^^ b)) = (d ^^ e) → d = (a ^^ (c ^^ e)))
      _ _ _ _ _ (he i)

def wordTuple (K : Type*) [Field K] (b : Bool) (p : Fin 8) : DiagCoords K :=
  (bitSign K b,bitSign K (normWord p 1),bitSign K (normWord p 2),bitSign K (normWord p 3))

theorem word_vertices (K : Type*) [Field K] (b : Bool) (p : Fin 8) (i : Idx) :
    (expandDiag (wordTuple K b p)).2 i = bitSign K (normWord p i) := by
  fin_cases i
  · simp [expandDiag,normWord,bitSign]
  all_goals rfl

theorem word_transport (K : Type*) [Field K] (b : Bool) (p : Fin 8) (w : FourPerm) :
    expandDiag (relabelDiag K w⁻¹ (wordTuple K b p)) =
      (bitSign K b,fun i => bitSign K (normWord p (w i) ^^ normWord p (w 0))) := by
  change expandDiag (readDiag (reanchor (moveScales w⁻¹⁻¹ (expandDiag (wordTuple K b p))))) = _
  rw [inv_inv,expand_read _ (by exact mul_inv_cancel _)]
  refine Prod.ext ?_ ?_
  · change bitSign K b * (expandDiag (wordTuple K b p)).2 (w 0)^2 = bitSign K b
    rw [word_vertices,bitSign_square,mul_one]
  · funext i
    change (expandDiag (wordTuple K b p)).2 (w i) * ((expandDiag (wordTuple K b p)).2 (w 0))⁻¹ = _
    rw [word_vertices,word_vertices,bitSign_ratio]

#print axioms word_coverage
#print axioms word_unique
#print axioms word_action_iff
#print axioms word_vertices
#print axioms word_transport

end Effective
end ChebyshevLocal
