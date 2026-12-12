import SpectrumCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

abbrev PowerPair := ℕ × ℕ

def powerValue (t : ℕ) (p : PowerPair) := p.1*t^p.2
def powersOf (L : List SizeCode) := (L.map Prod.snd).toFinset

-- Cancel the smaller power first. The two subtractions are natural subtraction.
def samePower (t : ℕ) (p q : PowerPair) :=
  p.1 * t^(p.2-q.2) = q.1 * t^(q.2-p.2)

theorem power_criterion {t : ℕ} (ht : 0 < t) (p q : PowerPair) :
    powerValue t p = powerValue t q ↔ samePower t p q := by
  have step (x y : ℕ) : x-y + min x y = x := by omega
  unfold powerValue samePower
  have step' : q.2-p.2 + min p.2 q.2 = q.2 := by omega
  conv_rhs => rw [← mul_left_inj' (pow_pos ht (min p.2 q.2)).ne']
  simp only [mul_assoc,← pow_add,step,step']

theorem exponent_separation {t : ℕ} {p q : PowerPair} (ht : 8 < t)
    (hp : p.1 ≤ 8) (hq : 0 < q.1) (he : p.2 < q.2) :
    powerValue t p < powerValue t q := by
  calc
    _ < t^p.2*t := by
      rw [powerValue,mul_comm p.1]
      exact Nat.mul_lt_mul_of_pos_left (by omega) (pow_pos (by omega) _)
    _ = t^(p.2+1) := (pow_succ _ _).symm
    _ ≤ t^q.2 := Nat.pow_le_pow_right (by omega) he
    _ ≤ _ := Nat.le_mul_of_pos_left _ hq

theorem large_power_injective {t : ℕ} (ht : 8 < t) (P : Finset PowerPair)
    (hb : ∀ p ∈ P, 0 < p.1 ∧ p.1 ≤ 8) :
    Set.InjOn (powerValue t) ↑P := by
  intro p hp q hq h
  obtain ⟨a,b⟩ := hb p hp
  obtain ⟨c,d⟩ := hb q hq
  have he : p.2 = q.2 := by
    rcases lt_trichotomy p.2 q.2 with hl|hl|hl
    · exact ((exponent_separation ht b c hl).ne h).elim
    · exact hl
    · exact ((exponent_separation ht d a hl).ne h.symm).elim
  rw [power_criterion (by omega),samePower,he] at h
  exact Prod.ext (by simpa using h) he

theorem klein_persistent :
    ∀ x ∈ kleinRows, ∀ y ∈ kleinRows, x.2 = y.2 → x.1 = y.1 := by decide +kernel

theorem matching_persistent (full : Bool) :
    ∀ x ∈ matchingRows full, ∀ y ∈ matchingRows full, x.1 < y.1 →
      (x.2 = y.2 ↔ (x = (4,4,4) ∧ y = (5,4,4)) ∨ (x = (5,2,4) ∧ y = (6,2,4))) := by
  cases full <;> decide +kernel

def extraCollision (L : List SizeCode) (t : ℕ) :=
  ∃ p ∈ powersOf L, ∃ q ∈ powersOf L, p ≠ q ∧ powerValue t p = powerValue t q

theorem extra_iff_drop (L : List SizeCode) (t : ℕ) :
    extraCollision L t ↔ ((powersOf L).image (powerValue t)).card ≠ (powersOf L).card := by
  rw [Ne,card_image_iff,extraCollision]
  constructor
  · rintro ⟨p,hp,q,hq,hn,he⟩ hi
    exact hn (hi hp hq he)
  · intro h
    by_contra hn
    apply h
    intro p hp q hq he
    by_contra hne
    exact hn ⟨p,hp,q,hq,hne,he⟩

#print axioms power_criterion
#print axioms exponent_separation
#print axioms large_power_injective
#print axioms klein_persistent
#print axioms matching_persistent
#print axioms extra_iff_drop

end ChebyshevLocal
