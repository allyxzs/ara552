#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 552 (vitrine) com PIL."""
import os
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
SERIF = "/usr/share/fonts/truetype/dejavu/DejaVuSerif%s.ttf"
MARROM = (107, 58, 42)
VERMELHO = (179, 64, 46)
CREME = (253, 246, 236)
CORES = [(232, 162, 180), (160, 90, 44), (242, 193, 78), (138, 75, 42),
         (217, 108, 79), (247, 227, 176), (179, 64, 46)]


def fonte(tam, negrito=False):
    return ImageFont.truetype(SERIF % ("-Bold" if negrito else ""), tam)


BANDEJAS = [
    ("Pão francês", "R$ 0,90", "548/600 · sobra 52"),
    ("Pão de queijo", "R$ 3,50", "291/300 · sobra 9"),
    ("Brigadeiro", "R$ 4,50", "228/240 · sobra 12"),
    ("Bolo de cenoura", "R$ 9,00", "73/80 · sobra 7"),
    ("Croissant", "R$ 11,00", "41/60 · sobra 19 !"),
    ("Torta de limão", "R$ 12,00", "30/48 · sobra 18 !"),
]


def desenhar(quadro=99):
    img = Image.new("RGB", (1200, 750), (243, 226, 207))
    d = ImageDraw.Draw(img)
    for y in range(0, 750, 48):
        d.line([(0, y), (1200, y)], fill=(230, 208, 182), width=2)
    # toldo listrado
    for i, x in enumerate(range(60, 1140, 72)):
        cor = VERMELHO if i % 2 == 0 else CREME
        d.rectangle([x, 36, x + 72, 84], fill=cor, outline=(138, 90, 59))
    d.rounded_rectangle([60, 84, 1140, 700], 14, fill=(255, 250, 242),
                        outline=(138, 90, 59), width=10)
    d.text((600, 122), "ARA 552 · PADARIAS & CONFEITARIAS",
           font=fonte(30, True), fill=MARROM, anchor="mm")
    for i, (item, preco, rotulo) in enumerate(BANDEJAS):
        if i >= quadro:
            break
        cx = 240 + (i % 3) * 360
        cy = 215 + (i // 3) * 185
        for k in range(5):
            x = cx - 88 + k * 44
            d.ellipse([x - 19, cy - 26, x + 19, cy + 8],
                      fill=CORES[(i + k) % len(CORES)],
                      outline=(107, 58, 42), width=2)
            d.ellipse([x - 6, cy - 34, x + 6, cy - 22], fill=VERMELHO)
        d.line([(cx - 130, cy + 14), (cx + 130, cy + 14)],
               fill=(201, 154, 104), width=8)
        alerta = "!" in rotulo
        d.rounded_rectangle([cx - 128, cy + 28, cx + 128, cy + 92], 4,
                            fill=(255, 253, 246),
                            outline=VERMELHO if alerta else (185, 138, 94),
                            width=2)
        d.text((cx, cy + 48), f"{item} · {preco}", font=fonte(18, True),
               fill=VERMELHO if alerta else MARROM, anchor="mm")
        d.text((cx, cy + 74), rotulo, font=fonte(17),
               fill=VERMELHO if alerta else (150, 104, 79), anchor="mm")
    if quadro >= 6:
        d.text((110, 612), "encomendas: 10:00 Maria · 11:15 Lúcia · 14:30 João · 16:00 Ana",
               font=fonte(22), fill=MARROM)
        d.text((110, 652), "receita do dia R$ 4.446,70 · perda com sobra R$ 323,00",
               font=fonte(22, True), fill=MARROM)
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    desenhar().save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [desenhar(q) for q in (1, 2, 3, 4, 5, 6, 99)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"),
                    save_all=True, append_images=quadros[1:],
                    duration=[450] * 6 + [1600], loop=0)
    print("assets/print.png e assets/demo.gif gerados")


if __name__ == "__main__":
    main()
