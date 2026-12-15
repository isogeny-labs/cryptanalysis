/-!
# Kernel-Checked NIST P-192, P-224, P-256, P-384, and P-521 Ordinary Guards & Explicit `(2,2)`-Self-Gluing Certificates

Zero-dependency, foundation-empty (`[]`), pure kernel-reduction Lean 4 (v4.36.0 core) verification across
**all five** standardized NIST prime curves (FIPS 186-5 / SP 800-186):

- **`thm15_all_five_nist_ordinary_nonspecial_guards`:** Certifies for P-192, P-224, P-256, P-384, and P-521
  that `Δ(E) ≢ 0 (mod p)`, `j(E) ≢ 0, 1728 (mod p)`, `t_E = p + 1 - n ≠ 0` (non-supersingular),
  `n ≠ p` (non-anomalous), and `n % 2 = 1` (odd order ⇒ irreducible 2-torsion cubic).
- **`thm16_nist_twist_gluing_smallest_odd_trace_divisors`:** Certifies exact Frobenius-trace divisibility
  for twist-only `(ℓ, ℓ)`-gluing (`E × E^d`): `89 ∣ t_{192}`, `17626237 ∣ t_{224}`, `113 ∣ t_{256}`,
  `1327 ∣ t_{384}`, and `3 ∣ t_{521}`.
- **`thm17_nist_mod4_and_mod3_gluing_regimes`:** Certifies `p % 4 = 3` on P-192, P-256, P-384, P-521
  (`p % 4 = 1` on P-224), and `(t_E^2 - 4 p) % 3 = 2` on P-192, P-384, P-521 (`(3,3)`-self-gluing `F_9^×`
  regime) vs `(t_E^2 - 4 p) % 3 = 0` on P-224 and P-256.
- **`thm18_p256_explicit_256bit_self_gluing_certificate`:** Foundation-empty kernel verification of the exact
  256-bit NIST P-256 (`secp256r1`) self-gluing poles `(x0_256, alpha_256)` and square-root witness `delta_256`:
  `(alpha_256 + x0_256) % p256 = b256`, `(alpha_256^2 - alpha_256 * x0_256 + x0_256^2) % p256 = 1`,
  `(delta_256^2) % p256 = (alpha_256 - x0_256) % p256`, and `(gamma_256^2) % p256 = f256(x0_256) % p256`.
- **`thm19_p192_p384_p521_explicit_self_gluing_certificates`:** Foundation-empty kernel verification of the exact
  `(x0, alpha, delta)` self-gluing certificates for 192-bit **P-192**, 384-bit **P-384**, and 521-bit **P-521**.
- **`thm20_p224_explicit_mobius_self_gluing_certificate`:** Foundation-empty kernel verification of the exact
  224-bit **P-224** (`p ≡ 1 (mod 4)`) Möbius-pair self-gluing certificate at `z0 = 9`, `z_inf = T(9)` with
  both quotient square-root witnesses `(s1_224, s2_224)`.
-/

namespace GluingConservationPureIC.NistPrimeCurvesGluingCertificates

/-! ## NIST Prime Curve Parameters (SP 800-186) -/

def p192 : Int := 6277101735386680763835789423207666416083908700390324961279
def b192 : Int := 2455155546008943817740293915197451784769108058161191238065
def n192 : Int := 6277101735386680763835789423176059013767194773182842284081

def p224 : Int := 26959946667150639794667015087019630673557916260026308143510066298881
def b224 : Int := 18958286285566608000408668544493926415504680968679321075787234672564
def n224 : Int := 26959946667150639794667015087019625940457807714424391721682722368061

def p256 : Int := 115792089210356248762697446949407573530086143415290314195533631308867097853951
def b256 : Int := 41058363725152142129326129780047268409114441015993725554835256314039467401291
def n256 : Int := 115792089210356248762697446949407573529996955224135760342422259061068512044369

def p384 : Int := 39402006196394479212279040100143613805079739270465446667948293404245721771496870329047266088258938001861606973112319
def b384 : Int := 27580193559959705877849011840389048093056905856361568521428707301988689241309860865136260764883745107765439761230575
def n384 : Int := 39402006196394479212279040100143613805079739270465446667946905279627659399113263569398956308152294913554433653942643

def p521 : Int := 6864797660130609714981900799081393217269435300143305409394463459185543183397656052122559640661454554977296311391480858037121987999716643812574028291115057151
def b521 : Int := 1093849038073734274511112390766805569936207598951683748994586394495953116150735016013708737573759623248592132296706313309438452531591012912142327488478985984
def n521 : Int := 6864797660130609714981900799081393217269435300143305409394463459185543183397655394245057746333217197532963996371363321113864768612440380340372808892707005449

/-- Programmatic ordinary non-special predicate for `y^2 = x^3 - 3 x + b` over `F_p` of order `n`:
    checks `Δ ≢ 0 (mod p)`, `j ≠ 0` (`1728 * (4 * (-3)^3) ≢ 0`), `j ≠ 1728`
    (`1728 * (4 * (-3)^3 - (4 * (-3)^3 + 27 b^2)) = -1728 * 27 b^2 ≢ 0`), `t = p + 1 - n ≠ 0` (`% p ≠ 0`),
    `n ≠ p`, and `n % 2 = 1`. -/
def isOrdinaryNonSpecialA3 (p b n : Int) : Bool :=
  let discCore := (4 * (-3 : Int) * (-3) * (-3) + 27 * b * b) % p
  let jNum0 := (1728 * 4 * (-3 : Int) * (-3) * (-3)) % p
  let jDiff1728 := (-1728 * 27 * b * b) % p
  let t := p + 1 - n
  decide (discCore ≠ 0 ∧ jNum0 ≠ 0 ∧ jDiff1728 ≠ 0 ∧ t % p ≠ 0 ∧ n ≠ p ∧ n % 2 = 1)

/-- **Theorem 15 (`thm15_all_five_nist_ordinary_nonspecial_guards`):**
    Kernel verification (`[]` zero axioms) that all five NIST prime curves (P-192, P-224, P-256, P-384, P-521)
    satisfy `Δ ≢ 0`, `j ≢ 0, 1728`, non-supersingularity, non-anomalousness, and odd group order. -/
theorem thm15_all_five_nist_ordinary_nonspecial_guards :
    isOrdinaryNonSpecialA3 p192 b192 n192 = true ∧
    isOrdinaryNonSpecialA3 p224 b224 n224 = true ∧
    isOrdinaryNonSpecialA3 p256 b256 n256 = true ∧
    isOrdinaryNonSpecialA3 p384 b384 n384 = true ∧
    isOrdinaryNonSpecialA3 p521 b521 n521 = true := by
  decide

/-- **Theorem 16 (`thm16_nist_twist_gluing_smallest_odd_trace_divisors`):**
    Kernel verification (`[]` zero axioms) of the exact odd prime divisors `ℓ ∣ t_E` governing
    twist-only `(ℓ, ℓ)`-gluing `E × E^d` across all five NIST prime curves. -/
theorem thm16_nist_twist_gluing_smallest_odd_trace_divisors :
    (p192 + 1 - n192) % 89 = 0 ∧
    (p224 + 1 - n224) % 17626237 = 0 ∧
    (p256 + 1 - n256) % 113 = 0 ∧
    (p384 + 1 - n384) % 1327 = 0 ∧
    (p521 + 1 - n521) % 3 = 0 := by
  decide

/-- **Theorem 17 (`thm17_nist_mod4_and_mod3_gluing_regimes`):**
    Kernel verification (`[]` zero axioms) of `p mod 4` (`3` on P-192/256/384/521; `1` on P-224) and
    `(t_E^2 - 4 p) mod 3` (`2` on P-192/384/521 ⇒ irreducible `F_9^×` `(3,3)`-self-gluing; `0` on P-224/256). -/
theorem thm17_nist_mod4_and_mod3_gluing_regimes :
    p192 % 4 = 3 ∧ p224 % 4 = 1 ∧ p256 % 4 = 3 ∧ p384 % 4 = 3 ∧ p521 % 4 = 3 ∧
    ((p192 + 1 - n192) * (p192 + 1 - n192) - 4 * p192) % 3 = 2 ∧
    ((p224 + 1 - n224) * (p224 + 1 - n224) - 4 * p224) % 3 = 0 ∧
    ((p256 + 1 - n256) * (p256 + 1 - n256) - 4 * p256) % 3 = 0 ∧
    ((p384 + 1 - n384) * (p384 + 1 - n384) - 4 * p384) % 3 = 2 ∧
    ((p521 + 1 - n521) * (p521 + 1 - n521) - 4 * p521) % 3 = 2 := by
  decide

/-! ## Explicit `(2,2)`-Self-Gluing Witnesses Across All Five NIST Prime Curves -/

def x0_256    : Int := 75359577092278433823730469078299345848734278675060860385205935185992303972991
def alpha_256 : Int := 81490875843229957068293107651155496090466305756223179365162952436914261282251
def delta_256 : Int := 113069005183265764714827664958202822735133121901571537574029940107755186462012
def gamma_256 : Int := 110331010001780607552946162863231325317626289644238635529079404012684620183954

/-- **Theorem 18 (`thm18_p256_explicit_256bit_self_gluing_certificate`):**
    Foundation-empty (`[]`) kernel verification of the 256-bit NIST P-256 (`secp256r1`) self-gluing curve
    `C_{EE} : Y^2 = f_{256}(X^2 + alpha_256)`: certifies the universal Möbius equations
    `alpha + x0 ≡ b256`, `alpha^2 - alpha * x0 + x0^2 ≡ 1` (hence `a ≡ -3`, `b ≡ alpha^3 + x0^3`),
    `delta_256^2 ≡ alpha_256 - x0_256 ≠ 0`, and `gamma_256^2 ≡ x0_256^3 - 3 x0_256 + b256 (mod p256)`. -/
theorem thm18_p256_explicit_256bit_self_gluing_certificate :
    (alpha_256 + x0_256) % p256 = b256 ∧
    (alpha_256 * alpha_256 - alpha_256 * x0_256 + x0_256 * x0_256) % p256 = 1 ∧
    (delta_256 * delta_256 - (alpha_256 - x0_256)) % p256 = 0 ∧
    (alpha_256 - x0_256) % p256 ≠ 0 ∧
    (gamma_256 * gamma_256 - (x0_256 * x0_256 * x0_256 - 3 * x0_256 + b256)) % p256 = 0 := by
  decide

def x0_192    : Int := 3909438099990305366167042050337289039933106634997446453096
def alpha_192 : Int := 4822819181405319215409041288067829160919910123554069746248
def delta_192 : Int := 3668314295292539434117729159882190319987189199442121311132

def x0_384    : Int := 4275320146817382531034682348709267753313676897771277292806756020724088778505386417795149598915851948515047276163640
def alpha_384 : Int := 23304873413142323346814329491679780339743228958590291228621951281264600462804474447341111165967893159250392485066935
def delta_384 : Int := 31812225668383842819662297716220256033681349388262701881710963887880939258878686134354217806409471149350360368157621

def x0_521    : Int := 5507353312576537727386474777454679651673565511603313105235667702181631872363319007480150603627140826285503181215007862298834812171637157557956894617024617077
def alpha_521 : Int := 2451293385627806262106538412393519135532077387491676053153382151499864427185072060656117774608073351940385262473179309047725628359670499166759461162569426058
def delta_521 : Int := 6642412358621232053608883981392084240788867133187041545456955705729175189362251620185978600457954261126295123820811033001513243614772022301005803846579024604

/-- **Theorem 19 (`thm19_p192_p384_p521_explicit_self_gluing_certificates`):**
    Foundation-empty (`[]`) kernel verification of the exact `(2,2)`-self-gluing certificates for
    192-bit **P-192** (`c = alpha_192`), 384-bit **P-384** (`c = x0_384`), and 521-bit **P-521** (`c = alpha_521`). -/
theorem thm19_p192_p384_p521_explicit_self_gluing_certificates :
    (alpha_192 + x0_192) % p192 = b192 ∧
    (alpha_192 * alpha_192 - alpha_192 * x0_192 + x0_192 * x0_192) % p192 = 1 ∧
    (delta_192 * delta_192 - (alpha_192 - x0_192)) % p192 = 0 ∧
    (alpha_384 + x0_384) % p384 = b384 ∧
    (alpha_384 * alpha_384 - alpha_384 * x0_384 + x0_384 * x0_384) % p384 = 1 ∧
    (delta_384 * delta_384 - (x0_384 - alpha_384)) % p384 = 0 ∧
    (alpha_521 + x0_521) % p521 = b521 ∧
    (alpha_521 * alpha_521 - alpha_521 * x0_521 + x0_521 * x0_521) % p521 = 1 ∧
    (delta_521 * delta_521 - (alpha_521 - x0_521)) % p521 = 0 := by
  decide

def x0_224    : Int := 11724497412598426342304784842383737373792390140218087523856053128148
def alpha_224 : Int := 7233788872968181658103883702110189041712290828461233551931181544416
def z0_224    : Int := 9
def zinf_224  : Int := 139195898467578245609865015246856461959765943024820228954725432184
def s1_224    : Int := 2075593803020807101039775789896346978754784623217896758018437673254
def s2_224    : Int := 2489196026659164147173579866792026227266289275396814635869608851144

/-- **Theorem 20 (`thm20_p224_explicit_mobius_self_gluing_certificate`):**
    Foundation-empty (`[]`) kernel verification of the 224-bit **NIST P-224** (`p ≡ 1 (mod 4)`) `(2,2)`-self-gluing
    certificate at `z0 = 9`, `z_inf = T(9)`: certifies `(z0 - x0) * z_inf ≡ alpha * z0 - 1 (mod p224)` and
    both untwisted elliptic-quotient square-root witnesses `s1_224^2 ≡ f(z_inf)(z_inf - z0)` and
    `s2_224^2 ≡ f(z0)(z0 - z_inf) (mod p224)`. -/
theorem thm20_p224_explicit_mobius_self_gluing_certificate :
    (alpha_224 + x0_224) % p224 = b224 ∧
    (alpha_224 * alpha_224 - alpha_224 * x0_224 + x0_224 * x0_224) % p224 = 1 ∧
    ((z0_224 - x0_224) * zinf_224 - (alpha_224 * z0_224 - 1)) % p224 = 0 ∧
    (zinf_224 - z0_224) % p224 ≠ 0 ∧
    (s1_224 * s1_224 - (zinf_224 * zinf_224 * zinf_224 - 3 * zinf_224 + b224) * (zinf_224 - z0_224)) % p224 = 0 ∧
    (s2_224 * s2_224 - (z0_224 * z0_224 * z0_224 - 3 * z0_224 + b224) * (z0_224 - zinf_224)) % p224 = 0 := by
  decide

end GluingConservationPureIC.NistPrimeCurvesGluingCertificates

#print axioms GluingConservationPureIC.NistPrimeCurvesGluingCertificates.thm15_all_five_nist_ordinary_nonspecial_guards
#print axioms GluingConservationPureIC.NistPrimeCurvesGluingCertificates.thm16_nist_twist_gluing_smallest_odd_trace_divisors
#print axioms GluingConservationPureIC.NistPrimeCurvesGluingCertificates.thm17_nist_mod4_and_mod3_gluing_regimes
#print axioms GluingConservationPureIC.NistPrimeCurvesGluingCertificates.thm18_p256_explicit_256bit_self_gluing_certificate
#print axioms GluingConservationPureIC.NistPrimeCurvesGluingCertificates.thm19_p192_p384_p521_explicit_self_gluing_certificates
#print axioms GluingConservationPureIC.NistPrimeCurvesGluingCertificates.thm20_p224_explicit_mobius_self_gluing_certificate
