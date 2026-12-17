#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real UI: dark petrol background, teal (#2dd4bf) route-map
hero with nodes, KPI cards on the right, EN/PT/ES pills.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
TEAL = (45, 212, 191)
ROSE = (251, 113, 133)
YELLOW = (250, 204, 21)


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    path = f"/usr/share/fonts/truetype/dejavu/{name}"
    return ImageFont.truetype(path, size) if os.path.exists(path) else ImageFont.load_default()


# Places on the map panel (x, y) and routes (from, to, badge colour).
PLACES = {
    "Hub Norte": (170, 300),
    "Porto Leste": (560, 250),
    "CD Central": (250, 560),
    "Vale Sul": (600, 540),
    "Serra Alta": (420, 210),
    "Capital": (640, 380),
    "Litoral": (120, 640),
}
ROUTES = [
    ("Hub Norte", "Porto Leste", ROSE),     # SHP-001 delayed
    ("CD Central", "Vale Sul", ROSE),       # SHP-002 delayed
    ("Hub Norte", "Serra Alta", YELLOW),    # SHP-003 at risk
    ("Porto Leste", "Capital", TEAL),       # SHP-004 on time
    ("CD Central", "Litoral", TEAL),        # SHP-005 on time
]


def bezier(p0, p1, p2, t):
    return tuple(
        (1 - t) ** 2 * a + 2 * (1 - t) * t * b + t ** 2 * c
        for a, b, c in zip(p0, p1, p2)
    )


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (4, 20, 26))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(4 + y // 60, 20 + y // 28, 26 + y // 34))
    d.ellipse([-200, -240, 420, 300], fill=(19, 78, 74, 120))
    d.ellipse([840, 430, 1380, 920], fill=(15, 118, 110, 90))
    # Top bar: brand pill + language pills
    d.rounded_rectangle([48, 36, 560, 92], 28, fill=(255, 255, 255, 18), outline=TEAL + (110,))
    d.text((72, 50), "ARA 1215 · Logistics Manager", font=font(25, True), fill=(236, 253, 245))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=TEAL if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(4, 33, 28) if i == 0 else (153, 246, 228))
    d.text((52, 118), "Route map · delay ranking", font=font(30, True), fill=(240, 253, 250))
    # Hero: route map panel
    d.rounded_rectangle([48, 180, 700, 690], 32, fill=(255, 255, 255, 14), outline=TEAL + (90,), width=2)
    for a, b, col in ROUTES:
        p0, p2 = PLACES[a], PLACES[b]
        p1 = ((p0[0] + p2[0]) / 2, (p0[1] + p2[1]) / 2 - 60)
        pts = [bezier(p0, p1, p2, i / 40) for i in range(41)]
        for i in range(0, 40, 2):  # dashed route
            d.line([pts[i], pts[i + 1]], fill=col + (230,), width=5)
    # Animated shipment dot travelling Hub Norte -> Porto Leste
    p0, p2 = PLACES["Hub Norte"], PLACES["Porto Leste"]
    p1 = ((p0[0] + p2[0]) / 2, (p0[1] + p2[1]) / 2 - 60)
    x, y = bezier(p0, p1, p2, t)
    d.ellipse([x - 13, y - 13, x + 13, y + 13], fill=(255, 255, 255), outline=ROSE, width=4)
    for name, (x, y) in PLACES.items():
        d.ellipse([x - 12, y - 12, x + 12, y + 12], fill=(4, 33, 28), outline=TEAL, width=4)
        d.text((x, y - 38), name, font=font(18, True), fill=(204, 251, 241), anchor="ma")
    # Side KPI cards (real demo numbers)
    cards = [("ON-TIME RATE", "60%"), ("TOTAL KM", "1,265"),
             ("COST / KM", "6.28"), ("MEAN LOAD", "63.4%")]
    for i, (lab, val) in enumerate(cards):
        y = 180 + i * 132
        d.rounded_rectangle([732, y, 1152, y + 112], 28,
                            fill=(255, 255, 255, 16), outline=TEAL + (80,))
        d.text((762, y + 18), lab, font=font(19, True), fill=TEAL)
        d.text((762, y + 46), val, font=font(40, True), fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
