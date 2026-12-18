#!/usr/bin/env python3
"""Generate assets/logo.svg, assets/print.png and assets/demo.gif (PIL, offline, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
N = "1851"; NAME = "Scooter and Micromobility Planner"; ACC = "#4ade80"; ACC2 = "#a3e635"; HERO = "dots"; TAG = "Scooter lane"
def hx(c): return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))
def font(s, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf" % ("-Bold" if bold else "")
    return ImageFont.truetype(p, s) if os.path.exists(p) else ImageFont.load_default()
def motif(d, box, t):
    x0, y0, x1, y1 = box; a, a2 = hx(ACC), hx(ACC2)
    if HERO == "bays":
        for i in range(3):
            bx = x0 + i*(x1-x0)//3
            d.rounded_rectangle([bx+12, y0+40, bx+(x1-x0)//3-12, y1-40], 20, outline=a+(255,), width=4)
            d.rounded_rectangle([bx+42, y0+120, bx+(x1-x0)//3-42, y0+185], 26, fill=(a if i == int(t*3) % 3 else a2)+(255,))
            d.ellipse([bx+62, y0+172, bx+96, y0+206], fill=(10, 18, 28, 255)); d.ellipse([bx+(x1-x0)//3-96, y0+172, bx+(x1-x0)//3-62, y0+206], fill=(10, 18, 28, 255))
    elif HERO == "dots":
        cy = (y0+y1)//2
        for x in range(x0+20, x1-20, 34): d.ellipse([x, cy-5, x+10, cy+5], fill=a+(220,))
        for i in range(4):
            cx = x0 + 80 + i*(x1-x0-160)//3; r = 52 if i == int(t*4) % 4 else 40
            d.ellipse([cx-r, cy-r, cx+r, cy+r], outline=a+(255,), width=5, fill=(255, 255, 255, 26))
            d.text((cx-14, cy-16), str(i+1), font=font(30, True), fill=(240, 250, 255, 255))
    elif HERO == "ribbon":
        pts = [(x0+30+i*(x1-x0-60)//60, (y0+y1)//2 + int(math.sin(i/60*5.2+t*2)*((y1-y0)//2-46))) for i in range(61)]
        d.line(pts, fill=a+(90,), width=34, joint="curve"); d.line(pts, fill=a+(255,), width=4, joint="curve")
        for i in range(5):
            px, py = pts[i*15]
            d.ellipse([px-19, py-19, px+19, py+19], fill=(10, 18, 28, 255), outline=a+(255,), width=4)
            d.text((px-6, py-11), str(i+1), font=font(19, True), fill=(255, 255, 255, 255))
    elif HERO == "gauges":
        for i in range(3):
            cx = x0 + (i*2+1)*(x1-x0)//6; cy = (y0+y1)//2; r = 96
            d.ellipse([cx-r, cy-r, cx+r, cy+r], outline=a+(255,), width=13, fill=(255, 255, 255, 22))
            ang = math.radians(140 + ((t*160 + i*70) % 260))
            d.line([cx, cy, cx+int(math.cos(ang)*70), cy+int(math.sin(ang)*70)], fill=a2+(255,), width=7)
            d.ellipse([cx-11, cy-11, cx+11, cy+11], fill=a+(255,))
    else:
        lx = x0 + 90
        d.line([lx, y0+36, lx, y1-36], fill=a+(255,), width=6)
        for i in range(5):
            cy = y0 + 60 + i*(y1-y0-120)//4
            r = 17 if i == int(t*5) % 5 else 12
            d.ellipse([lx-r, cy-r, lx+r, cy+r], fill=a+(255,))
            d.rounded_rectangle([lx+44, cy-26, x1-50, cy+26], 16, fill=(255, 255, 255, 26), outline=(255, 255, 255, 60))
def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (7, 13, 22)); d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(7+8*y//H, 13+14*y//H, 22+22*y//H))
    d.ellipse([-200, -240, 430, 330], fill=hx(ACC)+(52,)); d.ellipse([840, 430, 1380, 920], fill=hx(ACC2)+(40,))
    d.rounded_rectangle([48, 34, 620, 92], 29, fill=(255, 255, 255, 18), outline=(255, 255, 255, 46))
    d.text((74, 49), "ARA %s · %s" % (N, NAME), font=font(24, True), fill=(238, 248, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 924 + i*74
        d.rounded_rectangle([x, 34, x+62, 92], 29, fill=hx(ACC)+(255,) if i == 0 else (255, 255, 255, 22))
        d.text((x+15, 51), lab, font=font(19, True), fill=(5, 17, 24) if i == 0 else (222, 240, 250))
    d.text((52, 116), TAG, font=font(31, True), fill=(242, 250, 255))
    d.rounded_rectangle([48, 176, 1152, 560], 32, fill=(255, 255, 255, 15), outline=(255, 255, 255, 52), width=2)
    motif(d, (80, 200, 1120, 536), t)
    for i, lab in enumerate(["127.0.0.1", "EN · PT · ES", "zero deps"]):
        x = 48 + i*300
        d.rounded_rectangle([x, 592, x+272, 694], 24, fill=(255, 255, 255, 15), outline=(255, 255, 255, 44))
        d.text((x+24, 626), lab, font=font(25, True), fill=hx(ACC))
    return img
def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i/12) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True, append_images=frames[1:], duration=140, loop=0)
    logo = ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 240">'
            '<rect width="240" height="240" rx="52" fill="#0a1420"/>'
            '<circle cx="120" cy="104" r="58" fill="none" stroke="%s" stroke-width="13"/>'
            '<circle cx="120" cy="104" r="17" fill="%s"/>'
            '<text x="120" y="208" text-anchor="middle" font-family="sans-serif" font-size="34" font-weight="bold" fill="#e8f1f8">%s</text></svg>\n') % (ACC, ACC2, N)
    with open(os.path.join(ROOT, "assets", "logo.svg"), "w") as f: f.write(logo)
if __name__ == "__main__": main()
