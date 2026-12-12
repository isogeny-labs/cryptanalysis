import KleinVectors

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

theorem swap_normalizes (s : FourPerm) (h : keepsPairs s) :
    keepsPairs (oddSwap⁻¹ * (s * oddSwap)) := by
  obtain ⟨i,rfl⟩ := vertex_bijective.2 s
  have key : ∀ i, keepsPairs (vertexIndex i) →
      keepsPairs (oddSwap⁻¹ * (vertexIndex i * oddSwap)) := by decide +kernel
  exact key i h

def reflectKlein : KleinClasses K → KleinClasses K :=
  Quotient.lift (fun x => kleinClass (moveClass oddSwap x)) (by
    rintro x _ ⟨s,rfl⟩
    rw [move_mul]
    exact klein_coset_move (swap_normalizes s.val s.property) x)

theorem reflect_involution (a : KleinClasses K) :
    reflectKlein (reflectKlein a) = a := by
  induction a using Quotient.inductionOn with
  | _ x =>
    change kleinClass (moveClass oddSwap (moveClass oddSwap x)) = kleinClass x
    rw [move_mul,show oddSwap * oddSwap = 1 by rw [Equiv.ext_iff]; decide +kernel,move_one]

theorem reflect_conjugates (a : KleinClasses K) :
    reflectKlein (rotateKlein (reflectKlein a)) = rotateKlein (rotateKlein a) := by
  induction a using Quotient.inductionOn with
  | _ x =>
    change kleinClass (moveClass oddSwap (moveClass turn (moveClass oddSwap x))) =
      kleinClass (moveClass turn (moveClass turn x))
    rw [move_mul,move_mul,move_mul]
    apply klein_coset_move
    decide +kernel

theorem reflect_forget (a : KleinClasses K) :
    forgetKlein (reflectKlein a) = oddFlip (forgetKlein a) := by
  induction a using Quotient.inductionOn with
  | _ x => rfl

def reflectFiber (a : EvenClasses K) :
    {b // forgetKlein b = a} ≃ {b // forgetKlein b = oddFlip a} where
  toFun b := ⟨reflectKlein b.val,by rw [reflect_forget,b.property]⟩
  invFun b := ⟨reflectKlein b.val,by rw [reflect_forget,b.property,odd_involution]⟩
  left_inv b := Subtype.ext (reflect_involution b.val)
  right_inv b := Subtype.ext (reflect_involution b.val)

theorem multiplicity_same {a b : EvenClasses K} (h : forgetEven b = forgetEven a) :
    kleinMultiplicity b = kleinMultiplicity a := by
  rcases (forget_fiber_iff a b).mp h with rfl|rfl
  · rfl
  · exact (Nat.card_congr (reflectFiber a)).symm

def forgetAll (b : KleinClasses K) := forgetEven (forgetKlein b)

def jointMultiplicity (z : JointClasses K) := Nat.card {b // forgetAll b = z}

theorem refinement_product [Fintype K] (a : EvenClasses K) :
    jointMultiplicity (forgetEven a) = parityCount (forgetEven a) * kleinMultiplicity a := by
  exact selected_fibers forgetKlein (fun b => forgetEven b = forgetEven a) _
    (fun _ h => multiplicity_same h)

theorem refinement_cases [Fintype K] (z : JointClasses K) :
    jointMultiplicity z = 1 ∨ jointMultiplicity z = 2 ∨
    jointMultiplicity z = 3 ∨ jointMultiplicity z = 6 := by
  obtain ⟨a,rfl⟩ := forget_surjective z
  rw [refinement_product]
  rcases parity_cases (forgetEven a) with h|h <;>
    rcases klein_one_or_three a with g|g <;> simp [h,g]

#print axioms swap_normalizes
#print axioms reflect_involution
#print axioms reflect_conjugates
#print axioms reflect_forget
#print axioms multiplicity_same
#print axioms refinement_product
#print axioms refinement_cases

end ChebyshevLocal
