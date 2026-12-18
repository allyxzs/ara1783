#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, deterministic)."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#f472b6"; TITLE = "Women in Sport Atlas"; SUB = 'Portrait medal cards for the women who moved the start line.'; N = "1783"; MOTIF = "medals"
STATS = [('Milestones', '12'), ('Span', '1960-2024'), ('Sports', '7')]
def rgb(h): return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))
A = rgb(ACCENT); BG = rgb("#1a0a12"); CARD = rgb("#2e1220"); TXT = rgb("#fdf2f8"); MUT = rgb("#d8a7bf")
def font(s, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, s) if os.path.exists(p) else ImageFont.load_default()
def motif(d, t):
    if MOTIF == "cones":
        for i, x in enumerate([150, 380, 610, 840]):
            h = int(150 * t) if i < 1 + t * 3 else 30
            d.polygon([(x, 520), (x + 55, 520 - h), (x + 110, 520)], fill=A)
            d.rectangle([x + 22, 520 - h // 2, x + 88, 520 - h // 2 + 16], fill=TXT)
        d.rectangle([90, 524, 1110, 536], fill=A)
    elif MOTIF == "podium":
        for x, h in [(170, 110), (440, 190), (710, 70)]:
            hh = int(h * t) + 8
            d.rounded_rectangle([x, 540 - hh, x + 220, 540], 14, fill=A)
            d.ellipse([x + 72, 540 - hh - 86, x + 148, 540 - hh - 10], outline=TXT, width=9)
    elif MOTIF == "medals":
        for i, x in enumerate([260, 600, 940]):
            r = int(72 * (0.4 + 0.6 * t))
            d.polygon([(x - 34, 300), (x - 6, 300), (x + 10, 392), (x - 18, 392)], fill=A)
            d.polygon([(x + 6, 300), (x + 34, 300), (x + 18, 392), (x - 10, 392)], fill=(249, 168, 212))
            d.ellipse([x - r, 470 - r, x + r, 470 + r], outline=A, width=14)
            d.text((x - 12, 448), str(i + 1), font=font(44, True), fill=TXT)
    elif MOTIF == "stadium":
        for rx, ry, c in [(470, 120, A), (360, 88, (74, 222, 128)), (250, 56, (250, 204, 21))]:
            d.ellipse([600 - rx * t, 440 - ry, 600 + rx * t, 440 + ry], outline=c, width=13)
        d.rectangle([562, 396, 638, 484], outline=TXT, width=6)
    else:  # rings
        cols = [(56, 189, 248), (229, 231, 235), (248, 113, 113), (250, 204, 21), (52, 211, 153)]
        pos = [(300, 420), (600, 420), (900, 420), (450, 492), (750, 492)]
        for (x, y), c in zip(pos, cols):
            r = int(92 * (0.35 + 0.65 * t))
            d.ellipse([x - r, y - r, x + r, y + r], outline=c, width=17)
def frame(t=1.0):
    W, H = 1200, 750
    im = Image.new("RGB", (W, H), BG); d = ImageDraw.Draw(im, "RGBA")
    for i in range(24):
        d.ellipse([-220 + i * 7, -260 + i * 5, 300 - i * 2, 250 - i * 2], fill=A + (7,))
    d.rounded_rectangle([48, 44, W - 48, H - 44], 32, fill=CARD + (238,), outline=A + (130,), width=2)
    d.text((88, 76), "ARA " + N, font=font(26, True), fill=A)
    d.text((88, 112), TITLE, font=font(50, True), fill=TXT)
    sub = SUB if len(SUB) <= 78 else SUB[:77] + "…"
    d.text((88, 178), sub, font=font(24), fill=MUT)
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = W - 330 + i * 78
        d.rounded_rectangle([x, 76, x + 62, 116], 20, fill=A + (255,) if i == 0 else (40, 40, 40, 255))
        d.text((x + 15, 85), lab, font=font(20, True), fill=(20, 20, 20) if i == 0 else TXT)
    motif(d, t)
    for i, (lab, val) in enumerate(STATS):
        x = 88 + i * 348
        d.rounded_rectangle([x, 612, x + 316, 690], 20, fill=BG + (255,), outline=A + (110,))
        d.text((x + 22, 624), lab, font=font(19), fill=MUT)
        d.text((x + 22, 648), val, font=font(32, True), fill=TXT)
    return im
if __name__ == "__main__":
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(0.15 + 0.85 * i / 11) for i in range(12)] + [frame(1.0)] * 4
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")
