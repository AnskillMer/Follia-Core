#!/usr/bin/env python3
"""Generate Could OS image assets from the supplied wallpaper and icon."""
from math import exp, sin
from pathlib import Path

from PIL import Image, ImageDraw, ImageOps
from PIL.PngImagePlugin import PngInfo

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets" / "brand"
WIDTH, HEIGHT = 1600, 1200


def logo():
    image = Image.open(ASSETS / "source-icon.png").convert("RGBA")
    bounds = image.getchannel("A").getbbox()
    if bounds is None:
        raise ValueError("The supplied icon is transparent")
    return image.crop(bounds)


def login():
    """Draw Morning Tide, the original Could OS sign-in landscape."""
    image = Image.new("RGB", (WIDTH, HEIGHT))
    pixels = image.load()
    for y in range(HEIGHT):
        v = y / HEIGHT
        for x in range(WIDTH):
            u = x / WIDTH
            glow = exp(-(((u - .77) / .32) ** 2 + ((v - .39) / .31) ** 2))
            base = (135 + 72 * v, 168 + 30 * v, 170 + 21 * v)
            pixels[x, y] = tuple(round(c + (t - c) * glow) for c, t in zip(base, (251, 223, 185)))

    draw = ImageDraw.Draw(image)
    draw.ellipse((1175, 383, 1289, 497), fill=(255, 237, 200))
    layers = [
        # y, amplitude, phase, top and bottom colors
        (.59, .062, 2.4, (137, 170, 159), (110, 146, 141)),
        (.66, .075, -.5, (97, 148, 141), (74, 128, 126)),
        (.76, .095, 2.0, (59, 118, 118), (43, 96, 104)),
        (.88, .105, 3.0, (39, 92, 101), (25, 69, 82)),
    ]
    for horizon, amplitude, phase, top, bottom in layers:
        edge = []
        for x in range(WIDTH):
            u = x / WIDTH
            wave = sin(u * 5.2 + phase) + .20 * sin(u * 10.5 + phase)
            edge.append(round(HEIGHT * (horizon + amplitude * wave)))
        mask = Image.new("1", image.size)
        ImageDraw.Draw(mask).polygon([*enumerate(edge), (WIDTH, HEIGHT), (0, HEIGHT)], fill=1)
        layer = Image.new("RGB", (1, HEIGHT))
        layer.putdata([
            tuple(round(a + (b - a) * max(0, min(1, (y / HEIGHT - horizon + .12) / .4)))
                  for a, b in zip(top, bottom))
            for y in range(HEIGHT)
        ])
        image.paste(layer.resize(image.size), mask=mask)

    # Quiet curved waterlines in the foreground, drawn from the final ridge.
    draw = ImageDraw.Draw(image)
    for offset in (20, 37, 61):
        draw.line([(x, edge[x] + offset) for x in range(WIDTH)], fill=(55, 107, 111), width=1)
    return image


def wallpaper():
    # Redox uses a zoom crop. A 4:3 canvas keeps the complete supplied image
    # visible on common 4:3, 16:10 and 16:9 displays.
    with Image.open(ASSETS / "source-wallpaper.png") as source:
        image = ImageOps.contain(source.convert("RGB"), (WIDTH, HEIGHT), Image.Resampling.LANCZOS)
        canvas = Image.new("RGB", (WIDTH, HEIGHT), source.convert("RGB").getpixel((0, 0)))
    canvas.paste(image, ((WIDTH-image.width)//2, (HEIGHT-image.height)//2))
    return canvas


def start_icon():
    canvas = Image.new("RGBA", (192, 192))
    draw = ImageDraw.Draw(canvas)
    draw.rounded_rectangle((7, 7, 185, 185), radius=39, fill=(232, 251, 249, 255), outline=(130, 219, 213, 255), width=3)
    image = ImageOps.contain(logo(), (145, 145), Image.Resampling.LANCZOS)
    canvas.alpha_composite(image, ((192-image.width)//2, (192-image.height)//2))
    return canvas.resize((48, 48), Image.Resampling.LANCZOS)


def main():
    from argparse import ArgumentParser

    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--login-only", action="store_true", help="Refresh only the sign-in background")
    args = parser.parse_args()
    ASSETS.mkdir(parents=True, exist_ok=True)
    metadata = PngInfo()
    metadata.add_text("Software", "CodeRabbit Agent (Could OS asset generator)")
    login().save(ASSETS / "login.png", optimize=True, pnginfo=metadata)
    if not args.login_only:
        wallpaper().save(ASSETS / "background.jpg", quality=95, subsampling=0, optimize=True)
        start_icon().save(ASSETS / "start-here.png", optimize=True)


if __name__ == "__main__":
    main()
