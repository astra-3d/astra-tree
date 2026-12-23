"""What scripts that model small parts of plants in Blender share: thin materials, tubes and sheets,
soft light, and an eye in front. Blender looks for it beside the script that it runs.
"""
from math import cos, pi, sin, tau
from random import Random

import bmesh
import bpy
from mathutils import Vector


def linear(text):
    return [((int(text[i : i + 2], 16) / 255 + 0.055) / 1.055) ** 2.4 for i in (1, 3, 5)] + [1]


def material(name, build):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nodes, links = m.node_tree.nodes, m.node_tree.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    links.new(build(nodes, links), out.inputs["Surface"])
    return m


def thin(color_of, through, rough=0.55):
    """Light is scattered back and passes through, as in petals."""

    def build(nodes, links):
        color, bump = color_of(nodes, links)
        front = nodes.new("ShaderNodeBsdfPrincipled")
        front.inputs["Roughness"].default_value = rough
        front.inputs["Specular IOR Level"].default_value = 0.25
        back = nodes.new("ShaderNodeBsdfTranslucent")
        mix = nodes.new("ShaderNodeMixShader")
        mix.inputs[0].default_value = through
        links.new(color, front.inputs["Base Color"])
        links.new(color, back.inputs["Color"])
        if bump:
            links.new(bump, front.inputs["Normal"])
            links.new(bump, back.inputs["Normal"])
        links.new(front.outputs[0], mix.inputs[1])
        links.new(back.outputs[0], mix.inputs[2])
        return mix.outputs[0]

    return build


def plain(text):
    def color(nodes, _):
        n = nodes.new("ShaderNodeRGB")
        n.outputs[0].default_value = linear(text)
        return n.outputs[0], None

    return color


class Maker:
    def __init__(self, seed):
        self.r = Random(seed)
        self.mesh = bmesh.new()
        self.uv = self.mesh.loops.layers.uv.new("UVMap")
        self.tone = self.mesh.loops.layers.float_color.new("tone")

    def sheet(self, rows, slot, uvs=None, tones=None):
        points = [[self.mesh.verts.new(p) for p in row] for row in rows]
        for i in range(len(rows) - 1):
            for j in range(len(rows[0]) - 1):
                at = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)]
                f = self.mesh.faces.new([points[a][b] for a, b in at])
                f.smooth, f.material_index = True, slot
                for loop, (a, b) in zip(f.loops, at):
                    if uvs:
                        loop[self.uv].uv = uvs[a][b]
                    if tones:
                        loop[self.tone] = tones[a][b]

    def tube(self, points, radii, slot, sides=7):
        rows = []
        for i, p in enumerate(points):
            way = (points[min(i + 1, len(points) - 1)] - points[max(i - 1, 0)]).normalized()
            a = way.orthogonal().normalized()
            b = way.cross(a)
            rows.append([p + (a * cos(k * tau / sides) + b * sin(k * tau / sides)) * radii[i] for k in range(sides + 1)])
        self.sheet(rows, slot)

    def ball(self, at, size, slot):
        rows = []
        for i in range(8):
            a = pi * (0.002 + 0.996 * i / 7)
            ring = [Vector((cos(k * tau / 10) * sin(a), sin(k * tau / 10) * sin(a), -cos(a))) for k in range(11)]
            rows.append([at @ Vector((p.x * size[0], p.y * size[1], p.z * size[2])) for p in ring])
        self.sheet(rows, slot)


def scene(side, samples, wide):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    prefs = bpy.context.preferences.addons["cycles"].preferences
    try:
        prefs.compute_device_type = "METAL"
        prefs.get_devices()
        for d in prefs.devices:
            d.use = True
        s.cycles.device = "GPU"
    except TypeError:
        pass
    s.cycles.samples, s.cycles.seed = samples, 1
    s.cycles.use_denoising = True
    s.render.film_transparent = True
    s.render.resolution_x = s.render.resolution_y = side
    s.render.image_settings.file_format = "PNG"
    s.render.image_settings.color_mode = "RGBA"
    s.view_settings.view_transform = "Standard"
    # Light from everywhere, a little more from above and from the front: shade, but no sun.
    s.world = bpy.data.worlds.new("sky")
    s.world.use_nodes = True
    s.world.node_tree.nodes["Background"].inputs[0].default_value = (1, 1, 1, 1)
    s.world.node_tree.nodes["Background"].inputs[1].default_value = 0.5
    light = bpy.data.objects.new("soft", bpy.data.lights.new("soft", "AREA"))
    light.data.energy, light.data.size = 3600, 14
    light.location = (-5, -14, 14)
    light.rotation_euler = (-Vector(light.location)).to_track_quat("-Z", "Y").to_euler()
    s.collection.objects.link(light)
    eye = bpy.data.objects.new("eye", bpy.data.cameras.new("eye"))
    eye.data.type, eye.data.ortho_scale = "ORTHO", wide
    eye.location, eye.rotation_euler = (0, -30, 0), (pi / 2, 0, 0)
    s.collection.objects.link(eye)
    s.camera = eye
    return s


def normals():
    """Which way each place faces, as seen by the camera."""

    def build(nodes, links):
        way = nodes.new("ShaderNodeNewGeometry")
        turn = nodes.new("ShaderNodeVectorTransform")
        turn.vector_type, turn.convert_from, turn.convert_to = "NORMAL", "WORLD", "CAMERA"
        half = nodes.new("ShaderNodeVectorMath")
        half.operation = "MULTIPLY_ADD"
        half.inputs[1].default_value, half.inputs[2].default_value = (0.5, 0.5, -0.5), (0.5, 0.5, 0.5)
        glow = nodes.new("ShaderNodeEmission")
        links.new(way.outputs["Normal"], turn.inputs[0])
        links.new(turn.outputs[0], half.inputs[0])
        links.new(half.outputs[0], glow.inputs[0])
        return glow.outputs[0]

    return material("normals", build)


def shoot(s, out, meshes, materials, samples):
    """Renders each mesh and which way it faces, as cell0.png and normal0.png and so on."""
    facing = normals()
    for i, made in enumerate(meshes):
        data = bpy.data.meshes.new("part")
        made.to_mesh(data)
        for m in materials:
            data.materials.append(m)
        thing = bpy.data.objects.new("part", data)
        s.collection.objects.link(thing)
        s.render.filepath = str(out / f"cell{i}.png")
        bpy.ops.render.render(write_still=True)
        s.view_layers[0].material_override = facing
        s.view_settings.view_transform = "Raw"
        s.cycles.samples, s.cycles.use_denoising = 16, False
        s.render.filepath = str(out / f"normal{i}.png")
        bpy.ops.render.render(write_still=True)
        s.view_layers[0].material_override = None
        s.view_settings.view_transform = "Standard"
        s.cycles.samples, s.cycles.use_denoising = samples, True
        bpy.data.objects.remove(thing)
