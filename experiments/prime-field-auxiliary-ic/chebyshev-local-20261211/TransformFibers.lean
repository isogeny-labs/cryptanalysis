import NormalizeTuples

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

variable {H : Subgroup FourPerm}

abbrev TransformMaps (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  ↥(Set.range (tupleAction (H := H) (K := K)))

def normalToMap (p : NormalTuples H K) : TransformMaps H K :=
  ⟨tupleAction p.val,p.val,rfl⟩

theorem normal_to_map_bijective :
    Function.Bijective (normalToMap (H := H) (K := K)) := by
  constructor
  · intro p r he
    exact normal_faithful (congrArg Subtype.val he)
  · rintro ⟨_,p,rfl⟩
    exact ⟨normalizeTuple p,Subtype.ext (normal_action p)⟩

def normalMapEquiv (H : Subgroup FourPerm) (K : Type*) [Field K] :
    NormalTuples H K ≃ TransformMaps H K :=
  Equiv.ofBijective _ normal_to_map_bijective

abbrev RawTransport (H : Subgroup FourPerm) (q r : Six K) :=
  {p : GroupTuples H K // tupleAction p q = r}

abbrev NormalTransport (H : Subgroup FourPerm) (q r : Six K) :=
  {p : NormalTuples H K // tupleAction p.val q = r}

abbrev MapTransport (H : Subgroup FourPerm) (q r : Six K) :=
  {F : TransformMaps H K // F.val q = r}

def transportCoordinates (H : Subgroup FourPerm) (q r : Six K) :
    RawTransport H q r ≃ NormalTransport H q r × Kˣ where
  toFun p := (⟨normalizeTuple p.val,(congrFun (normal_action p.val) q).trans p.property⟩,
    p.val.2.2 0)
  invFun z := ⟨shiftTuple z.1.val.val z.2,
    (congrFun (shift_action z.1.val.val z.2) q).trans z.1.property⟩
  left_inv p := Subtype.ext ((tupleCoordinates H K).left_inv p.val)
  right_inv z := by
    have he := (tupleCoordinates H K).right_inv (z.1.val,z.2)
    have h2 := congrArg Prod.snd he
    exact Prod.ext (Subtype.ext (congrArg Prod.fst he)) h2

def normalTransportEquiv (H : Subgroup FourPerm) (q r : Six K) :
    NormalTransport H q r ≃ MapTransport H q r :=
  Equiv.subtypeEquiv (normalMapEquiv H K) (fun _ => Iff.rfl)

def rawMapCoordinates (H : Subgroup FourPerm) (q r : Six K) :
    RawTransport H q r ≃ MapTransport H q r × Kˣ :=
  (transportCoordinates H q r).trans
    (Equiv.prodCongr (normalTransportEquiv H q r) (Equiv.refl _))

def effectiveFixers (H : Subgroup FourPerm) (q : Six K) :=
  Nat.card (MapTransport H q q)

variable [Fintype K]

theorem normal_tuple_count (H : Subgroup FourPerm) :
    Nat.card (NormalTuples H K) = Fintype.card ↥H * (Fintype.card K-1)^4 := by
  have ht : 0 < Fintype.card K-1 := Nat.sub_pos_of_lt Fintype.one_lt_card
  have he := Nat.card_congr (tupleCoordinates H K)
  conv_rhs at he => rw [Nat.card_prod,Nat.card_units,Nat.card_eq_fintype_card (α := K)]
  apply Nat.eq_of_mul_eq_mul_right ht
  rw [← he,Nat.card_eq_fintype_card]
  simp [GroupTuples,Scales,Four,Idx,Fintype.card_units]
  ring

theorem distinct_map_count (H : Subgroup FourPerm) :
    Nat.card (TransformMaps H K) = Fintype.card ↥H * (Fintype.card K-1)^4 :=
  (Nat.card_congr (normalMapEquiv H K)).symm.trans (normal_tuple_count H)

theorem transport_count (H : Subgroup FourPerm) (q r : Six K) :
    Nat.card (RawTransport H q r) = Nat.card (MapTransport H q r) * (Fintype.card K-1) := by
  rw [Nat.card_congr (rawMapCoordinates H q r),Nat.card_prod,Nat.card_units,
    Nat.card_eq_fintype_card (α := K)]

theorem effective_factor (H : Subgroup FourPerm) (q : Six K) :
    groupFixers H q = effectiveFixers H q * (Fintype.card K-1) :=
  transport_count H q q

#print axioms normal_to_map_bijective
#print axioms normal_tuple_count
#print axioms distinct_map_count
#print axioms transport_count
#print axioms effective_factor

end ChebyshevLocal
