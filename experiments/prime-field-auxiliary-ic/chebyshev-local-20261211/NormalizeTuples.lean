import SizeProjections

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

variable {H : Subgroup FourPerm}

abbrev NormalTuples (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {p : GroupTuples H K // p.2.2 0 = 1}

def tupleAction (p : GroupTuples H K) := applyTuple (liftTuple p)

-- Multiply all four vertex scales by c and compensate at the common scale.
def shiftTuple (p : GroupTuples H K) (c : Kˣ) : GroupTuples H K :=
  (p.1,p.2.1 * (c^2)⁻¹,fun i => p.2.2 i * c)

theorem post_scalar (p : GroupTuples H K) (c : Kˣ) :
    postSubgroup p (scalarTuple H c) = shiftTuple p c := by
  change (1*p.1,_) = _
  rw [one_mul]
  rfl

theorem shift_action (p : GroupTuples H K) (c : Kˣ) :
    tupleAction (shiftTuple p c) = tupleAction p := by
  rw [← post_scalar]
  funext q
  rw [tupleAction,subgroup_apply]
  exact congrArg (tupleAction p) (central_trivial c q)

theorem shift_one (p : GroupTuples H K) : shiftTuple p 1 = p := by
  simp [shiftTuple]

theorem shift_mul (p : GroupTuples H K) (c d : Kˣ) :
    shiftTuple (shiftTuple p c) d = shiftTuple p (c*d) := by
  simp [shiftTuple,mul_pow,mul_assoc]
  exact mul_comm _ _

def normalizeTuple (p : GroupTuples H K) : NormalTuples H K :=
  ⟨shiftTuple p (p.2.2 0)⁻¹,mul_inv_cancel _⟩

theorem normal_action (p : GroupTuples H K) :
    tupleAction (normalizeTuple p).val = tupleAction p := shift_action p _

theorem normal_fixed (p : NormalTuples H K) : normalizeTuple p.val = p := by
  apply Subtype.ext
  change shiftTuple p.val (p.val.2.2 0)⁻¹ = p.val
  rw [p.property,inv_one,shift_one]

theorem normalize_shift (p : GroupTuples H K) (c : Kˣ) :
    normalizeTuple (shiftTuple p c) = normalizeTuple p := by
  apply Subtype.ext
  change shiftTuple (shiftTuple p c) (p.2.2 0*c)⁻¹ = shiftTuple p _
  rw [shift_mul,mul_inv_rev,← mul_assoc,mul_inv_cancel,one_mul]

def tupleCoordinates (H : Subgroup FourPerm) (K : Type*) [Field K] :
    GroupTuples H K ≃ NormalTuples H K × Kˣ where
  toFun p := (normalizeTuple p,p.2.2 0)
  invFun z := shiftTuple z.1.val z.2
  left_inv p := by
    change shiftTuple (shiftTuple p (p.2.2 0)⁻¹) (p.2.2 0) = p
    rw [shift_mul,inv_mul_cancel,shift_one]
  right_inv z := by
    apply Prod.ext
    · exact (normalize_shift z.1.val z.2).trans (normal_fixed _)
    · change z.1.val.2.2 0*z.2 = z.2
      rw [z.1.property,one_mul]

theorem action_eq_shift (p r : GroupTuples H K) :
    tupleAction p = tupleAction r ↔ ∃ c : Kˣ, r = shiftTuple p c := by
  constructor
  · intro he
    obtain ⟨h,rfl⟩ := (postSubgroup p).surjective r
    have hk : subgroupKernel h := by
      intro q
      apply applyTuple_injective (liftTuple p)
      rw [← subgroup_apply]
      exact congrFun he.symm q
    obtain ⟨c,rfl⟩ := (subgroup_kernel_iff h).mp hk
    exact ⟨c,post_scalar p c⟩
  · rintro ⟨c,rfl⟩
    exact (shift_action p c).symm

theorem action_eq_normal (p r : GroupTuples H K) :
    tupleAction p = tupleAction r ↔ normalizeTuple p = normalizeTuple r := by
  constructor
  · intro h
    obtain ⟨c,rfl⟩ := (action_eq_shift p r).mp h
    exact (normalize_shift p c).symm
  · intro h
    rw [← normal_action p,← normal_action r,h]

theorem normal_faithful :
    Function.Injective (fun p : NormalTuples H K => tupleAction p.val) := by
  intro p r he
  simpa only [normal_fixed] using (action_eq_normal p.val r.val).mp he

#print axioms post_scalar
#print axioms shift_action
#print axioms shift_one
#print axioms shift_mul
#print axioms normal_action
#print axioms normal_fixed
#print axioms normalize_shift
#print axioms action_eq_shift
#print axioms action_eq_normal
#print axioms normal_faithful

end ChebyshevLocal
