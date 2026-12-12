import TwoProducts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

variable [DecidableEq K]

abbrev GraphFiber (K : Type*) [Field K] [DecidableEq K] (n : Fin 11) :=
  {z : JointClasses K // classShape z = n}

theorem fiber_rep {n : Fin 11} (z : GraphFiber K n) :
    ∃ q : Six K, vectorBits q = graphBits n ∧ jointClass q = z.val := by
  obtain ⟨z,hz⟩ := z
  induction z using Quotient.inductionOn with
  | _ q =>
    change vectorShape q = n at hz
    obtain ⟨s,h⟩ := canonical_vector q
    exact ⟨permSix s q,by rw [h,hz],(perm_class s q).symm⟩

theorem shape_of_bits {n : Fin 11} {q : Six K} (h : vectorBits q = graphBits n) :
    classShape (jointClass q) = n := by
  change shape (vectorBits q) = n
  rw [h,shape_graph]

theorem small_exponent (n : Fin 11) (hn : n.val < 8) :
    orbitExponent (bitSet (graphBits n)) = 0 := by
  revert n; decide +kernel

theorem small_count [Fintype K] (n : Fin 11) (hn : n.val < 8) :
    Nat.card (GraphFiber K n) = 1 := by
  let S := bitSet (graphBits n)
  have hc := counts_on (K := K) S
  rw [show orbitExponent S = 0 from small_exponent n hn,pow_zero] at hc
  have hs := (Nat.card_eq_one_iff_unique.mp hc).1
  let q := fillSupport (K := K) S 1
  have hq : positions q = S := fill_positions _ _
  apply Nat.card_eq_one_iff_exists.mpr
  refine ⟨⟨jointClass q,shape_of_bits ((bits_iff _ _).mpr hq)⟩,?_⟩
  intro z
  obtain ⟨r,hr,he⟩ := fiber_rep z
  have hd : labelOn S ⟨r,(bits_iff _ _).mp hr⟩ = labelOn S ⟨q,hq⟩ := hs.elim _ _
  have ha : Quotient.mk (vectorSetoid K) r = Quotient.mk _ q := congrArg Subtype.val hd
  exact Subtype.ext (he.symm.trans (related_class (Quotient.exact ha)))

def doubleFiber (b : Bool) : InverseClasses K → GraphFiber K (doubleTag b) :=
  Quotient.lift (fun x => ⟨jointClass (doubleVec b x),shape_of_bits (double_bits b x)⟩)
    (fun x y h => Subtype.ext ((double_eq b x y).mpr h))

theorem double_bijective (b : Bool) : Function.Bijective (doubleFiber (K := K) b) := by
  constructor
  · intro x y
    induction x using Quotient.inductionOn with
    | _ x =>
      induction y using Quotient.inductionOn with
      | _ y =>
        intro h
        exact (invClass_eq _ _).mpr ((double_eq b x y).mp (congrArg Subtype.val h))
  · intro z
    obtain ⟨q,hq,he⟩ := fiber_rep z
    obtain ⟨x,hx,_⟩ := double_normal b q hq
    exact ⟨invClass x,Subtype.ext ((related_class hx).trans he)⟩

theorem full_bits (q : Six K) : vectorBits q = graphBits 10 ↔ ∀ i, q i ≠ 0 := by
  have ht : bitSet (graphBits 10) = univ := by
    ext i; fin_cases i <;> simp [bitSet_mem,graphBits,edgeMask]
  rw [bits_iff,ht,eq_univ_iff_forall]
  simp [positions]

def fullFiber : CombinedClasses K → GraphFiber K 10 :=
  Quotient.lift (fun q => ⟨jointClass q.val,shape_of_bits ((full_bits _).mpr q.property)⟩)
    (fun _ _ h => Subtype.ext ((joint_eq _ _).mpr h))

theorem full_bijective : Function.Bijective (fullFiber (K := K)) := by
  constructor
  · intro x y
    induction x using Quotient.inductionOn with
    | _ x =>
      induction y using Quotient.inductionOn with
      | _ y =>
        intro h
        exact Quotient.sound ((joint_eq x.val y.val).mp (congrArg Subtype.val h))
  · intro z
    obtain ⟨q,hq,he⟩ := fiber_rep z
    exact ⟨Quotient.mk _ ⟨q,(full_bits _).mp hq⟩,Subtype.ext he⟩

#print axioms fiber_rep
#print axioms shape_of_bits
#print axioms small_exponent
#print axioms small_count
#print axioms double_bijective
#print axioms full_bits
#print axioms full_bijective

end ChebyshevLocal
