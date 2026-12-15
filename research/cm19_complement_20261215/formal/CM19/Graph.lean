import Init

open Lean.Grind
namespace CM19

variable {E J : Type} [IntModule E] [IntModule J]

def triple {A : Type} [IntModule A] (a : A) := a + a + a
def delta (c d : E → J) (w : E → E) (q : E) := triple (c q) - d (w q)

theorem mapTriple {A B : Type} [IntModule A] [IntModule B] (f : A → B)
    (hf : ∀ x y, f (x + y) = f x + f y) (x : A) :
    f (triple x) = triple (f x) := by
  unfold triple
  rw [hf, hf]

theorem projection (c d : E → J) (w : E → E) (f : J → E)
    (ha : ∀ x y, f (x + y) = f x + f y)
    (hs : ∀ x y, f (x - y) = f x - f y) (q : E) :
    f (delta c d w q) = triple (f (c q)) - f (d (w q)) := by
  unfold delta
  rw [hs, mapTriple f ha]

theorem retraction (c d : E → J) (w b : E → E) (r : J → E)
    (ra : ∀ x y, r (x + y) = r x + r y)
    (rs : ∀ x y, r (x - y) = r x - r y)
    (rc : ∀ x, r (c x) = x + x) (rd : ∀ x, r (d x) = b x)
    (norm : ∀ x, b (w x) = x + x + x + x + x) (q : E) :
    r (delta c d w q) = q := by
  rw [projection c d w r ra rs, rc, rd, norm]
  unfold triple
  grind only

theorem annihilation (c d : E → J) (w : E → E) (h : J → E)
    (ha : ∀ x y, h (x + y) = h x + h y)
    (hs : ∀ x y, h (x - y) = h x - h y)
    (hc : ∀ x, h (c x) = w x) (hd : ∀ x, h (d x) = triple x) (q : E) :
    h (delta c d w q) = 0 := by
  rw [projection c d w h ha hs, hc, hd]
  grind only

theorem firstProjection (c d : E → J) (w : E → E) (l : J → E)
    (la : ∀ x y, l (x + y) = l x + l y)
    (ls : ∀ x y, l (x - y) = l x - l y)
    (lc : ∀ x, l (c x) = 0) (ld : ∀ x, l (d x) = x) (q : E) :
    l (delta c d w q) = - w q := by
  rw [projection c d w l la ls, lc, ld]
  unfold triple
  grind only

#print axioms mapTriple
#print axioms projection
#print axioms retraction
#print axioms annihilation
#print axioms firstProjection
theorem graph (c d : E → J) (w b : E → E) (l r h : J → E)
    (ca : ∀ x y, c (x + y) = c x + c y) (cz : c 0 = 0)
    (ba : ∀ x y, b (x + y) = b x + b y) (bz : b 0 = 0)
    (la : ∀ x y, l (x + y) = l x + l y)
    (ls : ∀ x y, l (x - y) = l x - l y) (lz : l 0 = 0)
    (lc : ∀ x, l (c x) = 0) (ld : ∀ x, l (d x) = x)
    (ra : ∀ x y, r (x + y) = r x + r y)
    (rs : ∀ x y, r (x - y) = r x - r y) (rz : r 0 = 0)
    (rc : ∀ x, r (c x) = x + x) (rd : ∀ x, r (d x) = b x)
    (norm : ∀ x, b (w x) = x + x + x + x + x)
    (ha : ∀ x y, h (x + y) = h x + h y)
    (hs : ∀ x y, h (x - y) = h x - h y) (hz : h 0 = 0)
    (hc : ∀ x, h (c x) = w x) (hd : ∀ x, h (d x) = triple x)
    (p q : E) : d p + delta c d w q = 0 ↔ p = w q ∧ triple q = 0 := by
  constructor
  · intro z
    have left := congrArg l z
    have right := congrArg r z
    have top := congrArg h z
    rw [la, ld, firstProjection c d w l la ls lc ld, lz] at left
    rw [ra, rd, retraction c d w b r ra rs rc rd norm, rz] at right
    rw [ha, hd, annihilation c d w h ha hs hc hd, hz] at top
    have bp : triple (b p) = 0 := by
      rw [← mapTriple b ba, show triple p = 0 by grind only, bz]
    unfold triple at bp ⊢
    grind only
  · rintro ⟨rfl, tq⟩
    unfold delta
    rw [← mapTriple c ca, tq, cz]
    grind only

#print axioms graph

theorem scalarRelation (c d : E → J) (w b : E → E) (r : J → E)
    (ca : ∀ x y, c (x + y) = c x + c y) (cz : c 0 = 0)
    (da : ∀ x y, d (x + y) = d x + d y) (dz : d 0 = 0)
    (wa : ∀ x y, w (x + y) = w x + w y) (wz : w 0 = 0)
    (ra : ∀ x y, r (x + y) = r x + r y)
    (rs : ∀ x y, r (x - y) = r x - r y)
    (rc : ∀ x, r (c x) = x + x) (rd : ∀ x, r (d x) = b x)
    (norm : ∀ x, b (w x) = x + x + x + x + x) (g q : E) (n : Nat) :
    delta c d w q = n • delta c d w g ↔ q = n • g := by
  have commute : delta c d w (n • g) = n • delta c d w g := by
    induction n with
    | zero =>
      rw [NatModule.zero_nsmul, NatModule.zero_nsmul, delta, cz, wz, dz]
      unfold triple
      grind only
    | succ n ih =>
      rw [NatModule.add_one_nsmul, NatModule.add_one_nsmul, ← ih]
      unfold delta triple
      rw [ca, wa, da]
      grind only
  rw [← commute]
  exact ⟨fun eq => by
    have back := congrArg r eq
    rwa [retraction c d w b r ra rs rc rd norm, retraction c d w b r ra rs rc rd norm] at back,
    congrArg (delta c d w)⟩

#print axioms scalarRelation
end CM19
