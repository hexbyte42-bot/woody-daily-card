#!/usr/bin/env python3
"""Generate the poster edition of a Woody daily card (552x768) + JSON.

Usage:
  make_poster_card.py YYYY-MM-DD --scene AI_IMAGE --scene-name "場景名" \\
      "第一行" "第二行" [--majority 2] [--focus-y 0.0] [--force]
  make_poster_card.py YYYY-MM-DD --scene AI_IMAGE "行一" "行二" \\
      --dry-run --out /tmp/poster.png     # image only, no JSON/index writes

Each day ships two editions: the original line-art card
(cards/YYYY-MM-DD.png, tools/make_card.py) and this poster edition
(cards/YYYY-MM-DD-poster.png) built from an AI-generated scene. The
scene fills the top 560px, snapped to the exact 4-colour panel palette
(tools/ink_snap.py logic: redmean nearest + 3x3 majority cleanup, no
dither); the bottom 208px is a white footer with a divider rule, two
lines of Traditional-Chinese text (poster-only short lines, written
for the scene -- the original card keeps its own 3-4 line daily text),
the date, and the Woody red seal (make_card.stamp_seal, jitter seeded
by "<date>-poster" so it lands differently from the original card's).

Supply gate: hAdj (horizontal neighbour-change rate) is the axis that
decides whether the case can be powered through the refresh; the
verified safe line is <= 10.5%. Above it this tool refuses: it prints
the metrics, writes nothing (no PNG, no JSON/index change) and exits
2. --force overrides and records metrics.h_adj_pass=false so a forced
card is never mistaken for a verified one.

JSON: the poster is merged as a "poster" field into cards/YYYY-MM-DD.json
and index.json / latest.json are rebuilt (latest = newest date that has
an original card, so a poster generated before its original never
becomes "latest"). If the original card does not exist yet, a stub
entry {date, image: null, text: [], poster: {...}} is created;
make_card.py preserves the poster field when it later writes that date.
Old app versions only read latest.json date/image and ignore "poster".
"""
import argparse
import datetime
import hashlib
import json
import os
import random
import sys

from PIL import Image, ImageDraw, ImageFont, ImageOps

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import ink_snap  # noqa: E402
import make_card  # noqa: E402
import motifs  # noqa: E402

W, H = 552, 768
SCENE_H = 560
H_ADJ_MAX_PCT = 10.5


def cover_crop_top(im, focus_y):
    """Cover-crop the scene to 552x560, anchored by focus_y (0=top).

    Poster prompts reserve the bottom of the AI image as blank space,
    so the default anchor is the top; raise --focus-y for sources whose
    subject sits lower.
    """
    im = ImageOps.exif_transpose(im).convert("RGB")
    iw, ih = im.size
    target = W / SCENE_H
    if iw / ih > target:  # too wide: crop width, centred
        cw = round(ih * target)
        x0 = (iw - cw) // 2
        im = im.crop((x0, 0, x0 + cw, ih))
    else:  # too tall: crop height at focus_y
        ch = round(iw / target)
        y0 = round((ih - ch) * focus_y)
        im = im.crop((0, y0, iw, y0 + ch))
    return im.resize((W, SCENE_H), Image.Resampling.LANCZOS)


def snap_canvas(canvas, majority):
    """Snap a full 552x768 canvas to the exact palette (ink_snap logic)."""
    codes = bytes(ink_snap.nearest_idx(c) for c in canvas.getdata())
    for _ in range(majority):
        codes = ink_snap.majority_pass(codes)
    out = Image.new("RGB", (W, H))
    out.putdata([ink_snap.PAL[c] for c in codes])
    return out


def draw_footer(img, date, lines, chen, wenkai):
    """White footer: divider, 2 text lines, date, Woody seal.

    Drawn with normal anti-aliasing, then the footer strip is snapped
    pixel-by-pixel to the exact palette so the finished poster carries
    only the 4 panel colours (the seal's motif red maps to panel red).
    Returns the seal jitter metadata.
    """
    d = ImageDraw.Draw(img)
    d.rectangle([0, SCENE_H, W, H], fill=motifs.WHITE)
    d.line([(28, SCENE_H), (W - 28, SCENE_H)], fill=motifs.INK, width=5)
    y = SCENE_H + 18
    for line in lines:
        size = 38
        while size > 26 and d.textlength(
                line, font=ImageFont.truetype(chen, size)) > 500:
            size -= 2
        if size != 38:
            print(f"WARNING line wider than 500px at 38px; shrunk to "
                  f"{size}px: {line}", file=sys.stderr)
        f = ImageFont.truetype(chen, size)
        w = d.textlength(line, font=f)
        if line and line[-1] in make_card.HANGING_PUNCT:
            w -= d.textlength(line[-1], font=f) / 2
        d.text(((W - w) / 2, y), line, font=f, fill=motifs.INK)
        y += 50
    # date centred in the space left of the seal (seal occupies x~448..532)
    rng = random.Random(int(hashlib.sha256(
        f"{date}-poster".encode()).hexdigest(), 16))
    dx, dy = rng.uniform(-10, 10), rng.uniform(-8, 8)
    angle = rng.uniform(-3, 3)
    seal = make_card.stamp_seal(wenkai, rng, angle)
    cx, cy = 490 + dx, 710 + dy
    img.paste(seal, (round(cx - seal.width / 2), round(cy - seal.height / 2)),
              seal)
    date_text = date.replace("-", ".")
    f = ImageFont.truetype(wenkai, 25)
    w = d.textlength(date_text, font=f)
    d.text((230 - w / 2, 716), date_text, font=f, fill=motifs.INK)
    # snap footer strip to the exact palette
    px = img.load()
    for j in range(SCENE_H, H):
        for i in range(W):
            c = px[i, j]
            if c not in ink_snap.PAL:
                px[i, j] = min(ink_snap.PAL, key=lambda p: sum(
                    (a - b) ** 2 for a, b in zip(c, p)))
    return {"dx": round(dx, 1), "dy": round(dy, 1), "angle": round(angle, 2)}


def metrics(img):
    """Ink metrics for the finished poster (percentages).

    peak64 is the worst 64-row window's vertical neighbour-change rate
    (windows stepped by 16 rows), the local flip-density peak.
    """
    pal = {c: i for i, c in enumerate(ink_snap.PAL)}
    codes = [pal.get(c, -1) for c in img.getdata()]
    assert -1 not in codes, "non-palette pixel survived snapping"
    v_adj = sum(codes[y * W + x] != codes[(y + 1) * W + x]
                for y in range(H - 1) for x in range(W)) / (W * (H - 1))
    h_adj = sum(codes[y * W + x] != codes[y * W + x + 1]
                for y in range(H) for x in range(W - 1)) / ((W - 1) * H)
    peak64 = max(
        sum(codes[y * W + x] != codes[(y + 1) * W + x]
            for y in range(s, s + 64) for x in range(W)) / (W * 64)
        for s in range(0, H - 64, 16))
    return {
        "non_white_pct": round(100 * (1 - codes.count(1) / (W * H)), 3),
        "v_adj_pct": round(100 * v_adj, 3),
        "h_adj_pct": round(100 * h_adj, 3),
        "peak64_v_adj_pct": round(100 * peak64, 3),
        "h_adj_pass": 100 * h_adj <= H_ADJ_MAX_PCT,
    }


def parse_args(argv=None):
    ap = argparse.ArgumentParser(
        description="Generate the poster edition of a daily card.")
    ap.add_argument("date", help="card date, YYYY-MM-DD")
    ap.add_argument("--scene", required=True,
                    help="AI-generated scene image (any size/format)")
    ap.add_argument("--scene-name",
                    help="scene label stored in JSON (default: file stem)")
    ap.add_argument("--majority", type=int, default=2,
                    help="3x3 majority cleanup passes (default 2)")
    ap.add_argument("--focus-y", type=float, default=0.0,
                    help="vertical crop anchor 0=top..1=bottom (default 0)")
    ap.add_argument("--force", action="store_true",
                    help="write even if hAdj exceeds the safe line")
    ap.add_argument("--dry-run", action="store_true",
                    help="write only --out; touch no cards/JSON/index")
    ap.add_argument("--out", help="output PNG path (required with --dry-run)")
    ap.add_argument("lines", nargs="+",
                    help="poster text, exactly 2 lines, Traditional Chinese")
    args = ap.parse_args(argv)
    try:
        datetime.date.fromisoformat(args.date)
    except ValueError:
        ap.error(f"date must be YYYY-MM-DD, got {args.date!r}")
    if len(args.lines) != 2:
        ap.error(f"poster text must be exactly 2 lines, got {len(args.lines)}")
    if not 0.0 <= args.focus_y <= 1.0:
        ap.error("--focus-y must be within 0..1")
    if args.dry_run and not args.out:
        ap.error("--dry-run requires --out")
    return args


def main(argv=None):
    args = parse_args(argv)
    date, lines = args.date, args.lines
    chen = make_card.font_path("ChenYuluoyan-dehinted.ttf")
    wenkai = make_card.font_path("wenkai-tc/fonts/TTF/LXGWWenKaiTC-Medium.ttf")
    miss = make_card.missing_glyphs(chen, "".join(lines))
    if miss:
        print(f"WARNING missing glyphs in handwriting font: {''.join(miss)}",
              file=sys.stderr)

    canvas = Image.new("RGB", (W, H), motifs.WHITE)
    canvas.paste(cover_crop_top(Image.open(args.scene), args.focus_y), (0, 0))
    img = snap_canvas(canvas, args.majority)
    seal_meta = draw_footer(img, date, lines, chen, wenkai)
    m = metrics(img)
    print(f"poster {date}: non-white {m['non_white_pct']}% "
          f"vAdj {m['v_adj_pct']}% hAdj {m['h_adj_pct']}% "
          f"(safe <= {H_ADJ_MAX_PCT}%) peak64 {m['peak64_v_adj_pct']}%")
    if not m["h_adj_pass"] and not args.force:
        print(f"ERROR hAdj {m['h_adj_pct']}% exceeds {H_ADJ_MAX_PCT}% safe "
              f"line; nothing written. Regenerate a flatter scene (larger "
              f"colour areas, fewer fine details) or raise --majority.",
              file=sys.stderr)
        return 2
    if not m["h_adj_pass"]:
        print("WARNING --force: writing despite hAdj over the safe line; "
              "metrics.h_adj_pass=false recorded.", file=sys.stderr)

    if args.dry_run:
        img.save(args.out)
        print(f"dry-run: wrote {args.out} only (no cards/JSON/index change)")
        return 0

    cards = os.path.join(ROOT, "cards")
    os.makedirs(cards, exist_ok=True)
    img.save(os.path.join(cards, f"{date}-poster.png"))
    poster = {
        "image": f"cards/{date}-poster.png",
        "text": lines,
        "scene": args.scene_name or os.path.splitext(
            os.path.basename(args.scene))[0],
        "seal": seal_meta,
        "metrics": m,
    }
    meta_path = os.path.join(cards, f"{date}.json")
    if os.path.exists(meta_path):
        with open(meta_path) as f:
            meta = json.load(f)
    else:  # poster before original: stub until make_card fills the date in
        meta = {"date": date, "image": None, "text": []}
    meta["poster"] = poster
    with open(meta_path, "w") as f:
        json.dump(meta, f, ensure_ascii=False, indent=2)
    n, latest_date = make_card.rebuild_index(ROOT)
    print(f"wrote cards/{date}-poster.png + poster field in "
          f"cards/{date}.json, index.json ({n} entries), "
          f"latest.json (date={latest_date})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
