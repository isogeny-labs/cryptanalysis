import ClassDistributions

open ChebyshevLocal

-- Every orbit size is a width times t^e, where e ≤ 4 by peak_mask_facts.
-- Different widths and exponents may coincide numerically.
def printBins (Q order : ℕ) (name : String) (vectors classes : ℕ → ℕ → ℕ → ℕ → ℕ) :
    IO Unit := do
  let t := Q-1
  let sizes := ((List.range 5).flatMap fun e => [1,2,4,8].map (· * t^e)).eraseDups
  let mut total := 0
  let mut orbits := 0
  let mut bins := 0
  for n in [0:7] do
    for s in sizes do
      let f := order*t^5/s
      let v := vectors Q n s f
      let c := classes Q n s f
      if v != c*s then throw (IO.userError "nonintegral class count")
      if v > 0 then
        IO.println s!"bin {Q} {name} {n} {s} {f} {v} {c}"
        total := total + v
        orbits := orbits + c
        bins := bins + 1
  if total != Q^6 then throw (IO.userError "incomplete distribution")
  IO.println s!"total {Q} {name} {bins} {total} {orbits}"

def main : IO Unit := do
  for Q in [2,3,4,5,7,9] do
    printBins Q 4 "klein" kleinVectorBin kleinClassBin
    printBins Q 8 "matching" matchingVectorBin matchingClassBin
