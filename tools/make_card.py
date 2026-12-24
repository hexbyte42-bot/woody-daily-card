#!/usr/bin/env python3
"""Generate a Woody daily card (552x768) + JSON.

Usage: make_card.py [--motif NAME] [--weather W] YYYY-MM-DD "line1" [...]
Motif priority: festival (fixed + lunar table) > --weather
(sunny/cloudy/partly/rain/snow/wind/fog/thunder) > keyword match on
the text > date rotation; --motif overrides everything. Woody avatar seal
(white-line plush avatar in a cowboy hat + "Woody" on red) is stamped beside the date; no text signature.
Text should be Traditional Chinese (ChenYuluoyan handwriting font
lacks many Simplified glyphs); missing glyphs are reported.
Fonts are looked up in ~/workspace/fonts-src (dev machine) or
$BUZZ_FONT_DIR. Lines after the first two are rendered red.
"""
import hashlib
import json
import os
import random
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


def stamp_seal(motifs, wenkai, rng, angle, size=84):
    """Render the seal on a transparent layer, rotate it a touch and
    roughen the ink slightly, like a real hand stamp. Supersampled 3x
    so rotation/downscale stays crisp on e-ink."""
    ss = 3
    layer = Image.new("RGBA", (size * ss, size * ss), (0, 0, 0, 0))
    motifs.draw_seal(ImageDraw.Draw(layer), 0, 0, size * ss,
                     ImageFont.truetype(wenkai, 20 * ss))
    # uneven ink: multiply alpha by a few soft random blotches
    alpha = layer.getchannel("A")
    blotch = Image.new("L", layer.size, 255)
    bd = ImageDraw.Draw(blotch)
    for _ in range(14):
        r = rng.uniform(18, 55) * ss
        x, y = rng.uniform(0, size * ss), rng.uniform(0, size * ss)
        bd.ellipse([x - r, y - r, x + r, y + r],
                   fill=rng.randint(228, 252))
    from PIL import ImageChops
    layer.putalpha(ImageChops.multiply(alpha, blotch))
    layer = layer.rotate(angle, resample=Image.BICUBIC, expand=True)
    return layer.resize((layer.width // ss, layer.height // ss),
                        Image.LANCZOS)


def main():
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    args = sys.argv[1:]
    motif_name = None
    weather = None
    while args[:1] in (["--motif"], ["--weather"]):
        if args[0] == "--motif":
            motif_name, args = args[1], args[2:]
        else:
            weather, args = args[1], args[2:]
    date, lines = args[0], args[1:]
    sys.path.insert(0, os.path.join(ROOT, "tools"))
    import motifs
    if weather is not None and weather not in motifs.WEATHER_MOTIFS:
        raise SystemExit(f"unknown weather {weather}; choose from "
                         f"{', '.join(motifs.WEATHER_MOTIFS)}")
    festival = None
    if motif_name is None:
        motif_name, festival = motifs.pick_motif2(date, lines, weather)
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
    # date only, no text signature (the seal already carries "Woody");
    # left-aligned with the yellow rule, seal stamped bottom-right
    sig = date.replace('-', '.')
    sf28 = ImageFont.truetype(wenkai, 28)
    d.text((126, 690), sig, font=sf28, fill=(90, 90, 90))
    # Woody avatar seal, hand-stamped: date-seeded position jitter and
    # slight rotation, so each day lands a little differently but
    # regenerating the same date reproduces the same stamp.
    rng = random.Random(int(hashlib.sha256(date.encode()).hexdigest(), 16))
    dx, dy = rng.uniform(-10, 10), rng.uniform(-8, 8)
    angle = rng.uniform(-3, 3)
    seal = stamp_seal(motifs, wenkai, rng, angle)
    cx, cy = 466 + dx, 698 + dy
    img.paste(seal, (round(cx - seal.width / 2), round(cy - seal.height / 2)),
              seal)
    seal_meta = {"dx": round(dx, 1), "dy": round(dy, 1),
                 "angle": round(angle, 2)}

    cards = os.path.join(ROOT, "cards")
    os.makedirs(cards, exist_ok=True)
    img.save(os.path.join(cards, f"{date}.png"))
    meta = {"date": date, "text": lines, "motif": motif_name,
            "weather": weather, "festival": festival, "seal": seal_meta,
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
    print(f"wrote cards/{date}.png (motif={motif_name} "
          f"weather={weather} festival={festival}) + json, "
          f"latest.json, index.json ({len(index)} cards)")


if __name__ == "__main__":
    main()
