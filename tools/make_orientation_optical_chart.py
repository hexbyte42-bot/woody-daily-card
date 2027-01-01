#!/usr/bin/env python3
"""Generate a horizontal-vs-vertical optical comparison card (552x768).

Default uses the proven `web-bench-optical-chart.png` layout (if present):
keeps its exact columns 1-2 (`1px V stripe`, `1x4 V brick`) and replaces
columns 3-5 with `1px H stripe`, `2x1 H brick`, `4x1 H brick` at the SAME
small 50x50 swatch area, so the card stays light enough for D4 power-check.
Swatch interiors are exact palette RGB values (no resampling/AA); write
with `nova-write --image ... --nearest`.

Usage:
  python3 tools/make_orientation_optical_chart.py \
      --base web-bench-optical-chart.png --style macro -o /tmp/orientation-chart.png
"""
import argparse
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

W, H = 552, 768
K, WHT, YEL, RED = (0, 0, 0), (255, 255, 255), (245, 205, 0), (200, 0, 0)
BAYER8 = [
    [0, 32, 8, 40, 2, 34, 10, 42], [48, 16, 56, 24, 50, 18, 58, 26],
    [12, 44, 4, 36, 14, 46, 6, 38], [60, 28, 52, 20, 62, 30, 54, 22],
    [3, 35, 11, 43, 1, 33, 9, 41], [51, 19, 59, 27, 49, 17, 57, 25],
    [15, 47, 7, 39, 13, 45, 5, 37], [63, 31, 55, 23, 61, 29, 53, 21],
]

# Exact swatch interiors measured from the original optical chart.
SW_X = [86, 178, 270, 362, 454]
SW_Y = [230, 348, 466, 584]
SW = 50

NEW_COLS = [
    ('1px H', 'stripe'),
    ('2x1 H', 'brick'),
    ('4x1 H', 'brick'),
]
# Row two-colour pairs (bg, fg); 4 rows matching original chart.
PAIRS = [(WHT, YEL), (YEL, RED), (K, WHT), (WHT, RED)]


def font(size, bold=False):
    for p in [
        '/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf' if bold else '/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',
        '/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',
    ]:
        if Path(p).exists():
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def pattern_bit(style, new_col, x, y):
    # new_col 0 -> 1px H stripe; 1 -> 2x1 H brick; 2 -> 4x1 H brick.
    if style == 'macro':
        # Exact transposes of macro brick geometry: 2x1 -> w=2,h=1; 4x1 -> w=4,h=1.
        if new_col == 0:
            return y & 1
        w = 2 if new_col == 1 else 4
        return ((x // w) + y) & 1
    # Bayer threshold mode at nominal 50% mix.
    if new_col == 0:
        v = BAYER8[y & 7][0]
    elif new_col == 1:
        v = BAYER8[y & 7][(x >> 1) & 7]
    else:
        v = BAYER8[y & 7][(x >> 2) & 7]
    return 1 if v < 32 else 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--base', default='web-bench-optical-chart.png', help='Original optical chart to reuse first 2 columns')
    ap.add_argument('--style', choices=['macro', 'bayer'], default='macro')
    ap.add_argument('-o', '--out', default='/tmp/orientation-chart.png')
    args = ap.parse_args()

    if args.base and Path(args.base).exists():
        im = Image.open(args.base).convert('RGB')
        if im.size != (W, H):
            raise SystemExit('base image must be 552x768')
    else:
        # Self-contained fallback with the same small 50x50 grid positions.
        im = Image.new('RGB', (W, H), WHT)
        d0 = ImageDraw.Draw(im)
        d0.text((12, 8), 'Orientation A/B: vertical vs horizontal microstructure', font=font(17, True), fill=K)
        old_labels = [('1px V', 'stripe'), ('1x4 V', 'brick')]
        for c, (l1, l2) in enumerate(old_labels):
            cx = SW_X[c] + SW // 2
            for li, txt in enumerate((l1, l2)):
                f = font(11, True)
                d0.text((cx - d0.textlength(txt, font=f) / 2, 198 + li * 14), txt, font=f, fill=K)
        for r, (bg, fg) in enumerate(PAIRS):
            for x in range(SW):
                for y in range(SW):
                    b0 = 1 if x % 2 else 0
                    b1 = ((x + y // 4) & 1)
                    px0 = SW_X[0] + x
                    px1 = SW_X[1] + x
                    im.putpixel((px0, SW_Y[r] + y), fg if b0 else bg)
                    im.putpixel((px1, SW_Y[r] + y), fg if b1 else bg)
            d0.text((8, SW_Y[r] + 18), f'R{r+1}', font=font(11, True), fill=K)

    d = ImageDraw.Draw(im)
    # Replace only interiors of columns 3..5 (index 2..4).
    for ci, (l1, l2) in enumerate(NEW_COLS):
        c = ci + 2
        sx = SW_X[c]
        for r, (bg, fg) in enumerate(PAIRS):
            sy = SW_Y[r]
            for y in range(SW):
                for x in range(SW):
                    b = pattern_bit(args.style, ci, x, y)
                    im.putpixel((sx + x, sy + y), fg if b else bg)

    # Clean column headers above columns 3..5 and draw matching labels.
    hdr_x0 = SW_X[2] - 8
    hdr_x1 = W  # erase full old right-hand header tail ("1x1 checker" tail)
    d.rectangle((hdr_x0, 184, hdr_x1, 226), fill=WHT)
    for ci, (l1, l2) in enumerate(NEW_COLS):
        cx = SW_X[ci + 2] + SW // 2
        for li, txt in enumerate((l1, l2)):
            f = font(11, True)
            d.text((cx - d.textlength(txt, font=f) / 2, 198 + li * 14), txt, font=f, fill=K)

    # Add compact footer map on the white area below the grid (grid ends y=635).
    d.rectangle((12, 646, 540, 674), fill=WHT)
    d.text((12, 650), 'Cols: 1px V | 1x4 V | 1px H | 2x1 H | 4x1 H   Rows: W:Y Y:R B:W W:R',
           font=font(11, True), fill=K)

    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    im.save(out)

    # Per-pattern interior flip rates averaged over 4 rows.
    print('Column interior average (50x50 swatches):')
    all_names = ['1px V', '1x4 V', '1px H', '2x1 H', '4x1 H']
    for c, name in enumerate(all_names):
        sx = SW_X[c]
        vs, hs = [], []
        for sy in SW_Y:
            vd = sum(1 for y in range(SW - 1) for x in range(SW)
                     if im.getpixel((sx + x, sy + y)) != im.getpixel((sx + x, sy + y + 1))) / (SW * (SW - 1))
            hd = sum(1 for y in range(SW) for x in range(SW - 1)
                     if im.getpixel((sx + x, sy + y)) != im.getpixel((sx + x + 1, sy + y))) / (SW * (SW - 1))
            vs.append(vd)
            hs.append(hd)
        print(f'  {name:6s}: vAdj {sum(vs)/4*100:6.2f}%   hAdj {sum(hs)/4*100:6.2f}%')
    print(f'wrote {out} (style={args.style})')


if __name__ == '__main__':
    main()
