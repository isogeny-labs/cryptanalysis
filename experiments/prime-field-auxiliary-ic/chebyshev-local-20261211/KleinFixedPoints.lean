import RefinementCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

theorem reflect_rotate (a : KleinClasses K) :
    reflectKlein (rotateKlein a) = rotateKlein (rotateKlein (reflectKlein a)) := by
  simpa only [reflect_involution] using reflect_conjugates (reflectKlein a)

theorem reflect_rotate_twice (a : KleinClasses K) :
    reflectKlein (rotateKlein (rotateKlein a)) = rotateKlein (reflectKlein a) := by
  rw [reflect_rotate,reflect_rotate,rotate_klein_cube]

theorem flip_single (a : EvenClasses K) :
    parityCount (forgetEven a) = 1 ↔ oddFlip a = a := by
  rw [parity_count]
  split <;> simp_all

theorem rotation_single (a : KleinClasses K) :
    kleinMultiplicity (forgetKlein a) = 1 ↔ rotateKlein a = a := by
  rw [klein_multiplicity]
  split <;> simp_all

theorem reflection_single (a : KleinClasses K) (h : reflectKlein a = a) :
    parityCount (forgetAll a) = 1 := by
  apply (flip_single _).mpr
  rw [← reflect_forget,h]

theorem reflection_exists (z : JointClasses K) (h : parityCount z = 1) :
    ∃ a, reflectKlein a = a ∧ forgetAll a = z := by
  obtain ⟨x,rfl⟩ := forget_surjective z
  obtain ⟨a,rfl⟩ := forget_klein_surjective x
  have he : forgetKlein (reflectKlein a) = forgetKlein a := by
    rw [reflect_forget,(flip_single _).mp h]
  rcases (klein_fiber_iff _ _).mp he with hs|hs|hs
  · exact ⟨a,hs,rfl⟩
  · exact ⟨rotateKlein (rotateKlein a),by rw [reflect_rotate_twice,hs],
      by rw [forgetAll,rotate_klein_forget,rotate_klein_forget]⟩
  · exact ⟨rotateKlein a,by rw [reflect_rotate,hs,rotate_klein_cube],
      by rw [forgetAll,rotate_klein_forget]⟩

theorem reflection_unique {a b : KleinClasses K} (ha : reflectKlein a = a)
    (hb : reflectKlein b = b) (he : forgetAll b = forgetAll a) : b = a := by
  have hf := (flip_single _).mp (reflection_single a ha)
  have hg := (forget_fiber_iff (forgetKlein a) (forgetKlein b)).mp he
  rw [hf,or_self] at hg
  rcases (klein_fiber_iff _ _).mp hg with h|h|h
  · exact h
  · rw [h,reflect_rotate,ha] at hb
    by_cases hn : rotateKlein a = a
    · exact h.trans hn
    · exact ((rotate_distinct a hn).2 hb).elim
  · rw [h,reflect_rotate_twice,ha] at hb
    by_cases hn : rotateKlein a = a
    · simpa only [hn] using h
    · exact ((rotate_distinct a hn).2 hb.symm).elim

theorem unique_tally {X : Type*} (P : X → Prop) (a : X) (ha : P a)
    (hu : ∀ b, P b → b = a) : Nat.card {b // P b} = 1 := by
  let e : {b // P b} ≃ Unit := {
    toFun := fun _ => ()
    invFun := fun _ => ⟨a,ha⟩
    left_inv := fun b => Subtype.ext (hu b.val b.property).symm
    right_inv := fun _ => rfl }
  simp [Nat.card_congr e]

def fixedOver (P : KleinClasses K → Prop) (z : JointClasses K) :=
  Nat.card {a // P a ∧ forgetAll a = z}

def byRotation (a : KleinClasses K) := rotateKlein a = a
def byReflection (a : KleinClasses K) := reflectKlein a = a
def byBoth (a : KleinClasses K) := byRotation a ∧ byReflection a

theorem reflection_count (z : JointClasses K) :
    fixedOver byReflection z = if parityCount z = 1 then 1 else 0 := by
  split
  next h =>
    obtain ⟨a,ha,hz⟩ := reflection_exists z h
    exact unique_tally _ a ⟨ha,hz⟩ (fun _ hb =>
      reflection_unique ha hb.1 (hb.2.trans hz.symm))
  next h =>
    have : IsEmpty {a // byReflection a ∧ forgetAll a = z} := by
      constructor
      rintro ⟨a,ha,rfl⟩
      exact h (reflection_single a ha)
    simp [fixedOver]

#print axioms reflect_rotate
#print axioms reflect_rotate_twice
#print axioms flip_single
#print axioms rotation_single
#print axioms reflection_single
#print axioms reflection_exists
#print axioms reflection_unique
#print axioms unique_tally
#print axioms reflection_count

end ChebyshevLocal
