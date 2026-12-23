//! What engines need besides the plant: shaders, and scripts that put them on it.

/// Engines with an export of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    /// Godot 4.
    Godot,
    /// Unity 6, with URP or the built-in pipeline.
    Unity,
    /// Unreal Engine 5.
    Unreal,
}
impl Engine {
    /// Every engine.
    pub const ALL: [Self; 3] = [Self::Godot, Self::Unity, Self::Unreal];
    /// Its name, for people.
    pub fn name(self) -> &'static str {
        match self {
            Self::Godot => "Godot",
            Self::Unity => "Unity",
            Self::Unreal => "Unreal Engine",
        }
    }
    /// How files with plants for it end. Unity has no importer for glTF, so ours has an ending
    /// of its own, and does not get in the way of one that somebody added.
    pub fn ending(self) -> &'static str {
        match self {
            Self::Unity => "astraplant",
            _ => "glb",
        }
    }
    /// The files that a project needs once, by their places in [`Self::folder`].
    pub fn kit(self) -> &'static [(&'static str, &'static str)] {
        macro_rules! files {
            ($at:literal: $($name:literal),*) => {
                &[$(($name, include_str!(concat!("../../../engines/", $at, "/", $name)))),*]
            };
        }
        match self {
            Self::Godot => files!("godot/addons/astra_tree":
                "bark.gdshader", "foliage.gdshader", "wind.gdshaderinc", "setup.gd",
                "post_import.gd", "importer.gd", "plugin.gd", "plugin.cfg"),
            Self::Unity => files!("unity/AstraTree":
                "AstraWind.hlsl", "Bark.shader", "Bark.shader.meta", "Foliage.shader",
                "Foliage.shader.meta", "Editor/AstraTree.Editor.asmdef",
                "Editor/PlantImporter.cs"),
            Self::Unreal => &[],
        }
    }
    /// Where a project has them.
    pub fn folder(self) -> &'static str {
        match self {
            Self::Godot => "addons/astra_tree",
            Self::Unity => "Assets/AstraTree",
            Self::Unreal => "",
        }
    }
    /// What lies beside a plant, by the end of its name. Settings are only for a new plant, as
    /// those that are there may have been changed.
    pub fn beside(self, plant: &str) -> Option<(&'static str, String)> {
        match self {
            Self::Godot => Some((
                ".glb.import",
                "[remap]\n\nimporter=\"scene\"\nimporter_version=1\ntype=\"PackedScene\"\n\n\
                 [params]\n\nimport_script/path=\"res://addons/astra_tree/post_import.gd\"\n"
                    .into(),
            )),
            Self::Unity => None,
            Self::Unreal => {
                let script = include_str!("../../../engines/unreal/astra_tree_import.py");
                let plant = plant.replace('\\', "/").replace('"', "\\\"");
                Some(("_import.py", script.replace("@PLANT@", &plant)))
            }
        }
    }
}
