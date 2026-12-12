import OrbitHistogram

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

abbrev ThreePerm := Equiv.Perm (Fin 3)
abbrev FourPerm := Equiv.Perm Idx

def permList : Fin 6 → ThreePerm :=
  let a : ThreePerm := Equiv.swap 0 1
  let b : ThreePerm := Equiv.swap 1 2
  ![1,a,b,Equiv.swap 0 2,a*b,b*a]

def liftsList : Fin 6 → FourPerm :=
  let a : FourPerm := Equiv.swap 1 2
  let b : FourPerm := Equiv.swap 2 3
  ![1,a,b,Equiv.swap 1 3,a*b,b*a]

theorem perm_bijective : Function.Bijective permList := by
  rw [Fintype.bijective_iff_injective_and_card, Fintype.card_perm]
  have h : ∀ i j, permList i 0 = permList j 0 → permList i 1 = permList j 1 → i = j := by
    decide +kernel
  exact ⟨fun i j he => h i j (by rw [he]) (by rw [he]),by simp; decide⟩

-- The diagonal entries are unused since the four vertices are distinct.
def edgeAt (i j : Idx) : Fin 6 :=
  ![![0,0,1,2],![0,0,3,4],![1,3,0,5],![2,4,5,0]] i j

def reindex (i j k l : Idx) : Fin 6 → Fin 6 :=
  ![edgeAt i j,edgeAt i k,edgeAt i l,edgeAt j k,edgeAt j l,edgeAt k l]

def edgeIndex (s : FourPerm) := reindex (s 0) (s 1) (s 2) (s 3)
def lo : Fin 3 → Fin 6 := ![0,1,2]
def hi : Fin 3 → Fin 6 := ![5,4,3]

def realizes (p : Fin 6 → Fin 6) (s : ThreePerm) : Prop :=
  ∀ i, (p (hi i) = hi (s i) ∧ p (lo i) = lo (s i)) ∨
       (p (hi i) = lo (s i) ∧ p (lo i) = hi (s i))

instance (p : Fin 6 → Fin 6) (s : ThreePerm) : Decidable (realizes p s) := by
  unfold realizes; infer_instance

set_option maxHeartbeats 3000000 in
theorem induced_perm (s : FourPerm) : ∃ r : ThreePerm, realizes (edgeIndex s) r := by
  have h : ∀ i j k l : Idx, i ≠ j → i ≠ k → i ≠ l → j ≠ k → j ≠ l → k ≠ l →
      ∃ n, realizes (reindex i j k l) (permList n) := by decide +kernel
  obtain ⟨n,hn⟩ := h (s 0) (s 1) (s 2) (s 3)
    (s.injective.ne (by decide)) (s.injective.ne (by decide)) (s.injective.ne (by decide))
    (s.injective.ne (by decide)) (s.injective.ne (by decide)) (s.injective.ne (by decide))
  exact ⟨permList n,hn⟩

theorem lift_perm (r : ThreePerm) : ∃ s : FourPerm, realizes (edgeIndex s) r := by
  have h : ∀ i, realizes (edgeIndex (liftsList i)) (permList i) := by decide +kernel
  obtain ⟨i,rfl⟩ := perm_bijective.2 r
  exact ⟨liftsList i,h i⟩

def reindexFull (s : FourPerm) (q : AllEdges K) : AllEdges K :=
  ⟨fun i => q.val (edgeIndex s i),fun _ => q.property _⟩

def products3 (q : AllEdges K) (i : Fin 3) := coordUnit q (hi i)*coordUnit q (lo i)

theorem products_reindex (s : FourPerm) (r : ThreePerm) (h : realizes (edgeIndex s) r)
    (q : AllEdges K) : products3 (reindexFull s q) = products3 q ∘ r := by
  funext i
  apply Units.ext
  change q.val (edgeIndex s (hi i))*q.val (edgeIndex s (lo i)) =
    q.val (hi (r i))*q.val (lo (r i))
  rcases h i with ⟨ha,hb⟩ | ⟨ha,hb⟩ <;> rw [ha,hb]
  exact mul_comm _ _

def combined (q r : AllEdges K) :=
  ∃ s : FourPerm, related (reindexFull s q).val r.val

theorem units_proportional (q r : AllEdges K) (t : Kˣ) :
    proportional q.val r.val t ↔ ∀ i, products3 r i = t * products3 q i := by
  constructor
  · rintro ⟨ha,hb,hc⟩ i
    fin_cases i
    · exact Units.ext ha
    · exact Units.ext hb
    · exact Units.ext hc
  · intro he
    exact ⟨congrArg Units.val (he 0),congrArg Units.val (he 1),congrArg Units.val (he 2)⟩

theorem combined_products (q r : AllEdges K) :
    combined q r ↔ ∃ s : ThreePerm, ∃ t : Kˣ, ∀ i, products3 r i = t * products3 q (s i) := by
  constructor
  · rintro ⟨s,hs⟩
    obtain ⟨p,hp⟩ := induced_perm s
    obtain ⟨_,t,ht⟩ := (orbit_iff _ _).mp hs
    have he := (units_proportional (reindexFull s q) r t).mp ht
    rw [products_reindex s p hp] at he
    exact ⟨p,t,he⟩
  · rintro ⟨p,t,ht⟩
    obtain ⟨s,hs⟩ := lift_perm p
    refine ⟨s,(orbit_iff _ _).mpr ⟨fun i => iff_of_false (r.property i)
      ((reindexFull s q).property i),t,(units_proportional (reindexFull s q) r t).mpr ?_⟩⟩
    rw [products_reindex s p hs]
    exact ht

def normalized (v : Fin 3 → Kˣ) : Labels K := (v 0 / v 1,v 2 / v 1)
def representative (x : Labels K) : Fin 3 → Kˣ := ![x.1,1,x.2]
def relabel (s : ThreePerm) (x : Labels K) := normalized (representative x ∘ s)

theorem norm_entry (v : Fin 3 → Kˣ) (i : Fin 3) :
    representative (normalized v) i = v i / v 1 := by
  fin_cases i <;> simp [normalized,representative]

theorem normalize_permute (v : Fin 3 → Kˣ) (s : ThreePerm) :
    relabel s (normalized v) = normalized (v ∘ s) := by
  unfold relabel
  change (representative (normalized v) (s 0) / representative (normalized v) (s 1),
    representative (normalized v) (s 2) / representative (normalized v) (s 1)) = _
  simp only [norm_entry, div_div_div_cancel_right]
  rfl

theorem relabel_one (x : Labels K) : relabel 1 x = x := by
  simp [relabel,normalized,representative]

theorem relabel_mul (s t : ThreePerm) (x : Labels K) :
    relabel t (relabel s x) = relabel (s*t) x :=
  normalize_permute (representative x ∘ s) t

theorem ratio_permute (s : FourPerm) (p : ThreePerm) (h : realizes (edgeIndex s) p)
    (q : AllEdges K) : ratios (reindexFull s q) = relabel p (ratios q) := by
  change normalized (products3 (reindexFull s q)) = relabel p (normalized (products3 q))
  rw [normalize_permute, products_reindex _ _ h]

def peers (x y : Labels K) := ∃ s : ThreePerm, relabel s x = y

theorem combined_iff (q r : AllEdges K) : combined q r ↔ peers (ratios q) (ratios r) := by
  constructor
  · rintro ⟨s,hs⟩
    obtain ⟨p,hp⟩ := induced_perm s
    exact ⟨p,(ratio_permute s p hp q).symm.trans ((ratio_criterion _ _).mp hs)⟩
  · rintro ⟨p,hp⟩
    obtain ⟨s,hs⟩ := lift_perm p
    exact ⟨s,(ratio_criterion _ _).mpr ((ratio_permute s p hs q).trans hp)⟩

theorem peer_equivalence : Equivalence (peers (K := K)) := by
  refine ⟨fun x => ⟨1,relabel_one x⟩,?_,?_⟩
  · rintro x _ ⟨s,rfl⟩
    exact ⟨s⁻¹,by rw [relabel_mul,mul_inv_cancel,relabel_one]⟩
  · rintro x _ _ ⟨s,rfl⟩ ⟨t,rfl⟩
    exact ⟨s*t,(relabel_mul s t x).symm⟩

#print axioms perm_bijective
#print axioms induced_perm
#print axioms lift_perm
#print axioms products_reindex
#print axioms units_proportional
#print axioms combined_products
#print axioms norm_entry
#print axioms normalize_permute
#print axioms relabel_one
#print axioms relabel_mul
#print axioms ratio_permute
#print axioms combined_iff
#print axioms peer_equivalence

end ChebyshevLocal
