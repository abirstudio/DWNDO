"""Builds every app icon size from art/DWNDO.png.

The source is already a square tile with room around the mark (the placeholder icon until an
official one replaces it), so each size is a plain resize: no crop that would differ between
small and large sizes.

Writes crates/app/assets/icons/app/dwndo-<size>.png, dwndo.ico (all sizes) and the browser
extension's icons. Run from the repository root: python -I tools/icon/build_icon.py
"""

from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "art" / "DWNDO.png"
APP = ROOT / "crates" / "app" / "assets" / "icons" / "app"
EXT = ROOT / "extension" / "icons"
SIZES = [16, 20, 24, 32, 48, 64, 128, 256]


def main() -> None:
    src = Image.open(SRC).convert("RGBA")
    bbox = src.split()[3].point(lambda v: 255 if v > 16 else 0).getbbox()
    if bbox is None:
        raise SystemExit(f"{SRC}: no artwork")
    art = src.crop(bbox)
    side = max(art.size)
    tile = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    tile.paste(art, ((side - art.width) // 2, (side - art.height) // 2), art)

    icons = {}
    for size in SIZES:
        icon = tile.resize((size, size), Image.LANCZOS)
        icons[size] = icon
        icon.save(APP / f"dwndo-{size}.png")
    big = icons[256]
    big.save(
        APP / "dwndo.ico",
        sizes=[(s, s) for s in SIZES],
        append_images=[icons[s] for s in SIZES if s != 256],
    )
    for size in (16, 32, 48, 128):
        icons[size].save(EXT / f"icon-{size}.png")
    print("wrote", ", ".join(str(s) for s in SIZES), "+ dwndo.ico + extension icons")


if __name__ == "__main__":
    main()
