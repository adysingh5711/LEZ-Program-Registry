#!/usr/bin/env python3
"""WCAG 2.2 contrast of every text/background pair of the UI, from the hex values in Theme.qml.
Prints the tables of DESIGN.md "Contrast". Exits 1 when a text pair is under 4.5 or a mark/boundary pair is under 3.0.
   python3 scripts/ui-contrast.py"""
import re, sys, pathlib
src = (pathlib.Path(__file__).parent / "../modules/lez_registry_ui/qml/Theme.qml").read_text()
H = {k: v for k, v in re.findall(r'property color (\w+): "(#[0-9A-Fa-f]{6})"', src)}
H["unknown"] = H["textMuted"]                       # `unknown: textMuted` in Theme.qml
rgb = lambda h: tuple(int(h[i:i + 2], 16) / 255 for i in (1, 3, 5))
def mix(top, a, base): return tuple(a * t + (1 - a) * b for t, b in zip(rgb(top) if isinstance(top, str) else top, rgb(base) if isinstance(base, str) else base))
def lum(c):
    f = lambda v: v / 12.92 if v <= 0.03928 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = map(f, c); return 0.2126 * r + 0.7152 * g + 0.0722 * b
def cr(a, b):
    la, lb = sorted((lum(rgb(a) if isinstance(a, str) else a), lum(rgb(b) if isinstance(b, str) else b)), reverse=True); return (la + 0.05) / (lb + 0.05)
bad = []
def cell(fg, bg, need):
    v = cr(fg, bg)
    if v < need: bad.append((fg, bg, round(v, 2), need))
    return f"{v:.1f}"
surf = {"page": H["page"], "panel": H["panel"], "raised": H["raised"],
        "rowHover on page": mix(H["raised"], .55, H["page"]), "rowHover on panel": mix(H["raised"], .55, H["panel"])}
print("Text on each surface (needs 4.5)\n\n| Foreground | " + " | ".join(surf) + " |\n|---|" + "---|" * len(surf))
for n in ["text", "textMuted", "textFaint", "textHint", "unknown", "gold", "goldBright", "ok", "caution", "danger", "info"]:
    print(f"| {n} `{H[n]}` | " + " | ".join(cell(H[n], b, 4.5) for b in surf.values()) + " |")
print("\nStatus text on its own 14% wash, over panel (also the plate) and raised (needs 4.5)\n\n| Badge | on panel | on raised | on rowHover on page |\n|---|---|---|---|")
for n in ["gold", "ok", "caution", "danger", "info", "unknown"]:
    bgs = [mix(H[n], .14, b) for b in (H["panel"], H["raised"], surf["rowHover on page"])]
    print(f"| {n} | " + " | ".join(cell(H[n], b, 4.5) for b in bgs) + " |")
band = mix(H["gold"], .22, H["panel"])              # trust-plate band: lattice at patternBand over the plate, worst case
print("\nTrust marks, non-text (needs 3.0): colour on page, panel, raised, rowHover on page, and the plate band (panel plus lattice at 22%)\n\n| Mark colour | page | panel | raised | rowHover | band |\n|---|---|---|---|---|---|")
for n in ["gold", "ok", "caution", "danger", "info", "unknown"]:
    print(f"| {n} | " + " | ".join(cell(H[n], b, 3.0) for b in (H["page"], H["panel"], H["raised"], surf["rowHover on page"], band)) + " |")
print("\nProgram mark tones on the mark tile (panel), non-text (needs 3.0)\n\n| Tone | on panel |\n|---|---|")
for n in ["gold", "goldBright", "goldDim"]: print(f"| {n} `{H[n]}` | {cell(H[n], H['panel'], 3.0)} |")
print("\nBoundaries (needs 3.0)\n\n| Pair | ratio |\n|---|---|")
for b in ("page", "panel", "raised"): print(f"| edgeStrong on {b} | {cell(H['edgeStrong'], H[b], 3.0)} |")
for b in ("page", "panel", "raised"): print(f"| goldBright (focus ring) on {b} | {cell(H['goldBright'], H[b], 3.0)} |")   # the ring of a card, chip, tab or button: 2 px, goldBright, on the surface it sits on
print(f"| goldBright (focus ring) on rowSelected (an open card, an open row) | {cell(H['goldBright'], H['raised'], 3.0)} |")   # rowSelected is `raised`
print(f"| goldInk on gold | {cell(H['goldInk'], H['gold'], 4.5)} |\n| goldInk on goldBright | {cell(H['goldInk'], H['goldBright'], 4.5)} |")
if bad: print("\nFAIL", bad, file=sys.stderr); sys.exit(1)
