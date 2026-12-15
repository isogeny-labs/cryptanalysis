"""Render only the recorded finite observations."""
import csv
from pathlib import Path

with open("results.csv", encoding="utf8") as f:
    rows = list(csv.DictReader(f))
assert len(rows) == 20
by_field = {13: [], 17: []}
for r in rows:
    by_field[int(r["p"])].append((int(r["width"]), int(r["dim"]), int(r["rank"]), int(r["deficiency"])))
for p, data in by_field.items():
    assert [w for w, _, _, _ in data] == list(range(9, 9 + len(data)))
    for w, dim, rank, deficiency in data:
        assert (rank == dim) == (w <= p), f"cap violated at p={p}, w={w}"
    # Growth formula past the cap.
    for w, _, _, deficiency in data:
        r = w - p
        if r > 0:
            assert deficiency == sum(p + j for j in range(1, r + 1)), f"formula violated at p={p}, w={w}"
print("Cap, control reproduction and growth formula all check out against results.csv")

ink = "#123451"
out = ['<svg xmlns="http://www.w3.org/2000/svg" width="1110" height="560">',
       '<rect width="100%" height="100%" fill="#fafaf6"/>']

def label(x, y, s, size=16, color=ink, bold=False, anchor="start"):
    out.append(f'<text x="{x}" y="{y}" font-family="DejaVu Sans" font-size="{size}" '
               f'font-weight="{700 if bold else 400}" fill="{color}" text-anchor="{anchor}">{s}</text>')

label(40, 50, "The Hasse grid cap is the field prime, not 13", 30, ink, True)
label(40, 88, "Echelon rank of the grid generators versus dim R\u2091, measured over F\u2081\u2083 (control, PR #2812) and F\u2081\u2087.", 16)
label(40, 112, "The span holds for every width up to p; past the cap each duplicate node adds exactly one direction.", 16)

for px, p in ((40, 13), (590, 17)):
    data = by_field[p]
    # Chart geometry: x = width 9..cap+3, y = rank 0..max dim.
    x0, y0 = px + 60, 430
    xmax = 9 + len(data) - 1
    yscale = 300.0 / 240.0  # dim R_20 = 231 < 240
    def X(w):
        return x0 + (w - 9) * (420.0 / (xmax - 9))
    def Y(v):
        return y0 - v * yscale
    title = ("F\u2081\u2083" if p == 13 else "F\u2081\u2087") + f"  (cap at width {p})"
    label(px + 200, 150, title, 18, ink, True, "middle")
    # dim curve
    dim_pts = " ".join(f"{X(w):.1f},{Y(dim):.1f}" for w, dim, _, _ in data)
    out.append(f'<polyline points="{dim_pts}" fill="none" stroke="#566680" stroke-width="2" stroke-dasharray="6 4"/>')
    # rank curve
    rank_pts = " ".join(f"{X(w):.1f},{Y(rank):.1f}" for w, _, rank, _ in data)
    out.append(f'<polyline points="{rank_pts}" fill="none" stroke="#00685b" stroke-width="3"/>')
    # cap marker
    xc = X(p)
    out.append(f'<line x1="{xc:.1f}" y1="{Y(0):.1f}" x2="{xc:.1f}" y2="{Y(240):.1f}" stroke="#a04b00" stroke-width="1.5" stroke-dasharray="3 3"/>')
    label(xc + 6, Y(240) + 14, f"w = {p}", 14, "#a04b00", True)
    # axes
    out.append(f'<line x1="{x0}" y1="{y0}" x2="{X(xmax):.1f}" y2="{y0}" stroke="{ink}" stroke-width="1"/>')
    out.append(f'<line x1="{x0}" y1="{y0}" x2="{x0}" y2="{Y(240):.1f}" stroke="{ink}" stroke-width="1"/>')
    for w in range(9, xmax + 1, 2):
        label(X(w), y0 + 18, str(w), 12, ink, False, "middle")
    for v in (0, 60, 120, 180, 240):
        label(x0 - 8, Y(v) + 4, str(v), 12, ink, False, "end")
    label(x0 + 200, y0 + 40, "width w", 14, ink, False, "middle")
    label(x0 + 8, Y(240) + 14, "rank / dim", 13, ink)
    # deficiency annotations past the cap
    for w, _, _, deficiency in data:
        if w > p:
            label(X(w) + 4, Y(0) - 14, f"+{deficiency}", 13, "#a04b00", True)

label(40, 490, "Deficiency past the cap:  deficit(p+r) = sum_{j=1..r} (p+j)   \u2014   measured 14, 29, 45 over F\u2081\u2083 and 18, 37, 57 over F\u2081\u2087.", 17, ink, True)
label(40, 516, "At r=1 the decomposition is exact: one generator escapes the factor r; the carrying generators divided by r are the negations of the width-p grid.", 15)
label(40, 544, "Field of 13 and 17 elements     \u2022     PR #2820     \u2022     results.csv     \u2022     [pcc:unverified]", 14)
Path("report.svg").write_text("\n".join(out + ["</svg>"]) + "\n", encoding="utf8")
print("report.svg written")
