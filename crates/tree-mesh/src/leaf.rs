//! Leaves and fronds: strips to both sides of a rib.
use crate::paint::Paint;
use crate::{Mesh, Quality, Vertex};
use std::f32::consts::PI;
use tree_grow::chance::{salt, share};
use tree_grow::{Frond, Leaf, Part, Plant, Quat, Vec3};
use tree_model::{Curve, Generator};
use tree_texture::{LEAVES, Photo};

/// One row of an outline: a place on the rib, and the edge beside it, as a share of half the
/// width and of the length.
type Row = (f32, f32, f32);

/// The right half of a leaf, from its base to its tip.
fn outline(name: &str) -> &'static [Row] {
    match name {
        "lance" => &[
            (0., 0., 0.),
            (0.15, 0.6, 0.15),
            (0.35, 1., 0.35),
            (0.65, 0.7, 0.65),
            (0.85, 0.33, 0.85),
            (1., 0., 1.),
        ],
        "drop" => &[
            (0., 0., 0.),
            (0.1, 0.72, 0.08),
            (0.25, 1., 0.25),
            (0.5, 0.8, 0.5),
            (0.78, 0.36, 0.78),
            (1., 0., 1.),
        ],
        "heart" => &[
            (0., 0., 0.),
            (0.03, 0.55, -0.12),
            (0.14, 0.95, 0.02),
            (0.32, 1., 0.3),
            (0.6, 0.68, 0.62),
            (0.85, 0.25, 0.86),
            (1., 0., 1.),
        ],
        "oak" => &[
            (0., 0., 0.),
            (0.12, 0.2, 0.12),
            (0.2, 0.55, 0.27),
            (0.3, 0.3, 0.33),
            (0.42, 0.9, 0.5),
            (0.52, 0.42, 0.55),
            (0.62, 1., 0.72),
            (0.74, 0.45, 0.77),
            (0.84, 0.68, 0.9),
            (0.94, 0.35, 0.97),
            (1., 0., 1.),
        ],
        "maple" => &[
            (0., 0., 0.),
            (0.05, 0.62, -0.02),
            (0.16, 0.36, 0.16),
            (0.26, 1., 0.48),
            (0.42, 0.62, 0.52),
            (0.52, 0.3, 0.6),
            (0.68, 0.48, 0.8),
            (0.82, 0.15, 0.84),
            (1., 0., 1.),
        ],
        "needle" => &[(0., 0.7, 0.), (0.8, 1., 0.8), (1., 0., 1.)],
        _ => &[
            (0., 0., 0.),
            (0.2, 0.66, 0.2),
            (0.45, 1., 0.45),
            (0.7, 0.8, 0.7),
            (0.88, 0.42, 0.88),
            (1., 0., 1.),
        ],
    }
}
/// Leaves shorter than this, in metres, have a simpler outline in games.
const SMALL: f32 = 0.09;
/// Four triangles, widest a bit below the middle.
const FOLDED: &[Row] = &[(0., 0., 0.), (0.42, 1., 0.42), (1., 0., 1.)];

/// What leaves of a generator are made of.
pub struct LeafMaker {
    rows: Vec<Row>,
    /// No rib in the middle, which leaves half of the triangles.
    flat: bool,
    flutter: f32,
    /// Its photos, which are cards that bend.
    photo: Option<Photo>,
}
impl LeafMaker {
    pub fn new(g: &Generator, quality: Quality) -> Self {
        let name = g.choice("outline");
        let full = outline(name);
        let whole = g.choice("style") != "folded";
        let photo = g.texture();
        if photo.is_some() {
            let steps = match quality {
                Quality::Cinematic if whole => 6,
                Quality::High if whole => 3,
                Quality::Billboard | Quality::Low => 1,
                _ => 2,
            };
            let rows = (0..=steps).map(|i| i as f32 / steps as f32);
            return Self {
                rows: rows.map(|t| (t, 1., t)).collect(),
                flat: quality <= Quality::Low,
                flutter: g.number("flutter"),
                photo,
            };
        }
        let rows = match quality {
            _ if name == "needle" && quality < Quality::Cinematic => FOLDED.to_vec(),
            Quality::Cinematic if whole => {
                // Another row between any two, so the leaf bends smoothly.
                let between = |w: &[Row]| {
                    let (a, b) = (w[0], w[1]);
                    let half = ((a.0 + b.0) / 2., (a.1 + b.1) / 2., (a.2 + b.2) / 2.);
                    [a, half]
                };
                let last = full[full.len() - 1];
                full.windows(2).flat_map(between).chain([last]).collect()
            }
            // Petals and the like are too small for all of their outline to be seen.
            Quality::High if whole && g.number("size") < SMALL && full.len() > 5 => {
                let widest = (0..full.len()).max_by(|a, b| full[*a].1.total_cmp(&full[*b].1));
                let widest = widest.unwrap_or(0).clamp(1, full.len() - 3);
                [0, widest, full.len() - 2, full.len() - 1]
                    .map(|i| full[i])
                    .to_vec()
            }
            Quality::High if whole => full.to_vec(),
            _ => FOLDED.to_vec(),
        };
        Self {
            rows,
            flat: name == "needle" || quality <= Quality::Low,
            flutter: g.number("flutter"),
            photo,
        }
    }

    pub fn add(&self, out: &mut Mesh, paint: &Paint, part: &Part, leaf: &Leaf, larger: f32) {
        let [side, up, along] = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| leaf.rotation * v);
        // There is room beside a leaf in its picture.
        let room = self.photo.as_ref().map_or(1., |t| t.wide);
        let (half, length) = (leaf.size.x * larger * 0.5 / room, leaf.size.y * larger);
        let pick = (share(part.key, salt("photo")) * (LEAVES * LEAVES) as f32) as usize;
        let picture = |u: f32, t: f32| match &self.photo {
            Some(_) => {
                let row = LEAVES - 1 - pick / LEAVES;
                [
                    ((pick % LEAVES) as f32 + u) / LEAVES as f32,
                    (row as f32 + t) / LEAVES as f32,
                ]
            }
            None => [u, t],
        };
        let (fold_sin, fold_cos) = libm::sincosf(leaf.fold);
        let color = paint.tint(part.key);
        // The rib is a part of a circle. A place on it, and the direction upwards there.
        let rib = |t: f32| {
            let angle = leaf.droop * t;
            let (sin, cos) = libm::sincosf(angle);
            let (forward, down) = if leaf.droop.abs() < 1e-3 {
                (t, 0.)
            } else {
                (sin / leaf.droop, (1. - cos) / leaf.droop)
            };
            (
                leaf.position + (along * forward - up * down) * length,
                up * cos + along * sin,
            )
        };
        // Normals lean to their side, so light runs across the leaf.
        let lean = side * (fold_sin * 0.7);
        let mut corner = |place: Vec3, normal: Vec3, u: f32, t: f32| {
            out.vertices.push(Vertex {
                position: place.to_array(),
                normal: normal.normalize_or(up).to_array(),
                uv: picture(u, t),
                color,
                turn: [0.; 2],
                wind: [
                    0.,
                    leaf.swing,
                    self.flutter * length * t.clamp(0., 1.),
                    part.phase,
                ],
            });
            out.vertices.len() as u32 - 1
        };
        // Left, middle and right of the row before.
        let mut before: Option<[u32; 3]> = None;
        for &(t, width, forward) in &self.rows {
            let (middle, middle_up) = rib(t);
            let row = if width == 0. {
                [corner(middle, middle_up, 0.5, t); 3]
            } else {
                let (edge, edge_up) = rib(forward);
                let sideways = side * (half * width * fold_cos);
                let lift = edge_up * (half * width * fold_sin);
                let left = corner(
                    edge - sideways + lift,
                    edge_up + lean,
                    0.5 - 0.5 * width,
                    forward,
                );
                let right = corner(
                    edge + sideways + lift,
                    edge_up - lean,
                    0.5 + 0.5 * width,
                    forward,
                );
                let middle = if self.flat {
                    left
                } else {
                    corner(middle, middle_up, 0.5, t)
                };
                [left, middle, right]
            };
            if let Some([l, m, r]) = before {
                let [left, middle, right] = row;
                let (flat, was, is) = (self.flat, l != r, left != right);
                let mut face = |a: u32, b: u32, c: u32| {
                    if a != b && b != c && c != a {
                        out.indices.extend([a, b, c]);
                    }
                };
                if flat {
                    match (was, is) {
                        (false, _) => face(l, right, left),
                        (true, false) => face(l, r, left),
                        (true, true) => {
                            face(l, r, right);
                            face(l, right, left);
                        }
                    }
                } else {
                    face(l, m, middle);
                    face(l, middle, left);
                    face(m, r, right);
                    face(m, right, middle);
                }
            }
            before = Some(row);
        }
    }
}

/// What fronds of a generator are made of.
pub struct FrondMaker {
    width: Curve,
    fold: f32,
    curl: f32,
    blades: usize,
    cuts: usize,
    across: usize,
    /// How many points of the parent one segment covers.
    stride: usize,
    flutter: f32,
}
impl FrondMaker {
    pub fn new(g: &Generator, quality: Quality) -> Self {
        let across = g.number("across") as usize;
        let far = quality <= Quality::Low;
        Self {
            width: g.along("width"),
            fold: g.number("fold").to_radians(),
            curl: g.number("curl_in").to_radians(),
            blades: g.number("blades") as usize,
            cuts: if far { 0 } else { g.number("cuts") as usize },
            across: match quality {
                Quality::Cinematic => across * 2,
                Quality::High => across,
                Quality::Medium => across.div_ceil(2),
                _ => 1,
            },
            stride: match quality {
                Quality::Cinematic => 1,
                Quality::High => 2,
                Quality::Medium => 4,
                _ => 8,
            },
            flutter: g.number("flutter"),
        }
    }

    pub fn add(
        &self,
        out: &mut Mesh,
        paint: &Paint,
        plant: &Plant,
        (part, frond): (&Part, &Frond),
        viewer: Option<Vec3>,
    ) {
        let Some(parent) = part.parent.map(|p| &plant.parts[p as usize]) else {
            return;
        };
        let [start, end] = frond.range;
        let color = paint.tint(part.key);
        // A place on the blade: along it from 0 to 1, and from the middle to an edge at -1 and 1.
        let mut corner = |blade: usize, t: f32, s: f32, narrow: f32, shift: f32| {
            let t = (t + shift).min(1.);
            let place = start + (end - start) * t;
            let on = plant
                .sample(parent, place)
                .expect("a frond grows on a branch");
            let turn = frond.roll + PI * blade as f32 / self.blades as f32;
            let mut frame = on.rotation * Quat::from_rotation_z(turn);
            if let Some(viewer) = viewer {
                /// How far blades turn to the viewer in a picture: 1 is flat.
                const FLAT: f32 = 0.7;
                let [side, up] = [frame * Vec3::X, frame * Vec3::Y];
                let (across, facing) = (viewer.dot(side), viewer.dot(up));
                let (across, facing) = if facing < 0. {
                    (-across, -facing)
                } else {
                    (across, facing)
                };
                let off = libm::atan2f(-across, facing);
                frame *= Quat::from_rotation_z(off * FLAT);
            }
            let half = frond.width * 0.5 * self.width.at(t) * narrow;
            // From the middle to the edge the blade turns by the curl, in a part of a circle.
            let (reach, sign) = (s.abs(), s.signum());
            let angle = self.fold + self.curl * reach;
            let (sin, cos) = libm::sincosf(self.fold + self.curl * reach * 0.5);
            let off = Vec3::new(sign * reach * half * cos, reach * half * sin, 0.);
            let (sin, cos) = libm::sincosf(if reach == 0. { 0. } else { angle });
            out.vertices.push(Vertex {
                position: (on.position + frame * off).to_array(),
                normal: (frame * Vec3::new(-sign * sin, cos, 0.)).to_array(),
                uv: [0.5 + 0.5 * s, t],
                color,
                turn: [0.; 2],
                wind: [
                    0.,
                    on.swing,
                    self.flutter * frond.width * (0.3 * t + 0.7 * reach),
                    part.phase,
                ],
            });
            out.vertices.len() as u32 - 1
        };
        let points = plant.spine(parent).len() as f32 * (end - start);
        let rows = ((points / self.stride as f32) as usize).max(2);
        let mut faces: Vec<[u32; 4]> = Vec::new();
        for blade in 0..self.blades {
            if self.cuts == 0 {
                let columns = self.across as i32;
                let grid: Vec<u32> = (0..=rows)
                    .flat_map(|row| (-columns..=columns).map(move |c| (row, c)))
                    .map(|(row, c)| {
                        let t = row as f32 / rows as f32;
                        corner(blade, t, c as f32 / columns as f32, 1., 0.)
                    })
                    .collect();
                let width = 2 * self.across + 1;
                for row in 0..rows {
                    for c in 0..width - 1 {
                        let a = row * width + c;
                        faces.push([grid[a], grid[a + 1], grid[a + width + 1], grid[a + width]]);
                    }
                }
                continue;
            }
            // Leaflets, which lean towards the tip and become narrow.
            let step = 1. / self.cuts as f32;
            for i in 0..self.cuts {
                for sign in [-1_f32, 1.] {
                    let mut before = None;
                    for c in 0..=self.across {
                        let s = c as f32 / self.across as f32;
                        let t = i as f32 * step;
                        let wide = step * 0.8 * (1. - 0.85 * s * s);
                        let lean = s * step * 1.6;
                        // Nearly 0, but still on its own side.
                        let s = sign * s.max(1e-4);
                        let low = corner(blade, t, s, 1., lean);
                        let high = corner(blade, t, s, 1., lean + wide);
                        if let Some((a, b)) = before {
                            faces.push(if sign > 0. {
                                [a, low, high, b]
                            } else {
                                [low, a, b, high]
                            });
                        }
                        before = Some((low, high));
                    }
                }
            }
        }
        for [a, b, c, d] in faces {
            out.indices.extend([a, b, c, a, c, d]);
        }
    }
}
