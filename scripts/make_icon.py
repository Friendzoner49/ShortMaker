"""Tạo assets/icon.ico (chạy một lần: python scripts/make_icon.py)."""
from PIL import Image, ImageDraw
import os

S = 1024
stops = [(0.0, (0, 201, 167)), (0.45, (0, 140, 255)), (1.0, (123, 47, 247))]

def color(t):
    for (a, ca), (b, cb) in zip(stops, stops[1:]):
        if t <= b:
            k = (t - a) / (b - a)
            return tuple(int(ca[i] + (cb[i] - ca[i]) * k) for i in range(3))
    return stops[-1][1]

grad = Image.new("RGB", (S, S))
px = grad.load()
for y in range(S):
    for x in range(S):
        px[x, y] = color(min(1.0, (x + (S - y)) / (2 * S) * 1.1))
mask = Image.new("L", (S, S), 0)
ImageDraw.Draw(mask).rounded_rectangle([40, 40, S - 40, S - 40], radius=230, fill=255)
img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
img.paste(grad, (0, 0), mask)
d = ImageDraw.Draw(img)
# khung điện thoại dọc + nút phát
d.rounded_rectangle([330, 200, 694, 824], radius=70, outline="white", width=46)
d.polygon([(450, 390), (450, 634), (630, 512)], fill="white")
out = os.path.join(os.path.dirname(__file__), "..", "assets", "icon.ico")
img.save(out, sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
img.resize((256, 256), Image.LANCZOS).save(os.path.join(os.path.dirname(__file__), "..", "assets", "icon.png"))
print("ok")
