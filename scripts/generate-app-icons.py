#!/usr/bin/env python3
"""Draw the original Could OS application icons (requires Pillow)."""
from pathlib import Path
from PIL import Image, ImageDraw

OUTPUT = Path(__file__).resolve().parents[1] / "assets" / "apps"
COLORS = {
    "terminal": ("#1b434e", "#b6f2df"),
    "settings": ("#5b569a", "#f7efff"),
    "calc": ("#237d73", "#effffa"),
    "open": ("#22698e", "#eefbff"),
    "viewer": ("#99506b", "#ffeced"),
}


def draw_icon(name, bg, fg):
    im = Image.new("RGBA", (128, 128))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle((5, 8, 122, 125), radius=27, fill="#163c4b50")
    d.rounded_rectangle((5, 3, 122, 120), radius=27, fill=bg)
    d.rounded_rectangle((12, 9, 115, 70), radius=20, outline="#ffffff38", width=2)

    def line(*points, width=7):
        d.line(points, fill=fg, width=width, joint="curve")

    if name == "terminal":
        line((32, 42), (51, 61), (32, 80))
        line((60, 80), (93, 80), width=5)
    elif name == "settings":
        for y, x in ((40, 55), (63, 85), (86, 48)):
            line((31, y), (97, y), width=4)
            d.ellipse((x - 9, y - 9, x + 9, y + 9), fill=fg)
    elif name == "calc":
        d.rounded_rectangle((36, 25, 92, 97), radius=9, outline=fg, width=5)
        d.rounded_rectangle((48, 37, 80, 48), radius=2, fill=fg)
        for x in (49, 67):
            for y in (60, 78):
                d.rounded_rectangle((x, y, x + 11, y + 10), radius=2, fill=fg)
    elif name == "open":
        line((66, 35), (34, 35), (34, 90), (91, 90), (91, 60), width=5)
        line((57, 69), (94, 32), width=5)
        line((75, 32), (94, 32), (94, 51), width=5)
    elif name == "viewer":
        d.rounded_rectangle((28, 31, 100, 89), radius=7, outline=fg, width=5)
        d.ellipse((73, 44, 83, 54), fill=fg)
        line((34, 81), (53, 61), (67, 74), (77, 64), (95, 82), width=5)
    im.resize((48, 48), Image.Resampling.LANCZOS).save(OUTPUT / f"{name}.png")


if __name__ == "__main__":
    for name, (bg, fg) in COLORS.items():
        draw_icon(name, bg, fg)
