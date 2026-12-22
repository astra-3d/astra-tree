//! Branches and leaves as pictures on a few triangles.
use crate::atlas::{Cell, Shot};
use crate::paint::Paint;
use crate::{Mesh, Vertex};
use std::f32::consts::PI;
use tree_grow::{Leaf, Part, Plant, Shape, Vec2, Vec3};

/// Where a part is, as a card sees it: right, along, and towards the viewer.
pub fn frame(plant: &Plant, part: &Part) -> (Vec3, [Vec3; 3]) {
    match part.shape {
        Shape::Leaf(l) => {
            let [side, up, along] = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| l.rotation * v);
            (l.position, [side, along, up])
        }
        _ => {
            let spine = plant.spine(part);
            let (base, tip) = (spine[0], spine[spine.len() - 1]);
            let along = (tip.position - base.position).normalize_or(base.rotation * Vec3::Z);
            let up = base.rotation * Vec3::Y;
            let up = (up - along * up.dot(along)).normalize_or(along.any_orthonormal_vector());
            (base.position, [up.cross(along), along, up])
        }
    }
}

/// The size of a part, to compare it with the one in its picture.
fn length(part: &Part) -> f32 {
    match part.shape {
        Shape::Branch(b) => b.length,
        Shape::Leaf(l) => l.size.y,
        _ => 1.,
    }
}

/// A picture that several parts can use.
pub struct Picture {
    /// The rectangle it shows, for a part of length 1.
    range: [Vec2; 2],
    pub cell: Cell,
}
impl Picture {
    pub fn new(shot: &Shot, of: &Part, cell: Cell) -> Self {
        Self {
            range: shot.frame_of().map(|v| v / length(of)),
            cell,
        }
    }

    /// Shows a part as `planes` pictures that cross each other.
    pub fn add(
        &self,
        out: &mut Mesh,
        paint: &Paint,
        plant: &Plant,
        part: &Part,
        (planes, larger, flutter): (usize, f32, f32),
    ) {
        let (origin, [side, along, up]) = frame(plant, part);
        let size = length(part) * larger;
        let [low, high] = self.range.map(|v| v * size);
        let (base, tip) = match part.shape {
            Shape::Leaf(Leaf { swing, .. }) => (swing, swing),
            _ => {
                let spine = plant.spine(part);
                (spine[0].swing, spine[spine.len() - 1].swing)
            }
        };
        let color = paint.shade(part.key);
        for plane in 0..planes {
            let (sin, cos) = libm::sincosf(PI * plane as f32 / planes as f32);
            let across = side * cos + up * sin;
            let normal = up * cos - side * sin;
            let first = out.vertices.len() as u32;
            for (x, y, u, v) in [
                (low.x, low.y, 0, 0),
                (high.x, low.y, 1, 0),
                (high.x, high.y, 1, 1),
                (low.x, high.y, 0, 1),
            ] {
                let cell = [self.cell.low, self.cell.high];
                let t = v as f32;
                out.vertices.push(Vertex {
                    position: (origin + across * x + along * y).to_array(),
                    normal: normal.to_array(),
                    uv: [cell[u][0], cell[v][1]],
                    color,
                    wind: [0., base + (tip - base) * t, flutter * size * t, part.phase],
                });
            }
            out.indices
                .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
        }
    }
}

/// The whole plant as pictures from the front and from the side, which cross each other.
pub fn billboards(shots: &[Shot], cells: &[Cell]) -> Mesh {
    /// Rows, so that it can bend in the wind.
    const ROWS: usize = 4;
    let mut out = Mesh::default();
    for (shot, cell) in shots.iter().zip(cells) {
        let [low, high] = shot.frame_of();
        let [side, up, front] = shot.frame;
        let first = out.vertices.len() as u32;
        for row in 0..=ROWS {
            let t = row as f32 / ROWS as f32;
            let y = low.y + (high.y - low.y) * t;
            for (x, u) in [(low.x, cell.low[0]), (high.x, cell.high[0])] {
                out.vertices.push(Vertex {
                    position: (shot.origin + side * x + up * y).to_array(),
                    // Half to the sky, as crowns are lit from above from every side.
                    normal: (front + Vec3::Y).normalize_or(Vec3::Y).to_array(),
                    uv: [u, cell.low[1] + (cell.high[1] - cell.low[1]) * t],
                    color: [255; 4],
                    wind: [0.; 4],
                });
            }
        }
        for row in 0..ROWS as u32 {
            let a = first + row * 2;
            out.indices.extend([a, a + 1, a + 3, a, a + 3, a + 2]);
        }
    }
    out
}
