"""Models clusters of cherry blossoms in 3D and renders them. Nothing in them is a photo.

usage: blender -b --python-exit-code 1 -P render_blossom.py -- OUT [SIDE] [SAMPLES] [CELLS]

Writes cell0.png and normal0.png up to three. `make_blossom_texture.py` puts them together.
Lengths are in centimetres.
"""
import sys
from math import cos, sin, tau
from pathlib import Path

from mathutils import Matrix, Vector, noise

sys.path.insert(0, str(Path(__file__).parent))
from studio import Maker, linear, material, plain, scene, shoot, thin

ARGS = sys.argv[sys.argv.index("--") + 1 :]
OUT = Path(ARGS[0])
SIDE, SAMPLES, CELLS = (int(ARGS[i]) if len(ARGS) > i else d for i, d in ((1, 1024), (2, 24), (3, 4)))
WIDE = 8.0


def petal_color(nodes, links):
    """Corners carry the colour. Veins fan out from the foot, finer towards the rim."""
    base = nodes.new("ShaderNodeVertexColor")
    base.layer_name = "tone"
    uv = nodes.new("ShaderNodeUVMap")
    stretch = nodes.new("ShaderNodeMapping")
    stretch.inputs["Scale"].default_value = (34, 1.3, 1)
    fine = nodes.new("ShaderNodeTexNoise")
    fine.inputs["Scale"].default_value = 1
    fine.inputs["Detail"].default_value = 3
    links.new(uv.outputs[0], stretch.inputs[0])
    links.new(stretch.outputs[0], fine.inputs["Vector"])
    veins = nodes.new("ShaderNodeValToRGB")
    veins.color_ramp.elements[0].position = 0.36
    veins.color_ramp.elements[0].color = linear("#eeb4c4")
    veins.color_ramp.elements[1].position = 0.56
    veins.color_ramp.elements[1].color = (1, 1, 1, 1)
    links.new(fine.outputs[0], veins.inputs[0])
    mix = nodes.new("ShaderNodeMix")
    mix.data_type, mix.blend_type = "RGBA", "MULTIPLY"
    mix.inputs["Factor"].default_value = 0.2
    links.new(base.outputs[0], mix.inputs["A"])
    links.new(veins.outputs[0], mix.inputs["B"])
    bump = nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value = 0.22
    bump.inputs["Distance"].default_value = 0.03
    links.new(fine.outputs[0], bump.inputs["Height"])
    return mix.outputs["Result"], bump.outputs[0]


class Blossoms(Maker):
    def petal(self, frame, k, size, open_, pink):
        r = self.r
        long = size * r.uniform(0.92, 1.06)
        wide = long * r.uniform(0.98, 1.14)
        curl, cup, twist = r.uniform(-0.35, 0.3), r.uniform(0.25, 0.6), r.uniform(-0.16, 0.16)
        wavy, off = r.uniform(0.05, 0.12), Vector((r.uniform(0, 99), r.uniform(0, 99), 0))
        notch, bent = r.uniform(0.05, 0.11), r.uniform(-0.12, 0.12)
        white, rim, foot = Vector(linear("#fdeef1")), Vector(linear("#f7bccb")), Vector(linear("#c23a63"))
        turn = frame @ Matrix.Rotation(k * tau / 5 + r.uniform(-0.09, 0.09), 4, "Z")
        rows, uvs, tones = [], [], []
        N, M = 26, 22
        for i in range(N + 1):
            t = i / N
            # A claw, widest past the middle, then round.
            half = 0.07 + 0.43 * min(1, max(0, t / 0.62)) ** 0.85
            if t > 0.6:
                half *= max(0.0, 1 - ((t - 0.6) / 0.405) ** 2.4) ** 0.5
            row, uv, tone = [], [], []
            for j in range(M + 1):
                q = j / M * 2 - 1
                x = q * half * wide
                y = t - notch * max(0, 1 - abs(q) * 3.2) * max(0, t - 0.72) / 0.28
                y = 0.05 + y * 0.95
                angle = open_ * (1 - 0.45 * t) - curl * t * t * 1.6
                ripple = noise.noise(Vector((q * 2.1, t * 2.4, 0)) + off) * wavy * 2
                ripple += noise.noise(Vector((q * 5, t * 5, 5)) + off) * wavy * 0.7 * t * t
                z = sin(angle) * y + cup * (q * half) ** 2 * 1.5 + ripple * (0.2 + t) + twist * q * half * t
                flat = cos(angle) * y
                row.append(turn @ Vector((flat * long + 0.02, x + bent * y * y * long, z * long)))
                uv.append((q * 0.5 + 0.5 + k * 1.7 + off.x, t + off.y))
                near = max(0, 1 - t / 0.42) ** 1.7
                edge = max(0, (t - 0.45) / 0.55) ** 1.6 * 0.8 + abs(q) ** 4 * 0.25
                c = white.lerp(rim, min(1, edge * pink))
                tone.append(c.lerp(foot, near * 0.75))
            rows.append(row), uvs.append(uv), tones.append(tone)
        self.sheet(rows, 0, uvs, tones)

    def flower(self, at, way, size, open_):
        r = self.r
        frame = Matrix.Translation(at) @ way.to_track_quat("Z", "Y").to_matrix().to_4x4()
        frame = frame @ Matrix.Rotation(r.uniform(0, tau), 4, "Z")
        pink = r.uniform(0.75, 1.25)
        for k in range(5):
            # Some lie over their neighbours, and some under them.
            lift = Matrix.Translation((0, 0, 0.022 * (k * 2 % 5)))
            self.petal(frame @ lift, k, size, open_ + r.uniform(-0.13, 0.13), pink)
        # The calyx behind, with its five tips.
        self.tube([frame @ Vector((0, 0, z)) for z in (-0.62, -0.5, -0.2, 0.03)], [0.05, 0.12, 0.15, 0.2], 1, 9)
        for k in range(5):
            a = (k + 0.5) * tau / 5
            tip = [frame @ Vector((cos(a) * d, sin(a) * d, z)) for d, z in ((0.12, 0.0), (0.4, -0.02), (0.72, 0.03))]
            self.tube(tip, [0.09, 0.08, 0.006], 1, 6)
        self.ball(frame @ Matrix.Translation((0, 0, 0.03)), (0.2, 0.2, 0.07), 2)
        # Stamens in two rings, and the pistil.
        for n in range(26):
            a, out = r.uniform(0, tau), r.choice((0.3, 0.62)) * r.uniform(0.7, 1.2)
            high = size * r.uniform(0.34, 0.52) * (1.15 - 0.4 * out)
            top = Vector((cos(a) * out * size * 0.55, sin(a) * out * size * 0.55, high))
            foot = Vector((cos(a) * 0.11, sin(a) * 0.11, 0.04))
            mid = foot.lerp(top, 0.5) + Vector((cos(a), sin(a), 0)) * -0.05
            self.tube([frame @ foot, frame @ mid, frame @ top], [0.014, 0.011, 0.009], 3, 5)
            self.ball(frame @ Matrix.Translation(top) @ Matrix.Rotation(r.uniform(0, 3), 4, "X"), (0.036, 0.03, 0.05), 4)
        self.tube([frame @ Vector((0, 0, 0)), frame @ Vector((0.02, 0, size * 0.42))], [0.025, 0.018], 5, 6)

    def bud(self, at, way, size):
        frame = Matrix.Translation(at) @ way.to_track_quat("Z", "Y").to_matrix().to_4x4()
        for k in range(3):
            tilt = Matrix.Rotation(k * tau / 3, 4, "Z") @ Matrix.Rotation(0.1, 4, "X")
            self.ball(frame @ tilt @ Matrix.Translation((0.03, 0, size * 0.75)), (size * 0.5, size * 0.46, size * 0.85), 6)
        self.tube([frame @ Vector((0, 0, z)) for z in (-0.45, -0.25, 0.1, 0.3)], [0.05, 0.12, 0.19, 0.17], 1, 9)

    def stalk(self, a, b, slack):
        mid = a.lerp(b, 0.5) + slack
        points = [(a.lerp(mid, t)).lerp(mid.lerp(b, t), t) for t in (i / 9 for i in range(10))]
        self.tube(points, [0.04 - 0.01 * i / 9 for i in range(10)], 7)


def cluster(seed, count, buds):
    """A few large flowers, loosely beside each other, with buds between them. No two groups have
    the same outline, or a tree of them looks like one of paddles."""
    m = Blossoms(seed)
    r = m.r
    foot = Vector((0, 0.3, -WIDE / 2 + 0.3))
    placed = []
    for _ in range(9000):
        if len(placed) == count:
            break
        at = Vector((r.uniform(-1.95, 1.95), r.uniform(-1.1, 0.9), r.uniform(-1.8, 1.95)))
        if any((at - p).length < 2.15 for p in placed):
            continue
        # They hold together.
        if placed and min((at - p).length for p in placed) > 2.7:
            continue
        placed.append(at)
    for at in placed:
        out = Vector((at.x * 0.28, 0, at.z * 0.2))
        face = (out + Vector((r.uniform(-0.45, 0.45), -1, r.uniform(-0.2, 0.5)))).normalized()
        m.flower(at, face, r.uniform(1.6, 1.95), r.choice((0.16, 0.26, 0.4, 0.7)))
        end = at - face * 0.6
        m.stalk(foot, end, Vector((end.x * 0.3, 0.7, -0.2)))
    others = []
    for _ in range(buds):
        # Beside the flowers, not in front of one.
        for _ in range(400):
            at = Vector((r.uniform(-3.3, 3.3), 1.6, r.uniform(-0.5, 3.2)))
            gaps = [Vector((at.x - p.x, at.z - p.z)).length for p in placed + others]
            if min(gaps) > 2.05:
                break
        else:
            continue
        others.append(at)
        way = (at - foot).normalized()
        m.bud(at, way, r.uniform(0.42, 0.6))
        m.stalk(foot, at - way * 0.44, Vector((at.x * 0.18, 0, 0.3)))
    return m.mesh


s = scene(SIDE, SAMPLES, WIDE)
materials = [
    material("petal", thin(petal_color, 0.42)),
    material("calyx", thin(plain("#7c2736"), 0.1)),
    material("heart", thin(plain("#7d1730"), 0.1)),
    material("filament", thin(plain("#f7d3dc"), 0.35)),
    material("anther", thin(plain("#d8a03c"), 0.1, 0.8)),
    material("pistil", thin(plain("#c9c56a"), 0.2)),
    material("bud", thin(plain("#e58aa6"), 0.35)),
    material("stalk", thin(plain("#8a5a4a"), 0.15)),
]
# Flowers and buds of each group.
GROUPS = [(4, 1), (3, 2), (5, 1), (2, 2)]
shoot(s, OUT, (cluster(31 + i, *GROUPS[i]) for i in range(CELLS)), materials, SAMPLES)
