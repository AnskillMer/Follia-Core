#!/usr/bin/env python3
"""Generate Could OS image assets from the supplied wallpaper and icon."""
from math import exp
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont, ImageOps

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets" / "brand"
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
WIDTH, HEIGHT = 1600, 1200


def logo():
    image = Image.open(ASSETS / "source-icon.png").convert("RGBA")
    bounds = image.getchannel("A").getbbox()
    if bounds is None:
        raise ValueError("The supplied icon is transparent")
    return image.crop(bounds)


def login():
    image = Image.new("RGB", (WIDTH, HEIGHT))
    pixels = image.load()
    for y in range(HEIGHT):
        for x in range(WIDTH):
            cyan = exp(-(((x - 1190) / 650) ** 2 + ((y - 250) / 590) ** 2))
            green = exp(-(((x - 220) / 550) ** 2 + ((y - 1050) / 550) ** 2))
            pixels[x, y] = (int(8 + 2 * cyan + 5 * green), int(28 + 42 * cyan + 54 * green), int(43 + 66 * cyan + 28 * green))
    overlay = Image.new("RGBA", image.size)
    draw = ImageDraw.Draw(overlay)
    for radius, alpha in [(440, 25), (610, 18), (800, 14)]:
        draw.ellipse((1210-radius, 260-radius, 1210+radius, 260+radius), outline=(152, 241, 230, alpha), width=2)
    image = Image.alpha_composite(image.convert("RGBA"), overlay)
    icon = ImageOps.contain(logo(), (155, 155), Image.Resampling.LANCZOS)
    image.alpha_composite(icon, ((WIDTH-icon.width)//2, 138))
    d = ImageDraw.Draw(image)
    font = ImageFont.truetype(FONT, 46)
    label = "C O U L D  O S"
    box = d.textbbox((0, 0), label, font=font)
    d.text(((WIDTH - (box[2] - box[0])) // 2, 314), label, font=font, fill=(242, 255, 253))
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
    ASSETS.mkdir(parents=True, exist_ok=True)
    login().save(ASSETS / "login.png", optimize=True)
    wallpaper().save(ASSETS / "background.jpg", quality=95, subsampling=0, optimize=True)
    start_icon().save(ASSETS / "start-here.png", optimize=True)


if __name__ == "__main__":
    main()
