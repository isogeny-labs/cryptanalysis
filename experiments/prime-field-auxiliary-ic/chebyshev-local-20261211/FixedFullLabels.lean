import ScalePolynomials

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def parameterClass (x : Labels K) : Classes K :=
  diagClass (recoverEdges x 1).val

theorem parameter_ratios (q : AllEdges K) :
    parameterClass (ratios q) = diagClass q.val :=
  (diag_eq _ _).mpr ((ratio_criterion _ q).mpr (recover_ratios _ _))

theorem parameter_injective : Function.Injective (parameterClass (K := K)) := by
  intro x y h
  rw [parameterClass,parameterClass,diag_eq,ratio_criterion,recover_ratios,recover_ratios] at h
  exact h

theorem parameter_full (x : Labels K) : (classSupport (parameterClass x)).card = 6 :=
  (six_iff_full _).mpr (recoverEdges x 1).property

theorem parameter_range (z : Classes K) :
    (classSupport z).card = 6 ↔ ∃ x, parameterClass x = z := by
  constructor
  · induction z using Quotient.inductionOn with
    | _ q =>
      intro h
      let r : AllEdges K := ⟨q,(six_iff_full q).mp h⟩
      exact ⟨ratios r, parameter_ratios r⟩
  · rintro ⟨x,rfl⟩
    exact parameter_full x

theorem parameter_action (s : FourPerm) (p : ThreePerm) (h : realizes (edgeIndex s) p)
    (x : Labels K) : moveClass s (parameterClass x) = parameterClass (relabel p x) := by
  have he := parameter_ratios (reindexFull s (recoverEdges x 1))
  rw [ratio_permute s p h,recover_ratios] at he
  exact he.symm

theorem full_fixed_products (s : FourPerm) (p : ThreePerm) (h : realizes (edgeIndex s) p)
    (q : AllEdges K) :
    moveClass s (diagClass q.val) = diagClass q.val ↔
      ∃ c : Kˣ, ∀ i, products3 q (p i) = c * products3 q i := by
  rw [eq_comm,move_mk,diag_eq,orbit_iff]
  let r := reindexFull s q
  have hz : sameZeros q.val r.val := fun i => iff_of_false (r.property i) (q.property i)
  change (sameZeros q.val r.val ∧ ∃ t, proportional q.val r.val t) ↔ _
  rw [and_iff_right hz]
  apply exists_congr
  intro c
  rw [units_proportional q r c]
  unfold r
  rw [products_reindex s p h]
  rfl

abbrev FixedFull (K : Type*) [Field K] (s : FourPerm) :=
  {z : InvariantClasses K s // (classSupport z.val).card = 6}

def fixedParameter (s : FourPerm) (p : ThreePerm) (h : realizes (edgeIndex s) p)
    (x : {x : Labels K // fixes x p}) : FixedFull K s :=
  ⟨⟨parameterClass x.val,by
    rw [parameter_action s p h]
    exact congrArg parameterClass x.property⟩,parameter_full x.val⟩

theorem fixedParameter_bijective (s : FourPerm) (p : ThreePerm) (h : realizes (edgeIndex s) p) :
    Function.Bijective (fixedParameter (K := K) s p h) := by
  constructor
  · intro x y he
    exact Subtype.ext (parameter_injective (congrArg (fun z : FixedFull K s => z.val.val) he))
  · intro z
    obtain ⟨x,hx⟩ := (parameter_range z.val.val).mp z.property
    have he : fixes x p := by
      apply parameter_injective
      rw [← parameter_action s p h,hx,z.val.property]
    exact ⟨⟨x,he⟩,Subtype.ext (Subtype.ext hx)⟩

theorem full_coeff_labels [Fintype K] (s : FourPerm) (p : ThreePerm)
    (h : realizes (edgeIndex s) p) :
    (invariantPolynomial K s).coeff 6 = Nat.card {x : Labels K // fixes x p} := by
  rw [invariant_coeff]
  exact Nat.card_congr (Equiv.ofBijective _ (fixedParameter_bijective s p h)).symm

#print axioms parameter_ratios
#print axioms parameter_injective
#print axioms parameter_full
#print axioms parameter_range
#print axioms parameter_action
#print axioms full_fixed_products
#print axioms fixedParameter_bijective
#print axioms full_coeff_labels

end ChebyshevLocal
