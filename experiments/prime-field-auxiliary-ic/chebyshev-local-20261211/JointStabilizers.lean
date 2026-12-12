import AllOrbitCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

abbrev Transforms (K : Type*) [Field K] := FourPerm × Scales K

def applyTuple (p : Transforms K) (q : Six K) := rescale p.2 (permSix p.1 q)

def jointSize (q : Six K) := Nat.card {r : Six K // jointOrbit q r}
def fixingTuples (q : Six K) := Nat.card {p : Transforms K // applyTuple p q = q}

def tupleMap (q : Six K) (p : Transforms K) : {r : Six K // jointOrbit q r} :=
  ⟨applyTuple p q,p.1,p.2,rfl⟩

def moveScales (s : FourPerm) : Scales K ≃ Scales K where
  toFun g := (g.1,g.2 ∘ s)
  invFun g := (g.1,g.2 ∘ s.symm)
  left_inv g := by ext <;> simp
  right_inv g := by ext <;> simp

theorem edge_weight_at (g : Scales K) (i j : Idx) (h : i ≠ j) :
    edgeWeights g (edgeAt i j) = g.1*g.2 i*g.2 j := by
  fin_cases i <;> fin_cases j <;> first | contradiction | rfl | exact mul_right_comm _ _ _

theorem move_rescale (s : FourPerm) (g : Scales K) (q : Six K) :
    permSix s (rescale g q) = rescale (moveScales s g) (permSix s q) := by
  funext i
  simp only [permSix,rescale,Function.comp_apply]
  have h (a b : Idx) (hn : a ≠ b) :
      edgeWeights g (edgeAt (s a) (s b)) = edgeWeights (moveScales s g) (edgeAt a b) := by
    rw [edge_weight_at _ _ _ (s.injective.ne hn), edge_weight_at _ _ _ hn]
    rfl
  have he : edgeWeights g (edgeIndex s i) = edgeWeights (moveScales s g) i := by
    fin_cases i
    · exact h 0 1 (by decide)
    · exact h 0 2 (by decide)
    · exact h 0 3 (by decide)
    · exact h 1 2 (by decide)
    · exact h 1 3 (by decide)
    · exact h 2 3 (by decide)
  rw [he]

theorem applyTuple_injective (p : Transforms K) : Function.Injective (applyTuple p) := by
  intro q r h
  have he := congrArg (fun v => permSix p.1⁻¹ (rescale p.2⁻¹ v)) h
  simpa only [applyTuple,← rescale_mul,inv_mul_cancel,rescale_one,permSix_mul,
    mul_inv_cancel,permSix_one] using he

-- Postcomposition permutes the original tuples, even when their action has a kernel.
def postTuple (p : Transforms K) : Transforms K ≃ Transforms K :=
  Equiv.prodCongr (Equiv.mulRight p.1) ((moveScales p.1).trans (Equiv.mulLeft p.2))

theorem post_apply (p h : Transforms K) (q : Six K) :
    applyTuple (postTuple p h) q = applyTuple p (applyTuple h q) := by
  change rescale (p.2 * moveScales p.1 h.2) (permSix (h.1*p.1) q) = _
  rw [rescale_mul,← permSix_mul,← move_rescale]
  rfl

theorem tuple_fiber (q : Six K) (r : {r : Six K // jointOrbit q r}) :
    Nat.card {p // tupleMap q p = r} = fixingTuples q := by
  obtain ⟨r,s,g,rfl⟩ := r
  let p : Transforms K := (s,g)
  symm
  apply Nat.card_congr
  refine Equiv.subtypeEquiv (postTuple p) ?_
  intro h
  rw [Subtype.ext_iff]
  change applyTuple h q = q ↔ applyTuple (postTuple p h) q = applyTuple p q
  rw [post_apply,(applyTuple_injective p).eq_iff]

variable [Fintype K]

theorem joint_stabilizer (q : Six K) :
    jointSize q * fixingTuples q = 24*(Fintype.card K-1)^5 := by
  have hc := card_fibers (tupleMap q) _ (tuple_fiber q)
  unfold jointSize
  rw [← hc,Nat.card_eq_fintype_card]
  simp [Transforms,FourPerm,Scales,Four,Idx,Fintype.card_perm,Fintype.card_units]
  norm_num [Nat.factorial]
  ring

theorem fixing_count (q : Six K) :
    fixingTuples q = 24*(Fintype.card K-1)^5 / jointSize q := by
  have hp : 0 < jointSize q := by
    let _ : Nonempty {r : Six K // jointOrbit q r} := ⟨q,joint_equivalence.refl _⟩
    exact Nat.card_pos
  rw [← joint_stabilizer q,Nat.mul_div_cancel_left _ hp]

#print axioms edge_weight_at
#print axioms move_rescale
#print axioms applyTuple_injective
#print axioms post_apply
#print axioms tuple_fiber
#print axioms joint_stabilizer
#print axioms fixing_count

end ChebyshevLocal
