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
All colours are the exact nova-write 4-colour palette (black/white/
yellow/red); ink coverage stats are printed and stored in the JSON.
The poster edition (tools/make_poster_card.py) shares the date's JSON
as a "poster" field, which regeneration here preserves.
"""
import argparse
import datetime
import hashlib
import json
import math
import os
import random
import sys
from collections import Counter

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import motifs  # noqa: E402

PALETTE = {"white": motifs.WHITE, "black": motifs.INK,
           "red": motifs.RED, "yellow": motifs.YEL}
# full-width punctuation that hangs: when centring, half its width is
# discounted so the visible body of the line sits centred and the
# punctuation spills into the right margin instead of dragging the
# whole line left
HANGING_PUNCT = "，。！？、"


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


def stamp_seal(wenkai, rng, angle, size=84):
    """Render the seal, roughen it like a real hand stamp, rotate a touch.

    Ageing is hard-edged only: a few pure-white specks and hairline
    cracks drawn straight onto the red block (seeded, so the same date
    reproduces the same stamp). No translucent blotches. The layer is
    supersampled 3x for a clean rotation, then every pixel is snapped
    to the palette (transparent / red / white) so the stamp carries no
    pink or grey intermediate colours onto the card.
    """
    ss = 3
    layer = Image.new("RGBA", (size * ss, size * ss), (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    motifs.draw_seal(d, 0, 0, size * ss,
                     ImageFont.truetype(wenkai, 20 * ss))
    # keep the ageing off the face: eyes / smile / blush live inside
    # the face plate (draw_seal: centre x, y 24..46 at the 84px
    # baseline), so reject any speck or crack touching that box
    # (scaled to `size`, padded a touch for the speck radius)
    fx0, fx1 = size / 2 - 19 * size / 84, size / 2 + 19 * size / 84
    fy0, fy1 = 22 * size / 84, 48 * size / 84

    def hits_face(x, y):  # x, y in un-supersampled seal coords
        return fx0 <= x <= fx1 and fy0 <= y <= fy1

    for _ in range(16):  # white specks where the ink missed
        for _attempt in range(20):
            x = rng.uniform(5, size - 5)
            y = rng.uniform(5, size - 5)
            if not hits_face(x, y):
                break
        else:
            continue
        r = rng.uniform(0.6, 1.5) * ss
        d.ellipse([x * ss - r, y * ss - r, x * ss + r, y * ss + r],
                  fill=motifs.WHITE + (255,))
    for _ in range(4):  # hairline cracks
        for _attempt in range(20):
            x = rng.uniform(8, size - 8)
            y = rng.uniform(8, size - 8)
            ang = rng.uniform(0, math.pi)
            ln = rng.uniform(4, 9)
            x2, y2 = x + ln * math.cos(ang), y + ln * math.sin(ang)
            # sample along the segment so a crack can't clip a corner
            # of the face box with both endpoints outside it
            if not any(hits_face(x + (x2 - x) * t / 8,
                                 y + (y2 - y) * t / 8) for t in range(9)):
                break
        else:
            continue
        d.line([(x * ss, y * ss), (x2 * ss, y2 * ss)],
               fill=motifs.WHITE + (255,), width=ss)
    layer = layer.rotate(angle, resample=Image.BICUBIC, expand=True)
    layer = layer.resize((layer.width // ss, layer.height // ss),
                         Image.LANCZOS)
    # snap to palette: binary alpha, nearest of red/white
    red, white = motifs.RED, motifs.WHITE
    px = layer.load()
    for j in range(layer.height):
        for i in range(layer.width):
            r, g, b, a = px[i, j]
            if a < 128:
                px[i, j] = (0, 0, 0, 0)
            else:
                dr = (r - red[0]) ** 2 + (g - red[1]) ** 2 + (b - red[2]) ** 2
                dw = (r - 255) ** 2 + (g - 255) ** 2 + (b - 255) ** 2
                px[i, j] = (red if dr <= dw else white) + (255,)
    return layer


def ink_stats(img):
    """Exact-palette pixel coverage, as percentages of the whole card."""
    counts = Counter(img.getdata())
    total = img.width * img.height
    stats = {f"{name}_pct": round(100 * counts.get(col, 0) / total, 3)
             for name, col in PALETTE.items()}
    stats["non_white_pct"] = round(100 - stats["white_pct"], 3)
    stats["non_palette_pct"] = round(
        100 - sum(stats[f"{n}_pct"] for n in PALETTE), 3)
    return stats


def rebuild_index(root=ROOT):
    """Rebuild index.json (newest date first) and latest.json.

    latest is the newest entry that has an original card image: a date
    may carry only a poster edition (stub entry, image=None) before its
    original is generated, and must not become "latest" early. Old app
    versions read only latest.json date/image and ignore "poster".
    Returns (entry count, latest date or None).
    """
    cards = os.path.join(root, "cards")
    index = []
    for name in sorted(os.listdir(cards), reverse=True):
        if name.endswith(".json"):
            with open(os.path.join(cards, name)) as f:
                index.append(json.load(f))
    with open(os.path.join(root, "index.json"), "w") as f:
        json.dump(index, f, ensure_ascii=False, indent=2)
    latest = next((e for e in index if e.get("image")), None)
    if latest is not None:
        with open(os.path.join(root, "latest.json"), "w") as f:
            json.dump(latest, f, ensure_ascii=False, indent=2)
    return len(index), latest["date"] if latest else None


def parse_args(argv=None):
    ap = argparse.ArgumentParser(
        description="Generate a Woody daily card (552x768) + JSON.")
    ap.add_argument("--motif", choices=list(motifs.MOTIFS),
                    help="force this motif (overrides festival/weather/"
                         "keyword/rotation)")
    ap.add_argument("--weather", choices=list(motifs.WEATHER_MOTIFS),
                    help="today's weather motif (festival still wins)")
    ap.add_argument("date", help="card date, YYYY-MM-DD")
    ap.add_argument("lines", nargs="+", help="card text, one arg per line "
                    "(Traditional Chinese; lines after the first two are red)")
    args = ap.parse_args(argv)
    try:
        datetime.date.fromisoformat(args.date)
    except ValueError:
        ap.error(f"date must be YYYY-MM-DD, got {args.date!r}")
    return args


def main(argv=None):
    args = parse_args(argv)
    date, lines = args.date, args.lines
    motif_name, festival = args.motif, None
    if motif_name is None:
        motif_name, festival = motifs.pick_motif2(date, lines, args.weather)
    chen = font_path("ChenYuluoyan-dehinted.ttf")
    wenkai = font_path("wenkai-tc/fonts/TTF/LXGWWenKaiTC-Medium.ttf")
    miss = missing_glyphs(chen, "".join(lines) + "今天的話")
    if miss:
        print(f"WARNING missing glyphs in handwriting font: {''.join(miss)}",
              file=sys.stderr)

    img = Image.new("RGB", (552, 768), motifs.WHITE)
    d = ImageDraw.Draw(img)
    motifs.MOTIFS[motif_name](d, 276, 116)                   # line-art motif
    d.rectangle([126, 210, 426, 218], fill=motifs.YEL)       # yellow rule

    def center(t, y, path, size, color=motifs.INK, sw=0):
        f = ImageFont.truetype(path, size)
        w = d.textlength(t, font=f)
        if t and t[-1] in HANGING_PUNCT:  # hanging punctuation
            w -= d.textlength(t[-1], font=f) / 2
        d.text(((552 - w) / 2, y), t, font=f, fill=color,
               stroke_width=sw, stroke_fill=color)
        return f

    center("今天的話", 238, chen, 60, sw=1)
    # body lines: vertically centred in the safe zone y in [315, 640],
    # leading tightens as the line count grows
    n = len(lines)
    base_size = 50
    leading = {1: 0, 2: 84, 3: 80, 4: 74, 5: 68}.get(n, 62)
    if n > 1 and (n - 1) * leading + base_size > 640 - 315:
        leading = (640 - 315 - base_size) / (n - 1)
    block = (n - 1) * leading + base_size
    y = 315 + (640 - 315 - block) / 2
    for i, line in enumerate(lines):
        size = base_size
        while size > 28 and d.textlength(
                line, font=ImageFont.truetype(chen, size)) > 480:
            size -= 2
        if size != base_size:
            print(f"WARNING line {i + 1} wider than 480px at {base_size}px; "
                  f"shrunk to {size}px: {line}", file=sys.stderr)
        center(line, y, chen, size,
               motifs.RED if i >= 2 else motifs.INK, sw=1)
        y += leading
    # date only, no text signature (the seal already carries "Woody");
    # centred, seal stamped bottom-right (clear of the date)
    center(date.replace('-', '.'), 690, wenkai, 25, motifs.INK)
    # Woody avatar seal, hand-stamped: date-seeded position jitter and
    # slight rotation, so each day lands a little differently but
    # regenerating the same date reproduces the same stamp.
    rng = random.Random(int(hashlib.sha256(date.encode()).hexdigest(), 16))
    dx, dy = rng.uniform(-10, 10), rng.uniform(-8, 8)
    angle = rng.uniform(-3, 3)
    seal = stamp_seal(wenkai, rng, angle)
    cx, cy = 466 + dx, 698 + dy
    img.paste(seal, (round(cx - seal.width / 2), round(cy - seal.height / 2)),
              seal)
    seal_meta = {"dx": round(dx, 1), "dy": round(dy, 1),
                 "angle": round(angle, 2)}

    stats = ink_stats(img)
    cards = os.path.join(ROOT, "cards")
    os.makedirs(cards, exist_ok=True)
    img.save(os.path.join(cards, f"{date}.png"))
    meta = {"date": date, "text": lines, "motif": motif_name,
            "weather": args.weather, "festival": festival, "seal": seal_meta,
            **stats, "image": f"cards/{date}.png"}
    # a poster edition may already exist for this date (generated before
    # or after the original); never clobber its field
    meta_path = os.path.join(cards, f"{date}.json")
    if os.path.exists(meta_path):
        with open(meta_path) as f:
            poster = json.load(f).get("poster")
        if poster:
            meta["poster"] = poster
    with open(meta_path, "w") as f:
        json.dump(meta, f, ensure_ascii=False, indent=2)
    # archive index for the site, newest date first; latest.json is the
    # newest date with an original card, so regenerating an old date (or
    # a poster-only future stub) never clobbers it
    n, latest_date = rebuild_index(ROOT)
    print(f"wrote cards/{date}.png (motif={motif_name} "
          f"weather={args.weather} festival={festival}) + json"
          f"{' (poster field preserved)' if meta.get('poster') else ''}, "
          f"index.json ({n} entries), latest.json (date={latest_date})")
    print(f"ink: non-white {stats['non_white_pct']}% "
          f"(black {stats['black_pct']}%, red {stats['red_pct']}%, "
          f"yellow {stats['yellow_pct']}%, "
          f"non-palette {stats['non_palette_pct']}%)")


if __name__ == "__main__":
    main()
