"""Imports a plant that Astra Tree exported for Unreal Engine 5.

In the editor: Tools > Execute Python Script, and choose the file NAME_import.py beside the plant.
It makes one static mesh with its levels, and materials with wind and light through leaves, in
/Game/AstraTree/NAME. The plugin "Python Editor Script Plugin" has to be on.

NOT TRIED YET: written from Epic's documentation, without an Unreal Engine to run it in.
"""
import json
import os
import struct
import tempfile

import unreal

PLANT = "@PLANT@"
WIND = 0.4
# How large the plant is on the screen when each level begins, as a share of its height.
SCREEN = [1.0, 0.35, 0.144, 0.062]

EDIT = unreal.MaterialEditingLibrary
ASSETS = unreal.EditorAssetLibrary

# The wind of docs/wind.md, in centimetres and with Z up.
BLOWN = """
float t = Time + frac(sin(dot(Origin.xy * 0.01, float2(12.9898, 78.233))) * 43758.5453) * 60;
float3 to = normalize(float3(Direction.xy, 0) + float3(1e-5, 0, 0));
float3 side = float3(-to.y, to.x, 0);
float gust = 0.6 + 0.25 * sin(t * 0.7) + 0.15 * sin(t * 1.9 + 1);
float turn = Near.y * 6.2832;
float3 p = Place * 0.01;
float3 whole = to * gust + side * 0.12 * sin(t * 1.1);
float3 bough = to * (0.35 + 0.5 * sin(t * 1.7 + turn)) + side * 0.4 * sin(t * 1.3 + turn * 2)
    + float3(0, 0, 0.35 * sin(t * 2.3 + turn * 3));
float3 leaf = float3(sin(t * 7.1 + p.x * 9 + p.z * 5), sin(t * 6.7 + p.y * 8 + p.x * 6),
    sin(t * 8.3 + p.z * 7 + p.y * 11));
return (whole * Far.x + bough * Far.y * gust + leaf * Near.x * gust) * Strength * 100;
"""


def read(path):
    with open(path, "rb") as file:
        data = file.read()
    length = struct.unpack("<I", data[12:16])[0]
    return json.loads(data[20 : 20 + length]), data[28 + length :]


def bring(files, folder):
    """Imports files, and gives the paths of what came out of them."""
    tasks = []
    for file, name in files:
        task = unreal.AssetImportTask()
        task.filename = file
        task.destination_path = folder
        task.destination_name = name
        task.automated = True
        task.replace_existing = True
        task.save = False
        tasks.append(task)
    unreal.AssetToolsHelpers.get_asset_tools().import_asset_tasks(tasks)
    return [list(task.imported_object_paths) for task in tasks]


def plain(name):
    return "".join(c if c.isalnum() else "_" for c in name)


def textures(document, data, folder):
    """The pictures of the plant as assets, by their number."""
    linear = set()
    for material in document["materials"]:
        for slot in (material.get("normalTexture"), material.get("occlusionTexture")):
            if slot:
                linear.add(document["textures"][slot["index"]]["source"])
    normals = {
        document["textures"][m["normalTexture"]["index"]]["source"]
        for m in document["materials"] if "normalTexture" in m
    }
    made = {}
    with tempfile.TemporaryDirectory() as place:
        files = []
        for i, image in enumerate(document.get("images", [])):
            view = document["bufferViews"][image["bufferView"]]
            start = view.get("byteOffset", 0)
            end = ".jpg" if "jpeg" in image["mimeType"] else ".png"
            name = "T_%d_%s" % (i, plain(image["name"]))
            path = os.path.join(place, name + end)
            with open(path, "wb") as file:
                file.write(data[start : start + view["byteLength"]])
            files.append((path, name))
        bring(files, folder)
        for i, (_, name) in enumerate(files):
            texture = ASSETS.load_asset(folder + "/" + name)
            if i in linear:
                texture.set_editor_property("srgb", False)
            if i in normals:
                kind = unreal.TextureCompressionSettings.TC_NORMALMAP
                texture.set_editor_property("compression_settings", kind)
                # glTF has its relief the other way up.
                texture.set_editor_property("flip_green_channel", True)
            made[i] = texture
    return made


def material(of, document, pictures, folder):
    thin = of.get("doubleSided", False)
    tools = unreal.AssetToolsHelpers.get_asset_tools()
    name = "M_" + plain(of["name"]) + "_%d" % document["materials"].index(of)
    if ASSETS.does_asset_exist(folder + "/" + name):
        ASSETS.delete_asset(folder + "/" + name)
    out = tools.create_asset(name, folder, unreal.Material, unreal.MaterialFactoryNew())

    def node(kind, x, y, **settings):
        made = EDIT.create_material_expression(out, kind, x, y)
        for key, value in settings.items():
            made.set_editor_property(key, value)
        return made

    def join(a, b, to, a_out="", b_out="", y=0):
        made = node(to, -300, y)
        EDIT.connect_material_expressions(a, a_out, made, "A")
        EDIT.connect_material_expressions(b, b_out, made, "B")
        return made

    def picture(slot, y, kind):
        if not slot:
            return None
        texture = pictures[document["textures"][slot["index"]]["source"]]
        return node(unreal.MaterialExpressionTextureSample, -900, y, texture=texture, sampler_type=kind)

    kinds, slots, wires = unreal.MaterialSamplerType, unreal.MaterialProperty, EDIT.connect_material_property
    pbr = of["pbrMetallicRoughness"]
    tint = node(unreal.MaterialExpressionVertexColor, -900, -300)
    color, color_out = tint, ""
    seen = picture(pbr.get("baseColorTexture"), -100, kinds.SAMPLERTYPE_COLOR)
    if seen:
        color, color_out = join(seen, tint, unreal.MaterialExpressionMultiply, "RGB", "", -200), ""
    wires(color, color_out, slots.MP_BASE_COLOR)
    relief = picture(of.get("normalTexture"), 200, kinds.SAMPLERTYPE_NORMAL)
    if relief:
        end, end_out = relief, "RGB"
        if thin:
            # Normals point out of the crown on both sides, and Unreal turns those at the back.
            side = node(unreal.MaterialExpressionTwoSidedSign, -900, 400)
            end, end_out = join(relief, side, unreal.MaterialExpressionMultiply, "RGB", "", 250), ""
        wires(end, end_out, slots.MP_NORMAL)
    surface = None if thin else picture(pbr.get("metallicRoughnessTexture"), 500, kinds.SAMPLERTYPE_LINEAR_COLOR)
    if surface:
        wires(surface, "G", slots.MP_ROUGHNESS)
        wires(surface, "R", slots.MP_AMBIENT_OCCLUSION)
    else:
        rough = node(unreal.MaterialExpressionConstant, -600, 500, r=pbr.get("roughnessFactor", 0.9))
        wires(rough, "", slots.MP_ROUGHNESS)
    if thin:
        out.set_editor_property("two_sided", True)
        out.set_editor_property("shading_model", unreal.MaterialShadingModel.MSM_TWO_SIDED_FOLIAGE)
        if seen:
            out.set_editor_property("blend_mode", unreal.BlendMode.BLEND_MASKED)
            out.set_editor_property("opacity_mask_clip_value", 0.4)
            wires(seen, "A", slots.MP_OPACITY_MASK)
        half = node(unreal.MaterialExpressionConstant, -600, -400, r=0.55)
        glow = node(unreal.MaterialExpressionMultiply, -100, -400)
        EDIT.connect_material_expressions(color, color_out, glow, "A")
        EDIT.connect_material_expressions(half, "", glow, "B")
        wires(glow, "", slots.MP_SUBSURFACE_COLOR)

    blown = node(unreal.MaterialExpressionCustom, -300, 800, code=BLOWN,
                 output_type=unreal.CustomMaterialOutputType.CMOT_FLOAT3, description="Astra wind")
    names = ["Time", "Origin", "Place", "Far", "Near", "Direction", "Strength"]
    inputs = []
    for key in names:
        one = unreal.CustomInput()
        one.set_editor_property("input_name", key)
        inputs.append(one)
    blown.set_editor_property("inputs", inputs)
    sources = [
        node(unreal.MaterialExpressionTime, -900, 700),
        node(unreal.MaterialExpressionObjectPositionWS, -900, 780),
        node(unreal.MaterialExpressionWorldPosition, -900, 860),
        node(unreal.MaterialExpressionTextureCoordinate, -900, 960, coordinate_index=1),
        node(unreal.MaterialExpressionTextureCoordinate, -900, 1040, coordinate_index=2),
        node(unreal.MaterialExpressionVectorParameter, -900, 1120, parameter_name="WindDirection",
             default_value=unreal.LinearColor(1.0, 0.3, 0.0, 0.0)),
        node(unreal.MaterialExpressionScalarParameter, -900, 1300, parameter_name="Wind", default_value=WIND),
    ]
    for source, key in zip(sources, names):
        EDIT.connect_material_expressions(source, "", blown, key)
    wires(blown, "", slots.MP_WORLD_POSITION_OFFSET)
    EDIT.recompile_material(out)
    return out


def run():
    document, data = read(PLANT)
    name = plain(os.path.splitext(os.path.basename(PLANT))[0])
    folder = "/Game/AstraTree/" + name
    paths = bring([(PLANT, name)], folder)[0]
    meshes = [ASSETS.load_asset(path) for path in paths]
    # Interchange may have made several assets from one file.
    if not any(isinstance(m, unreal.StaticMesh) for m in meshes):
        meshes = [ASSETS.load_asset(p) for p in ASSETS.list_assets(folder, True)]
    meshes = [m for m in meshes if isinstance(m, unreal.StaticMesh)]
    if not meshes:
        raise RuntimeError("Unreal made no mesh from " + PLANT)
    meshes.sort(key=lambda m: m.get_name())

    pictures = textures(document, data, folder + "/Textures")
    made = [material(m, document, pictures, folder + "/Materials") for m in document["materials"]]
    editor = unreal.get_editor_subsystem(unreal.StaticMeshEditorSubsystem)
    for mesh, of in zip(meshes, document["meshes"]):
        for slot, part in enumerate(of["primitives"]):
            mesh.set_material(slot, made[part["material"]])
    first = meshes[0]
    for level, mesh in enumerate(meshes[1:], 1):
        editor.set_lod_from_static_mesh(first, level, mesh, 0, False)
    if len(meshes) > 1:
        editor.set_lod_screen_sizes(first, SCREEN[: len(meshes)])
    ASSETS.save_directory(folder)
    unreal.log("Astra Tree: %s with %d levels is in %s" % (first.get_name(), len(meshes), folder))


run()
