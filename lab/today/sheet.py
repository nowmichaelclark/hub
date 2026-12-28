"""Puts the pictures of `views` on one sheet: today's game left, the lab's
patches right. python3 sheet.py DIR OUT.jpg [name title]..."""
import sys
from PIL import Image, ImageDraw, ImageFont

folder, out, *rest = sys.argv[1:]
rows = list(zip(rest[::2], rest[1::2]))
W, H, TOP, BAR = 1000, 517, 70, 44
font = lambda s: ImageFont.load_default(size=s)
sheet = Image.new("RGB", (2 * W + 12, TOP + len(rows) * (H + BAR)), "white")
d = ImageDraw.Draw(sheet)
d.text((16, 14), "Today", fill="black", font=font(38))
d.text((W + 28, 14), "With the lab's change", fill="black", font=font(38))
for i, (name, title) in enumerate(rows):
    y = TOP + i * (H + BAR)
    d.text((16, y + 6), f"{i + 1}. {title}", fill="black", font=font(28))
    for j, way in enumerate(["before", "after"]):
        p = Image.open(f"{folder}/{name}-{way}.png").resize((W, H), Image.LANCZOS)
        sheet.paste(p, (j * (W + 12), y + BAR))
sheet.save(out, quality=88)
print(out, sheet.size)
