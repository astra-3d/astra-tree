"""Makes the small pictures of the library, and the table that lists them.

    cargo run --release -p astra-tree -- --portraits FOLDER --quality high
    python3 tools/prepare_portraits.py FOLDER

Needs Pillow.
"""
import pathlib
import sys

from PIL import Image

SIDE = 224
root = pathlib.Path(__file__).resolve().parent.parent / "crates/astra-tree"
files = root / "pictures"
files.mkdir(exist_ok=True)
names = []
for path in sorted(pathlib.Path(sys.argv[1]).glob("*.png")):
    picture = Image.open(path).convert("RGB").resize((SIDE, SIDE), Image.Resampling.LANCZOS)
    picture.save(files / f"{path.stem}.jpg", quality=86, optimize=True)
    names.append(path.stem)
for old in files.glob("*.jpg"):
    if old.stem not in names:
        old.unlink()
rows = "".join(f'    ("{n}", include_bytes!("../../pictures/{n}.jpg")),\n' for n in names)
(root / "src/editor/pictures.rs").write_text(
    "//! Pictures of the examples. `tools/prepare_portraits.py` writes this file.\n\n"
    "/// Pixels along each side.\n"
    f"pub const SIDE: u32 = {SIDE};\n"
    "/// JPEGs, by the names of the examples in small letters with lines for gaps.\n"
    f"#[rustfmt::skip]\npub const PICTURES: [(&str, &[u8]); {len(names)}] = [\n{rows}];\n"
)
