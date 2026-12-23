using System;
using System.Collections.Generic;
using System.IO;
using System.Text;
using UnityEditor;
using UnityEditor.AssetImporters;
using UnityEngine;
using UnityEngine.Rendering;

namespace AstraTree
{
    /// Reads plants that Astra Tree exported for Unity: binary glTF with the levels, wind and
    /// pictures of one plant. The file becomes a prefab with an LOD group.
    [ScriptedImporter(1, "astraplant")]
    public sealed class PlantImporter : ScriptedImporter
    {
        [Tooltip("How strong the wind blows.")]
        [Range(0, 1)] public float wind = 0.4f;
        [Tooltip("Higher keeps the fine levels longer.")]
        [Range(0.1f, 10)] public float levelDistance = 1;
        [Tooltip("Smaller files and less memory, a little less sharp.")]
        public bool compressTextures = true;

        /// Up to how many times its own size away each level is shown, at a view of 60 degrees.
        static readonly float[] Reach = { 2.5f, 6, 14, 200 };

#pragma warning disable 0649
        [Serializable] class Document
        {
            public Node[] nodes; public MeshOf[] meshes; public MaterialOf[] materials;
            public Accessor[] accessors; public View[] bufferViews; public TextureOf[] textures;
            public ImageOf[] images; public Sampler[] samplers;
        }
        [Serializable] class Node { public string name; public int mesh; }
        [Serializable] class MeshOf { public string name; public Primitive[] primitives; }
        [Serializable] class Primitive { public Attributes attributes; public int indices; public int material; }
        [Serializable] class Attributes
        {
            public int POSITION = -1, NORMAL = -1, COLOR_0 = -1;
            public int TEXCOORD_0 = -1, TEXCOORD_1 = -1, TEXCOORD_2 = -1, TEXCOORD_3 = -1;
        }
        [Serializable] class Accessor { public int bufferView, componentType, count; public string type; }
        [Serializable] class View { public int byteOffset, byteLength; }
        [Serializable] class TextureOf { public int source, sampler; }
        [Serializable] class Sampler { public int wrapS; }
        [Serializable] class ImageOf { public string name; public int bufferView; }
        [Serializable] class Slot { public int index = -1; }
        [Serializable] class Pbr
        {
            public float roughnessFactor = 1;
            public Slot baseColorTexture = new Slot(), metallicRoughnessTexture = new Slot();
        }
        [Serializable] class MaterialOf
        {
            public string name; public bool doubleSided;
            public Pbr pbrMetallicRoughness = new Pbr();
            public Slot normalTexture = new Slot();
        }
#pragma warning restore 0649

        byte[] data;
        int start;
        Document plant;
        readonly Dictionary<string, Texture2D> textures = new Dictionary<string, Texture2D>();
        readonly Dictionary<int, Material> materials = new Dictionary<int, Material>();

        public override void OnImportAsset(AssetImportContext context)
        {
            textures.Clear();
            materials.Clear();
            data = File.ReadAllBytes(context.assetPath);
            if (data.Length < 28 || BitConverter.ToUInt32(data, 0) != 0x46546C67)
            {
                context.LogImportError("This is no plant from Astra Tree.");
                return;
            }
            int text = BitConverter.ToInt32(data, 12);
            plant = JsonUtility.FromJson<Document>(Encoding.UTF8.GetString(data, 20, text));
            start = 28 + text;

            var root = new GameObject(Path.GetFileNameWithoutExtension(context.assetPath));
            context.AddObjectToAsset("plant", root);
            context.SetMainObject(root);
            var levels = new List<LOD>();
            for (int i = 0; i < plant.nodes.Length; i++)
            {
                var part = root;
                if (plant.nodes.Length > 1)
                {
                    part = new GameObject(plant.nodes[i].name);
                    part.transform.SetParent(root.transform, false);
                }
                var from = plant.meshes[plant.nodes[i].mesh];
                var mesh = ReadMesh(from);
                context.AddObjectToAsset("mesh " + i, mesh);
                part.AddComponent<MeshFilter>().sharedMesh = mesh;
                var renderer = part.AddComponent<MeshRenderer>();
                renderer.sharedMaterials = Array.ConvertAll(from.primitives, p => Dress(context, p.material));
                float reach = Reach[Mathf.Min(i, Reach.Length - 1)] * levelDistance;
                if (i == plant.nodes.Length - 1) reach = Reach[Reach.Length - 1] * levelDistance;
                levels.Add(new LOD(Mathf.Min(0.99f, 1 / (2 * reach * Mathf.Tan(30 * Mathf.Deg2Rad))), new Renderer[] { renderer }));
            }
            if (levels.Count > 1)
            {
                var group = root.AddComponent<LODGroup>();
                group.SetLODs(levels.ToArray());
                group.RecalculateBounds();
            }
            data = null;
        }

        /// The numbers of an accessor, one after another.
        float[] Numbers(int index, out int width)
        {
            var a = plant.accessors[index];
            width = a.type == "SCALAR" ? 1 : a.type[3] - '0';
            var numbers = new float[a.count * width];
            int at = start + plant.bufferViews[a.bufferView].byteOffset;
            if (a.componentType == 5126)
                Buffer.BlockCopy(data, at, numbers, 0, numbers.Length * 4);
            else
                for (int i = 0; i < numbers.Length; i++)
                    numbers[i] = BitConverter.ToUInt16(data, at + i * 2) / 65535f;
            return numbers;
        }

        Mesh ReadMesh(MeshOf from)
        {
            var of = from.primitives[0].attributes;
            // Unity looks the other way along X, so that is turned around, and triangles with it.
            Vector3[] Places(int index)
            {
                var n = Numbers(index, out _);
                var all = new Vector3[n.Length / 3];
                for (int i = 0; i < all.Length; i++) all[i] = new Vector3(-n[i * 3], n[i * 3 + 1], n[i * 3 + 2]);
                return all;
            }
            var mesh = new Mesh { name = from.name, indexFormat = IndexFormat.UInt32 };
            mesh.vertices = Places(of.POSITION);
            mesh.normals = Places(of.NORMAL);
            int count = mesh.vertexCount;
            var uv = Numbers(of.TEXCOORD_0, out _);
            var far = Numbers(of.TEXCOORD_1, out _);
            var near = Numbers(of.TEXCOORD_2, out _);
            var color = Numbers(of.COLOR_0, out _);
            var turn = of.TEXCOORD_3 >= 0 ? Numbers(of.TEXCOORD_3, out _) : null;
            var uvs = new Vector2[count];
            var winds = new Vector4[count];
            var colors = new Color[count];
            var turns = turn == null ? null : new Vector2[count];
            for (int i = 0; i < count; i++)
            {
                uvs[i] = new Vector2(uv[i * 2], 1 - uv[i * 2 + 1]);
                winds[i] = new Vector4(far[i * 2], far[i * 2 + 1], near[i * 2], near[i * 2 + 1]);
                colors[i] = new Color(color[i * 4], color[i * 4 + 1], color[i * 4 + 2], 1);
                if (turns != null) turns[i] = new Vector2(-turn[i * 2], turn[i * 2 + 1]);
            }
            // The second set is left for baked light.
            mesh.uv = uvs;
            mesh.SetUVs(2, winds);
            if (turns != null) mesh.SetUVs(3, turns);
            mesh.colors = colors;
            mesh.subMeshCount = from.primitives.Length;
            for (int s = 0; s < from.primitives.Length; s++)
            {
                var a = plant.accessors[from.primitives[s].indices];
                var triangles = new int[a.count];
                Buffer.BlockCopy(data, start + plant.bufferViews[a.bufferView].byteOffset, triangles, 0, a.count * 4);
                for (int i = 0; i < triangles.Length; i += 3)
                    (triangles[i], triangles[i + 1]) = (triangles[i + 1], triangles[i]);
                mesh.SetTriangles(triangles, s, false);
            }
            mesh.RecalculateTangents();
            mesh.RecalculateBounds();
            // Room for the wind, or a plant at the edge of the view disappears too early.
            var bounds = mesh.bounds;
            bounds.Expand(bounds.size.y * 0.1f);
            mesh.bounds = bounds;
            return mesh;
        }

        Material Dress(AssetImportContext context, int index)
        {
            if (materials.TryGetValue(index, out var done)) return done;
            var of = plant.materials[index];
            string name = of.doubleSided ? "Foliage" : "Bark";
            string path = AssetDatabase.GUIDToAssetPath(of.doubleSided ? FoliageGuid : BarkGuid);
            var shader = AssetDatabase.LoadAssetAtPath<Shader>(path);
            if (!string.IsNullOrEmpty(path)) context.DependsOnArtifact(path);
            if (shader == null)
            {
                context.LogImportError($"The shader {name} of Astra Tree is missing. Export the plant once more.");
                shader = Shader.Find("Hidden/InternalErrorShader");
            }
            var material = new Material(shader) { name = of.name, enableInstancing = true };
            material.SetFloat("_Wind", wind);
            material.SetFloat("_Roughness", of.pbrMetallicRoughness.roughnessFactor);
            void Wear(string slot, Slot from, bool light)
            {
                if (from != null && from.index >= 0) material.SetTexture(slot, Picture(context, from.index, light));
            }
            Wear("_MainTex", of.pbrMetallicRoughness.baseColorTexture, false);
            Wear("_BumpMap", of.normalTexture, true);
            if (!of.doubleSided) Wear("_SurfaceMap", of.pbrMetallicRoughness.metallicRoughnessTexture, true);
            context.AddObjectToAsset("material " + index, material);
            materials[index] = material;
            return material;
        }

        Texture2D Picture(AssetImportContext context, int index, bool linear)
        {
            string key = "texture " + index;
            if (textures.TryGetValue(key, out var done)) return done;
            var image = plant.images[plant.textures[index].source];
            var view = plant.bufferViews[image.bufferView];
            var bytes = new byte[view.byteLength];
            Buffer.BlockCopy(data, start + view.byteOffset, bytes, 0, bytes.Length);
            var picture = new Texture2D(2, 2, TextureFormat.RGBA32, true, linear) { name = image.name };
            picture.LoadImage(bytes, false);
            var sampler = plant.textures[index].sampler;
            bool repeats = plant.samplers == null || plant.samplers.Length <= sampler || plant.samplers[sampler].wrapS != 33071;
            picture.wrapMode = repeats ? TextureWrapMode.Repeat : TextureWrapMode.Clamp;
            picture.anisoLevel = 4;
            picture.filterMode = FilterMode.Trilinear;
            if (compressTextures && picture.width % 4 == 0 && picture.height % 4 == 0)
            {
                bool phone = context.selectedBuildTarget == BuildTarget.Android || context.selectedBuildTarget == BuildTarget.iOS;
                var format = phone ? TextureFormat.ASTC_6x6 : TextureFormat.BC7;
                EditorUtility.CompressTexture(picture, format, TextureCompressionQuality.Fast);
            }
            picture.Apply(false, true);
            context.AddObjectToAsset(key, picture);
            textures[key] = picture;
            return picture;
        }

        const string BarkGuid = "a57a7ee0ba4c4e0c8b6f3d1e5a9c2b01";
        const string FoliageGuid = "a57a7ee0f01a4e0c8b6f3d1e5a9c2b02";
    }
}
