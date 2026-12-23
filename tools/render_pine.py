"""Models shoots of a Scots pine in 3D, needle by needle, and renders them.

usage: blender -b --python-exit-code 1 -P render_pine.py -- OUT [SIDE] [SAMPLES] [CELLS]

Writes cell0.png and normal0.png up to three. `make_blossom_texture.py` puts them together.
Lengths are in centimetres.
"""
import sys
from math import cos, radians, sin, tau
from pathlib import Path

from mathutils import Matrix, Vector

sys.path.insert(0, str(Path(__file__).parent))
from studio import Maker, linear, material, plain, scene, shoot, thin

ARGS = sys.argv[sys.argv.index("--") + 1 :]
OUT = Path(ARGS[0])
SIDE, SAMPLES, CELLS = (int(ARGS[i]) if len(ARGS) > i else d for i, d in ((1, 1024), (2, 24), (3, 4)))
WIDE = 21.5
OLD = [Vector(linear(c)) for c in ("#34522a", "#3e5d2d", "#48652f", "#395836", "#526b31")]
NEW = [Vector(linear(c)) for c in ("#a3b838", "#bcc544", "#8fa936")]
DRY = Vector(linear("#94692f"))


def tone(nodes, _):
    n = nodes.new("ShaderNodeVertexColor")
    n.layer_name = "tone"
    return n.outputs[0], None


class Pine(Maker):
    def needle(self, at, way, out, long, colors):
        """A narrow blade, folded along its middle and a little bent."""
        r = self.r
        side = way.cross(out).normalized()
        up = side.cross(way).normalized()
        roll = r.uniform(0, tau)
        side, up = side * cos(roll) + up * sin(roll), up * cos(roll) - side * sin(roll)
        bend = up * r.uniform(-0.1, 0.1) + side * r.uniform(-0.08, 0.08) + Vector((0, 0, r.uniform(-0.02, 0.05)))
        rows, tones = [], []
        N = 6
        for i in range(N + 1):
            t = i / N
            half = 0.135 * min(1, 0.6 + 3 * t) * (1 - max(0, (t - 0.75) / 0.25) ** 2 * 0.85)
            p = at + way * (long * t) + bend * (long * t * t)
            rows.append([p - side * half + up * half * 0.5, p, p + side * half + up * half * 0.5])
            c = colors[0].lerp(colors[1], t ** 1.4)
            tones.append([c * 1.06, c * 0.9, c * 1.06])
        self.sheet(rows, 0, None, tones)

    def twig(self, points, thick, bare, fresh, long=5.4):
        """A shoot along these points. Needles stand on it in pairs from `bare` on, and lean more
        towards its tip the closer they are to that. `fresh` is how far its candle has come."""
        r = self.r
        count = len(points)
        self.tube(points, [thick * (1 - 0.55 * i / (count - 1)) for i in range(count)], 1)
        far = sum((points[i + 1] - points[i]).length for i in range(count - 1))
        pairs = int(far * (1 - bare) / 0.27)
        spin = r.uniform(0, tau)
        for n in range(pairs):
            t = bare + (1 - bare) * (n + r.random()) / pairs
            x = min(t * (count - 1), count - 1.001)
            i = int(x)
            at = points[i].lerp(points[i + 1], x - i)
            way = (points[i + 1] - points[i]).normalized()
            spin += 2.39996
            a = way.orthogonal().normalized()
            out = a * cos(spin) + way.cross(a) * sin(spin)
            lean = radians(58 - 38 * max(0, (t - 0.55) / 0.45) ** 1.3 + r.uniform(-9, 9))
            green = r.choice(OLD)
            tips = green.lerp(r.choice(NEW), 0.04 + 0.3 * max(0, t - 0.7) / 0.3 * fresh)
            if t < bare + 0.2 and r.random() < 0.07:
                green = tips = DRY
            size = long * r.uniform(0.82, 1.08) * (0.7 + 0.3 * min(1, (t - bare) / 0.12))
            for k in (-1, 1):
                # Both of a pair come out of one sheath and part.
                d = (way * cos(lean) + out * sin(lean) + way.cross(out) * k * r.uniform(0.05, 0.15)).normalized()
                self.needle(at + out * thick * 0.5, d, out, size, (green * 0.72, tips))
        # The candle: this year's growth, short, pale and upright.
        end, way = points[-1], (points[-1] - points[-2]).normalized()
        way = (way + Vector((0, 0, 0.35))).normalized()
        high = 0.7 + 1.9 * fresh
        self.tube([end + way * (high * k / 3) for k in range(4)], [0.17, 0.2, 0.17, 0.05], 2)
        for n in range(int(6 + 22 * fresh)):
            t = r.uniform(0.05, 1)
            a = way.orthogonal().normalized()
            spin += 2.39996
            out = a * cos(spin) + way.cross(a) * sin(spin)
            lean = radians(r.uniform(16, 42) * (1.15 - 0.6 * t))
            c = r.choice(NEW)
            d = way * cos(lean) + out * sin(lean)
            self.needle(end + way * high * t, d, out, r.uniform(1.6, 3.) * (0.6 + 0.5 * fresh), (c * 0.75, c * 1.12))


def curve(a, way, long, lift, sway, count=9):
    """Points from `a` that turn upwards on their way."""
    points, p, way = [a], a, way.normalized()
    for _ in range(count - 1):
        way = (way + Vector((sway, 0, lift)) / count).normalized()
        p = p + way * (long / (count - 1))
        points.append(p)
    return points


def branchlet(seed, shoots, lean):
    """A stem with a tuft at its end and others beside it. They fill the picture, but sky shows
    between them."""
    m = Pine(seed)
    r = m.r
    foot = Vector((0, 0, -WIDE / 2 + 0.45))
    stem = curve(foot, Vector((lean, 0, 1)), 15.6, 0.2, -lean * 1.2, 12)
    m.twig(stem, 0.17, 0.42, r.uniform(0.5, 0.9), 5.8)
    for i in range(shoots):
        t = 0.06 + 0.6 * i / max(1, shoots - 1)
        side = 1 if i % 2 else -1
        at = stem[int(t * 11)]
        way = Vector((side * r.uniform(0.85, 1.15), r.uniform(-0.6, 0.35), r.uniform(0.5, 0.85)))
        long = r.uniform(8.6, 11.4) * (1.05 - 0.55 * t)
        m.twig(curve(at, way, long, 0.75, 0), 0.13, 0.25, r.choice((0.05, 0.2, 0.5, 0.9)), 5.2)
    return m.mesh


s = scene(SIDE, SAMPLES, WIDE)
materials = [
    material("needle", thin(tone, 0.25, 0.42)),
    material("stem", thin(plain("#9a6a3c"), 0.02, 0.8)),
    material("candle", thin(plain("#b98f4e"), 0.1, 0.7)),
]
GROUPS = [(4, 0.1), (3, -0.14), (3, -0.06), (4, 0.06)]
shoot(s, OUT, (branchlet(71 + i, *GROUPS[i]) for i in range(CELLS)), materials, SAMPLES)
