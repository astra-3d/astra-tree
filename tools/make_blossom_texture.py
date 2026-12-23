"""Puts what `render_blossom.py` or `render_pine.py` rendered into one texture.

usage: python -I make_blossom_texture.py RENDERED OUT [NAME]

Needs Pillow and numpy. Colours are divided by their mean, as `prepare_textures.py` does, and it
prints the same line.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

SIZE = 2048
CELL = SIZE // 2
MARGIN = 20


def to_light(v):
    return np.where(v <= 0.04045, v / 12.92, ((np.maximum(v, 0) + 0.055) / 1.055) ** 2.4)


def to_bytes(v):
    v = np.clip(v, 0, 1)
    v = np.where(v <= 0.0031308, v * 12.92, 1.055 * v ** (1 / 2.4) - 0.055)
    return np.round(v * 255).astype(np.uint8)


def spread(light, weight):
    """Fills empty places with the colours next to them, or edges get the mean colour from afar."""
    if len(light) == 1:
        return light
    half = len(light) // 2
    four = lambda v: v.reshape(half, 2, half, 2, -1).sum((1, 3))
    full = four(weight[..., None])
    small = four(light * weight[..., None]) / np.maximum(full, 1e-6)
    small = spread(small, np.minimum(full[..., 0], 1))
    large = small.repeat(2, 0).repeat(2, 1)
    return large + (light - large) * weight[..., None]


def save(out, name, light, weight, normal, wide, alpha=None):
    mean = (light * weight[..., None]).sum((0, 1)) / weight.sum()
    share = light / mean
    level = min(1 / np.quantile(share[weight > 0.5], 0.998), 1)
    if alpha is not None:
        share = np.where(alpha[..., None] == 0, spread(share, weight), share)
    pixels = to_bytes(share * level)
    if alpha is None:
        Image.fromarray(pixels).save(out / f"{name}.jpg", quality=86, optimize=True)
    else:
        Image.fromarray(np.dstack([pixels, alpha])).save(out / f"{name}.png", optimize=True)
    Image.fromarray(normal).save(out / f"{name}_normal.jpg", quality=84, optimize=True)
    color = ", ".join(f"0x{c:02X}" for c in to_bytes(mean))
    print(f'"{name}", [{color}], {level:.4f}, {wide:.3f}')


def sheet_of(rendered, out, name):
    sheet = np.zeros((SIZE, SIZE, 4))
    bumps = np.full((SIZE, SIZE, 3), (128, 128, 255), np.uint8)
    wide = []
    for cell in range(4):
        image = Image.open(rendered / f"cell{cell}.png").convert("RGBA")
        assert image.size == (CELL, CELL), "render with SIDE 1024"
        pixels = np.asarray(image, float)
        alpha = pixels[..., 3] / 255
        edge = np.minimum.reduce([np.arange(CELL), CELL - 1 - np.arange(CELL)])
        alpha *= (edge[:, None] >= MARGIN) * (edge[None] >= MARGIN)
        at = (slice(cell // 2 * CELL, (cell // 2 + 1) * CELL), slice(cell % 2 * CELL, (cell % 2 + 1) * CELL))
        sheet[at] = np.dstack([to_light(pixels[..., :3] / 255), alpha])
        n = np.asarray(Image.open(rendered / f"normal{cell}.png").convert("RGB"), float) / 127.5 - 1
        n[alpha < 0.5] = (0, 0, 1)
        # What is seen faces the camera.
        n[..., 2] = np.maximum(n[..., 2], 0.15)
        n /= np.linalg.norm(n, axis=-1, keepdims=True)
        bumps[at] = np.round(n * 127.5 + 127.5).astype(np.uint8)
        columns = np.nonzero(alpha.max(0) > 0.5)[0]
        wide.append((columns[-1] - columns[0]) / (CELL - 2 * MARGIN))
    alpha = np.round(sheet[..., 3] * 255).astype(np.uint8)
    save(out, name, sheet[..., :3], sheet[..., 3], bumps, min(np.mean(wide), 0.99), alpha)


if __name__ == "__main__":
    sheet_of(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3] if len(sys.argv) > 3 else "blossom")
