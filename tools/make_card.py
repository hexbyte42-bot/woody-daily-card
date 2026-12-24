#!/usr/bin/env python3
"""Generate a Buzz daily card (552x768) + JSON.

Usage: make_card.py YYYY-MM-DD "line1" ["line2" ...]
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
    date, lines = sys.argv[1], sys.argv[2:]
    chen = font_path("ChenYuluoyan-dehinted.ttf")
    wenkai = font_path("wenkai-tc/fonts/TTF/LXGWWenKaiTC-Medium.ttf")
    miss = missing_glyphs(chen, "".join(lines) + "今天的話")
    if miss:
        print(f"WARNING missing glyphs in handwriting font: {''.join(miss)}",
              file=sys.stderr)

    img = Image.new("RGB", (552, 768), (255, 255, 255))
    d = ImageDraw.Draw(img)
    d.ellipse([226, 60, 326, 160], fill=(200, 30, 30))       # red sun
    d.rectangle([126, 186, 426, 194], fill=(240, 190, 20))   # yellow rule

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
    center(f"— Buzz · {date.replace('-', '.')}", 690, wenkai, 28,
           (90, 90, 90))

    cards = os.path.join(ROOT, "cards")
    os.makedirs(cards, exist_ok=True)
    img.save(os.path.join(cards, f"{date}.png"))
    meta = {"date": date, "text": lines,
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
    print(f"wrote cards/{date}.png + json, latest.json, index.json "
          f"({len(index)} cards)")


if __name__ == "__main__":
    main()
