#!/usr/bin/env python3
"""Procedural line-art motifs for Woody daily cards.

Each motif draws inside a ~200x150 box centred at (cx, cy).
Black strokes (width>=5 so they survive 4-colour e-ink dithering)
with red/yellow accents, on white. Low non-white ratio by design.
"""
import math

# exact nova-write 4-colour e-ink palette: black / white / yellow / red
INK = (0, 0, 0)
RED = (200, 40, 35)
YEL = (240, 190, 0)
WHITE = (255, 255, 255)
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
    d.arc([cx + 30, cy + 6, cx + 92, cy + 66], 300, 130, fill=INK, width=W)
    d.ellipse([cx - 42, cy - 8, cx + 42, cy + 62],
              fill=WHITE, outline=INK, width=W)  # body behind head
    # ears behind head so bases tuck cleanly
    for s in (-1, 1):
        ear = [(cx + s * 32, cy - 44), (cx + s * 38, cy - 78),
               (cx + s * 6, cy - 58)]
        d.polygon(ear, fill=WHITE)
        _line(d, ear)
    d.ellipse([cx - 34, cy - 62, cx + 34, cy + 4],
              fill=WHITE, outline=INK, width=W)  # head masks overlaps
    _dot(d, cx - 14, cy - 32, 4, INK)
    _dot(d, cx + 14, cy - 32, 4, INK)
    d.arc([cx - 10, cy - 26, cx, cy - 14], 0, 180, fill=INK, width=4)
    d.arc([cx, cy - 26, cx + 10, cy - 14], 0, 180, fill=INK, width=4)
    for s in (-1, 1):
        _line(d, [(cx + s * 26, cy - 24), (cx + s * 52, cy - 30)], w=4)
        _line(d, [(cx + s * 26, cy - 16), (cx + s * 52, cy - 12)], w=4)
    _dot(d, cx, cy + 4, 6, RED)  # collar bell


def moon_stars(d, cx, cy):
    d.pieslice([cx - 62, cy - 62, cx + 62, cy + 62], 55, 305, fill=YEL)
    d.ellipse([cx - 18, cy - 66, cx + 78, cy + 58], fill=WHITE)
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
    # spout arcs + droplets
    d.arc([cx - 38, cy - 64, cx - 12, cy - 20], 180, 270, fill=YEL, width=5)
    d.arc([cx - 12, cy - 64, cx + 14, cy - 20], 270, 360, fill=YEL, width=5)
    for dx, dy, col in [(-38, -60, YEL), (-12, -74, RED), (14, -60, YEL)]:
        _dot(d, cx + dx, cy + dy, 5, col)
    # body arc + tail + belly
    d.arc([cx - 84, cy - 42, cx + 62, cy + 54], 160, 345, fill=INK, width=W)
    _line(d, [(cx + 59, cy - 6), (cx + 90, cy - 36), (cx + 86, cy + 2),
              (cx + 62, cy + 12)])
    _line(d, [(cx - 80, cy + 22), (cx - 30, cy + 38), (cx + 34, cy + 34),
              (cx + 62, cy + 12)])
    _dot(d, cx - 52, cy + 2, 5, INK)
    d.arc([cx - 70, cy + 2, cx - 44, cy + 24], 10, 135, fill=INK, width=4)
    # pectoral fin masked over belly line, clear of waves below
    fin = [(cx - 4, cy + 26), (cx + 12, cy + 48), (cx + 26, cy + 26)]
    d.polygon(fin, fill=WHITE)
    _line(d, fin)
    for x in (cx - 70, cx - 14, cx + 42):
        d.arc([x, cy + 62, x + 46, cy + 84], 180, 360, fill=INK, width=5)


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
        # white fill first so trunk/branch lines and earlier canopy
        # outlines don't show through the blob
        d.ellipse([cx + x - r, cy + y - r, cx + x + r, cy + y + r],
                  fill=WHITE, outline=INK, width=W)
    # fruit placed clear of every canopy outline (no dot straddles a line)
    for x, y in [(-48, -28), (50, -50), (-12, -82), (16, -80), (38, -28)]:
        _dot(d, cx + x, cy + y, 6, RED)  # fruit
    _line(d, [(cx - 56, cy + 70), (cx + 56, cy + 70)], fill=YEL, w=5)
    _dot(d, cx - 70, cy + 58, 4, INK)
    _dot(d, cx + 72, cy + 58, 4, INK)


def umbrella(d, cx, cy):
    d.pieslice([cx - 84, cy - 66, cx + 84, cy + 62], 180, 360, fill=RED)
    for x in (-56, -28, 0, 28, 56):  # scalloped edge
        d.ellipse([cx + x - 14, cy - 14, cx + x + 14, cy + 10],
                  fill=WHITE)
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
    # tripod behind the tube
    _line(d, [(cx - 10, cy + 6), (cx - 44, cy + 72)], w=5)
    _line(d, [(cx - 10, cy + 6), (cx + 24, cy + 72)], w=5)
    _line(d, [(cx - 10, cy + 6), (cx - 10, cy + 68)], w=4)
    # eyepiece stub
    _line(d, [(cx - 66, cy + 36), (cx - 78, cy + 45)], fill=INK, w=10)
    # clean white tapered tube + color collar bands + crisp black frame
    pts = [(cx - 73, cy + 27), (cx + 38, cy - 64),
           (cx + 58, cy - 36), (cx - 59, cy + 45)]
    d.polygon(pts, fill=WHITE)
    _line(d, [(cx - 45, cy + 4), (cx - 30, cy + 25)], fill=YEL, w=6)
    _line(d, [(cx + 18, cy - 48), (cx + 37, cy - 21)], fill=RED, w=6)
    d.line(pts + [pts[0]], fill=INK, width=W, joint="curve")
    for px, py in pts:
        _dot(d, px, py, W / 2, INK)
    _dot(d, cx - 10, cy + 8, 6, INK)  # mount clamp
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
              fill=WHITE, width=4)
        d.arc([cx - rx, cy - 44, cx + rx, cy + 44], 270, 90,
              fill=WHITE, width=4)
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
    _line(d, [(cx - 58, cy + 26), (cx - 82, cy + 34)])
    d.ellipse([cx - 44, cy - 56, cx + 8, cy - 8],
              fill=WHITE, outline=INK, width=5)
    d.ellipse([cx - 6, cy - 62, cx + 40, cy - 16],
              fill=WHITE, outline=INK, width=5)
    # white body -> inset yellow stripes -> black outline on top
    body = [cx - 58, cy - 6, cx + 30, cy + 58]
    d.ellipse(body, fill=WHITE)
    for x in (-34, -12, 10):
        d.arc([cx + x - 16, cy - 1, cx + x + 16, cy + 53], 270, 90,
              fill=YEL, width=9)
    d.ellipse(body, outline=INK, width=W)
    d.ellipse([cx + 22, cy - 16, cx + 72, cy + 34],
              fill=WHITE, outline=INK, width=W)
    _dot(d, cx + 54, cy + 2, 5, INK)
    d.arc([cx + 40, cy + 6, cx + 64, cy + 26], 15, 140, fill=INK, width=4)
    _line(d, [(cx + 44, cy - 14), (cx + 36, cy - 38)])
    _line(d, [(cx + 58, cy - 14), (cx + 62, cy - 38)])
    _dot(d, cx + 36, cy - 40, 6, RED)
    _dot(d, cx + 62, cy - 40, 6, RED)
    for x, y in [(-84, -34), (-62, -58)]:
        _dot(d, cx + x, cy + y, 4, INK)


def puppy(d, cx, cy):
    """Christmas-cup puppy, abstracted to the 4-colour palette: long
    yellow body (no brown/green on this panel), red Santa hat with a
    white pompom, black polka-dot scarf, bow on the tail."""
    # tail curving up behind the body: black under-stroke, yellow core
    tail = _quad_curve((cx - 62, cy + 14), (cx - 88, cy + 2),
                       (cx - 84, cy - 30), 8)
    _line(d, tail, fill=INK, w=16)
    _line(d, tail, fill=YEL, w=8)
    # short legs behind the body (body masks their tops)
    for x in (-52, 6):
        d.rounded_rectangle([cx + x, cy + 32, cx + x + 20, cy + 72],
                            9, fill=YEL, outline=INK, width=5)
    # long body + white belly patch
    d.rounded_rectangle([cx - 70, cy - 4, cx + 42, cy + 50], 26,
                        fill=YEL, outline=INK, width=W)
    d.ellipse([cx - 48, cy + 30, cx + 20, cy + 58], fill=WHITE)
    d.rounded_rectangle([cx - 70, cy - 4, cx + 42, cy + 50], 26,
                        outline=INK, width=W)
    # head overlapping the body's right end, white snout in front
    d.ellipse([cx + 22, cy - 44, cx + 80, cy + 14],
              fill=YEL, outline=INK, width=W)
    d.ellipse([cx + 56, cy - 18, cx + 94, cy + 12],
              fill=WHITE, outline=INK, width=5)
    _dot(d, cx + 88, cy - 6, 6, INK)            # nose
    _dot(d, cx + 62, cy - 22, 5, INK)           # eye
    d.arc([cx + 62, cy - 6, cx + 84, cy + 10], 20, 130,
          fill=INK, width=4)                    # smile
    # Santa hat flopping left: red cone, white brim band, white pompom
    d.polygon([(cx + 30, cy - 38), (cx + 72, cy - 40), (cx + 16, cy - 74)],
              fill=RED)
    _line(d, [(cx + 30, cy - 38), (cx + 16, cy - 74)], fill=INK, w=5)
    _line(d, [(cx + 72, cy - 40), (cx + 16, cy - 74)], fill=INK, w=5)
    _line(d, [(cx + 26, cy - 36), (cx + 76, cy - 38)], fill=INK, w=17)
    _line(d, [(cx + 26, cy - 36), (cx + 76, cy - 38)], fill=WHITE, w=10)
    _dot(d, cx + 14, cy - 74, 11, INK)
    _dot(d, cx + 14, cy - 74, 8, WHITE)         # pompom
    # black polka-dot scarf: neck band + hanging tail over the chest
    _line(d, [(cx + 34, cy - 2), (cx + 40, cy + 34)], fill=INK, w=20)
    d.polygon([(cx + 30, cy + 26), (cx + 52, cy + 26),
               (cx + 48, cy + 62), (cx + 28, cy + 56)], fill=INK)
    for x, y in [(36, 8), (40, 24), (38, 40), (42, 52)]:
        _dot(d, cx + x, cy + y, 3, WHITE)
    # floppy ear in front of the scarf's top, white so it reads against
    # both the yellow head and the black scarf
    ear = (_quad_curve((cx + 40, cy - 36), (cx + 26, cy - 4),
                       (cx + 36, cy + 20), 8)
           + _quad_curve((cx + 36, cy + 20), (cx + 50, cy + 2),
                         (cx + 52, cy - 30), 8)[1:])
    d.polygon(ear, fill=WHITE)
    d.line(ear + [ear[0], ear[1]], fill=INK, width=5, joint="curve")
    # red bow tied at the tail base
    for s in (-1, 1):
        d.polygon([(cx - 66, cy + 2), (cx - 66 + s * 18, cy - 10),
                   (cx - 66 + s * 18, cy + 14)], fill=RED, outline=INK,
                  width=4)
    _dot(d, cx - 66, cy + 2, 5, RED)
    # ground + accents
    _line(d, [(cx - 62, cy + 80), (cx + 62, cy + 80)], fill=YEL, w=5)
    _star(d, cx - 80, cy - 58, 10, YEL)
    _dot(d, cx + 84, cy - 62, 4, INK)


def draw_seal(d, x, y, size, font):
    """Woody's signature seal: white-line avatar + "Woody" on red.

    Avatar = cream plush round little person (Woody's current avatar):
    hooded one-piece round body, pale face plate, two bean eyes, small
    smile arc, blush dots — plus a cowboy hat for Woody （胡迪）.
    Stroke hierarchy at the 84px baseline (scaled by s): outer contour
    and hat brim 4px, face plate / features 3px, smile 2.5px — bold
    enough to survive 4-colour e-ink, fine enough that the face keeps
    clear air around the eyes. `font` is a PIL font (~size*0.24).
    """
    s = size / 84.0
    cx = x + size / 2
    d.rounded_rectangle([x, y, x + size, y + size], 10 * s, fill=RED)
    w_outer = max(1, int(4 * s + 0.5))    # body contour, hat crown + brim
    w_face = max(1, int(3 * s + 0.5))     # face plate, arms, feet
    w_smile = max(1, int(2.5 * s + 0.5))  # smile arc
    # hooded round body: tall blob, wider belly (shifted down for the hat)
    d.rounded_rectangle([cx - 24 * s, y + 14 * s, cx + 24 * s, y + 56 * s],
                        21 * s, outline=WHITE, width=w_outer)
    # little arms at the sides
    d.arc([cx - 31 * s, y + 34 * s, cx - 15 * s, y + 54 * s],
          100, 260, fill=WHITE, width=w_face)
    d.arc([cx + 15 * s, y + 34 * s, cx + 31 * s, y + 54 * s],
          -80, 80, fill=WHITE, width=w_face)
    # cowboy hat. First paint the brim's disc back to red so the head's
    # top arc doesn't show through / collide with the brim, then crown
    # and brim outline on top of the cleaned ground.
    d.ellipse([cx - 29 * s, y + 8 * s, cx + 29 * s, y + 20 * s], fill=RED)
    d.arc([cx - 13 * s, y + 1 * s, cx + 13 * s, y + 17 * s],
          180, 360, fill=WHITE, width=w_outer)                # crown top
    d.line([(cx - 13 * s, y + 9 * s), (cx - 13 * s, y + 13 * s)],
           fill=WHITE, width=w_outer)                         # crown sides
    d.line([(cx + 13 * s, y + 9 * s), (cx + 13 * s, y + 13 * s)],
           fill=WHITE, width=w_outer)
    d.ellipse([cx - 29 * s, y + 8 * s, cx + 29 * s, y + 20 * s],
              outline=WHITE, width=w_outer)                  # brim
    # face plate: widened so eyes/blush keep clear air from the edge
    d.rounded_rectangle([cx - 16.5 * s, y + 24 * s, cx + 16.5 * s, y + 46 * s],
                        10 * s, outline=WHITE, width=w_face)
    # bean eyes
    for dx in (-7.5, 7.5):
        r = 2.8 * s
        d.ellipse([cx + dx * s - r, y + 32 * s - r,
                   cx + dx * s + r, y + 32 * s + r], fill=WHITE)
    # smile arc
    d.arc([cx - 6 * s, y + 31 * s, cx + 6 * s, y + 42 * s],
          35, 145, fill=WHITE, width=w_smile)
    # blush: two dots under the eyes, clear of the face-plate edge
    for dx in (-11.5, 11.5):
        r = 1.9 * s
        d.ellipse([cx + dx * s - r, y + 38 * s - r,
                   cx + dx * s + r, y + 38 * s + r], fill=WHITE)
    # stubby feet
    d.line([(cx - 12 * s, y + 56 * s), (cx - 12 * s, y + 59 * s)],
           fill=WHITE, width=w_face)
    d.line([(cx + 12 * s, y + 56 * s), (cx + 12 * s, y + 59 * s)],
           fill=WHITE, width=w_face)
    # "Woody" under the avatar, lifted 2.5px so the y descender clears
    # the seal's bottom edge
    t = "Woody"
    tw = d.textlength(t, font=font)
    d.text((x + (size - tw) / 2, y + 57.5 * s), t, font=font,
           fill=WHITE, stroke_width=max(1, int(0.7 * s + 0.5)),
           stroke_fill=WHITE)


MOTIFS = {
    "cat": cat, "moon": moon_stars, "plane": paper_plane,
    "lighthouse": lighthouse, "whale": whale, "balloon": balloon,
    "tree": tree, "umbrella": umbrella, "sailboat": sailboat,
    "firefly": firefly_jar, "telescope": telescope, "sun": sleepy_sun,
    "lantern": lantern, "bee": bee, "puppy": puppy,
}

# keyword phrases -> motif, checked in order against the day's text.
# Phrases, not single characters: a lone 大/小/平/安 must not trigger a
# motif. Specific festival words come first so e.g. 平安夜 beats 燈火.
KEYWORDS = [
    # puppy first: 聖誕狗 / 小狗 must beat the generic 聖誕 below
    # (festival priority in pick_motif2 still wins on the day itself)
    ("puppy", ("小狗", "狗狗", "聖誕狗", "臘腸狗", "柴犬",
               "puppy", "Puppy")),
    ("christmas_tree", ("聖誕", "平安夜")),
    ("cake", ("生日", "蛋糕")),
    ("qixi", ("七夕", "鵲橋", "情人節")),
    ("tangyuan", ("湯圓", "元宵")),
    ("mooncake", ("月餅", "中秋")),
    ("zongzi", ("粽子", "端午")),
    ("firecracker", ("鞭炮", "除夕", "春節", "過年")),
    ("fireworks", ("煙火", "煙花", "跨年", "元旦")),
    ("pumpkin", ("萬聖", "南瓜")),
    ("lantern", ("燈火", "燈籠", "溫暖")),
    ("whale", ("鯨", "深海")),
    ("moon", ("月亮", "月光", "晚安", "好夢", "夢境")),
    ("umbrella", ("雨傘", "撐傘", "傘下")),
    ("sailboat", ("帆船", "航海", "出航", "船帆")),
    ("cat", ("貓咪", "貓兒", "擼貓")),
    ("tree", ("大樹", "小樹", "樹葉", "春天", "花開", "生長")),
    ("plane", ("紙飛機", "飛機", "想念", "寄信", "遠行")),
    ("balloon", ("氣球", "熱氣球", "天空", "自由", "飄浮")),
    ("lighthouse", ("燈塔", "迷路", "方向", "指引")),
    ("firefly", ("螢火蟲", "螢火", "夏夜", "蟲鳴")),
    ("telescope", ("星空", "宇宙", "望遠鏡", "銀河")),
    ("sun", ("太陽", "早晨", "晴天", "醒來", "陽光")),
    ("bee", ("蜜蜂", "蜂蜜", "忙碌", "工作", "甜蜜")),
    ("snow", ("下雪", "雪花", "雪人", "積雪")),
    ("rain", ("下雨", "雨天", "雨聲", "淋濕")),
]


def _keyword_motif(text):
    joined = "".join(text)
    for name, phrases in KEYWORDS:
        if any(ph in joined for ph in phrases):
            return name
    return None


def pick_motif(date_str, text):
    """Keyword match on the day's text, else rotate by date ordinal."""
    hit = _keyword_motif(text)
    if hit:
        return hit
    names = list(MOTIFS)
    y, m, dd = (int(p) for p in date_str.split("-"))
    import datetime
    return names[datetime.date(y, m, dd).toordinal() % len(names)]


# ---------- weather motifs ----------

def _cloud(d, cx, cy, s=1.0):
    """Seamless cloud via outer-black / inner-white mask (occludes bg)."""
    puffs = [(-38, 8, 30), (-6, -12, 38), (34, 6, 32)]
    for dx, dy, r in puffs:
        _dot(d, cx + dx * s, cy + dy * s, r * s, INK)
    d.rectangle([cx - 38 * s, cy + 6 * s, cx + 34 * s, cy + 38 * s], fill=INK)
    for dx, dy, r in puffs:
        _dot(d, cx + dx * s, cy + dy * s, r * s - W, WHITE)
    d.rectangle([cx - 38 * s, cy + 8 * s, cx + 34 * s, cy + 38 * s - W],
                fill=WHITE)


def sunny(d, cx, cy):
    for i in range(8):
        ang = i * math.pi / 4
        _line(d, [(cx + 54 * math.cos(ang), cy + 54 * math.sin(ang)),
                  (cx + 80 * math.cos(ang), cy + 80 * math.sin(ang))],
              fill=YEL if i % 2 else RED, w=7)
    d.ellipse([cx - 48, cy - 48, cx + 48, cy + 48], fill=YEL)
    d.ellipse([cx - 48, cy - 48, cx + 48, cy + 48], outline=INK, width=5)
    _dot(d, cx - 16, cy - 10, 5, INK)
    _dot(d, cx + 16, cy - 10, 5, INK)
    d.arc([cx - 16, cy - 4, cx + 16, cy + 28], 15, 165, fill=INK, width=5)
    _dot(d, cx - 30, cy + 10, 7, RED)
    _dot(d, cx + 30, cy + 10, 7, RED)


def cloudy(d, cx, cy):
    _cloud(d, cx, cy - 6, 1.15)
    _dot(d, cx - 24, cy + 58, 4, INK)
    _dot(d, cx + 30, cy + 64, 4, INK)


def partly_cloudy(d, cx, cy):
    for i in range(6):
        ang = math.pi + i * math.pi / 5.5
        _line(d, [(cx - 38 + 34 * math.cos(ang), cy - 34 + 34 * math.sin(ang)),
                  (cx - 38 + 52 * math.cos(ang), cy - 34 + 52 * math.sin(ang))],
              fill=YEL, w=6)
    d.ellipse([cx - 70, cy - 66, cx - 6, cy - 2], fill=YEL)
    d.ellipse([cx - 70, cy - 66, cx - 6, cy - 2], outline=INK, width=5)
    _dot(d, cx - 48, cy - 40, 4, INK)
    _dot(d, cx - 28, cy - 40, 4, INK)
    d.arc([cx - 48, cy - 38, cx - 28, cy - 18], 15, 165, fill=INK, width=4)
    _cloud(d, cx + 16, cy + 26, 0.95)


def rain(d, cx, cy):
    _cloud(d, cx, cy - 34, 1.05)
    for x, y in [(-52, 22), (-18, 34), (18, 22), (52, 34), (-34, 52), (34, 56)]:
        _line(d, [(cx + x, cy + y), (cx + x - 10, cy + y + 24)],
              fill=RED if x == 18 else INK, w=6)


def snow(d, cx, cy):
    _cloud(d, cx, cy - 38, 1.0)
    for x, y in [(-52, 26), (-16, 40), (20, 26), (54, 42), (-34, 62), (38, 66)]:
        for ang in (0, math.pi / 3, 2 * math.pi / 3):
            _line(d, [(cx + x - 11 * math.cos(ang), cy + y - 11 * math.sin(ang)),
                      (cx + x + 11 * math.cos(ang), cy + y + 11 * math.sin(ang))],
                  fill=INK, w=4)
        _dot(d, cx + x, cy + y, 3, RED)


def wind(d, cx, cy):
    # (y, x0, x1, radius, curl_up, color): arc meets line tangentially
    for y, x0, x1, r, up, col in [
        (-28, -76, 12, 20, True, INK),
        (2, -84, 58, 22, True, RED),
        (26, -74, 44, 20, False, INK),
        (48, -56, -2, 16, False, YEL),
    ]:
        _line(d, [(cx + x0, cy + y), (cx + x1, cy + y)], fill=col, w=W)
        if up:
            box = [cx + x1 - r, cy + y + W / 2 - 2 * r,
                   cx + x1 + r, cy + y + W / 2]
            d.arc(box, 170, 90, fill=col, width=W)
        else:
            box = [cx + x1 - r, cy + y - W / 2,
                   cx + x1 + r, cy + y - W / 2 + 2 * r]
            d.arc(box, 270, 190, fill=col, width=W)
    for x, y, col in [(-64, -56, RED), (78, -50, YEL), (76, 52, YEL)]:
        _dot(d, cx + x, cy + y, 5, col)


def fog(d, cx, cy):
    _cloud(d, cx, cy - 40, 0.9)
    for i, (y, x0, x1) in enumerate([(18, -72, 56), (40, -48, 76),
                                      (62, -76, 34)]):
        _line(d, [(cx + x0, cy + y), (cx + x1, cy + y)],
              fill=RED if i == 1 else INK, w=6)


def thunder(d, cx, cy):
    _cloud(d, cx, cy - 40, 1.05)
    d.polygon([(cx + 12, cy + 2), (cx - 22, cy + 52), (cx + 2, cy + 52),
               (cx - 14, cy + 88), (cx + 34, cy + 34), (cx + 8, cy + 34)],
              fill=YEL, outline=INK, width=5)
    for x, y in [(-58, 18), (56, 14), (-42, 52)]:
        _line(d, [(cx + x, cy + y), (cx + x - 9, cy + y + 22)], w=6)


# ---------- festival motifs ----------

def christmas_tree(d, cx, cy):
    _line(d, [(cx - 12, cy + 44), (cx - 12, cy + 68)])
    _line(d, [(cx + 12, cy + 44), (cx + 12, cy + 68)])
    _line(d, [(cx - 34, cy + 68), (cx + 34, cy + 68)], fill=RED)
    # bottom-to-top white fill so upper tiers mask lower apexes
    for hw, top, bot in [(70, -6, 46), (52, -38, 12), (34, -66, -22)]:
        pts = [(cx, cy + top), (cx - hw, cy + bot), (cx + hw, cy + bot)]
        d.polygon(pts, fill=WHITE)
        d.line(pts + [pts[0]], fill=INK, width=W, joint="curve")
        for px, py in pts:
            _dot(d, px, py, W / 2, INK)
    _star(d, cx, cy - 76, 15, YEL)
    for x, y, col in [(-10, -34, RED), (12, -28, YEL),
                      (-22, 0, YEL), (18, 2, RED),
                      (-38, 32, RED), (0, 28, RED), (38, 32, YEL)]:
        _dot(d, cx + x, cy + y, 7, col)
    for x, y in [(-84, -52), (84, -64), (-78, 30), (80, 8)]:
        _dot(d, cx + x, cy + y, 4, INK)


def fireworks(d, cx, cy):
    for bx, by, r, col in [(-38, -34, 44, RED), (44, -48, 36, YEL),
                           (6, 22, 30, INK)]:
        for i in range(10):
            ang = i * math.pi / 5
            _line(d, [(cx + bx + r * 0.45 * math.cos(ang),
                       cy + by + r * 0.45 * math.sin(ang)),
                      (cx + bx + r * math.cos(ang),
                       cy + by + r * math.sin(ang))], fill=col, w=5)
        _dot(d, cx + bx, cy + by, 6, col)
    _line(d, [(cx - 62, cy + 78), (cx + 62, cy + 78)], fill=YEL, w=5)


def firecracker(d, cx, cy):
    d.ellipse([cx - 10, cy - 84, cx + 10, cy - 64], outline=RED, width=5)
    _line(d, [(cx, cy - 64), (cx, cy + 56)], fill=INK, w=5)
    # 5 pairs of angled red capsules (black outer + red inner round-cap)
    for i in range(5):
        y = cy - 52 + i * 22
        for s in (-1, 1):
            _line(d, [(cx, y + 3), (cx + s * 14, y)], fill=INK, w=4)
            seg = [(cx + s * 16, y), (cx + s * 42, y + 8)]
            _line(d, seg, fill=INK, w=16)
            _line(d, seg, fill=RED, w=8)
    _star(d, cx, cy + 68, 12, YEL)
    _dot(d, cx, cy + 68, 5, RED)
    _star(d, cx - 78, cy - 54, 11, YEL)
    _star(d, cx + 78, cy + 26, 10, YEL)
    _dot(d, cx + 72, cy - 66, 5, RED)
    _dot(d, cx - 74, cy + 48, 5, RED)


def tangyuan(d, cx, cy):
    d.arc([cx - 76, cy - 2, cx + 76, cy + 82], 0, 180, fill=INK, width=W)
    _line(d, [(cx - 73, cy + 40), (cx + 73, cy + 40)])
    _line(d, [(cx - 34, cy + 86), (cx + 34, cy + 86)], fill=RED)
    # outer two first, center ball in front; white fill masks bowl rim
    for x, y in [(-38, 26), (38, 26), (0, 18)]:
        d.ellipse([cx + x - 22, cy + y - 22, cx + x + 22, cy + y + 22],
                  fill=WHITE, outline=INK, width=W)
        _dot(d, cx + x, cy + y - 4, 5, RED)
    for x in (-30, 0, 30):  # steam
        d.arc([cx + x - 12, cy - 56, cx + x + 12, cy - 18],
              270, 90, fill=YEL, width=5)
    _star(d, cx - 84, cy - 44, 10)
    _star(d, cx + 84, cy - 44, 10, RED)


def _quad_curve(p0, p1, p2, steps=10):
    pts = []
    for k in range(steps + 1):
        t = k / steps
        u = 1 - t
        pts.append((u * u * p0[0] + 2 * u * t * p1[0] + t * t * p2[0],
                    u * u * p0[1] + 2 * u * t * p1[1] + t * t * p2[1]))
    return pts


def _closed_bspline(ctrl, steps=8):
    out = []
    n = len(ctrl)
    for i in range(n):
        p0, p1, p2 = ctrl[(i - 1) % n], ctrl[i], ctrl[(i + 1) % n]
        a = ((p0[0] + p1[0]) / 2, (p0[1] + p1[1]) / 2)
        b = ((p1[0] + p2[0]) / 2, (p1[1] + p2[1]) / 2)
        out.extend(_quad_curve(a, p1, b, steps)[:-1])
    return out


def mooncake(d, cx, cy):
    # 12-petal scalloped golden crust (outer black petals + inner yellow mask)
    ring_r, r_out, r_in = 52, 18, 12
    centers = [(cx + ring_r * math.cos(i * math.pi / 6),
                cy + ring_r * math.sin(i * math.pi / 6)) for i in range(12)]
    for px, py in centers:
        _dot(d, px, py, r_out, INK)
    _dot(d, cx, cy, 56, YEL)
    for px, py in centers:
        _dot(d, px, py, r_in, YEL)
    # inner embossed medallion: white face + red traditional frame + "月"
    d.ellipse([cx - 44, cy - 44, cx + 44, cy + 44],
              fill=WHITE, outline=INK, width=5)
    d.rounded_rectangle([cx - 26, cy - 26, cx + 26, cy + 26],
                        6, outline=RED, width=4)
    _line(d, [(cx - 10, cy - 15), (cx - 10, cy + 4), (cx - 14, cy + 15)],
          fill=RED, w=5)
    _line(d, [(cx - 10, cy - 15), (cx + 12, cy - 15),
              (cx + 12, cy + 15), (cx + 6, cy + 12)], fill=RED, w=5)
    _line(d, [(cx - 9, cy - 5), (cx + 11, cy - 5)], fill=RED, w=5)
    _line(d, [(cx - 9, cy + 4), (cx + 11, cy + 4)], fill=RED, w=5)
    _star(d, cx - 82, cy - 58, 11, YEL)
    _star(d, cx + 84, cy + 42, 10, RED)
    _dot(d, cx + 78, cy - 52, 4, INK)


def zongzi(d, cx, cy):
    # red hanging loop at top (tucks behind the body)
    d.ellipse([cx - 12, cy - 82, cx + 12, cy - 50], outline=RED, width=5)
    # protruding steamed reed-leaf tip behind the right flank
    leaf_top = _quad_curve((cx + 24, cy + 4), (cx + 56, cy - 22),
                           (cx + 84, cy - 20), 10)
    leaf_bot = _quad_curve((cx + 84, cy - 20), (cx + 72, cy + 16),
                           (cx + 46, cy + 30), 10)
    leaf_poly = leaf_top + leaf_bot[1:]
    d.polygon(leaf_poly, fill=YEL)
    d.line(leaf_poly + [leaf_poly[0], leaf_poly[1]],
           fill=INK, width=5, joint="curve")
    _line(d, _quad_curve((cx + 38, cy + 10), (cx + 60, cy - 4),
                         (cx + 77, cy - 15), 6), fill=INK, w=4)
    # plump rounded-triangle body (C1 smooth closed B-spline)
    ctrl = [(cx, cy - 74), (cx + 34, cy - 8), (cx + 78, cy + 52),
            (cx, cy + 56), (cx - 78, cy + 52), (cx - 34, cy - 8)]
    poly = _closed_bspline(ctrl, steps=8)
    d.polygon(poly, fill=WHITE)
    # diagonal leaf-overlap fold + reed veins
    _line(d, _quad_curve(poly[46], (cx + 6, cy - 14), poly[15], 8),
          fill=INK, w=5)
    _line(d, [(cx - 34, cy + 18), (cx - 18, cy + 30)], fill=YEL, w=4)
    _line(d, [(cx - 42, cy + 30), (cx - 26, cy + 42)], fill=YEL, w=4)
    d.line(poly + [poly[0], poly[1]], fill=INK, width=W, joint="curve")
    # criss-cross red binding twine anchored on the body edge
    _line(d, [poly[11], poly[31]], fill=RED, w=6)
    _line(d, [poly[45], poly[25]], fill=RED, w=6)
    # centre knot + two dangling string ends
    kx, ky = cx, cy + 20
    _dot(d, kx, ky, 7, RED)
    _line(d, _quad_curve((kx, ky), (kx - 8, ky + 10), (kx - 13, cy + 38), 6),
          fill=RED, w=5)
    _line(d, _quad_curve((kx, ky), (kx + 9, ky + 9), (kx + 15, cy + 36), 6),
          fill=RED, w=5)
    _line(d, [(cx - 56, cy + 68), (cx + 56, cy + 68)], fill=YEL, w=5)
    _dot(d, cx - 74, cy - 42, 4, INK)
    _star(d, cx - 78, cy + 12, 9, YEL)


def qixi(d, cx, cy):
    # two hearts over a magpie bridge arc
    for hx, col in [(-40, RED), (40, YEL)]:
        d.pieslice([cx + hx - 30, cy - 58, cx + hx, cy - 28], 180, 360,
                   fill=col)
        d.pieslice([cx + hx, cy - 58, cx + hx + 30, cy - 28], 180, 360,
                   fill=col)
        # top vertices exactly on the lobes' diameter line (cy-43) and
        # at the lobes' outer edges, so no white seam opens between
        # the pieslices and the triangle
        d.polygon([(cx + hx - 30, cy - 43), (cx + hx + 30, cy - 43),
                   (cx + hx, cy + 6)], fill=col)
    d.arc([cx - 88, cy - 6, cx + 88, cy + 96], 180, 360, fill=INK, width=W)
    for x in (-60, -30, 0, 30, 60):  # bridge planks / magpies
        y = cy + 45 - int(38 * math.cos(x / 88 * math.pi / 2))
        _dot(d, cx + x, y, 6, INK)
    _star(d, cx, cy - 76, 12)
    _star(d, cx - 84, cy - 66, 9, RED)
    _star(d, cx + 84, cy - 66, 9)


def cake(d, cx, cy):
    for x in (-28, 0, 28):  # candles behind top rim
        _line(d, [(cx + x, cy - 34), (cx + x, cy - 58)], fill=YEL, w=7)
        _dot(d, cx + x, cy - 68, 7, RED)
    d.rectangle([cx - 66, cy + 6, cx + 66, cy + 58], fill=WHITE)
    # icing drips tucked right under the lower tier's top black bar
    for x in (-60, -36, -12, 12, 36):
        d.arc([cx + x, cy - 2, cx + x + 24, cy + 22], 0, 180,
              fill=RED, width=5)
    d.rectangle([cx - 66, cy + 6, cx + 66, cy + 58], outline=INK, width=W)
    d.rectangle([cx - 46, cy - 34, cx + 46, cy + 6],
                fill=WHITE, outline=INK, width=W)
    _line(d, [(cx - 82, cy + 60), (cx + 82, cy + 60)], fill=RED)
    _star(d, cx - 84, cy - 52, 10)
    _star(d, cx + 84, cy - 52, 10)


def pumpkin(d, cx, cy):
    d.ellipse([cx - 64, cy - 44, cx + 64, cy + 62], fill=YEL)
    d.ellipse([cx - 64, cy - 44, cx + 64, cy + 62], outline=INK, width=5)
    for rx in (26, 48):
        d.arc([cx - rx, cy - 44, cx + rx, cy + 62], 90, 270,
              fill=INK, width=4)
        d.arc([cx - rx, cy - 44, cx + rx, cy + 62], 270, 90,
              fill=INK, width=4)
    _line(d, [(cx, cy - 44), (cx + 8, cy - 70)], w=9)
    d.polygon([(cx - 34, cy - 8), (cx - 12, cy - 8), (cx - 23, cy + 10)],
              fill=INK)
    d.polygon([(cx + 12, cy - 8), (cx + 34, cy - 8), (cx + 23, cy + 10)],
              fill=INK)
    d.arc([cx - 34, cy + 8, cx + 34, cy + 50], 15, 165, fill=RED, width=7)


WEATHER_MOTIFS = {
    "sunny": "sunny", "cloudy": "cloudy", "partly": "partly",
    "rain": "rain", "snow": "snow", "wind": "wind",
    "fog": "fog", "thunder": "thunder",
}

MOTIFS.update({
    "sunny": sunny, "cloudy": cloudy, "partly": partly_cloudy,
    "rain": rain, "snow": snow, "wind": wind, "fog": fog,
    "thunder": thunder,
    "christmas_tree": christmas_tree, "fireworks": fireworks,
    "firecracker": firecracker, "tangyuan": tangyuan,
    "mooncake": mooncake, "zongzi": zongzi, "qixi": qixi,
    "cake": cake, "pumpkin": pumpkin,
})

# Fixed Gregorian festivals: (month, day) -> (festival name, motif)
FIXED_FESTIVALS = {
    (1, 1): ("元旦", "fireworks"),
    (2, 14): ("情人節", "qixi"),
    (6, 1): ("兒童節", "balloon"),
    (10, 1): ("國慶", "fireworks"),
    (10, 31): ("萬聖節", "pumpkin"),
    (12, 24): ("平安夜", "christmas_tree"),
    (12, 25): ("聖誕節", "christmas_tree"),
    (12, 31): ("跨年", "fireworks"),
}

# Lunar festivals, Gregorian dates for 2026-2027 (checked 2026-12-24
# against multiple published festival tables; extend yearly).
LUNAR_FESTIVALS = {
    "2026-02-16": ("除夕", "firecracker"),
    "2026-02-17": ("春節", "firecracker"),
    "2026-03-03": ("元宵", "tangyuan"),
    "2026-06-19": ("端午", "zongzi"),
    "2026-08-19": ("七夕", "qixi"),
    "2026-09-25": ("中秋", "mooncake"),
    "2027-02-05": ("除夕", "firecracker"),
    "2027-02-06": ("春節", "firecracker"),
    "2027-02-20": ("元宵", "tangyuan"),
    "2027-06-09": ("端午", "zongzi"),
    "2027-08-08": ("七夕", "qixi"),
    "2027-09-15": ("中秋", "mooncake"),
}

# date-rotation pool: the original everyday motifs only
ROTATION = ["cat", "moon", "plane", "lighthouse", "whale", "balloon",
            "tree", "umbrella", "sailboat", "firefly", "telescope",
            "sun", "lantern", "bee", "puppy"]


def festival_for(date_str):
    """(festival name, motif) for a date, or None."""
    if date_str in LUNAR_FESTIVALS:
        return LUNAR_FESTIVALS[date_str]
    y, m, dd = (int(p) for p in date_str.split("-"))
    return FIXED_FESTIVALS.get((m, dd))


def pick_motif2(date_str, text, weather=None):
    """Priority: festival > weather > text keyword > date rotation.

    Returns (motif, festival_name_or_None)."""
    fest = festival_for(date_str)
    if fest:
        return fest[1], fest[0]
    if weather:
        return WEATHER_MOTIFS[weather], None
    hit = _keyword_motif(text)
    if hit:
        return hit, None
    import datetime
    y, m, dd = (int(p) for p in date_str.split("-"))
    return ROTATION[datetime.date(y, m, dd).toordinal() % len(ROTATION)], None
