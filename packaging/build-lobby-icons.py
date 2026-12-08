#!/usr/bin/env python3
"""Crop and package the Lobby Suite Liquid Glass icons into transparent macOS squircles.

Run with:
    uv run --with pillow python3 packaging/build-lobby-icons.py
"""

from __future__ import annotations

import math
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
SRC_ASSETS = Path(
    "/Users/antoinepinelli/.grok/agent-host-daemon/projects/"
    "Users-antoinepinelli-Cursor-App-Suite-courly/assets"
)
GLINTMOTION_ICON = Path(
    "/Users/antoinepinelli/Cursor/App/Suite/soflution-motion/apps/desktop/build/icon.png"
)

# Exact squircle bounds measured on the 1024x1024 generated studio renders.
# Slightly inset by 2px so no dark studio backdrop bleeds into the antialiased rim.
CROP_BOX = (179, 155, 845, 821)  # 666 x 666

# macOS continuous-curvature squircle exponent (close to Apple's superellipse).
SQUIRCLE_N = 4.6

APP_ICON_SOURCES: dict[str, str] = {
    "photocraft": "icon-photocraft.jpg",
    "lightcraft": "icon-lightcraft.jpg",
    "pdfcraft": "icon-pdfcraft.jpg",
    "vectorcraft": "icon-vectorcraft.jpg",
    "designcraft": "icon-designcraft-v2.jpg",
    "figcraft": "icon-figcraft.jpg",
    "filmcraft": "icon-filmcraft.jpg",
    "effectcraft": "icon-effectcraft.jpg",
    "anicraft": "icon-anicraft.jpg",
    "wordcraft": "icon-wordcraft.jpg",
    "gridcraft": "icon-gridcraft.jpg",
    "deckcraft": "icon-deckcraft.jpg",
    "notecraft": "icon-notecraft.jpg",
    "soundcraft": "icon-soundcraft.jpg",
    "loopcraft": "icon-loopcraft.jpg",
    "cadcraft": "icon-cadcraft.jpg",
    "solidcraft": "icon-solidcraft.jpg",
    "texturecraft": "icon-texturecraft.jpg",
    "materialcraft": "icon-materialcraft.jpg",
    "stencilcraft": "icon-stencilcraft.jpg",
    "craft-anything": "icon-craft-anything.jpg",
}


def make_squircle_mask(size: int, n: float = SQUIRCLE_N, inset: float = 1.0) -> Image.Image:
    """Create an anti-aliased superellipse alpha mask at `size x size`."""
    # Supersample 2x for crisp, smooth edges.
    ss = 2
    big = size * ss
    half = (big - 1) / 2.0
    radius = half - inset * ss
    mask = Image.new("L", (big, big), 0)
    px = mask.load()
    for y in range(big):
        dy = abs((y - half) / radius)
        dy_n = dy**n
        for x in range(big):
            dx = abs((x - half) / radius)
            val = dx**n + dy_n
            if val <= 1.0:
                px[x, y] = 255
            elif val < 1.04:
                # Smooth 1px feather along the superellipse curve.
                t = max(0.0, min(1.0, (1.04 - val) / 0.04))
                px[x, y] = int(round(t * 255))
    return mask.resize((size, size), Image.Resampling.LANCZOS)


def extract_squircle(src_path: Path, out_size: int, pad_ratio: float = 0.02, shadow: bool = False) -> Image.Image:
    """Crop the squircle from a generated studio render onto a transparent canvas."""
    im = Image.open(src_path).convert("RGBA")
    cropped = im.crop(CROP_BOX)

    inner = int(round(out_size * (1.0 - 2.0 * pad_ratio)))
    inner = max(1, inner)
    scaled = cropped.resize((inner, inner), Image.Resampling.LANCZOS)
    mask = make_squircle_mask(inner)
    scaled.putalpha(mask)

    canvas = Image.new("RGBA", (out_size, out_size), (0, 0, 0, 0))
    offset = (out_size - inner) // 2

    if shadow and out_size >= 64:
        sh = Image.new("RGBA", (out_size, out_size), (0, 0, 0, 0))
        sh_alpha = mask.point(lambda a: int(a * 0.38))
        sh_layer = Image.new("RGBA", (inner, inner), (0, 0, 0, 255))
        sh_layer.putalpha(sh_alpha)
        dy = max(1, int(round(out_size * 0.022)))
        sh.paste(sh_layer, (offset, min(out_size - inner, offset + dy)))
        blur_r = max(1.0, out_size * 0.024)
        sh = sh.filter(ImageFilter.GaussianBlur(radius=blur_r))
        canvas = Image.alpha_composite(canvas, sh)

    canvas.paste(scaled, (offset, offset), scaled)
    return canvas


def build_macos_template_icon(out_path: Path, size: int = 44) -> None:
    """Render a crisp pure-black macOS menu-bar template icon (22pt @2x) matching Lobby's L."""
    ss = 4
    big = size * ss
    im = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    draw = ImageDraw.Draw(im)

    # Outer rounded squircle frame (subtle stroke) + bold sculptural L inside.
    pad = int(big * 0.11)
    r_outer = int(big * 0.20)
    stroke = max(4, int(big * 0.065))
    draw.rounded_rectangle(
        [pad, pad, big - pad, big - pad],
        radius=r_outer,
        outline=(0, 0, 0, 255),
        width=stroke,
    )

    # Bold L mark with rounded terminals (mirrors the Liquid Glass L proportions).
    lx = int(big * 0.33)
    ty = int(big * 0.27)
    by = int(big * 0.73)
    rx = int(big * 0.69)
    arm = int(big * 0.145)
    rad = int(arm * 0.36)
    draw.rounded_rectangle([lx, ty, lx + arm, by], radius=rad, fill=(0, 0, 0, 255))
    draw.rounded_rectangle([lx, by - arm, rx, by], radius=rad, fill=(0, 0, 0, 255))

    final = im.resize((size, size), Image.Resampling.LANCZOS)
    final.save(out_path, "PNG", optimize=True)


def main() -> None:
    lobby_src = SRC_ASSETS / "lobby-suite-logo-piste-2.jpg"
    app_icon_dir = ROOT / "assets" / "app-icon"
    brand_dir = ROOT / "docs" / "brand"
    pack_dir = ROOT / "target" / "icon-pack"
    pack_dir.mkdir(parents=True, exist_ok=True)

    # 1. macOS 1024px icon (Apple 824/1024 grid => ~9.7% margin + subtle drop shadow).
    mac_1024 = extract_squircle(lobby_src, 1024, pad_ratio=0.097, shadow=True)
    mac_1024.save(app_icon_dir / "artcraft-launcher-1024.png", "PNG", optimize=True)

    # Pack PNG slots for xtask icns (16..1024).
    for s in (16, 32, 64, 128, 256, 512, 1024):
        slot = mac_1024 if s == 1024 else mac_1024.resize((s, s), Image.Resampling.LANCZOS)
        slot.save(pack_dir / f"icns-{s}.png", "PNG", optimize=True)

    # 2. Full-bleed squircle (minimal 2% margin) for hicolor, Windows .ico, UI hero & tray.
    flat_1024 = extract_squircle(lobby_src, 1024, pad_ratio=0.02, shadow=False)

    icon_id = "ai.storyteller.artcraft-launcher"
    for s in (16, 24, 32, 48, 64, 128, 256, 512):
        out = app_icon_dir / "hicolor" / f"{s}x{s}" / "apps" / f"{icon_id}.png"
        out.parent.mkdir(parents=True, exist_ok=True)
        flat_1024.resize((s, s), Image.Resampling.LANCZOS).save(out, "PNG", optimize=True)

    for s in (16, 20, 24, 32, 40, 48, 64, 128, 256):
        flat_1024.resize((s, s), Image.Resampling.LANCZOS).save(
            pack_dir / f"ico-{s}.png", "PNG", optimize=True
        )

    # Docs/brand copies used by egui Settings/Update hero & tray.
    flat_1024.resize((512, 512), Image.Resampling.LANCZOS).save(
        brand_dir / "lobby-suite-mark.png", "PNG", optimize=True
    )
    flat_1024.resize((64, 64), Image.Resampling.LANCZOS).save(
        brand_dir / "lobby-suite-mark-64.png", "PNG", optimize=True
    )
    build_macos_template_icon(brand_dir / "lobby-suite-mark-template-44.png", size=44)

    # Also refresh nightly launcher icon so dev builds show the new Lobby mark too.
    nightly_dir = ROOT / "assets" / "nightly-icons"
    flat_1024.resize((128, 128), Image.Resampling.LANCZOS).save(
        nightly_dir / "artcraft-launcher.png", "PNG", optimize=True
    )

    # 3. Bundle all 21 Liquid Glass app icons (128x128 for launcher + 512x512 in target/web-icons).
    core_icons_dir = ROOT / "crates" / "core" / "assets" / "app-icons"
    core_icons_dir.mkdir(parents=True, exist_ok=True)
    web_icons_dir = ROOT / "target" / "web-icons"
    web_icons_dir.mkdir(parents=True, exist_ok=True)

    # Save Lobby icon for web as well.
    flat_1024.resize((512, 512), Image.Resampling.LANCZOS).save(
        web_icons_dir / "lobby.png", "PNG", optimize=True
    )

    for app_id, filename in APP_ICON_SOURCES.items():
        src = SRC_ASSETS / filename
        if not src.exists():
            raise FileNotFoundError(f"Missing generated icon: {src}")
        hi = extract_squircle(src, 512, pad_ratio=0.02, shadow=False)
        hi.save(web_icons_dir / f"{app_id}.png", "PNG", optimize=True)
        hi.resize((128, 128), Image.Resampling.LANCZOS).save(
            core_icons_dir / f"{app_id}.png", "PNG", optimize=True
        )
        # Keep nightly-icons updated where a matching file exists.
        nightly_file = nightly_dir / f"{app_id}.png"
        if nightly_file.exists():
            hi.resize((128, 128), Image.Resampling.LANCZOS).save(nightly_file, "PNG", optimize=True)

    # 4. Glintmotion icon (from existing Soflution Glintmotion desktop icon).
    if GLINTMOTION_ICON.exists():
        glint = Image.open(GLINTMOTION_ICON).convert("RGBA")
        glint.resize((512, 512), Image.Resampling.LANCZOS).save(
            web_icons_dir / "glintmotion.png", "PNG", optimize=True
        )
        glint.resize((128, 128), Image.Resampling.LANCZOS).save(
            core_icons_dir / "glintmotion.png", "PNG", optimize=True
        )

    # 5. Courly icon copy for web.
    courly_src = ROOT / "crates" / "core" / "assets" / "courly-128.png"
    if courly_src.exists():
        courly_im = Image.open(courly_src).convert("RGBA")
        courly_im.save(web_icons_dir / "courly.png", "PNG", optimize=True)

    print(f"Processed Lobby logo + {len(APP_ICON_SOURCES)} Liquid Glass app icons + Glintmotion.")


if __name__ == "__main__":
    main()
