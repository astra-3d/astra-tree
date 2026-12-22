"""Draws the faces of cubes for plants made of blocks: wood and leaves.

usage: python -I make_block_textures.py OUT

Every picture holds 8 x 8 different faces with worn edges, lighter and darker ones. It repeats. They are drawn from random numbers with
a fixed seed, so nobody else has a right in them. Needs Pillow, numpy and scipy. It prints the
levels for `crates/tree-texture/src/lib.rs`; the mean is grey, so a plant keeps its own colours.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter

SIZE, SIDE = 1024, 8
CELL = SIZE // SIDE


def step(low, high, v):
    t = np.clip((v - low) / (high - low), 0, 1)
    return t * t * (3 - 2 * t)


def field(chance, across, along):
    v = gaussian_filter(chance.standard_normal((CELL, CELL)), (along, across), mode="reflect")
    return v / v.std()


def face(chance, wood):
    grain = CELL / 256
    noise = lambda chance, across, along: field(chance, across * grain, along * grain)
    y, x = (np.mgrid[0:CELL, 0:CELL] + 0.5) / CELL
    wobble = 0.007 * noise(chance, 9, 9)
    edge = np.minimum(np.minimum(x, 1 - x), np.minimum(y, 1 - y)) + wobble
    if wood:
        # Fibres run up, with a few cracks between them.
        fibres = 0.6 * noise(chance, 2, 30) + 0.4 * noise(chance, 5, 50)
        cracks = step(1.5, 2.3, noise(chance, 2.5, 26))
        spots = noise(chance, 16, 22)
        height = 0.006 * fibres - 0.03 * cracks
        light = 1 + 0.10 * fibres + 0.12 * spots - 0.4 * cracks
    else:
        # Small leaves that lie on each other.
        clumps, small = noise(chance, 9, 9), noise(chance, 3.5, 3.5)
        height = 0.008 * clumps + 0.005 * small
        light = 1 + 0.12 * clumps + 0.12 * small + 0.08 * noise(chance, 30, 30)
    bevel = step(0, 0.085, edge)
    height = height + 0.055 * bevel
    light = light * (0.42 + 0.58 * step(0.0, 0.04, edge))
    light = light + 0.16 * step(0.03, 0.06, edge) * (1 - step(0.075, 0.12, edge))
    down, right = np.gradient(gaussian_filter(height, 1) * CELL)
    normal = np.stack([-right, down, np.ones_like(right)], -1)
    light = light * chance.uniform(0.76, 1.24)
    return np.clip(light, 0.1, None), normal / np.linalg.norm(normal, axis=-1, keepdims=True)


def srgb(v):
    return np.where(v <= 0.0031308, v * 12.92, 1.055 * np.clip(v, 1e-9, None) ** (1 / 2.4) - 0.055)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    for seed, name in enumerate(["block_wood", "block_leaves"]):
        chance = np.random.default_rng(seed + 1)
        rows = [[face(chance, seed == 0) for _ in range(SIDE)] for _ in range(SIDE)]
        light = np.block([[f[0] for f in row] for row in rows])
        normal = np.concatenate([np.concatenate([f[1] for f in row], 1) for row in rows], 0)
        light /= light.mean()
        level = min(1 / np.quantile(light, 0.999), 1)
        grey = np.round(srgb(np.clip(light * level, 0, 1)) * 255).astype(np.uint8)
        Image.fromarray(np.stack([grey] * 3, -1)).save(out / f"{name}.jpg", quality=84, optimize=True)
        bumps = np.round(normal * 127.5 + 127.5).astype(np.uint8)
        Image.fromarray(bumps).save(out / f"{name}_normal.jpg", quality=84, optimize=True)
        print(name, f"{level:.4f}")
