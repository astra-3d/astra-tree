//! Small pictures of what each node of a material makes.
use crate::foliage;
use crate::graph::{Graph, Spot};
use crate::sculpt::{Mixed, Tile, in_rows, stored};
use std::f32::consts::TAU;
use tree_grow::Vec3;
use tree_grow::chance::salt;
use tree_model::material::{Material, NodeId};
use tree_model::{Generator, Kind};
use tree_texture::Photo;

/// What one node makes.
#[derive(Clone, Debug, PartialEq)]
pub struct Preview {
    /// Which node it is.
    pub node: NodeId,
    /// Pixels along each side.
    pub side: usize,
    /// Red, green, blue and how solid it is, row by row from the top.
    pub pixels: Vec<[u8; 4]>,
}

/// Pictures of all nodes, also of those that lead nowhere yet: on a leaf for leaves with a
/// texture, and on a piece of bark for everything else. Masks are white where there is much.
pub fn previews(g: &Generator, material: &Material) -> Vec<Preview> {
    let nodes = material.sorted();
    let photo = g.texture();
    let leaf = photo.as_ref().filter(|p| p.leaf && g.kind == Kind::Leaf);
    let (side, each, solid, wide) = match leaf {
        Some(photo) => foliage::sketch(photo, &nodes, g.number("size")),
        None => {
            let bark = photo.filter(|p| !p.leaf);
            (SIDE, bark_nodes(bark.as_ref(), &nodes), None, WIDE)
        }
    };
    let pixel = wide / side as f32;
    let pictures = nodes.iter().enumerate().map(|(k, node)| {
        let at = |x: usize, y: usize| &each[y.min(side - 1) * side + x.min(side - 1)][k];
        let pixels = (0..side * side).map(|i| {
            let (x, y) = (i % side, i / side);
            let solid = solid.as_ref().map_or(255, |s| s[i]);
            let m = at(x, y);
            // Light from the upper left shows how deep it is.
            let slope = (m.high - at(x + 1, y + 1).high) / pixel;
            let lit = if solid == 255 {
                1. - slope.clamp(-0.6, 0.6)
            } else {
                1.
            };
            let [r, g, b] =
                (m.color).map(|c| (stored((c * lit * m.open).clamp(0., 1.)) * 255.).round() as u8);
            [r, g, b, solid]
        });
        Preview {
            node: node.id,
            side,
            pixels: pixels.collect(),
        }
    });
    pictures.collect()
}

/// Pixels along a picture of bark, and how many metres of a branch it shows.
const SIDE: usize = 96;
const WIDE: f32 = 0.6;

/// What every node makes at every pixel of a piece of bark. The foot is below, what looks up
/// is above, and hollows run along it.
fn bark_nodes(own: Option<&Photo>, nodes: &[&tree_model::material::Node]) -> Vec<Vec<Mixed>> {
    const RADIUS: f32 = 0.1;
    const PIXEL: f32 = WIDE / SIDE as f32;
    let tile = |photo: Photo, metres: f32| {
        let pixels = photo.side() as f32 / metres * PIXEL;
        let halvings = (0..6).take_while(|i| pixels > 1.6 * (1 << i) as f32);
        Tile::kept(Some(&photo), halvings.count())
    };
    let graph = Graph::new(nodes, own, tile, (salt("bark"), WIDE, RADIUS, false));
    in_rows(SIDE, |y| {
        let row = (0..SIDE).map(|x| {
            let share = [x, y].map(|v| (v as f32 + 0.5) / SIDE as f32);
            let (across, height) = (share[0] * WIDE, (1. - share[1]) * WIDE);
            let spot = Spot {
                at: Vec3::new(across, height, 0.),
                height,
                angle: across / 0.3,
                far: 0.3,
                up: 1. - 2. * share[1],
                hollow: libm::sinf(share[0] * 2. * TAU),
                part: [0.; 3],
            };
            graph.each(&spot, |tile, metres| {
                tile.place([across / metres, height / metres], metres)
            })
        });
        row.collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tree_model::Model;
    use tree_model::material::Step;

    fn wearer(kind: Kind) -> Generator {
        let mut model = Model::new("");
        let mut id = model.add(Kind::Branch, "", model.root()).unwrap();
        if kind == Kind::Leaf {
            id = model.add(kind, "", id).unwrap();
        }
        let g = model.generator_mut(id).unwrap();
        if kind == Kind::Leaf {
            g.set_choice("texture", "maple");
        }
        g.clone()
    }

    /// Every node has a picture with something on it, connected or not.
    #[test]
    fn every_node_has_a_picture() {
        for kind in [Kind::Branch, Kind::Leaf] {
            let mut m = Material::own("");
            let own = m.nodes()[1].id;
            for step in Step::ALL {
                if step != Step::Output && step != Step::Own {
                    let id = m.add(step).unwrap();
                    if let Some(first) = step.inputs().first()
                        && first.wire == tree_model::material::Wire::Layer
                    {
                        m.connect(id, first.key, Some(own)).unwrap();
                    }
                }
            }
            let all = previews(&wearer(kind), &m);
            assert_eq!(all.len(), m.nodes().len());
            for p in &all {
                let step = m.node(p.node).unwrap().step;
                assert_eq!(p.pixels.len(), p.side * p.side);
                let empty = p.pixels.iter().filter(|p| p[3] == 0).count();
                assert_eq!(empty > 0, kind == Kind::Leaf, "{step:?}");
                let solid: Vec<_> = p.pixels.iter().filter(|p| p[3] > 100).collect();
                let varied = solid.iter().any(|p| p[..3] != solid[0][..3]);
                // Bark has no parts of a leaf, leaves have no upper side, and what is mixed
                // from nothing is everywhere.
                let flat = [Step::Part, Step::Plain, Step::Combine].contains(&step);
                assert!(varied || flat, "{step:?} on {kind:?}");
            }
        }
    }

    /// What the output shows is what leads to it.
    #[test]
    fn the_output_shows_the_last_layer() {
        let m = Material::new("");
        let all = previews(&wearer(Kind::Branch), &m);
        assert_eq!(all.len(), 2);
        assert!(all[0].pixels == all[1].pixels);
        assert_eq!(all[1].node, m.output().id);
    }
}
