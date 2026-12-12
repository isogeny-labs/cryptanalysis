import SharedDiagonals

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h k : ThreeVertex H} {u : CubeFiber K h} {v : CubeFiber K k}
variable {S : ThroughSix u.val} {T : ThroughSix v.val}

theorem same_projected_twos (u : CubeFiber K h) (S : ThroughSix u.val)
    (v : CubeFiber K k) (T : ThroughSix v.val) (he : Subgroup.zpowers h.val = Subgroup.zpowers k.val) :
    centralTwos u S = centralTwos v T := by
  have hf : fixedDiagonal K h.val.val = fixedDiagonal K k.val.val :=
    SetLike.ext (fixed_same_projection h k he)
  ext c
  change c ∈ subCentral S.val ∧ c^2 = 1 ↔ c ∈ subCentral T.val ∧ c^2 = 1
  rw [six_central_map u S,six_central_map v T,hf]

theorem scalar_sign_mem (u : CubeFiber K h) (S : ThroughSix u.val) (r : Signs K) :
    diagonalMap H K (scalarTuple r.val) ∈ centralTwos u S := by
  refine ⟨(fixed_central_iff u S _).mpr (scalar_relabel _ _),?_⟩
  have hp : (scalarTuple r.val)^2 = 1 := by simp [scalarTuple,Prod.ext_iff,r.property]
  rw [← map_pow,hp,map_one]

def commonScalar (u : CubeFiber K h) (S : ThroughSix u.val)
    (v : CubeFiber K k) (T : ThroughSix v.val) (r : Signs K) : diagMeet u S v T :=
  ⟨_,scalar_sign_mem u S r,scalar_sign_mem v T r⟩

theorem common_scalar_bijective (u : CubeFiber K h) (S : ThroughSix u.val)
    (v : CubeFiber K k) (T : ThroughSix v.val) (hn : Subgroup.zpowers h.val ≠ Subgroup.zpowers k.val) :
    Function.Bijective (commonScalar u S v T) := by
  constructor
  · intro r s he
    have ht : scalarTuple r.val = scalarTuple s.val :=
      diagonal_injective (H := H) (congrArg Subtype.val he)
    exact Subtype.ext (congrArg Prod.fst ht)
  · rintro ⟨a,ha,hb⟩
    obtain ⟨d,rfl⟩ := (kernel_image a).mp (six_central_kernel u S _ ha.1)
    have hp : d^2 = 1 := diagonal_injective (H := H) (by rw [map_pow,ha.2,map_one])
    obtain ⟨r,rfl⟩ := shared_fixed_scalar h k hn d
      ((fixed_central_iff u S d).mp ha.1) ((fixed_central_iff v T d).mp hb.1)
    exact ⟨⟨r,congrArg Prod.fst hp⟩,rfl⟩

theorem diag_meet_order (u : CubeFiber K h) (S : ThroughSix u.val)
    (v : CubeFiber K k) (T : ThroughSix v.val) :
    Nat.card ↥(diagMeet u S v T) =
      if ringChar K = 2 then 1 else if Subgroup.zpowers h.val = Subgroup.zpowers k.val then 4 else 2 := by
  by_cases he : Subgroup.zpowers h.val = Subgroup.zpowers k.val
  · rw [diagMeet,same_projected_twos u S v T he,inf_idem,central_twos_card v T,ite_eq_left he]
  · rw [← Nat.card_congr (Equiv.ofBijective _ (common_scalar_bijective u S v T he)),
      sign_card_all,ite_eq_right he]

#print axioms commonScalar

#print axioms same_projected_twos
#print axioms scalar_sign_mem
#print axioms common_scalar_bijective
#print axioms diag_meet_order

end Effective
end ChebyshevLocal
