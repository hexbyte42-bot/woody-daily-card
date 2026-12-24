#!/usr/bin/env python3
"""Procedural line-art motifs for Woody daily cards.

Each motif draws inside a ~200x150 box centred at (cx, cy).
Black strokes (width>=5 so they survive 4-colour e-ink dithering)
with red/yellow accents, on white. Low non-white ratio by design.
"""
import math

INK = (20, 20, 20)
RED = (200, 30, 30)
YEL = (240, 190, 20)
W = 6  # stroke width


def _line(d, pts, fill=INK, w=W):
    d.line(pts, fill=fill, width=w, joint="curve")
    for x, y in (pts[0], pts[-1]):  # round caps
        r = w / 2
        d.ellipse([x - r, y - r, x + r, y + r], fill=fill)


def _dot(d, x, y, r, fill):
    d.ellipse([x - r, y - r, x + r, y + r], fill=fill)


def _star(d, x, y, r, fill=YEL):
    pts = []
    for i in range(10):
        ang = -math.pi / 2 + i * math.pi / 5
        rad = r if i % 2 == 0 else r * 0.45
        pts.append((x + rad * math.cos(ang), y + rad * math.sin(ang)))
    d.polygon(pts, fill=fill)


def cat(d, cx, cy):
    # sitting cat silhouette outline + tail
    d.ellipse([cx - 42, cy - 8, cx + 42, cy + 62], outline=INK, width=W)  # body
    d.ellipse([cx - 34, cy - 62, cx + 34, cy + 4], outline=INK, width=W)   # head
    _line(d, [(cx - 30, cy - 48), (cx - 38, cy - 78), (cx - 8, cy - 60)])   # ears
    _line(d, [(cx + 30, cy - 48), (cx + 38, cy - 78), (cx + 8, cy - 60)])
    _dot(d, cx - 14, cy - 32, 4, INK)
    _dot(d, cx + 14, cy - 32, 4, INK)
    d.arc([cx - 10, cy - 26, cx, cy - 14], 0, 180, fill=INK, width=4)      # mouth
    d.arc([cx, cy - 26, cx + 10, cy - 14], 0, 180, fill=INK, width=4)
    for s in (-1, 1):                                                       # whiskers
        _line(d, [(cx + s * 26, cy - 24), (cx + s * 52, cy - 30)], w=4)
        _line(d, [(cx + s * 26, cy - 16), (cx + s * 52, cy - 12)], w=4)
    d.arc([cx + 30, cy + 6, cx + 92, cy + 66], 300, 130, fill=INK, width=W)  # tail
    _dot(d, cx, cy + 2, 6, RED)                                             # collar bell


def moon_stars(d, cx, cy):
    d.pieslice([cx - 62, cy - 62, cx + 62, cy + 62], 55, 305, fill=YEL)
    d.ellipse([cx - 18, cy - 66, cx + 78, cy + 58], fill=(255, 255, 255))
    _star(d, cx + 52, cy - 48, 16)
    _star(d, cx + 76, cy + 6, 12, RED)
    _star(d, cx + 30, cy + 48, 11)
    _dot(d, cx + 84, cy - 34, 4, INK)
    _dot(d, cx + 58, cy + 34, 4, INK)


def paper_plane(d, cx, cy):
    _line(d, [(cx - 84, cy + 18), (cx + 84, cy - 56), (cx - 6, cy + 58),
              (cx - 20, cy + 6), (cx - 84, cy + 18)])
    _line(d, [(cx - 20, cy + 6), (cx + 84, cy - 56)])
    _line(d, [(cx - 20, cy + 6), (cx + 30, cy + 44)], fill=RED)
    for i, (x, y) in enumerate([(cx - 78, cy + 52), (cx - 52, cy + 64),
                                (cx - 24, cy + 72)]):  # dotted trail
        _dot(d, x, y, 4, INK if i % 2 else RED)


def lighthouse(d, cx, cy):
    _line(d, [(cx - 26, cy + 66), (cx - 16, cy - 30), (cx + 16, cy - 30),
              (cx + 26, cy + 66), (cx - 26, cy + 66)])
    _line(d, [(cx - 21, cy + 22), (cx + 21, cy + 22)], fill=RED)
    _line(d, [(cx - 18, cy - 4), (cx + 18, cy - 4)], fill=RED)
    d.rectangle([cx - 14, cy - 52, cx + 14, cy - 30], outline=INK, width=W)
    _dot(d, cx, cy - 41, 7, YEL)
    _line(d, [(cx - 20, cy - 52), (cx, cy - 72), (cx + 20, cy - 52)])
    for s in (-1, 1):  # light beams
        _line(d, [(cx + s * 18, cy - 46), (cx + s * 82, cy - 66)], fill=YEL, w=5)
        _line(d, [(cx + s * 18, cy - 36), (cx + s * 82, cy - 22)], fill=YEL, w=5)
    for x in (cx - 72, cx - 24, cx + 24):  # waves
        d.arc([x, cy + 58, x + 44, cy + 80], 180, 360, fill=INK, width=5)


def whale(d, cx, cy):
    d.arc([cx - 84, cy - 44, cx + 66, cy + 56], 150, 30, fill=INK, width=W)
    _line(d, [(cx + 62, cy - 18), (cx + 92, cy - 48), (cx + 88, cy - 6),
              (cx + 66, cy + 8)])  # tail
    _line(d, [(cx - 80, cy + 22), (cx - 30, cy + 40), (cx + 40, cy + 34),
              (cx + 66, cy + 8)])
    _dot(d, cx - 52, cy - 2, 5, INK)
    d.arc([cx - 72, cy - 2, cx - 44, cy + 22], 10, 130, fill=INK, width=4)  # smile
    _line(d, [(cx - 6, cy + 30), (cx + 16, cy + 52), (cx + 34, cy + 30)])   # fin
    for dx, dy in [(-30, -58), (-8, -72), (14, -58)]:                       # spout
        _dot(d, cx + dx, cy + dy, 5, RED if dx == -8 else YEL)
    for x in (cx - 70, cx - 14, cx + 42):
        d.arc([x, cy + 52, x + 46, cy + 74], 180, 360, fill=INK, width=5)


def balloon(d, cx, cy):
    d.ellipse([cx - 52, cy - 74, cx + 52, cy + 30], outline=INK, width=W)
    d.arc([cx - 26, cy - 74, cx + 26, cy + 30], 90, 270, fill=RED, width=5)
    d.arc([cx - 26, cy - 74, cx + 26, cy + 30], 270, 90, fill=RED, width=5)
    _line(d, [(cx - 52, cy - 22), (cx + 52, cy - 22)], fill=YEL, w=5)
    _line(d, [(cx - 30, cy + 22), (cx - 16, cy + 48)])
    _line(d, [(cx + 30, cy + 22), (cx + 16, cy + 48)])
    d.rectangle([cx - 18, cy + 48, cx + 18, cy + 72], outline=INK, width=W)
    _dot(d, cx - 76, cy - 30, 4, INK)
    _dot(d, cx + 78, cy + 16, 4, INK)
    d.arc([cx + 56, cy - 64, cx + 96, cy - 40], 180, 360, fill=INK, width=5)  # cloud


def tree(d, cx, cy):
    _line(d, [(cx, cy + 70), (cx, cy - 6)])
    _line(d, [(cx, cy + 30), (cx - 34, cy - 2)])
    _line(d, [(cx, cy + 16), (cx + 36, cy - 16)])
    for x, y, r in [(-38, -34, 30), (38, -40, 32), (0, -62, 36)]:
        d.ellipse([cx + x - r, cy + y - r, cx + x + r, cy + y + r],
                  outline=INK, width=W)
    for x, y in [(-40, -30), (30, -58), (44, -24), (-6, -76), (8, -38)]:
        _dot(d, cx + x, cy + y, 6, RED)  # fruit
    _line(d, [(cx - 56, cy + 70), (cx + 56, cy + 70)], fill=YEL, w=5)
    _dot(d, cx - 70, cy + 58, 4, INK)
    _dot(d, cx + 72, cy + 58, 4, INK)


def umbrella(d, cx, cy):
    d.pieslice([cx - 84, cy - 66, cx + 84, cy + 62], 180, 360, fill=RED)
    for x in (-56, -28, 0, 28, 56):  # scalloped edge
        d.ellipse([cx + x - 14, cy - 14, cx + x + 14, cy + 10],
                  fill=(255, 255, 255))
    _line(d, [(cx, cy - 66), (cx, cy - 80)])
    _line(d, [(cx, cy - 2), (cx, cy + 54)])
    d.arc([cx, cy + 36, cx + 36, cy + 72], 0, 180, fill=INK, width=W)  # hook
    for x, y in [(-72, 26), (-40, 48), (64, 34), (84, 6), (40, 58)]:
        _line(d, [(cx + x, cy + y), (cx + x - 6, cy + y + 16)], fill=YEL, w=5)


def sailboat(d, cx, cy):
    _line(d, [(cx, cy - 74), (cx, cy + 34)])
    d.polygon([(cx + 6, cy - 68), (cx + 6, cy + 26), (cx + 58, cy + 26)],
              outline=INK, width=W)
    d.polygon([(cx - 6, cy - 52), (cx - 6, cy + 26), (cx - 46, cy + 26)],
              fill=YEL)
    _line(d, [(cx, cy - 74), (cx + 30, cy - 64), (cx, cy - 54)], fill=RED, w=5)
    _line(d, [(cx - 66, cy + 38), (cx + 66, cy + 38), (cx + 44, cy + 64),
              (cx - 44, cy + 64), (cx - 66, cy + 38)])
    for x in (cx - 84, cx - 28, cx + 28):
        d.arc([x, cy + 62, x + 48, cy + 84], 180, 360, fill=INK, width=5)


def firefly_jar(d, cx, cy):
    d.rounded_rectangle([cx - 44, cy - 40, cx + 44, cy + 66], 18,
                        outline=INK, width=W)
    d.rectangle([cx - 30, cy - 60, cx + 30, cy - 40], outline=INK, width=W)
    _line(d, [(cx - 30, cy - 50), (cx + 30, cy - 50)], fill=RED, w=5)
    for x, y in [(-22, -12), (16, -22), (24, 16), (-14, 30), (4, 2)]:
        _dot(d, cx + x, cy + y, 7, YEL)
        _dot(d, cx + x, cy + y, 3, INK)
    _star(d, cx - 72, cy - 44, 11)
    _star(d, cx + 74, cy - 20, 9, RED)
    _dot(d, cx + 66, cy + 34, 4, INK)


def telescope(d, cx, cy):
    _line(d, [(cx - 70, cy + 34), (cx + 52, cy - 52)], w=16)  # tube body hint
    d.polygon([(cx - 78, cy + 22), (cx + 40, cy - 66), (cx + 62, cy - 40),
               (cx - 56, cy + 46)], outline=INK, width=W)
    _line(d, [(cx + 40, cy - 66), (cx + 62, cy - 40)], fill=RED)
    _line(d, [(cx - 78, cy + 22), (cx - 56, cy + 46)], fill=YEL)
    _line(d, [(cx - 16, cy + 8), (cx - 44, cy + 72)])   # tripod
    _line(d, [(cx - 16, cy + 8), (cx + 16, cy + 72)])
    _line(d, [(cx - 16, cy + 8), (cx - 8, cy + 72)], w=4)
    _star(d, cx + 76, cy - 66, 13)
    _star(d, cx - 74, cy - 52, 10, RED)
    _dot(d, cx + 34, cy - 78, 4, INK)


def sleepy_sun(d, cx, cy):
    for i in range(8):
        ang = i * math.pi / 4 + 0.39
        _line(d, [(cx + 52 * math.cos(ang), cy + 52 * math.sin(ang)),
                  (cx + 74 * math.cos(ang), cy + 74 * math.sin(ang))],
              fill=YEL if i % 2 else RED, w=6)
    d.ellipse([cx - 46, cy - 46, cx + 46, cy + 46], fill=YEL)
    d.ellipse([cx - 46, cy - 46, cx + 46, cy + 46], outline=INK, width=5)
    d.arc([cx - 30, cy - 18, cx - 8, cy + 2], 0, 180, fill=INK, width=5)   # closed eyes
    d.arc([cx + 8, cy - 18, cx + 30, cy + 2], 0, 180, fill=INK, width=5)
    d.arc([cx - 12, cy + 8, cx + 12, cy + 30], 15, 165, fill=INK, width=5)  # smile
    _dot(d, cx - 30, cy + 12, 7, RED)
    _dot(d, cx + 30, cy + 12, 7, RED)


def lantern(d, cx, cy):
    _line(d, [(cx, cy - 78), (cx, cy - 58)])
    d.rectangle([cx - 22, cy - 58, cx + 22, cy - 44], fill=INK)
    d.ellipse([cx - 56, cy - 44, cx + 56, cy + 44], fill=RED)
    for rx in (20, 40):  # ribs
        d.arc([cx - rx, cy - 44, cx + rx, cy + 44], 90, 270,
              fill=(255, 255, 255), width=4)
        d.arc([cx - rx, cy - 44, cx + rx, cy + 44], 270, 90,
              fill=(255, 255, 255), width=4)
    _dot(d, cx, cy, 10, YEL)  # glowing core
    d.rectangle([cx - 22, cy + 44, cx + 22, cy + 56], fill=INK)
    _line(d, [(cx, cy + 56), (cx, cy + 72)], fill=RED)
    _line(d, [(cx - 8, cy + 72), (cx - 8, cy + 86)], fill=RED, w=4)
    _line(d, [(cx, cy + 72), (cx, cy + 88)], fill=RED, w=4)
    _line(d, [(cx + 8, cy + 72), (cx + 8, cy + 86)], fill=RED, w=4)
    _star(d, cx - 80, cy - 40, 10)
    _star(d, cx + 80, cy - 24, 9)


def bee(d, cx, cy):
    """A bee — busy, sweet (kept from the old name)."""
    d.ellipse([cx - 58, cy - 6, cx + 30, cy + 58], outline=INK, width=W)  # body
    for x in (-34, -12, 10):  # stripes
        d.arc([cx + x - 16, cy - 6, cx + x + 16, cy + 58], 270, 90,
              fill=YEL, width=9)
    d.ellipse([cx + 22, cy - 16, cx + 72, cy + 34], outline=INK, width=W)  # head
    _dot(d, cx + 54, cy + 2, 5, INK)
    d.arc([cx + 40, cy + 6, cx + 64, cy + 26], 15, 140, fill=INK, width=4)
    _line(d, [(cx + 44, cy - 14), (cx + 36, cy - 38)])                     # antennae
    _line(d, [(cx + 58, cy - 14), (cx + 62, cy - 38)])
    _dot(d, cx + 36, cy - 40, 6, RED)
    _dot(d, cx + 62, cy - 40, 6, RED)
    d.ellipse([cx - 44, cy - 56, cx + 8, cy - 8], outline=INK, width=5)    # wings
    d.ellipse([cx - 6, cy - 62, cx + 40, cy - 16], outline=INK, width=5)
    _line(d, [(cx - 58, cy + 26), (cx - 82, cy + 34)])                      # sting
    for x, y in [(-84, -34), (-62, -58)]:
        _dot(d, cx + x, cy + y, 4, INK)


def draw_seal(d, x, y, size, font):
    """Woody's signature seal: white-line avatar + "Woody" on red.

    Avatar = cream plush round little person (Woody's current avatar):
    hooded one-piece round body, pale face plate, two bean eyes, small
    smile arc, blush dots — plus a cowboy hat for Woody （胡迪）.
    Strokes >=5px so it survives 4-colour e-ink at seal size.
    `font` is a PIL font (~size*0.24) for "Woody".
    """
    s = size / 84.0
    cx = x + size / 2
    d.rounded_rectangle([x, y, x + size, y + size], 10 * s, fill=RED)
    w = max(4, round(5 * s))
    white = (255, 255, 255)
    # hooded round body: tall blob, wider belly (shifted down for the hat)
    d.rounded_rectangle([cx - 22 * s, y + 14 * s, cx + 22 * s, y + 56 * s],
                        20 * s, outline=white, width=w)
    # little arms at the sides
    d.arc([cx - 29 * s, y + 34 * s, cx - 14 * s, y + 54 * s],
          100, 260, fill=white, width=w)
    d.arc([cx + 14 * s, y + 34 * s, cx + 29 * s, y + 54 * s],
          -80, 80, fill=white, width=w)
    # cowboy hat: rounded crown + wide flat brim (ellipse, front arc)
    d.arc([cx - 13 * s, y + 1 * s, cx + 13 * s, y + 17 * s],
          180, 360, fill=white, width=w)                      # crown top
    d.line([(cx - 13 * s, y + 9 * s), (cx - 13 * s, y + 13 * s)],
           fill=white, width=w)                               # crown sides
    d.line([(cx + 13 * s, y + 9 * s), (cx + 13 * s, y + 13 * s)],
           fill=white, width=w)
    d.ellipse([cx - 29 * s, y + 8 * s, cx + 29 * s, y + 20 * s],
              outline=white, width=w)                         # brim
    # face plate
    d.rounded_rectangle([cx - 15 * s, y + 20 * s, cx + 15 * s, y + 42 * s],
                        9 * s, outline=white, width=w)
    # bean eyes
    for dx in (-7.5, 7.5):
        r = 2.8 * s
        d.ellipse([cx + dx * s - r, y + 29 * s - r,
                   cx + dx * s + r, y + 29 * s + r], fill=white)
    # smile arc
    d.arc([cx - 6 * s, y + 28 * s, cx + 6 * s, y + 40 * s],
          35, 145, fill=white, width=max(3, round(3.5 * s)))
    # blush: two short dash clusters under the eyes
    for dx in (-11, 11):
        r = 1.9 * s
        d.ellipse([cx + dx * s - r, y + 35 * s - r,
                   cx + dx * s + r, y + 35 * s + r], fill=white)
    # stubby feet
    d.line([(cx - 12 * s, y + 56 * s), (cx - 12 * s, y + 59 * s)],
           fill=white, width=w)
    d.line([(cx + 12 * s, y + 56 * s), (cx + 12 * s, y + 59 * s)],
           fill=white, width=w)
    # "Woody" under the avatar
    t = "Woody"
    tw = d.textlength(t, font=font)
    d.text((x + (size - tw) / 2, y + 60 * s), t, font=font,
           fill=white, stroke_width=1, stroke_fill=white)


MOTIFS = {
    "cat": cat, "moon": moon_stars, "plane": paper_plane,
    "lighthouse": lighthouse, "whale": whale, "balloon": balloon,
    "tree": tree, "umbrella": umbrella, "sailboat": sailboat,
    "firefly": firefly_jar, "telescope": telescope, "sun": sleepy_sun,
    "lantern": lantern, "bee": bee,
}

# keyword -> motif, checked in order against the day's text
KEYWORDS = [
    ("lantern", "燈光亮平安夜回家溫暖"),
    ("moon", "月夢睡晚安星"),
    ("umbrella", "雨傘濕"),
    ("sailboat", "船海航遠方"),
    ("whale", "鯨深海大"),
    ("cat", "貓懶窩"),
    ("tree", "樹春花葉生長"),
    ("plane", "飛信想念寄"),
    ("balloon", "氣球天空飄自由"),
    ("lighthouse", "路方向迷指引"),
    ("firefly", "螢夏小蟲"),
    ("telescope", "星空宇宙望"),
    ("sun", "太陽早晨晴醒"),
    ("bee", "忙蜜甜工作"),
]


def pick_motif(date_str, text):
    """Keyword match on the day's text, else rotate by date ordinal."""
    joined = "".join(text)
    for name, keys in KEYWORDS:
        if any(k in joined for k in keys):
            return name
    names = list(MOTIFS)
    y, m, dd = (int(p) for p in date_str.split("-"))
    import datetime
    return names[datetime.date(y, m, dd).toordinal() % len(names)]
