import ECSolve.Shortcut
import ECSolve.PrimaryExamples

/-!
A command-line adapter for Zhang's December 16 Lean solver. It uses the
upstream finite-field presentation and the verified short-scan fallback.
The earlier sphere-sum reference lives in the accompanying Rust example.

Run with `lean --run CertifiedReplay.lean P A B PX PY QX QY` and a
LEAN_PATH containing the built upstream source and its pinned Mathlib.
Use `--no-shortcut` on the smallest preset if replaying the ordinary
algorithm without its verified short scan.
-/

open ECSolve ECSolve.Primary WeierstrassCurve

private def sample (name : String) : Option CurveInput :=
  match name with
  | "identity" => some CurveInput.shortest
  | "binary" => Examples.binary
  | "absent" => Examples.noSolution
  | "anomalous" => Examples.anomalous
  | "extension25" => Examples.power25
  | "extension27" => Examples.mixed30
  | _ => none

private def primeInput (args : List String) : Except String CurveInput := do
  let some [p,a,b,px,py,qx,qy] := args.mapM String.toNat?
    | throw "expected P A B PX PY QX QY as nonnegative decimal integers"
  if p > 1000000 then throw "this adapter uses trial-division primality for toy inputs"
  if !([a,b,px,py,qx,qy].all (· < p)) then throw "noncanonical coordinate or coefficient"
  if h : p.Prime then
    letI : Fact p.Prime := ⟨h⟩
    let field := Presentation.linear p
    let e (x : Nat) : field.K := Examples.element field [x]
    let curve : Affine field.K := ⟨0,0,0,e a,e b⟩
    match Examples.input? field curve (some (e px,e py)) (some (e qx,e qy)) with
    | some d => return d
    | none => throw "singular curve or off-curve point"
  else
    throw "P must be prime"

private def request (args : List String) : Except String CurveInput :=
  match args with
  | [name] =>
    match sample name with
    | some d => .ok d
    | none => .error "unknown preset"
  | _ => primeInput args

def main (args : List String) : IO UInt32 := do
  if let ["--pool", raw] := args then
    match raw.toNat? with
    | some q =>
      if q < 2 then
        IO.eprintln "expected a field size of at least two"
        return 2
      let table := ECSolve.Bounds.tableSize q
      IO.println s!"field-order bits {q.size}, pool-bound bits {table.size}, fast branch {decide (table ≤ q)}"
      return 0
    | none =>
      IO.eprintln "expected a decimal field size"
      return 2
  let (useShortcut, args) :=
    match args with
    | "--no-shortcut" :: tail => (false, tail)
    | _ => (true, args)
  match request args with
  | .error msg =>
    IO.eprintln msg
    return 2
  | .ok d =>
    let (order, answer) := if useShortcut then Shortcut.run d else Algorithm.run d
    IO.println s!"order {order}, logarithm {answer}"
    return 0
