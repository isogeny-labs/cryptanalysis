import CM19.Graph

open Lean.Grind
namespace CM19
variable {E J : Type} [IntModule E] [IntModule J]

-- The adjoint of delta, expanded in terms of the original maps.
def dualDelta (r h : J → E) (b : E → E) (x : J) := triple (r x) - b (h x)

theorem mixedInverse (d c : E → J) (l r h : J → E) (b w : E → E)
    (la : ∀ x y, l (x+y) = l x + l y)
    (ld : ∀ x, l (d x) = x) (lc : ∀ x, l (c x) = 0)
    (ra : ∀ x y, r (x+y) = r x + r y)
    (rd : ∀ x, r (d x) = b x) (rc : ∀ x, r (c x) = x+x)
    (ha : ∀ x y, h (x+y) = h x + h y)
    (hd : ∀ x, h (d x) = triple x) (hc : ∀ x, h (c x) = w x)
    (ba : ∀ x y, b (x+y) = b x + b y)
    (norm : ∀ x, b (w x) = x+x+x+x+x) (p q : E) :
    (l (d p + c q), dualDelta r h b (d p + c q)) = (p,q) := by
  unfold dualDelta
  rw [la, ld, lc, ra, rd, rc, ha, hd, hc, ba, mapTriple b ba, norm]
  unfold triple
  apply Prod.ext <;> simp only <;> grind only

theorem triangularChange (d c : E → J) (w : E → E)
    (ds : ∀ x y, d (x-y) = d x - d y)
    (ca : ∀ x y, c (x+y) = c x + c y) (p q : E) :
    d p + delta c d w q = d (p-w q) + c (triple q) := by
  rw [ds, mapTriple c ca, delta]
  grind only

-- No group or torsion assumption is needed for this last implication.
omit [IntModule E] in
theorem mixedRecompose (d c : E → J) (l k : J → E)
    (left : ∀ p q, (l (d p+c q), k (d p+c q)) = (p,q))
    (onto : ∀ x, ∃ p q, d p+c q = x) (x : J) :
    d (l x) + c (k x) = x := by
  obtain ⟨p,q,rfl⟩ := onto x
  have eq := left p q
  have a := congrArg Prod.fst eq
  have b := congrArg Prod.snd eq
  change l (d p+c q) = p at a
  change k (d p+c q) = q at b
  rw [a,b]

#print axioms mixedInverse
#print axioms triangularChange
#print axioms mixedRecompose
end CM19
