#!/usr/bin/env python3
"""Generate a Buzz daily card (552x768) + JSON.

Usage: make_card.py [--motif NAME] YYYY-MM-DD "line1" ["line2" ...]
A line-art motif (tools/motifs.py) is picked by keyword match on the
text, else rotated by date; --motif overrides. A red seal （布茲）
is stamped beside the signature.
Text should be Traditional Chinese (ChenYuluoyan handwriting font
lacks many Simplified glyphs); missing glyphs are reported.
Fonts are looked up in ~/workspace/fonts-src (dev machine) or
$BUZZ_FONT_DIR. Lines after the first two are rendered red.
"""
import json
import os
import sys

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def font_path(name, *fallbacks):
    dirs = [os.environ.get("BUZZ_FONT_DIR", ""),
            os.path.expanduser("~/workspace/fonts-src"),
            os.path.join(ROOT, "tools")]
    for d in dirs:
        if not d:
            continue
        for cand in (name,) + fallbacks:
            p = os.path.join(d, cand)
            if os.path.exists(p):
                return p
    raise SystemExit(f"font not found: {name} (set BUZZ_FONT_DIR)")


def missing_glyphs(font_file, text):
    try:
        from fontTools.ttLib import TTFont
    except ImportError:
        return []
    cmap = TTFont(font_file).getBestCmap()
    return sorted({c for c in text if ord(c) not in cmap and not c.isspace()})


def main():
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    args = sys.argv[1:]
    motif_name = None
    if args[:1] == ["--motif"]:
        motif_name, args = args[1], args[2:]
    date, lines = args[0], args[1:]
    sys.path.insert(0, os.path.join(ROOT, "tools"))
    import motifs
    if motif_name is None:
        motif_name = motifs.pick_motif(date, lines)
    if motif_name not in motifs.MOTIFS:
        raise SystemExit(f"unknown motif {motif_name}; "
                         f"choose from {', '.join(motifs.MOTIFS)}")
    chen = font_path("ChenYuluoyan-dehinted.ttf")
    wenkai = font_path("wenkai-tc/fonts/TTF/LXGWWenKaiTC-Medium.ttf")
    miss = missing_glyphs(chen, "".join(lines) + "今天的話")
    if miss:
        print(f"WARNING missing glyphs in handwriting font: {''.join(miss)}",
              file=sys.stderr)

    img = Image.new("RGB", (552, 768), (255, 255, 255))
    d = ImageDraw.Draw(img)
    motifs.MOTIFS[motif_name](d, 276, 102)                    # line-art motif
    d.rectangle([126, 196, 426, 204], fill=(240, 190, 20))   # yellow rule

    def center(t, y, path, size, color=(20, 20, 20), sw=0):
        f = ImageFont.truetype(path, size)
        w = d.textlength(t, font=f)
        d.text(((552 - w) / 2, y), t, font=f, fill=color,
               stroke_width=sw, stroke_fill=color)

    center("今天的話", 225, chen, 60, sw=1)
    y = 340
    for i, line in enumerate(lines):
        center(line, y, chen, 50,
               (200, 30, 30) if i >= 2 else (20, 20, 20), sw=1)
        y += 78
    sig = f"— Buzz · {date.replace('-', '.')}"
    sf28 = ImageFont.truetype(wenkai, 28)
    d.text((250 - d.textlength(sig, font=sf28) / 2, 690), sig,
           font=sf28, fill=(90, 90, 90))  # left of centre, seal sits right
    # red seal （白文印） beside the signature: 布 / 茲 stacked, white on red
    sx, sy, ss = 404, 668, 58
    d.rounded_rectangle([sx, sy, sx + ss, sy + ss], 7, fill=(200, 30, 30))
    sf = ImageFont.truetype(wenkai, 24)
    for i, ch in enumerate("布茲"):
        w = d.textlength(ch, font=sf)
        d.text((sx + (ss - w) / 2, sy + 3 + i * 27), ch, font=sf,
               fill=(255, 255, 255), stroke_width=1,
               stroke_fill=(255, 255, 255))

    cards = os.path.join(ROOT, "cards")
    os.makedirs(cards, exist_ok=True)
    img.save(os.path.join(cards, f"{date}.png"))
    meta = {"date": date, "text": lines, "motif": motif_name,
            "image": f"cards/{date}.png"}
    with open(os.path.join(cards, f"{date}.json"), "w") as f:
        json.dump(meta, f, ensure_ascii=False, indent=2)
    with open(os.path.join(ROOT, "latest.json"), "w") as f:
        json.dump(meta, f, ensure_ascii=False, indent=2)
    # archive index for the site
    index = []
    for name in sorted(os.listdir(cards), reverse=True):
        if name.endswith(".json"):
            with open(os.path.join(cards, name)) as f:
                index.append(json.load(f))
    with open(os.path.join(ROOT, "index.json"), "w") as f:
        json.dump(index, f, ensure_ascii=False, indent=2)
    print(f"wrote cards/{date}.png (motif={motif_name}) + json, "
          f"latest.json, index.json ({len(index)} cards)")


if __name__ == "__main__":
    main()
