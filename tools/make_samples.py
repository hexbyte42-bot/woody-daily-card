#!/usr/bin/env python3
"""Regenerate motif-samples.png (all motifs, labelled) and
seal-sample.png (stamp at card size + seal enlarged) in the repo root.
Run after touching motifs.py / draw_seal to eyeball every motif."""
import os
import random
import sys

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import motifs  # noqa: E402
from make_card import font_path, stamp_seal  # noqa: E402


def motif_samples():
    names = list(motifs.MOTIFS)
    cols, cw, ch = 6, 220, 220
    rows = (len(names) + cols - 1) // cols
    img = Image.new("RGB", (cols * cw, rows * ch), motifs.WHITE)
    d = ImageDraw.Draw(img)
    label = ImageFont.truetype(
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 20)
    for i, name in enumerate(names):
        cx = (i % cols) * cw + cw // 2
        cy = (i // cols) * ch + 100
        motifs.MOTIFS[name](d, cx, cy)
        w = d.textlength(name, font=label)
        d.text((cx - w / 2, (i // cols) * ch + 194), name,
               font=label, fill=motifs.INK)
    img.save(os.path.join(ROOT, "motif-samples.png"))
    print(f"wrote motif-samples.png ({len(names)} motifs)")


def seal_sample():
    wenkai = font_path("wenkai-tc/fonts/TTF/LXGWWenKaiTC-Medium.ttf")
    img = Image.new("RGB", (420, 240), motifs.WHITE)
    # left: the stamp exactly as it lands on a card (specks + rotation)
    seal = stamp_seal(wenkai, random.Random(20261224), -0.48)
    img.paste(seal, (20, 78), seal)
    # right: enlarged, unrotated, to judge the avatar strokes
    motifs.draw_seal(ImageDraw.Draw(img), 150, 20, 200,
                     ImageFont.truetype(wenkai, 48))
    img.save(os.path.join(ROOT, "seal-sample.png"))
    print("wrote seal-sample.png")


if __name__ == "__main__":
    motif_samples()
    seal_sample()
