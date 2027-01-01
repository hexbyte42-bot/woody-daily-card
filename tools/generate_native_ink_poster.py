#!/usr/bin/env python3
"""Generate native 4-colour ukiyo-e ink poster (no photo conversion, no dither).

Every output pixel is one of the exact nova-write panel colours:
K=(0,0,0), W=(255,255,255), Y=(245,205,0), R=(200,0,0).
Outlines are >=4px so pigment strokes stay crisp on physical e-ink.
"""
import math
import os
import sys
from PIL import Image, ImageDraw

W, H = 552, 768
K = (0, 0, 0)
WHT = (255, 255, 255)
Y = (245, 205, 0)
R = (200, 0, 0)


def cloud(d, x, y, w, color=WHT, outline=None):
    h = 14
    d.rounded_rectangle([x, y, x + w, y + h], radius=7, fill=color, outline=outline, width=3 if outline else 1)
    d.ellipse([x + 12, y - 5, x + 44, y + h + 3], fill=color, outline=outline, width=2 if outline else 1)
    d.ellipse([x + w - 48, y - 3, x + w - 20, y + h + 2], fill=color)


def draw_poster(out_path):
    im = Image.new("RGB", (W, H), WHT)
    d = ImageDraw.Draw(im)

    # Horizon yellow sky band.
    d.rectangle([28, 290, W - 28, 455], fill=Y)

    # Big rising red sun (drawn before Fuji so peak overlaps it).
    cx, cy, sr = 300, 255, 96
    d.ellipse([cx - sr, cy - sr, cx + sr, cy + sr], fill=R)

    # Ukiyo-e flat cloud ribbons across sky/sun.
    for x, y, w in [(58, 140, 150), (330, 108, 140), (70, 226, 115), (385, 222, 105),
                    (52, 320, 132), (390, 332, 118), (165, 372, 120)]:
        cloud(d, x, y, w, WHT, K if y < 290 else None)

    # Small flying birds (thick dark strokes).
    for bx, by in [(112, 86), (138, 96), (430, 164), (454, 172)]:
        d.arc([bx - 14, by - 8, bx, by + 10], 200, 340, fill=K, width=4)
        d.arc([bx, by - 8, bx + 14, by + 10], 200, 340, fill=K, width=4)

    # Distant warm red mountain ridge behind Fuji.
    ridge = [(30, 445), (95, 402), (150, 428), (205, 390), (260, 425),
             (360, 392), (425, 420), (475, 396), (522, 430), (522, 530), (30, 530)]
    d.polygon(ridge, fill=R)
    d.line(ridge[:9], fill=K, width=5, joint="curve")

    # Mount Fuji: gold lit left slope, dark right slope, crisp outlines, white snowcap.
    peak = (276, 226)
    left_base = (36, 518)
    right_base = (516, 518)
    fuji = [left_base, (132, 410), (218, 298), peak, (328, 288), (408, 402), right_base]
    d.polygon(fuji, fill=Y)
    # Right shadow slope (black charcoal) with subtle yellow ridge stripes.
    shadow = [peak, (300, 246), (328, 288), (408, 402), right_base, (296, 518), (286, 392), (270, 300)]
    d.polygon(shadow, fill=K)
    for off in range(0, 90, 18):
        d.line([(306 + off // 2, 285 + off), (344 + off * 1.4, 485)], fill=Y, width=3)
    # Red sunlit accent facet on lower-left slope.
    d.polygon([(160, 370), (214, 308), (232, 510), (98, 514)], fill=R)
    # White snowcap with classic jagged fingered edge.
    snow = [peak, (308, 254), (326, 286), (304, 294), (294, 324), (280, 298),
            (266, 330), (254, 296), (238, 320), (230, 292), (218, 298), (242, 254)]
    d.polygon(snow, fill=WHT)
    # Crisp mountain outlines (>=5px black).
    d.line([left_base, (132, 410), (218, 298), peak, (328, 288), (408, 402), right_base], fill=K, width=6, joint="curve")
    d.line([peak, (270, 300), (286, 392), (296, 518)], fill=K, width=4)
    d.line(snow + [snow[0]], fill=K, width=4, joint="curve")

    # Sea base (deep charcoal ink) from y=505 to bottom inner frame.
    d.rectangle([28, 505, W - 28, H - 28], fill=K)
    # Overlapping wave bands: yellow / white / red ribbons with thick K outlines.
    wave_ys = [522, 566, 612, 660, 706]
    wave_cols = [Y, WHT, Y, R, Y]
    for idx, (wy, col) in enumerate(zip(wave_ys, wave_cols)):
        pts_top = []
        for x in range(28, W - 27, 8):
            yy = wy + 11 * math.sin((x / 86.0) + idx * 0.9)
            pts_top.append((x, yy))
        poly = pts_top + [(W - 28, H - 26), (28, H - 26)]
        # Draw only ribbon thickness by stroking wide polyline then border
        d.line(pts_top, fill=col, width=24, joint="curve")
        d.line([(x, y - 12) for x, y in pts_top], fill=K, width=4)
        d.line([(x, y + 12) for x, y in pts_top], fill=K, width=4)

    # Hero curling Great Wave crest on left foreground.
    # Body curl: concentric thick arcs in K, Y and W with white foam circles.
    d.arc([24, 430, 258, 650], 150, 335, fill=K, width=24)
    d.arc([42, 448, 238, 632], 150, 330, fill=Y, width=14)
    d.arc([58, 466, 220, 616], 150, 320, fill=WHT, width=6)
    # Foam claws around crest (white circles with K rings).
    for fx, fy, fr in [(72, 500, 13), (92, 478, 12), (118, 462, 11), (146, 456, 10),
                       (174, 460, 9), (198, 470, 8), (52, 528, 11)]:
        d.ellipse([fx - fr, fy - fr, fx + fr, fy + fr], fill=WHT, outline=K, width=4)
    # Scattered foam spray dots.
    for fx, fy, fr in [(212, 442, 5), (226, 456, 4), (236, 476, 4), (62, 472, 4), (44, 492, 5)]:
        d.ellipse([fx - fr, fy - fr, fx + fr, fy + fr], fill=WHT)

    # Vermilion hanko seal top-right (white geometric strokes, no font needed).
    sx0, sy0, sx1, sy1 = 466, 48, 518, 120
    d.rounded_rectangle([sx0, sy0, sx1, sy1], radius=5, fill=R)
    # Stylized vertical seal glyph bars in white, thick >=4px.
    d.line([(478, 62), (506, 62)], fill=WHT, width=4)
    d.line([(492, 58), (492, 84)], fill=WHT, width=4)
    d.line([(480, 74), (504, 74)], fill=WHT, width=4)
    d.rectangle([480, 88, 504, 108], outline=WHT, width=4)
    d.line([(492, 88), (492, 108)], fill=WHT, width=4)

    # Double frame borders drawn last for clean poster edge.
    d.rectangle([14, 14, W - 15, H - 15], outline=K, width=7)
    d.rectangle([24, 24, W - 25, H - 25], outline=R, width=3)

    os.makedirs(os.path.dirname(os.path.abspath(out_path)), exist_ok=True)
    im.save(out_path)
    return im


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "native-ink-fuji.png"
    draw_poster(out)
    print("wrote", out)
