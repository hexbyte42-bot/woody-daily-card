#!/usr/bin/env python3
"""Snap an image to the exact 4-colour e-ink palette without random dither.

Intended for native-palette illustrations and external AI-generated images.
Uses exact palette mapping plus optional 3x3 majority cleanup of isolated specks
(outlines >=3px survive). Writes a 552x768 PNG ready for nova-write --nearest.

Examples:
  python tools/ink_snap.py ai-art.png out.png --mode cover --majority 1
  python tools/ink_snap.py poster.jpg out.png --mode contain --bg 255,255,255
"""
import argparse
from collections import Counter
from PIL import Image, ImageOps

W, H = 552, 768
PAL = [(0, 0, 0), (255, 255, 255), (245, 205, 0), (200, 0, 0)]


def fit_image(im, mode, bg):
    im = ImageOps.exif_transpose(im).convert("RGB")
    iw, ih = im.size
    if mode == "contain":
        scale = min(W / iw, H / ih)
        nw, nh = max(1, round(iw * scale)), max(1, round(ih * scale))
        canvas = Image.new("RGB", (W, H), bg)
        resized = im.resize((nw, nh), Image.Resampling.LANCZOS)
        canvas.paste(resized, ((W - nw) // 2, (H - nh) // 2))
        return canvas
    scale = max(W / iw, H / ih)
    nw, nh = max(W, round(iw * scale)), max(H, round(ih * scale))
    resized = im.resize((nw, nh), Image.Resampling.LANCZOS)
    x0, y0 = (nw - W) // 2, (nh - H) // 2
    return resized.crop((x0, y0, x0 + W, y0 + H))


def nearest_idx(c):
    r, g, b = c
    # Compuphase redmean squared distance, zero saturation penalty on pre-tuned art.
    out = []
    for i, (pr, pg, pb) in enumerate(PAL):
        rm = (r + pr) / 2.0
        dr, dg, db = r - pr, g - pg, b - pb
        d = (2.0 + rm / 256.0) * dr * dr + 4.0 * dg * dg + (2.0 + (255.0 - rm) / 256.0) * db * db
        out.append((d, i))
    return min(out)[1]


def majority_pass(codes):
    out = bytearray(codes)
    for y in range(1, H - 1):
        for x in range(1, W - 1):
            cnt = Counter(codes[y * W + x + dx + dy * W] for dy in (-1, 0, 1) for dx in (-1, 0, 1))
            win, n = cnt.most_common(1)[0]
            # Only replace an isolated minority pixel with a strong local majority (>=6/9).
            if codes[y * W + x] != win and n >= 6:
                out[y * W + x] = win
    return bytes(out)


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("src")
    ap.add_argument("dst")
    ap.add_argument("--mode", choices=["cover", "contain"], default="cover")
    ap.add_argument("--bg", default="255,255,255")
    ap.add_argument("--majority", type=int, default=0, help="passes of 3x3 majority cleanup")
    args = ap.parse_args()
    bg = tuple(int(v) for v in args.bg.split(","))
    assert len(bg) == 3
    fitted = fit_image(Image.open(args.src), args.mode, bg)
    pixels = fitted.get_flattened_data() if hasattr(fitted, 'get_flattened_data') else fitted.getdata()
    codes = bytes(nearest_idx(c) for c in pixels)
    for _ in range(args.majority):
        codes = majority_pass(codes)
    out = Image.new("RGB", (W, H))
    out.putdata([PAL[c] for c in codes])
    out.save(args.dst)
    vd = sum(codes[y * W + x] != codes[(y + 1) * W + x] for y in range(H - 1) for x in range(W)) / (W * (H - 1))
    hd = sum(codes[y * W + x] != codes[y * W + x + 1] for y in range(H) for x in range(W - 1)) / ((W - 1) * H)
    cnt = [codes.count(i) / (W * H) * 100 for i in range(4)]
    print(f"saved {args.dst} (mode={args.mode}, majority={args.majority})")
    print(f"vAdj={vd*100:.2f}% hAdj={hd*100:.2f}% edge={(vd+hd)*100:.2f}% K/W/Y/R={cnt[0]:.1f}/{cnt[1]:.1f}/{cnt[2]:.1f}/{cnt[3]:.1f}%")


if __name__ == "__main__":
    main()
