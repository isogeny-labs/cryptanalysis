#!/usr/bin/env python3
"""Generate the editable explanatory SVG from retained outcomes (presentation only)."""
from __future__ import annotations

import html
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
CELL = ROOT / "evidence" / "native-cell.json"
OUT = ROOT / "REPORT.svg"


def esc(value: object) -> str:
    return html.escape(str(value), quote=True)


def main() -> None:
    if CELL.exists():
        cell = json.loads(CELL.read_text())
    else:
        rho_only = json.loads((ROOT / "evidence" / "rho-only.json").read_text())
        cell = {
            "complete": False,
            "native_source": {
                "meter_steps": "unknown (censored)",
                "recursive_calls": "unknown",
                "contractions": "unknown",
                "functional_assignments": "unknown",
            },
            "rho_neg_v2": rho_only["rho_neg_v2"],
            "rho_over_native_meter_ratio": None,
        }
    native = cell["native_source"]
    rho = cell["rho_neg_v2"]
    complete = cell["complete"]
    status = "COMPLETE (forced toy cell)" if complete else "INCOMPLETE / UNKNOWN"
    status_color = "#166534" if complete else "#b45309"
    native_steps = native["meter_steps"]
    rho_steps = rho["meter_steps"]
    ratio = cell["rho_over_native_meter_ratio"]
    ratio_text = "null" if ratio is None else f"{ratio:.6g}"
    panel_path = ROOT / "evidence" / "rho-panel.json"
    if panel_path.exists():
        panel = json.loads(panel_path.read_text())
        verified = sum(1 for row in panel["rows"] if row["verified"])
        panel_text = f"rho seed panel: {verified}/5 verified; every row retained"
    else:
        panel_text = "rho seed panel: censored after 31296.254 s; no output rows"
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="1400" height="900" viewBox="0 0 1400 900">
  <title>Fixed-m tensor successor proof and execution boundaries</title>
  <desc>Conditional Lean bridges, open analytic and sparse-cost inputs, and an explicitly non-source-admitted forced native-source toy cell paired with rho.negation_v2. All results are pcc unverified.</desc>
  <defs>
    <marker id="arrow" markerWidth="10" markerHeight="10" refX="9" refY="3" orient="auto"><path d="M0,0 L10,3 L0,6 Z" fill="#475569"/></marker>
    <style>
      .title {{ font: 700 28px sans-serif; fill: #0f172a; }}
      .head {{ font: 700 19px sans-serif; fill: #0f172a; }}
      .text {{ font: 15px sans-serif; fill: #1e293b; }}
      .small {{ font: 13px sans-serif; fill: #334155; }}
      .box {{ fill: #f8fafc; stroke: #64748b; stroke-width: 1.5; rx: 14; }}
      .pass {{ fill: #ecfdf5; stroke: #059669; stroke-width: 2; rx: 14; }}
      .open {{ fill: #fff7ed; stroke: #d97706; stroke-width: 2; rx: 14; }}
      .forced {{ fill: #eff6ff; stroke: #2563eb; stroke-width: 2; rx: 14; }}
      .arrow {{ stroke: #475569; stroke-width: 2; fill: none; marker-end: url(#arrow); }}
    </style>
  </defs>
  <rect width="1400" height="900" fill="#ffffff"/>
  <text x="40" y="48" class="title">Fixed-m tensor successor: what is discharged, and what is not</text>
  <text x="40" y="76" class="small">All results [pcc:unverified] · no complete practical ECDLP or source-asymptotic claim</text>

  <rect x="40" y="110" width="410" height="250" class="pass"/>
  <text x="65" y="145" class="head">F1 · nondegeneracy bridges</text>
  <text x="65" y="178" class="text">Lean exit 0; standard axioms only</text>
  <text x="65" y="208" class="text">✓ inverse-square fibres ≤ 2</text>
  <text x="65" y="236" class="text">✓ polynomial roots ⇒ DilationNondeg</text>
  <text x="65" y="264" class="text">✓ radical-field / torsion algebra</text>
  <text x="65" y="304" class="small">Witness polynomials are still assumed.</text>
  <text x="65" y="328" class="small">General SemaevNondeg remains open.</text>

  <rect x="495" y="110" width="410" height="250" class="pass"/>
  <text x="520" y="145" class="head">F2 · FactorBaseVar bridge</text>
  <text x="520" y="178" class="text">Lean exit 0; standard axioms only</text>
  <text x="520" y="208" class="text">✓ fb deviation = character sum</text>
  <text x="520" y="236" class="text">✓ FactorBaseVar ↔ CharacterVariance</text>
  <text x="520" y="264" class="text">✓ ordered-pair budget expansion</text>
  <text x="520" y="304" class="small">Ordinary-pair Weil bound remains input.</text>
  <text x="520" y="328" class="small">The numerical budget remains explicit.</text>

  <rect x="950" y="110" width="410" height="250" class="open"/>
  <text x="975" y="145" class="head">Still open · full reduction</text>
  <text x="975" y="180" class="text">• Semaev construction / nonvanishing</text>
  <text x="975" y="210" class="text">• Weil ordinary-pair estimate</text>
  <text x="975" y="240" class="text">• Schoof order + factoring cost</text>
  <text x="975" y="270" class="text">• sparse solver existence / success</text>
  <text x="975" y="300" class="text">• priced sparse-LA theorem</text>
  <text x="975" y="330" class="small">L114 algebra ≠ a priced sparse solver.</text>

  <path d="M245 360 L245 405 L700 405 L700 435" class="arrow"/>
  <path d="M700 360 L700 435" class="arrow"/>
  <path d="M1155 360 L1155 405 L700 405" class="arrow"/>

  <rect x="190" y="435" width="1020" height="100" class="open"/>
  <text x="220" y="472" class="head">No new source-admitted root_u &gt; 0 regime</text>
  <text x="220" y="503" class="text">usize lambda ≤ 64, while source root_u = lambda / 131072; forced parameters bypass admission.</text>

  <path d="M700 535 L700 570" class="arrow"/>
  <rect x="100" y="570" width="1200" height="245" class="forced"/>
  <text x="130" y="608" class="head">N1 · forced native-source cell (non-source-admitted)</text>
  <text x="130" y="640" class="text">F₅, order 7, G=(0,1), Q=(3,3) · active u=1 root, exact direct children · native-width not run</text>
  <text x="130" y="675" class="text" fill="{status_color}">{esc(status)}</text>
  <text x="130" y="710" class="text">native-meter/v1: native={esc(native_steps)} · rho.negation_v2={esc(rho_steps)} · rho/native={esc(ratio_text)}</text>
  <text x="130" y="742" class="text">recursive calls={esc(native['recursive_calls'])} · contractions={esc(native['contractions'])} · functional assignments={esc(native['functional_assignments'])}</text>
  <text x="130" y="774" class="small">Instrumented calls only; not complete bit-level pricing, calibrated GAE, scaling or wall-time evidence.</text>
  <text x="130" y="798" class="small">Same target and coordinates-only native Curve arithmetic; {esc(panel_text)}.</text>

  <text x="40" y="860" class="small">Sources: fast-ecdlp d1deb5abe… · crypto 81782b7101… · lane 8 integrated 4243f4d40… · protocol and raw evidence in this directory</text>
</svg>
'''
    OUT.write_text(svg)
    print(OUT)


if __name__ == "__main__":
    main()
