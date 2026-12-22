"""Draws the blossoms of a cherry. Nothing in them is a photo.

usage: python -I make_blossom_texture.py OUT

Needs Pillow and numpy. The same numbers come out every time.
Colours are divided by their mean, as `prepare_textures.py` does, and it prints the same line.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

SIZE = 1024
CELL = SIZE // 2
MARGIN = 10


def to_light(v):
    return np.where(v <= 0.04045, v / 12.92, ((np.maximum(v, 0) + 0.055) / 1.055) ** 2.4)


def to_bytes(v):
    v = np.clip(v, 0, 1)
    v = np.where(v <= 0.0031308, v * 12.92, 1.055 * v ** (1 / 2.4) - 0.055)
    return np.round(v * 255).astype(np.uint8)


def hexed(text):
    return to_light(np.array([int(text[i : i + 2], 16) for i in (1, 3, 5)]) / 255)


def step(low, high, v):
    t = np.clip((v - low) / (high - low), 0, 1)
    return t * t * (3 - 2 * t)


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


class Sheet:
    """One cell, drawn twice as large."""

    def __init__(self):
        self.size = CELL * 2
        shape = (self.size, self.size)
        self.color = np.ones((*shape, 3)) * hexed("#f3c9d4")
        self.alpha = np.zeros(shape)
        self.normal = np.zeros((*shape, 3))
        self.normal[..., 2] = 1
        self.y, self.x = np.mgrid[0 : self.size, 0 : self.size] + 0.5

    def put(self, mask, color, normal=None):
        mask = mask[..., None]
        self.color = self.color * (1 - mask) + color * mask
        self.alpha = np.maximum(self.alpha, mask[..., 0])
        if normal is not None:
            self.normal = self.normal * (1 - mask) + normal * mask

    def stalk(self, a, b, wide, color):
        a, b = np.array(a), np.array(b)
        way = b - a
        t = np.clip(((self.x - a[0]) * way[0] + (self.y - a[1]) * way[1]) / way.dot(way), 0, 1)
        bow = np.sin(t * np.pi) * 8
        off = np.hypot(self.x - a[0] - way[0] * t - bow, self.y - a[1] - way[1] * t)
        self.put(np.clip(wide - off + 0.5, 0, 1), color * (0.8 + 0.4 * (off < wide * 0.4))[..., None])

    def flat(self, at, radius, turn, tilt, lean):
        """Places in a flower that leans: in its plane, from -1 to 1."""
        dx, dy = (self.x - at[0]) / radius, (self.y - at[1]) / radius
        c, s = np.cos(lean), np.sin(lean)
        u, v = dx * c + dy * s, (dy * c - dx * s) / tilt
        return np.hypot(u, v), np.arctan2(v, u) + turn

    def flower(self, chance, at, radius, deep):
        tilt, lean = chance.uniform(0.62, 1), chance.uniform(0, np.pi)
        r, angle = self.flat(at, radius, chance.uniform(0, 7), tilt, lean)
        near = r < 1.25
        # The shadow on what is behind.
        shadow = np.clip(1.12 - r, 0, 0.22) / 0.22 * 0.24 * (self.alpha > 0.5)
        self.color = self.color * (1 - shadow[..., None] * np.array([0.6, 1, 0.8]))
        outer, inner = hexed("#fadfe5"), hexed(["#e0728f", "#d2557a"][deep])
        for k in (0, 2, 4, 1, 3):
            off = (angle - k * np.pi * 0.4 + np.pi) % (2 * np.pi) - np.pi
            long = chance.uniform(0.92, 1.05)
            p, q = r * np.cos(off) / long, r * np.sin(off)
            t = np.clip(p, 0, 1)
            # Narrow at the foot, widest beyond the middle, and round at the end.
            half = 0.1 + 0.36 * step(0, 0.6, t)
            half = half * np.sqrt(np.clip(1 - (np.maximum(t - 0.6, 0) / 0.44) ** 2, 0, 1))
            notch = 1 - 0.1 * np.exp(-((q / 0.06) ** 2))
            edge = np.minimum((half - np.abs(q)) * radius, (notch - p) * radius)
            mask = np.clip(edge + 0.5, 0, 1) * (p > 0) * near
            t = np.clip(p, 0, 1)[..., None]
            color = inner + (outer - inner) * step(0.05, 0.85, t)
            # Veins, and a rim where petals lie over each other.
            veins = 1 - 0.05 * np.cos(q / np.maximum(half, 0.05) * 14)[..., None]
            rim = 1 - 0.2 * np.exp(-np.maximum(edge, 0) / (radius * 0.035))[..., None]
            color = color * veins * rim * chance.uniform(0.93, 1.03)
            # Petals are cups.
            wise = np.arctan2(self.y - at[1], self.x - at[0])
            cup = 0.5 * (0.35 - np.clip(p, 0, 1))
            side = 0.7 * q
            n = np.stack(
                [cup * np.cos(wise) - side * np.sin(wise), -(cup * np.sin(wise) + side * np.cos(wise)), np.ones_like(p)],
                -1,
            )
            n /= np.linalg.norm(n, axis=-1, keepdims=True)
            self.put(mask, np.clip(color, 0, 1), n)
        self.put(np.clip((0.13 - r) * radius + 0.5, 0, 1), hexed("#a81f48"))
        for _ in range(15):
            a, far = chance.uniform(0, 2 * np.pi), chance.uniform(0.2, 0.4)
            c, s = np.cos(lean), np.sin(lean)
            u, v = np.cos(a) * far * radius, np.sin(a) * far * radius * tilt
            tip = (at[0] + u * c - v * s, at[1] + u * s + v * c)
            self.stalk_thin(at, tip, radius * 0.012 + 0.5, hexed("#f0b9c6"))
            off = np.hypot(self.x - tip[0], self.y - tip[1])
            self.put(np.clip(radius * 0.035 + 0.8 - off, 0, 1), hexed("#d99a3a"))

    def stalk_thin(self, a, b, wide, color):
        a, b = np.array(a), np.array(b)
        way = b - a
        t = np.clip(((self.x - a[0]) * way[0] + (self.y - a[1]) * way[1]) / way.dot(way), 0, 1)
        off = np.hypot(self.x - a[0] - way[0] * t, self.y - a[1] - way[1] * t)
        self.put(np.clip(wide - off + 0.5, 0, 1) * 0.8, color)

    def bud(self, at, radius, turn):
        dx, dy = self.x - at[0], self.y - at[1]
        p = (dx * np.cos(turn) + dy * np.sin(turn)) / radius
        q = (dy * np.cos(turn) - dx * np.sin(turn)) / radius
        half = 0.55 * np.sqrt(np.clip(1 - p * p, 0, 1)) * (1 - 0.25 * p)
        mask = np.clip((half - np.abs(q)) * radius + 0.5, 0, 1) * (np.abs(p) < 1)
        color = hexed("#b53a5c") + (hexed("#ef9db3") - hexed("#b53a5c")) * step(-0.8, 0.7, p)[..., None]
        self.put(mask, color * (1 - 0.5 * np.abs(q))[..., None])


def blossoms(out):
    chance = np.random.default_rng(5)
    sheet = np.zeros((SIZE, SIZE, 4))
    bumps = np.full((SIZE, SIZE, 3), (128, 128, 255), np.uint8)
    foot = np.array([CELL, CELL * 2 - 24.0])
    wide = []
    for cell in range(4):
        s = Sheet()
        flowers = []
        for i in range(9):
            a = i * 2.4 + chance.uniform(-0.3, 0.3)
            far = np.sqrt((i + 0.4) / 9) * 285
            at = np.array([CELL + np.cos(a) * far, 500 + np.sin(a) * far * 1.08])
            flowers.append((far, at, chance.uniform(150, 185)))
        green = hexed("#7d6a35")
        buds = [np.array([CELL + dx, dy]) for dx, dy in ((-330 + 60 * cell, 170), (300 - 50 * cell, 130))]
        for at in [f[1] for f in flowers] + buds:
            s.stalk(foot, at, 4.5, green)
        for at in buds:
            way = at - np.array([CELL, 500])
            s.bud(at, 58, np.arctan2(way[1], way[0]))
        for far, at, radius in sorted(flowers, key=lambda f: -f[0]):
            s.flower(chance, at, radius, int(chance.uniform() < 0.35))
        half = lambda v: (v[::2, ::2] + v[1::2, ::2] + v[::2, 1::2] + v[1::2, 1::2]) / 4
        alpha = half(s.alpha)
        edge = np.minimum.reduce([np.arange(CELL), CELL - 1 - np.arange(CELL)])
        alpha *= (edge[:, None] >= MARGIN) * (edge[None] >= MARGIN)
        at = (slice(cell // 2 * CELL, (cell // 2 + 1) * CELL), slice(cell % 2 * CELL, (cell % 2 + 1) * CELL))
        sheet[at] = np.dstack([half(s.color), alpha])
        n = half(s.normal)
        n /= np.linalg.norm(n, axis=-1, keepdims=True)
        bumps[at] = np.round(n * 127.5 + 127.5).astype(np.uint8)
        columns = np.nonzero(alpha.max(0) > 0.5)[0]
        wide.append((columns[-1] - columns[0]) / (CELL - 2 * MARGIN))
    alpha = np.round(sheet[..., 3] * 255).astype(np.uint8)
    save(out, "blossom", sheet[..., :3], sheet[..., 3], bumps, min(np.mean(wide), 0.99), alpha)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    blossoms(out)
