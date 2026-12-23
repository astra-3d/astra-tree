use crate::material::{Material, lit, materials};
use crate::png;
use serde_json::{Map, Value, json};
use tree_mesh::{Atlas, Mesh, Surface, Vertex};

const FLOAT: u32 = 5126;
const UNSIGNED_INT: u32 = 5125;
const UNSIGNED_SHORT: u32 = 5123;
const VERTICES: u32 = 34962;
const INDICES: u32 = 34963;
const CLAMP: u32 = 33071;
const REPEAT: u32 = 10497;
const LINEAR: u32 = 9729;
const LINEAR_MIPMAP_LINEAR: u32 = 9987;

/// The parts of a file while it is put together.
#[derive(Default)]
struct File {
    data: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
    materials: Vec<Value>,
    /// The pictures of cards so far, and the materials that have them.
    atlases: Vec<(Atlas, usize)>,
    textures: Vec<Value>,
    images: Vec<Value>,
}

/// A plant as binary glTF 2.0. With several meshes, each becomes an object whose name ends in
/// `_LOD0`, `_LOD1` and so on, as Unity and Unreal Engine expect it. `None` if there is
/// nothing to write, or more than the 4 GB that a file can hold.
pub fn glb(meshes: &[&Mesh], name: &str) -> Option<Vec<u8>> {
    let meshes: Vec<_> = meshes.iter().filter(|m| !m.indices.is_empty()).collect();
    let size: usize = (meshes.iter())
        .map(|m| m.vertices.len() * 64 + m.indices.len() * 4 + (16 << 20))
        .sum();
    if meshes.is_empty() || u32::try_from(size).is_err() {
        return None;
    }
    let used: Vec<&Mesh> = meshes.iter().map(|m| **m).collect();
    let used = materials(&used);
    let mut file = File::default();
    let mut nodes = Vec::new();
    let mut written = Vec::new();
    for (level, mesh) in meshes.iter().enumerate() {
        let name = if meshes.len() == 1 {
            name.to_string()
        } else {
            format!("{name}_LOD{level}")
        };
        // Plugins of engines know plants by it.
        nodes.push(json!({ "mesh": level, "name": name, "extras": { "astra_tree": 1 } }));
        written.push(json!({ "name": name, "primitives": file.primitives(mesh, &used) }));
    }
    let mut document = json!({
        "asset": { "version": "2.0", "generator": "Astra Tree" },
        "scene": 0,
        "scenes": [{ "nodes": (0..nodes.len()).collect::<Vec<_>>() }],
        "nodes": nodes,
        "meshes": written,
        "materials": file.materials,
        "accessors": file.accessors,
        "bufferViews": file.views,
        "buffers": [{ "byteLength": file.data.len() }],
    });
    // Empty lists are not allowed.
    if !file.images.is_empty() {
        document["images"] = file.images.into();
        document["textures"] = file.textures.into();
        // The first for leaves and cards, the second for bark.
        let sampler = |wrap: u32| {
            json!({
                "magFilter": LINEAR, "minFilter": LINEAR_MIPMAP_LINEAR,
                "wrapS": wrap, "wrapT": wrap,
            })
        };
        document["samplers"] = json!([sampler(CLAMP), sampler(REPEAT)]);
    }
    Some(pack(document.to_string().into_bytes(), &file.data))
}

impl File {
    /// Notes that everything since `from` belongs together.
    fn view(&mut self, from: usize, target: Option<u32>) -> usize {
        let mut view = json!({
            "buffer": 0, "byteOffset": from, "byteLength": self.data.len() - from,
        });
        if let Some(target) = target {
            view["target"] = target.into();
        }
        // The next one starts at a whole step again.
        self.data.resize(self.data.len().next_multiple_of(4), 0);
        self.views.push(view);
        self.views.len() - 1
    }

    fn attribute<const N: usize>(
        &mut self,
        mesh: &Mesh,
        of: impl Fn(&Vertex) -> [f32; N],
    ) -> Value {
        let from = self.data.len();
        for v in &mesh.vertices {
            of(v).iter().for_each(|x| self.data.extend(x.to_le_bytes()));
        }
        let view = self.view(from, Some(VERTICES));
        self.accessors.push(json!({
            "bufferView": view, "componentType": FLOAT, "count": mesh.vertices.len(),
            "type": format!("VEC{N}"),
        }));
        (self.accessors.len() - 1).into()
    }

    fn colors(&mut self, mesh: &Mesh, used: &[Material]) -> Value {
        // What their pictures have already.
        let mut most = vec![[1.; 3]; mesh.vertices.len()];
        for section in &mesh.sections {
            if let Some(m) = used.iter().find(|m| m.holds(section)) {
                for i in &mesh.indices[section.range()] {
                    most[*i as usize] = m.most;
                }
            }
        }
        let from = self.data.len();
        for (v, most) in mesh.vertices.iter().zip(most) {
            for (c, most) in lit(v.color).into_iter().zip(most) {
                // Colours are light here, for which eight bits are too coarse.
                let c = (c / most).min(1.) * 65535.;
                self.data.extend((c as u16).to_le_bytes());
            }
            self.data.extend(u16::MAX.to_le_bytes());
        }
        let view = self.view(from, Some(VERTICES));
        self.accessors.push(json!({
            "bufferView": view, "componentType": UNSIGNED_SHORT, "normalized": true,
            "count": mesh.vertices.len(), "type": "VEC4",
        }));
        (self.accessors.len() - 1).into()
    }

    fn primitives(&mut self, mesh: &Mesh, used: &[Material]) -> Vec<Value> {
        let mut attributes = Map::new();
        let position = self.attribute(mesh, |v| v.position);
        let last = self.accessors.len() - 1;
        self.accessors[last]["min"] = json!(mesh.bounds[0]);
        self.accessors[last]["max"] = json!(mesh.bounds[1]);
        attributes.insert("POSITION".into(), position);
        attributes.insert("NORMAL".into(), self.attribute(mesh, |v| v.normal));
        // glTF counts from the top of a picture.
        let uv = self.attribute(mesh, |v| [v.uv[0], 1. - v.uv[1]]);
        attributes.insert("TEXCOORD_0".into(), uv);
        let far = self.attribute(mesh, |v| [v.wind[0], v.wind[1]]);
        attributes.insert("TEXCOORD_1".into(), far);
        let near = self.attribute(mesh, |v| [v.wind[2].max(0.), v.wind[3]]);
        attributes.insert("TEXCOORD_2".into(), near);
        // Only for plants with cards that face the viewer.
        if mesh.vertices.iter().any(|v| v.turn != [0.; 2]) {
            let turn = self.attribute(mesh, |v| v.turn);
            attributes.insert("TEXCOORD_3".into(), turn);
        }
        attributes.insert("COLOR_0".into(), self.colors(mesh, used));

        let mut primitives = Vec::new();
        for of in used {
            let from = self.data.len();
            for section in mesh.sections.iter().filter(|s| of.holds(s)) {
                for i in &mesh.indices[section.range()] {
                    self.data.extend(i.to_le_bytes());
                }
            }
            let count = (self.data.len() - from) / 4;
            if count == 0 {
                continue;
            }
            let view = self.view(from, Some(INDICES));
            self.accessors.push(json!({
                "bufferView": view, "componentType": UNSIGNED_INT, "count": count, "type": "SCALAR",
            }));
            primitives.push(json!({
                "attributes": attributes,
                "indices": self.accessors.len() - 1,
                "material": self.material(of, mesh),
            }));
        }
        primitives
    }

    fn texture(&mut self, name: &str, (mime, bytes): (&str, &[u8]), sampler: usize) -> usize {
        let from = self.data.len();
        self.data.extend(bytes);
        let view = self.view(from, None);
        self.images
            .push(json!({ "name": name, "bufferView": view, "mimeType": mime }));
        self.textures
            .push(json!({ "source": self.images.len() - 1, "sampler": sampler }));
        self.textures.len() - 1
    }

    fn material(&mut self, of: &Material, mesh: &Mesh) -> usize {
        let (surface, name) = (of.surface, of.name());
        let own = surface == Surface::Card && of.texture.is_none();
        let atlas = mesh.atlas.as_ref().filter(|_| own);
        // Levels of one plant mostly have the same pictures.
        if let Some((_, at)) = self.atlases.iter().find(|a| Some(&a.0) == atlas) {
            return *at;
        }
        // Cards of every mesh have pictures of their own. The others are alike.
        let same = |m: &Value| m["name"] == name;
        if let (None, Some(i)) = (atlas, self.materials.iter().position(same)) {
            return i;
        }
        let mut material = json!({
            "name": name,
            "doubleSided": surface.is_thin(),
            "pbrMetallicRoughness": {
                "metallicFactor": 0.,
                "roughnessFactor": if surface == Surface::Bark || surface == Surface::Solid && of.texture.is_some() { 0.95 } else { 0.65 },
            },
        });
        const PNG: &str = "image/png";
        let pictures = if let Some(atlas) = atlas {
            let color = png(atlas.size, &atlas.color);
            let normal = png(atlas.size, &atlas.normal);
            let color = self.texture("Cards colour", (PNG, &color), 0);
            Some((color, self.texture("Cards normal", (PNG, &normal), 0)))
        } else if let (Some(t), Some(pixels), Some((end, normal))) =
            (&of.texture, of.picture(), of.normals())
        {
            let sampler = usize::from(!t.leaf);
            let color = png(t.side() as u32, &pixels);
            let color = self.texture(&format!("{name} colour"), (PNG, &color), sampler);
            let kind = if end == "png" { PNG } else { "image/jpeg" };
            let normal = (kind, &*normal);
            Some((
                color,
                self.texture(&format!("{name} normal"), normal, sampler),
            ))
        } else {
            None
        };
        if let Some((color, normal)) = pictures {
            material["pbrMetallicRoughness"]["baseColorTexture"] = json!({ "index": color });
            material["normalTexture"] = json!({ "index": normal });
            if let Some(surfaces) = of.surfaces() {
                let at = self.texture(&format!("{name} surface"), (PNG, &surfaces), 1);
                let of = &mut material["pbrMetallicRoughness"];
                of["roughnessFactor"] = 1.0.into();
                of["metallicRoughnessTexture"] = json!({ "index": at });
                material["occlusionTexture"] = json!({ "index": at });
            }
            if surface == Surface::Card {
                material["alphaMode"] = "MASK".into();
                material["alphaCutoff"] = 0.4.into();
            }
        }
        self.materials.push(material);
        let at = self.materials.len() - 1;
        self.atlases.extend(atlas.map(|a| (a.clone(), at)));
        at
    }
}

/// The container: a head, the description and the data, in whole steps of four bytes.
fn pack(mut text: Vec<u8>, data: &[u8]) -> Vec<u8> {
    text.resize(text.len().next_multiple_of(4), b' ');
    let total = 12 + 8 + text.len() + 8 + data.len();
    let mut out = Vec::with_capacity(total);
    let word = |out: &mut Vec<u8>, v: usize| out.extend((v as u32).to_le_bytes());
    out.extend(b"glTF");
    word(&mut out, 2);
    word(&mut out, total);
    word(&mut out, text.len());
    out.extend(b"JSON");
    out.extend(text);
    word(&mut out, data.len());
    out.extend(b"BIN\0");
    out.extend(data);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use tree_grow::{Limits, grow};
    use tree_mesh::{Quality, mesh};
    use tree_model::examples::EXAMPLES;

    fn word(bytes: &[u8], at: usize) -> usize {
        u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
    }
    fn read(file: &[u8]) -> (Value, &[u8]) {
        assert_eq!(
            (&file[..4], word(file, 4), word(file, 8)),
            (&b"glTF"[..], 2, file.len())
        );
        let text = word(file, 12);
        let data = &file[20 + text + 8..];
        assert_eq!(word(file, 20 + text), data.len());
        (serde_json::from_slice(&file[20..20 + text]).unwrap(), data)
    }

    /// With leaves that wear their photo themselves.
    fn shrub() -> tree_model::Model {
        let mut model = (EXAMPLES[3].model)();
        let leaves = model.generators().last().unwrap().id;
        let g = model.generator_mut(leaves).unwrap();
        assert!(g.settings.remove("style").is_some());
        let twigs = model.generators().iter().find(|g| g.name == "Twigs");
        let twigs = twigs.unwrap().id;
        (model.generator_mut(twigs).unwrap()).set_choice("cards", "far");
        model
    }

    #[test]
    fn files_describe_what_they_hold() {
        let model = shrub();
        let plant = grow(&model, Limits::default());
        let levels = Quality::LEVELS.map(|q| mesh(&model, &plant, q));
        let file = glb(&levels.each_ref(), "A \"shrub\"").unwrap();
        let (json, data) = read(&file);
        assert_eq!(json["buffers"][0]["byteLength"], data.len());
        assert_eq!(json["nodes"][0]["name"], "A \"shrub\"_LOD0");
        assert_eq!(json["nodes"].as_array().unwrap().len(), 4);
        // Views follow each other, each at a whole step of four bytes, up to the end.
        let mut end = 0_usize;
        for view in json["bufferViews"].as_array().unwrap() {
            assert_eq!(view["byteOffset"], end.next_multiple_of(4));
            end = (view["byteOffset"].as_u64().unwrap() + view["byteLength"].as_u64().unwrap())
                as usize;
        }
        assert_eq!(end.next_multiple_of(4), data.len());
        for (level, written) in levels.iter().zip(json["meshes"].as_array().unwrap()) {
            let drawn: u64 = (written["primitives"].as_array().unwrap().iter())
                .map(|p| &json["accessors"][p["indices"].as_u64().unwrap() as usize])
                .map(|a| a["count"].as_u64().unwrap())
                .sum();
            assert_eq!(drawn as usize, level.indices.len());
        }
        // Accessors stay within their views.
        for a in json["accessors"].as_array().unwrap() {
            let size = match (
                a["componentType"].as_u64().unwrap(),
                a["type"].as_str().unwrap(),
            ) {
                (5126, "VEC3") => 12,
                (5126, "VEC2") | (5123, "VEC4") => 8,
                (5125, "SCALAR") => 4,
                other => panic!("{other:?}"),
            };
            let view = &json["bufferViews"][a["bufferView"].as_u64().unwrap() as usize];
            assert_eq!(
                a["count"].as_u64().unwrap() * size,
                view["byteLength"].as_u64().unwrap()
            );
        }
        // Cards bring a picture for their colour and one for their relief, which levels share if
        // they are the same, and all levels share those of the textures.
        let mut atlases: Vec<_> = levels.iter().filter_map(|m| m.atlas.as_ref()).collect();
        let all = atlases.len();
        atlases.dedup();
        let with_cards = atlases.len();
        assert!(with_cards < all, "{with_cards} of {all}");
        let used = materials(&levels.each_ref());
        let textures = used.iter().filter(|m| m.texture.is_some()).count();
        assert_eq!(textures, 2);
        let images = json["images"].as_array().unwrap().len();
        // Bark has a third one, for light and roughness.
        let surfaces = used.iter().filter(|m| m.surfaces().is_some()).count();
        assert_eq!(surfaces, 1);
        assert_eq!(images, 2 * (with_cards + textures) + surfaces);
        let view = &json["bufferViews"][json["images"][0]["bufferView"].as_u64().unwrap() as usize];
        let at = view["byteOffset"].as_u64().unwrap() as usize;
        assert_eq!(&data[at + 1..at + 4], b"PNG");
    }

    #[test]
    fn one_quality_keeps_its_name() {
        let model = shrub();
        let mesh = mesh(&model, &grow(&model, Limits::default()), Quality::High);
        let file = glb(&[&mesh], "Shrub").unwrap();
        let (json, _) = read(&file);
        assert_eq!(json["nodes"][0]["name"], "Shrub");
        assert_eq!(json["nodes"][0]["extras"]["astra_tree"], 1);
        let materials = json["materials"].as_array().unwrap();
        let names: Vec<_> = materials.iter().map(|m| m["name"].as_str()).collect();
        assert_eq!(
            names,
            ["Bark_smooth", "Bark", "Cards_round"].map(Some),
            "stems, twigs and leaves"
        );
        // Bark repeats, leaves do not, and only they have holes.
        for (material, wrap) in [(0, REPEAT), (2, CLAMP)] {
            let m = &materials[material];
            let index = |v: &Value| v.as_u64().unwrap() as usize;
            let at = index(&m["pbrMetallicRoughness"]["baseColorTexture"]["index"]);
            let sampler = index(&json["textures"][at]["sampler"]);
            assert_eq!(json["samplers"][sampler]["wrapS"], wrap);
            assert_eq!(m.get("alphaMode").is_some(), wrap == CLAMP);
        }
    }

    #[test]
    fn plain_plants_have_no_pictures() {
        let model = (EXAMPLES[7].model)();
        let mesh = mesh(&model, &grow(&model, Limits::default()), Quality::High);
        let (json, _) = read(&glb(&[&mesh], "").unwrap());
        assert!(json.get("images").is_none());
    }

    #[test]
    fn nothing_is_no_file() {
        assert!(glb(&[&Mesh::default()], "").is_none());
    }
}
