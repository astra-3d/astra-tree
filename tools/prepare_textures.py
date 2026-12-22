"""Makes the bundled textures from downloads of ambientCG (CC0).

usage: python -I prepare_textures.py BARKS LEAVES OUT
       python -I prepare_textures.py --surfaces BARKS SCANS OUT

BARKS holds the unpacked 1K-JPG files of each bark and LEAVES the 2K-JPG files of each leaf set,
in folders with the names of the assets. Needs Pillow, numpy and scipy. It prints the lines for
`crates/tree-texture/src/lib.rs`.

The second form makes what barks have besides their colours: `NAME_surface.jpg` with the light that
reaches a place, the roughness and the height, in red, green and blue. SCANS holds 2K files of
Poly Haven (CC0), in folders with the names of the assets.

Colours are divided by their mean, so that a program can give them another one: what is seen is
the colour of a corner x the picture / its level. The level is as high as fits into the picture.
"""
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

BARKS = {
    "furrowed": "Bark001",
    "plated": "Bark004",
    "scaly": "Bark014",
    "ridged": "Bark012",
    "smooth": "Bark007",
    "patchy": "Bark009",
    "moss": "Moss002",
}
# Barks with a depth that was measured, from Poly Haven.
SCANS = {
    "craggy": "bark_willow_02",
    "weathered": "jolcham_oak_bark_01",
    "cherry": "sakura_bark",
    "pine": "pine_bark",
}
# The asset, quarter turns to the left that bring the stalk down, and which leaves to take,
# counted by rows.
LEAVES = {
    "oak": ("LeafSet016", 0, [0, 3, 4, 1]),
    "dry oak": ("LeafSet012", 3, [2, 3, 4, 5]),
    "maple": ("LeafSet027", 0, [0, 1, 4, 5]),
    "ivy": ("LeafSet029", 1, [0, 1, 4, 5]),
    "round": ("LeafSet024", 0, [0, 1, 2, 4]),
    "toothed": ("LeafSet001", 0, [0, 2, 3, 5]),
    "long": ("LeafSet022", 0, [1, 2, 4, 5]),
    "spray": ("LeafSet019", 3, [0, 1, 2]),
}
SIZE = 1024
CELL = SIZE // 2
MARGIN = 10


def to_light(v):
    v = np.asarray(v, dtype=np.float64) / 255
    return np.where(v <= 0.04045, v / 12.92, ((v + 0.055) / 1.055) ** 2.4)


def to_bytes(v):
    v = np.clip(v, 0, 1)
    v = np.where(v <= 0.0031308, v * 12.92, 1.055 * v ** (1 / 2.4) - 0.055)
    return np.round(v * 255).astype(np.uint8)


def load(folder, asset, what, mode="RGB"):
    return Image.open(next((Path(folder) / asset).glob(f"*_{what}.jpg"))).convert(mode)


def even(color, weight):
    """Divides colours by their mean. Returns the picture, the mean and the level."""
    light = to_light(color)
    mean = (light * weight[..., None]).sum((0, 1)) / weight.sum()
    share = light / mean
    # A few bright specks may be cut.
    level = 1 / np.quantile(share[weight > 0.5], 0.998)
    return to_bytes(share * level), to_bytes(mean), min(level, 1)


def line(table, name, asset, mean, level, wide, ends):
    file = name.replace(" ", "_")
    color = ", ".join(f"0x{c:02X}" for c in mean)
    print(f'{table}: ("{name}", "{asset}", [{color}], {level:.4f}, {wide:.3f}), {file}.{ends}')


def bark(source, out, name, asset):
    color, normal = load(source, asset, "Color"), load(source, asset, "NormalGL")
    shade = to_light(np.asarray(load(source, asset, "AmbientOcclusion", "L"))) if any(
        (Path(source) / asset).glob("*_AmbientOcclusion.jpg")
    ) else np.ones(np.asarray(color).shape[:2])
    color = to_bytes(to_light(np.asarray(color)) * (0.4 + 0.6 * shade[..., None]))
    normal = np.asarray(normal)
    # Narrow ones repeat until they are square.
    times = color.shape[0] // color.shape[1]
    color, normal = np.tile(color, (1, times, 1)), np.tile(normal, (1, times, 1))
    color, mean, level = even(color, np.ones(color.shape[:2]))
    for pixels, end in [(color, ""), (normal, "_normal")]:
        image = Image.fromarray(pixels).resize((SIZE, SIZE), Image.LANCZOS)
        image.save(out / f"{name}{end}.jpg", quality=84, optimize=True)
    line("BARK", name, asset, mean, level, 1, "jpg")


def square(pixels):
    """Narrow ones repeat until they are square."""
    return np.tile(pixels, (1, pixels.shape[0] // pixels.shape[1]) + (1,) * (pixels.ndim - 2))


def save(pixels, path, side, quality):
    image = Image.fromarray(pixels).resize((side, side), Image.LANCZOS)
    image.save(path, quality=quality, optimize=True, subsampling=0)


def surface(out, name, height, normal, rough, shade, side):
    """Returns how deep the bark is, compared to the width of its picture."""
    low, high = np.quantile(height, [0.001, 0.999])
    height = np.clip((height - low) / (high - low), 0, 1)
    wide = height.shape[1]
    # How steep the normals are says how many pixels the whole range is.
    small = ndimage.gaussian_filter(height, 1.5, mode="wrap")
    rise = (np.roll(small, -1, 1) - np.roll(small, 1, 1)) / 2
    n = normal.astype(np.float64) / 127.5 - 1
    slope = ndimage.gaussian_filter(-n[..., 0] / np.clip(n[..., 2], 0.1, 1), 1.5, mode="wrap")
    deep = slope.std() / rise.std() / wide
    if shade is None:
        shade = np.ones_like(height)
        for far in (4, 16):
            over = ndimage.gaussian_filter(height, far, mode="wrap") - height
            shade *= np.clip(1 - 1.6 * over * deep * wide / far, 0.15, 1)
    sheet = np.stack([shade, rough, height], -1)
    save(np.round(sheet * 255).astype(np.uint8), out / f"{name}_surface.jpg", side, 90)
    return deep


def gray(path):
    pixels = np.asarray(Image.open(path)).astype(np.float64)
    pixels = pixels[..., 0] if pixels.ndim == 3 else pixels
    return pixels / (65535 if pixels.max() > 255 else 255)


def cover(source, out, name, asset):
    at = lambda what: next((Path(source) / asset).glob(f"*_{what}.jpg"))
    normal = square(np.asarray(load(source, asset, "NormalGL")))
    height, rough = (square(gray(at(w))) for w in ("Displacement", "Roughness"))
    print(f"{name}: deep {surface(out, name, height, normal, rough, None, SIZE):.4f}")


def scan(source, out, name, asset):
    at = lambda what: next((Path(source) / asset).glob(f"{what}.*"))
    color, normal = (np.asarray(Image.open(at(w)).convert("RGB")) for w in ("Diffuse", "nor_gl"))
    height, rough, shade = (gray(at(w)) for w in ("Displacement", "Rough", "AO"))
    # Broad light and dark parts would show how it repeats.
    light = to_light(color)
    broad = ndimage.zoom(light, (1 / 16, 1 / 16, 1), order=1)
    far = broad.shape[1] / 7
    broad = ndimage.gaussian_filter(broad, (far, far, 0), mode="wrap")
    broad = ndimage.zoom(broad / broad.mean((0, 1)), (16, 16, 1), order=1)
    light = light / broad**0.6 * (0.55 + 0.45 * shade[..., None])
    color, mean, level = even(to_bytes(light), np.ones(light.shape[:2]))
    save(square(color), out / f"{name}.jpg", 2 * SIZE, 86)
    save(square(normal), out / f"{name}_normal.jpg", 2 * SIZE, 86)
    deep = surface(out, name, *map(square, (height, normal, rough, shade)), 2 * SIZE)
    line("BARK", name, asset, mean, level, 1, "jpg")
    print(f"{name}: deep {deep:.4f}")


def surfaces(barks, scans, out):
    with ProcessPoolExecutor(4) as pool:
        jobs = [pool.submit(scan, scans, out, *n) for n in SCANS.items()]
        jobs += [pool.submit(cover, barks, out, *n) for n in BARKS.items()]
        for job in jobs:
            job.result()


def leaves(source, out, name, asset, turns, picks):
    color = np.rot90(np.asarray(load(source, asset, "Color")), turns)
    cover = np.rot90(np.asarray(load(source, asset, "Opacity", "L")), turns)
    normal = np.rot90(np.asarray(load(source, asset, "NormalGL")), turns).astype(np.float64)
    # Normals turn with their picture.
    x, y = normal[..., 0] - 127.5, normal[..., 1] - 127.5
    for _ in range(turns):
        x, y = -y, x
    normal = np.stack([x + 127.5, y + 127.5, normal[..., 2]], -1)
    # Rows are counted in the picture as it was, so turn the marks as well.
    marks, count = ndimage.label(np.rot90(ndimage.binary_dilation(cover > 40, iterations=3), -turns))
    boxes = ndimage.find_objects(marks)
    large = [i for i, b in enumerate(boxes) if (marks[b] == i + 1).sum() > 4000]
    middle = lambda i: [(s.start + s.stop) / 2 for s in boxes[i]]
    tall = np.mean([boxes[i][0].stop - boxes[i][0].start for i in large])
    order = sorted(large, key=lambda i: middle(i)[0])
    rows, last = [], None
    for i in order:
        if last is None or middle(i)[0] - last > tall * 0.5:
            rows.append([])
        rows[-1].append(i)
        last = middle(i)[0]
    order = [i for row in rows for i in sorted(row, key=lambda i: middle(i)[1])]
    marks = np.rot90(marks, turns)
    sheet = np.zeros((SIZE, SIZE, 4), np.uint8)
    bumps = np.full((SIZE, SIZE, 3), (128, 128, 255), np.uint8)
    wide = []
    even_color, mean, level = even(color, np.isin(marks, [order[p] + 1 for p in picks]) * (cover / 255))
    picks = [(p, False) for p in picks] + [(p, True) for p in picks[1:]]
    for cell, (pick, mirrored) in enumerate(picks[:4]):
        mine = marks == order[pick] + 1
        box = ndimage.find_objects(mine.astype(int))[0]
        alpha = (cover * mine)[box]
        # Colours run on beyond the edge, or it would get dark when it is scaled.
        far = ndimage.distance_transform_edt(alpha < 200, return_distances=False, return_indices=True)
        parts = [even_color[box][tuple(far)], normal[box][tuple(far)].clip(0, 255).astype(np.uint8), alpha]
        high, broad = alpha.shape
        room = CELL - 2 * MARGIN
        scale = min(room / high, room / broad)
        size = (max(1, round(broad * scale)), max(1, round(high * scale)))
        parts = [np.asarray(Image.fromarray(p).resize(size, Image.LANCZOS)).copy() for p in parts]
        if mirrored:
            parts = [p[:, ::-1].copy() for p in parts]
            parts[1][..., 0] = 255 - parts[1][..., 0]
        wide.append(size[0] / room)
        foot = parts[2][-max(2, size[1] // 40):].sum(0)
        stalk = (foot * np.arange(size[0])).sum() / max(foot.sum(), 1)
        left = int(np.clip(CELL / 2 - stalk, MARGIN, CELL - MARGIN - size[0]))
        top, across = cell // 2 * CELL, cell % 2 * CELL
        y, x = top + CELL - MARGIN - size[1], across + left
        # Outside of the leaf, its mean, so that small versions keep their colour.
        fill = to_bytes(np.full(3, level))
        sheet[top : top + CELL, across : across + CELL, :3] = fill
        at = (slice(y, y + size[1]), slice(x, x + size[0]))
        near = ndimage.binary_dilation(parts[2] > 0, iterations=6)[..., None]
        sheet[at][..., :3] = np.where(near, parts[0], fill)
        sheet[at][..., 3] = np.where(parts[2] < 24, 0, parts[2])
        bumps[at] = np.where(near, parts[1], (128, 128, 255))
    file = name.replace(" ", "_")
    Image.fromarray(sheet).save(out / f"{file}.png", optimize=True)
    Image.fromarray(bumps).save(out / f"{file}_normal.jpg", quality=80, optimize=True)
    line("LEAF", name, asset, mean, level, np.mean(wide), "png")


if __name__ == "__main__":
    if sys.argv[1] == "--surfaces":
        surfaces(sys.argv[2], sys.argv[3], Path(sys.argv[4]))
        sys.exit()
    barks, sets, out = map(Path, sys.argv[1:])
    out.mkdir(parents=True, exist_ok=True)
    for name, asset in BARKS.items():
        bark(barks, out, name, asset)
    for name, (asset, turns, picks) in LEAVES.items():
        leaves(sets, out, name, asset, turns, picks)
