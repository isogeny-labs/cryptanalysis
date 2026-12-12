import EdgeRelabel

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

-- In edge order 01,02,03,12,13,23. The first eight types have at most
-- one complete opposite pair. The cycle and diamond have two.
def graphBits : Fin 11 → Pattern6 :=
  ![(false,false,false,false,false,false), -- empty
    (true,false,false,false,false,false),  -- edge
    (true,true,false,false,false,false),   -- adjacent edges
    (true,false,false,false,false,true),   -- matching
    (true,true,true,false,false,false),    -- star
    (true,true,false,true,false,false),    -- triangle
    (true,true,false,false,false,true),    -- path
    (true,true,true,false,false,true),     -- triangle with pendant edge
    (true,true,false,false,true,true),     -- cycle
    (true,true,true,false,true,true),      -- diamond
    (true,true,true,true,true,true)]

def graphWeight : Fin 11 → ℕ := ![0,1,2,2,3,3,3,4,4,5,6]

def shape (w : Pattern6) : Fin 11 :=
  let (a,b,c,d,e,f) := w
  let m := (a && f).toNat + (b && e).toNat + (c && d).toNat
  let star := (a && b && c) || (a && d && e) || (b && d && f) || (c && e && f)
  match a.toNat+b.toNat+c.toNat+d.toNat+e.toNat+f.toNat with
  | 0 => 0
  | 1 => 1
  | 2 => if m = 0 then 2 else 3
  | 3 => if m = 1 then 6 else if star then 4 else 5
  | 4 => if m = 2 then 8 else 7
  | 5 => 9
  | _ => 10

def tuple6 (p : Six Bool) : Pattern6 := (p 0,p 1,p 2,p 3,p 4,p 5)

def moveBits (p : Fin 6 → Fin 6) (w : Pattern6) := tuple6 (edgeMask w ∘ p)

def distinct4 (i j k l : Idx) : Prop :=
  i ≠ j ∧ i ≠ k ∧ i ≠ l ∧ j ≠ k ∧ j ≠ l ∧ k ≠ l

instance (i j k l : Idx) : Decidable (distinct4 i j k l) := by
  unfold distinct4; infer_instance

theorem distinct_perm (s : FourPerm) : distinct4 (s 0) (s 1) (s 2) (s 3) := by
  unfold distinct4
  simp

theorem perm_of_distinct {i j k l : Idx} (h : distinct4 i j k l) :
    ∃ s : FourPerm, edgeIndex s = reindex i j k l := by
  let f : Idx → Idx := ![i,j,k,l]
  have hi : Function.Injective f := by
    intro a b he
    unfold distinct4 at h
    fin_cases a <;> fin_cases b <;> simp [f] at he ⊢ <;> grind
  exact ⟨Equiv.ofBijective f ((Finite.injective_iff_bijective).mp hi),rfl⟩

set_option maxHeartbeats 12000000 in
theorem normalize_graph (w : Pattern6) :
    ∃ s : FourPerm, moveBits (edgeIndex s) w = graphBits (shape w) := by
  have h : ∀ a b c d e f : Bool, ∃ i j k l : Idx, distinct4 i j k l ∧
      moveBits (reindex i j k l) (a,b,c,d,e,f) = graphBits (shape (a,b,c,d,e,f)) := by
    decide +kernel
  obtain ⟨a,b,c,d,e,f⟩ := w
  obtain ⟨i,j,k,l,hd,he⟩ := h a b c d e f
  obtain ⟨s,hs⟩ := perm_of_distinct hd
  exact ⟨s,by rw [hs]; exact he⟩

set_option maxHeartbeats 6000000 in
theorem shape_canonical (s : FourPerm) (n : Fin 11) :
    shape (moveBits (edgeIndex s) (graphBits n)) = n := by
  have h : ∀ m : Fin 11, ∀ i j k l : Idx, distinct4 i j k l →
      shape (moveBits (reindex i j k l) (graphBits m)) = m := by decide +kernel
  exact h n _ _ _ _ (distinct_perm s)

theorem shape_graph (n : Fin 11) : shape (graphBits n) = n := by
  revert n; decide +kernel

theorem shape_weight (w : Pattern6) :
    (bitSet w).card = graphWeight (shape w) := by
  obtain ⟨a,b,c,d,e,f⟩ := w
  refine (mask_data a b c d e f).1.trans ?_
  revert a b c d e f; decide +kernel

variable [DecidableEq K]

def vectorBits (q : Six K) := maskEquiv.symm (positions q)
def vectorShape (q : Six K) := shape (vectorBits q)

theorem bits_set (q : Six K) : bitSet (vectorBits q) = positions q :=
  maskEquiv.apply_symm_apply _

theorem bits_iff (q : Six K) (w : Pattern6) :
    vectorBits q = w ↔ positions q = bitSet w :=
  maskEquiv.symm_apply_eq

theorem mask_value (q : Six K) (i : Fin 6) :
    edgeMask (vectorBits q) i = true ↔ q i ≠ 0 := by
  rw [← bitSet_mem,bits_set]
  simp [positions]

theorem bits_perm (s : FourPerm) (q : Six K) :
    vectorBits (permSix s q) = moveBits (edgeIndex s) (vectorBits q) := by
  apply maskEquiv.injective
  change bitSet _ = bitSet _
  ext i
  rw [bitSet_mem,bitSet_mem,mask_value]
  have he : ∀ p : Six Bool, edgeMask (tuple6 p) i = p i := by
    intro p; fin_cases i <;> rfl
  rw [moveBits,he,Function.comp_apply,mask_value]
  rfl

theorem canonical_vector (q : Six K) :
    ∃ s : FourPerm, vectorBits (permSix s q) = graphBits (vectorShape q) := by
  obtain ⟨s,h⟩ := normalize_graph (vectorBits q)
  exact ⟨s,by rw [bits_perm]; exact h⟩

theorem vector_shape_perm (s : FourPerm) (q : Six K) :
    vectorShape (permSix s q) = vectorShape q := by
  obtain ⟨u,h⟩ := canonical_vector q
  have he : permSix (u⁻¹*s) (permSix u q) = permSix s q := by
    rw [permSix_mul,mul_inv_cancel_left]
  rw [← he]
  unfold vectorShape
  rw [bits_perm,h,shape_canonical]
  rfl

theorem class_shape_eq {q r : Six K} (h : jointClass q = jointClass r) :
    vectorShape q = vectorShape r := by
  obtain ⟨s,hr⟩ := (joint_eq _ _).mp h
  rw [← vector_shape_perm s q]
  unfold vectorShape vectorBits
  rw [related_support hr]

def classShape : JointClasses K → Fin 11 :=
  Quotient.lift vectorShape (fun _ _ h => class_shape_eq ((joint_eq _ _).mpr h))

def classWeight (z : JointClasses K) := graphWeight (classShape z)

theorem weight_mk (q : Six K) : classWeight (jointClass q) = (positions q).card := by
  exact (shape_weight (vectorBits q)).symm.trans (congrArg card (bits_set q))

#print axioms distinct_perm
#print axioms perm_of_distinct
#print axioms normalize_graph
#print axioms shape_canonical
#print axioms shape_graph
#print axioms shape_weight
#print axioms bits_set
#print axioms bits_iff
#print axioms mask_value
#print axioms bits_perm
#print axioms canonical_vector
#print axioms vector_shape_perm
#print axioms class_shape_eq
#print axioms weight_mk

end ChebyshevLocal
