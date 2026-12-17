#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (960x540) with PIL.

Scene mirrors the real UI: dark premium tower dashboard, amber accent,
risk-matrix cards with traffic lights (demo scores: storm 60 amber,
icing 78 red, birds 48 amber, vibration 29 green, maintenance 66 amber,
overall 66). The rotor turning is the animated element.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 960, 540
BG = (20, 17, 12)
CARD = (38, 33, 24)
AMBER = (255, 176, 46)
CREAM = (242, 236, 221)
MUTED = (201, 188, 156)
GREEN = (61, 220, 132)
RED = (255, 90, 78)

DIMS = [("Storm", 60, AMBER), ("Icing", 78, RED), ("Birds", 48, AMBER),
        ("Vibration", 29, GREEN), ("Maintenance", 66, AMBER)]


def fonte(tamanho, negrito=False):
    nomes = ["DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf",
             "DejaVuSansMono-Bold.ttf" if negrito else "DejaVuSansMono.ttf"]
    for nome in nomes:
        caminho = "/usr/share/fonts/truetype/dejavu/" + nome
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def cena(angulo):
    img = Image.new("RGB", (L, A), BG)
    dr = ImageDraw.Draw(img, "RGBA")
    # amber glow top-right
    for r in range(320, 0, -40):
        dr.ellipse([L - r, -r // 2, L + r // 3, r], fill=(255, 176, 46, 7))
    dr.text((36, 28), "ARA 1043 — Wind Energy Guardian", font=fonte(30, True), fill=CREAM)
    dr.text((36, 68), "protects the turbine, prevents the risk · EN / PT / ES",
            font=fonte(16), fill=MUTED)
    # tower card
    dr.rounded_rectangle([36, 104, 330, 470], 22, fill=CARD, outline=(255, 176, 46, 90), width=2)
    cx, cy = 183, 205
    for k in range(3):
        a = math.radians(angulo + 120 * k - 90)
        tip = (cx + 92 * math.cos(a), cy + 92 * math.sin(a))
        side = (cx + 10 * math.cos(a + 1.9), cy + 10 * math.sin(a + 1.9))
        dr.polygon([(cx, cy), side, tip], fill=CREAM)
    dr.polygon([(172, 400), (180, 212), (188, 212), (196, 400)], fill=(232, 223, 200))
    dr.ellipse([cx - 13, cy - 13, cx + 13, cy + 13], fill=AMBER)
    dr.ellipse([cx - 5, cy - 34, cx + 5, cy - 24], fill=RED)
    dr.ellipse([110, 396, 256, 410], fill=(255, 176, 46, 70))
    dr.text((183, 416), "OVERALL RISK", font=fonte(13, True), fill=MUTED, anchor="ma")
    dr.text((183, 432), "66", font=fonte(40, True), fill=AMBER, anchor="ma")
    # risk matrix cards (2 columns x 3 rows, last cell = recommendation)
    x0, y0, w, h, gap = 356, 104, 272, 112, 16
    for i, (nome, score, cor) in enumerate(DIMS):
        x = x0 + (i % 2) * (w + gap)
        y = y0 + (i // 2) * (h + gap)
        dr.rounded_rectangle([x, y, x + w, y + h], 18, fill=CARD, outline=(255, 255, 255, 28), width=1)
        dr.text((x + 18, y + 14), nome, font=fonte(18, True), fill=CREAM)
        for j, c in enumerate([GREEN, AMBER, RED]):
            on = c == cor
            dr.ellipse([x + w - 78 + j * 24, y + 14, x + w - 62 + j * 24, y + 30],
                       fill=c if on else (44, 44, 44))
        dr.rounded_rectangle([x + 18, y + 48, x + w - 18, y + 58], 5, fill=(20, 17, 12))
        dr.rounded_rectangle([x + 18, y + 48, x + 18 + (w - 36) * score // 100, y + 58], 5, fill=cor)
        dr.text((x + 18, y + 66), str(score), font=fonte(28, True), fill=cor)
    x = x0 + (w + gap)
    y = y0 + 2 * (h + gap)
    dr.rounded_rectangle([x, y, x + w, y + h], 18, fill=(58, 42, 12), outline=AMBER, width=2)
    dr.text((x + 18, y + 16), "RECOMMENDATION", font=fonte(13, True), fill=MUTED)
    dr.text((x + 18, y + 40), "Reduce load /", font=fonte(22, True), fill=(255, 210, 122))
    dr.text((x + 18, y + 68), "curtail", font=fonte(22, True), fill=(255, 210, 122))
    dr.text((36, 500), "127.0.0.1:10430 · local & private · heuristic aid, not a safety system",
            font=fonte(15), fill=MUTED)
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(25).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i * 15) for i in range(16)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=110, loop=0)
    print("print.png and demo.gif generated (960x540, 16 frames)")


if __name__ == "__main__":
    main()
