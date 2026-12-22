"""Puts the clusters that `render_blossom.py` rendered into one texture.

usage: python -I make_blossom_texture.py RENDERED OUT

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


def save(out, name, light, weight, normal, wide, alpha=None):
    mean = (light * weight[..., None]).sum((0, 1)) / weight.sum()
    share = light / mean
    level = min(1 / np.quantile(share[weight > 0.5], 0.998), 1)
    pixels = to_bytes(share * level)
    if alpha is None:
        Image.fromarray(pixels).save(out / f"{name}.jpg", quality=86, optimize=True)
    else:
        pixels[alpha == 0] = to_bytes(np.full(3, level))
        Image.fromarray(np.dstack([pixels, alpha])).save(out / f"{name}.png", optimize=True)
    Image.fromarray(normal).save(out / f"{name}_normal.jpg", quality=84, optimize=True)
    color = ", ".join(f"0x{c:02X}" for c in to_bytes(mean))
    print(f'"{name}", [{color}], {level:.4f}, {wide:.3f}')


def blossoms(rendered, out):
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
    save(out, "blossom", sheet[..., :3], sheet[..., 3], bumps, min(np.mean(wide), 0.99), alpha)


if __name__ == "__main__":
    blossoms(Path(sys.argv[1]), Path(sys.argv[2]))
