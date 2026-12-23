//! Branches and leaves as pictures on a few triangles.
use crate::atlas::{Cell, Shot};
use crate::paint::Paint;
use crate::{Mesh, Vertex};
use std::f32::consts::PI;
use tree_grow::chance::{salt, share};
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
            // Seen from the side that gets the light, where the upper sides of its leaves are.
            let up = if up.y < 0. { -up } else { up };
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

/// The size of a part across and along its picture. A branch that bends is not as long there as
/// its bark is, and would stick out of the plant.
fn extent(plant: &Plant, part: &Part) -> Vec2 {
    let long = length(part);
    let straight = match part.shape {
        Shape::Branch(_) => {
            let spine = plant.spine(part);
            let chord = spine[spine.len() - 1].position.distance(spine[0].position);
            // One that comes back to its start has to be seen as well.
            chord.max(0.3 * long)
        }
        _ => long,
    };
    Vec2::new(long, straight)
}

/// A picture that several parts can use.
pub struct Picture {
    /// The rectangle it shows, for a part with an extent of 1.
    range: [Vec2; 2],
    pub cell: Cell,
    /// Which parts it is for.
    pub look: Look,
}

/// What parts look like that share a picture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Look {
    /// As the generator says.
    #[default]
    Plain,
    /// A leaf in any colour, which its corners bring.
    Neutral,
    /// A branch whose leaves were brushed: how many are left, how much they are coloured, and
    /// roughly in which colour.
    Brushed(Full, u8, [u8; 3]),
}
/// How many leaves a branch has, compared to those that it had without the brush.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Full {
    Bare,
    Sparse,
    AsGrown,
    Dense,
}
impl Picture {
    pub fn new(shot: &Shot, plant: &Plant, of: &Part, cell: Cell, look: Look) -> Self {
        Self {
            range: shot.frame_of().map(|v| v / extent(plant, of)),
            cell,
            look,
        }
    }
    fn color(&self, paint: &Paint, key: u64) -> [u8; 4] {
        match self.look {
            Look::Neutral => paint.dye(key),
            _ => paint.shade(key),
        }
    }

    /// Shows a part as `planes` pictures that cross each other.
    pub fn add(
        &self,
        out: &mut Mesh,
        paint: &Paint,
        plant: &Plant,
        part: &Part,
        (planes, (fold, rows), larger, flutter): (usize, (f32, usize), f32, f32),
    ) {
        if planes == 0 {
            return self.face(out, paint, plant, part, (larger, flutter));
        }
        let (origin, [side, along, up]) = frame(plant, part);
        let size = length(part) * larger;
        let extent = extent(plant, part) * larger;
        let [low, high] = self.range.map(|v| v * extent);
        let (base, tip) = match part.shape {
            Shape::Leaf(Leaf { swing, .. }) => (swing, swing),
            _ => {
                let spine = plant.spine(part);
                (spine[0].swing, spine[spine.len() - 1].swing)
            }
        };
        let color = self.color(paint, part.key);
        // How far the middle of the branch is from the straight line to its tip, so that long
        // ones hang and rise as they do up close. What goes sideways is in the picture.
        let spine = match part.shape {
            Shape::Branch(_) => plant.spine(part),
            _ => &[],
        };
        let off = |y: f32| -> Vec3 {
            let at = |i: usize| {
                let d = spine[i].position - origin;
                let y = d.dot(along);
                (y, d - along * y)
            };
            let Some(next) = (1..spine.len()).find(|&i| at(i).0 >= y) else {
                return Vec3::ZERO;
            };
            let ((from, a), (to, b)) = (at(next - 1), at(next));
            a.lerp(b, ((y - from) / (to - from).max(1e-6)).clamp(0., 1.))
        };
        let most = (spine.iter())
            .map(|p| (p.position - origin).dot(up).abs())
            .fold(0., f32::max);
        // What is all but straight gets a little of a bend by itself.
        let is_bent = rows > 0 && most > 0.1 * length(part);
        for plane in 0..planes {
            let (sin, cos) = libm::sincosf(PI * plane as f32 / planes as f32);
            let across = side * cos + up * sin;
            let normal = up * cos - side * sin;
            let first = out.vertices.len() as u32;
            // From the left to the right, with the branch between if it folds there.
            let middle = low.x < 0. && high.x > 0. && fold > 0.;
            let columns = [Some(low.x), middle.then_some(0.), Some(high.x)];
            let (sink, narrow) = libm::sincosf(fold);
            // It hangs down towards its tip, so no card is seen from its edge as a whole.
            let rows = match (is_bent, fold > 0.) {
                // Strongly bent ones need more.
                (true, _) if most > 0.22 * length(part) => rows + 1,
                (true, _) => rows.max(1),
                (_, true) => rows.max(1),
                _ => 1,
            };
            // Grass is lit like the ground that it stands on, whatever side of it is seen.
            let of_ground = part.parent.is_none();
            for row in 0..=rows {
                let t = row as f32 / rows as f32;
                let y = low.y + (high.y - low.y) * t;
                let bend = if is_bent { 0. } else { t * fold };
                let (hang, slope) = if is_bent {
                    let step = 0.1 * extent.y;
                    let more = off(y + step) - off(y - step);
                    (normal * off(y).dot(normal), more.dot(normal) / (2. * step))
                } else {
                    (Vec3::ZERO, 0.)
                };
                let (down, along_it) = libm::sincosf(bend * 0.5);
                for x in columns.into_iter().flatten() {
                    let cell = [self.cell.low, self.cell.high];
                    let u = (x - low.x) / (high.x - low.x);
                    let place = across * x * narrow - normal * x.abs() * sink;
                    // Round, as the leaves around a branch are.
                    let out_of = normal * narrow + across * x.signum() * sink;
                    let bent = if middle && x != 0. { out_of } else { normal };
                    let bent = if rows > 1 {
                        (bent + along * (libm::sinf(bend) - slope)).normalize_or(bent)
                    } else {
                        bent
                    };
                    let bent = if of_ground {
                        (bent * 0.8 + Vec3::Y).normalize_or(bent)
                    } else {
                        bent
                    };
                    let place = place + hang;
                    let place = if rows > 1 {
                        place + (along * along_it - normal * down) * y
                    } else {
                        place + along * y
                    };
                    out.vertices.push(Vertex {
                        position: (origin + place).to_array(),
                        normal: bent.to_array(),
                        uv: [
                            cell[0][0] + (cell[1][0] - cell[0][0]) * u,
                            cell[0][1] + (cell[1][1] - cell[0][1]) * t,
                        ],
                        color,
                        turn: [0.; 2],
                        wind: [0., base + (tip - base) * t, flutter * size * t, part.phase],
                    });
                }
            }
            let row = 2 + u32::from(middle);
            for left in (0..rows as u32 * row).filter(|i| i % row != row - 1) {
                out.indices
                    .extend([0, 1, row + 1, 0, row + 1, row].map(|corner| first + left + corner));
            }
        }
    }
}

impl Picture {
    /// Shows a part as one picture that shaders turn to the viewer around its middle.
    fn face(
        &self,
        out: &mut Mesh,
        paint: &Paint,
        plant: &Plant,
        part: &Part,
        (larger, flutter): (f32, f32),
    ) {
        let (origin, [side, along, up]) = frame(plant, part);
        let size = length(part) * larger;
        let extent = extent(plant, part) * larger;
        let [low, high] = self.range.map(|v| v * extent);
        let (half, center) = ((high - low) * 0.5, (high + low) * 0.5);
        let middle = origin + side * center.x + along * center.y;
        // It leans as far from upright as the part does, to either side.
        let lean = libm::acosf(along.y.clamp(-1., 1.));
        let lean = if share(part.key, salt("lean")) < 0.5 {
            lean
        } else {
            -lean
        };
        let (sin, cos) = libm::sincosf(lean);
        let swing = match part.shape {
            Shape::Leaf(l) => [l.swing; 2],
            _ => {
                let spine = plant.spine(part);
                [spine[0].swing, spine[spine.len() - 1].swing]
            }
        };
        let color = self.color(paint, part.key);
        let first = out.vertices.len() as u32;
        for (u, v) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
            let (x, y) = (half.x * (u as f32 * 2. - 1.), half.y * (v as f32 * 2. - 1.));
            let turn = [x * cos + y * sin, y * cos - x * sin];
            let cell = [self.cell.low, self.cell.high];
            out.vertices.push(Vertex {
                position: (middle + Vec3::new(turn[0], turn[1], 0.)).to_array(),
                // Away from the branch, as the way it faces changes.
                normal: (up + Vec3::Y).normalize_or(Vec3::Y).to_array(),
                uv: [cell[u][0], cell[v][1]],
                color,
                turn,
                wind: [0., swing[v], flutter * size * v as f32, part.phase],
            });
        }
        out.indices
            .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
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
                    turn: [0.; 2],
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
