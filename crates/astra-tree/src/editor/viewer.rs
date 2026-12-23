//! The plant in the viewport, in light and wind, drawn on the GPU.
use super::document::Document;
use super::grower::Grown;
use super::hand::{Hand, Tools};
use astra::reactive::{Signal, signal};
use astra::render::{
    GpuFrame,
    wgpu::{self, util::DeviceExt},
};
use astra::ui::{Element, Event, EventCx, Propagation};
use astra::viewport::Viewport;
use astra::{CursorIcon, Key, NamedKey, Point, PointerButton, Rect};
use glam::Vec3;
use glam::camera::rh::{
    proj::directx::{orthographic, perspective},
    view::{look_at_mat4, look_to_mat4},
};
use std::sync::Arc;
use std::time::Duration;
use tree_mesh::{Atlas, Surface, Vertex};
use tree_texture::{Grain, Photo, Texture};

/// Where the plant is looked at from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub target: Vec3,
}
/// The angle of view from top to bottom, in radians.
const FOV: f32 = 0.6;
impl Eye {
    /// The whole plant, a little from above.
    pub fn framing(bounds: [[f32; 3]; 2]) -> Self {
        let [low, high] = bounds.map(Vec3::from);
        let size = high - low;
        let radius = (size.y * 0.5).max(size.x.max(size.z) * 0.45).max(0.05);
        Self {
            yaw: 0.6,
            pitch: 0.12,
            distance: radius * 1.32 / (FOV * 0.5).tan(),
            // A little higher in the view, as controls lie over its lower edge.
            target: low.midpoint(high) - Vec3::Y * radius * 0.1,
        }
    }
    /// The whole plant as large as a picture of this shape allows, width compared to height.
    pub fn portrait(bounds: [[f32; 3]; 2], aspect: f32) -> Self {
        let size = Vec3::from(bounds[1]) - Vec3::from(bounds[0]);
        let wide = size.x.max(size.z) * 0.5 / aspect;
        let radius = (size.y * 0.5).max(wide).max(0.02) + size.x.min(size.z) * 0.06;
        Self {
            distance: radius * 1.06 / (FOV * 0.5).tan() + size.x.max(size.z) * 0.3,
            target: Vec3::from(bounds[0]).midpoint(Vec3::from(bounds[1])),
            ..Self::framing(bounds)
        }
    }
    /// Right, up and forward.
    pub fn axes(self) -> [Vec3; 3] {
        let ((sy, cy), (sp, cp)) = (self.yaw.sin_cos(), self.pitch.sin_cos());
        let forward = Vec3::new(-sy * cp, -sp, -cy * cp);
        let right = Vec3::new(cy, 0., -sy);
        [right, right.cross(forward), forward]
    }
    fn position(self) -> Vec3 {
        self.target - self.axes()[2] * self.distance
    }
    fn orbit(&mut self, yaw: f32, pitch: f32) {
        self.yaw = (self.yaw + yaw).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch + pitch).clamp(-0.25, 1.55);
    }
    fn zoom(&mut self, steps: f32) {
        self.distance = (self.distance * 0.88_f32.powf(steps)).clamp(0.02, 500.);
    }
    /// Moves what is looked at with the pointer, in shares of the height of the view.
    fn pan(&mut self, x: f32, y: f32) {
        let [right, up, _] = self.axes();
        let height = 2. * self.distance * (FOV * 0.5).tan();
        self.target += (up * y - right * x) * height;
    }
}

/// How far two points of the picture are from each other.
pub fn apart(a: Point, b: Point) -> f32 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// Where things are in the picture, and the other way round.
pub struct Lens {
    eye: Vec3,
    axes: [Vec3; 3],
    middle: Point,
    /// Pixels for a metre that is a metre away.
    focus: f32,
}
impl Lens {
    pub fn new(eye: Eye, view: Rect) -> Self {
        Self {
            eye: eye.position(),
            axes: eye.axes(),
            middle: view.center(),
            focus: view.height() * 0.5 / (FOV * 0.5).tan(),
        }
    }
    /// The way the camera looks.
    pub fn forward(&self) -> Vec3 {
        self.axes[2]
    }
    /// How far away something is, straight ahead.
    pub fn depth(&self, p: Vec3) -> f32 {
        (p - self.eye).dot(self.axes[2])
    }
    /// How many pixels a metre has at a depth.
    pub fn pixels(&self, depth: f32) -> f32 {
        self.focus / depth.max(1e-3)
    }
    /// Where something is seen, unless it is behind the camera.
    pub fn see(&self, p: Vec3) -> Option<Point> {
        let depth = self.depth(p);
        let [right, up, _] = self.axes;
        let (off, size) = (p - self.eye, self.pixels(depth));
        let at = |by: Vec3| off.dot(by) * size;
        (depth > 0.01).then(|| Point::new(self.middle.x + at(right), self.middle.y - at(up)))
    }
    /// The way that is seen at a point, as long as it takes to get a metre away.
    fn ray(&self, p: Point) -> Vec3 {
        let [right, up, forward] = self.axes;
        let (x, y) = (p.x - self.middle.x, self.middle.y - p.y);
        forward + (right * x + up * y) / self.focus
    }
    /// The eye, and the way of length 1 that is seen at a point.
    pub fn through(&self, p: Point) -> (Vec3, Vec3) {
        (self.eye, self.ray(p).normalize())
    }
    /// What is seen at a point, as far away as `other`.
    pub fn beside(&self, p: Point, other: Vec3) -> Option<Vec3> {
        let depth = self.depth(other);
        (depth > 0.01).then(|| self.eye + self.ray(p) * depth)
    }
    /// The place at this height that is seen at a point.
    pub fn ground(&self, p: Point, height: f32) -> Option<Vec3> {
        let ray = self.ray(p);
        let far = (height - self.eye.y) / ray.y;
        (far.is_finite() && (0.01..500.).contains(&far)).then(|| self.eye + ray * far)
    }
}

/// What the controls over the viewport change.
#[derive(Clone, Copy)]
pub struct Options {
    /// None follows the plant.
    pub eye: Signal<Option<Eye>>,
    pub leaves: Signal<bool>,
    pub shadows: Signal<bool>,
    pub ground: Signal<bool>,
    /// Shows which parts the selected generator made.
    pub marks: Signal<bool>,
    pub wind: Signal<bool>,
    pub strength: Signal<f64>,
    /// Direction of the sun in degrees.
    pub sun: Signal<f64>,
    /// A calm backdrop in place of the sky and the ground, for the pictures of the library.
    pub portrait: Signal<bool>,
    pub tools: Tools,
    time: Signal<f32>,
}
impl Options {
    pub fn new() -> Self {
        Self {
            eye: signal(None),
            leaves: signal(true),
            shadows: signal(true),
            ground: signal(true),
            marks: signal(false),
            wind: signal(false),
            strength: signal(0.5),
            sun: signal(75.),
            portrait: signal(false),
            tools: Tools::new(),
            time: signal(0.),
        }
    }
    /// The eye, wherever it is now.
    pub fn eye(self, document: Document) -> Eye {
        self.eye.get().unwrap_or_else(|| {
            let bounds = document
                .grown
                .with(|g| g.as_ref().map(|g| g.mesh.bounds))
                .unwrap_or([[0.; 3], [0., 1., 0.]]);
            Eye::framing(bounds)
        })
    }
}

struct Scene {
    grown: Option<Arc<Grown>>,
    eye: Eye,
    sun: Vec3,
    time: f32,
    wind: f32,
    /// The place of the selected generator in the model.
    marked: Option<u32>,
    leaves: bool,
    shadows: bool,
    ground: bool,
    portrait: bool,
}
impl PartialEq for Scene {
    fn eq(&self, o: &Self) -> bool {
        let same = match (&self.grown, &o.grown) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        };
        let rest = |s: &Self| {
            (
                (s.eye, s.sun, s.time, s.wind),
                (s.marked, s.leaves, s.shadows, s.ground, s.portrait),
            )
        };
        same && rest(self) == rest(o)
    }
}

pub fn viewer(document: Document, options: Options) -> Element {
    let mut navigation = Navigation::default();
    let mut resources = None;
    let view = Viewport::new(
        "Plant viewer",
        move |cx| {
            let o = options;
            // Nobody can draw on what moves.
            let wind = o.wind.get() && !o.tools.on();
            if wind {
                cx.request_animation();
            }
            let (sin, cos) = (o.sun.get() as f32).to_radians().sin_cos();
            let marked = o.marks.get().then(|| document.selected()).flatten();
            Scene {
                grown: document.grown.get(),
                eye: o.eye(document),
                sun: Vec3::new(sin * 0.62, 0.78, cos * 0.62).normalize(),
                time: if wind { o.time.get() } else { 0. },
                wind: if wind { o.strength.get() as f32 } else { 0. },
                marked: marked
                    .and_then(|id| {
                        let place = |g: &tree_model::Generator| g.id == id;
                        document
                            .model
                            .with(|m| m.generators().iter().position(place))
                    })
                    .map(|i| i as u32),
                leaves: o.leaves.get(),
                shadows: o.shadows.get(),
                ground: o.ground.get(),
                portrait: o.portrait.get(),
            }
        },
        move |scene, frame| draw(&mut resources, scene, frame),
    )
    .on_event(move |cx, event| navigation.input(document, options, cx, event));
    Element::new(view)
}

#[derive(Default)]
struct Navigation {
    drag: Option<(PointerButton, Point)>,
    last: Option<Duration>,
    hand: Hand,
}
impl Navigation {
    fn input(
        &mut self,
        document: Document,
        options: Options,
        cx: &mut EventCx<'_>,
        event: &Event,
    ) -> Propagation {
        if self.drag.is_none() && self.hand.input((document, options), cx, event) {
            return Propagation::Stop;
        }
        let draws = astra::reactive::untrack(|| options.tools.on());
        let change = |by: &dyn Fn(&mut Eye)| {
            let mut eye = astra::reactive::untrack(|| options.eye(document));
            by(&mut eye);
            options.eye.set(Some(eye));
        };
        match event {
            Event::AnimationFrame { elapsed } => {
                if options.wind.get_untracked() {
                    let last = self.last.replace(*elapsed).unwrap_or(*elapsed);
                    let passed = elapsed.saturating_sub(last).as_secs_f32().min(0.05);
                    options.time.update(|t| *t += passed);
                } else {
                    self.last = None;
                }
            }
            Event::PointerDown {
                clicks: 2,
                button: PointerButton::Primary,
                ..
            } => options.eye.set(None),
            Event::PointerDown {
                position, button, ..
            } => {
                self.drag = Some((*button, *position));
                cx.set_cursor(CursorIcon::Grabbing);
            }
            Event::PointerMove { position } => {
                let Some((button, from)) = self.drag else {
                    return Propagation::Continue;
                };
                let by = *position - from;
                self.drag = Some((button, *position));
                // While the first button draws, the second turns the plant from anywhere.
                let turns =
                    button == PointerButton::Primary || draws && button == PointerButton::Secondary;
                let pan = !turns || cx.modifiers().shift;
                let height = cx.rect().height().max(1.);
                change(&|eye| {
                    if pan {
                        eye.pan(by.x / height, by.y / height);
                    } else {
                        eye.orbit(-by.x * 0.008, by.y * 0.008);
                    }
                });
                cx.set_cursor(CursorIcon::Grabbing);
            }
            Event::PointerUp { .. } | Event::WindowFocusLost | Event::FocusOut => self.drag = None,
            Event::Scroll { delta, .. } => {
                let steps = delta.zoom_steps();
                change(&|eye| eye.zoom(steps));
            }
            Event::Key(k) if k.pressed => {
                let (yaw, pitch) = match &k.key {
                    Key::Named(NamedKey::ArrowLeft) => (0.1, 0.),
                    Key::Named(NamedKey::ArrowRight) => (-0.1, 0.),
                    Key::Named(NamedKey::ArrowUp) => (0., 0.08),
                    Key::Named(NamedKey::ArrowDown) => (0., -0.08),
                    Key::Named(NamedKey::Home) => {
                        options.eye.set(None);
                        return Propagation::Stop;
                    }
                    _ => return Propagation::Continue,
                };
                change(&|eye| eye.orbit(yaw, pitch));
            }
            _ => return Propagation::Continue,
        }
        Propagation::Stop
    }
}

const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const SAMPLES: u32 = 4;
const SHADOWS: u32 = 2048;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    view: [[f32; 4]; 4],
    back: [[f32; 4]; 4],
    light: [[f32; 4]; 4],
    eye: [f32; 4],
    sun: [f32; 4],
    wind: [f32; 4],
    now: [f32; 4],
}

/// The plant on the GPU.
struct Uploaded {
    of: Arc<Grown>,
    buffers: Option<(wgpu::Buffer, wgpu::Buffer)>,
    pictures: wgpu::BindGroup,
}
struct Attachments {
    size: (u32, u32),
    depth: wgpu::TextureView,
    color: wgpu::TextureView,
}
struct Resources {
    device: wgpu::Device,
    attachments: Attachments,
    uniforms: wgpu::Buffer,
    scene: wgpu::BindGroup,
    picture_layout: wgpu::BindGroupLayout,
    shadow: wgpu::BindGroup,
    shadow_map: wgpu::TextureView,
    /// In the order of [`Surface::ALL`].
    surfaces: [wgpu::RenderPipeline; 4],
    shades: [wgpu::RenderPipeline; 4],
    backdrop: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    /// The bundled textures that were needed so far, and those of the plant.
    textures: Vec<(Photo, wgpu::BindGroup)>,
    repeating: wgpu::Sampler,
    empty: wgpu::BindGroup,
    uploaded: Option<Uploaded>,
}

fn target(
    device: &wgpu::Device,
    (width, height): (u32, u32),
    format: wgpu::TextureFormat,
    samples: u32,
    usage: wgpu::TextureUsages,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("Plant viewer"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: usage | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&Default::default())
}
impl Attachments {
    fn new(device: &wgpu::Device, size: (u32, u32)) -> Self {
        let none = wgpu::TextureUsages::empty();
        Self {
            size,
            depth: target(device, size, DEPTH, SAMPLES, none),
            color: target(device, size, GpuFrame::FORMAT, SAMPLES, none),
        }
    }
}

/// A picture, `size` pixels wide, with smaller and smaller copies. Pixels that are empty do not count, so
/// foliage keeps its colour at a distance; how full a pixel is becomes the average.
fn picture(gpu: (&wgpu::Device, &wgpu::Queue), size: u32, pixels: &[[u8; 4]]) -> wgpu::TextureView {
    shrinking(gpu, size, pixels, true)
}
/// How full a pixel has to be for this share of all to be at least as full.
fn seen_at(pixels: &[[u8; 4]], share: f32) -> f32 {
    let mut counts = [0_usize; 256];
    for p in pixels {
        counts[usize::from(p[3])] += 1;
    }
    let wanted = share * pixels.len() as f32;
    let mut sum = 0;
    for (full, count) in counts.iter().enumerate().rev() {
        sum += count;
        if sum as f32 >= wanted {
            return full as f32;
        }
    }
    0.
}
/// The same with or without transparency in the last channel. It is a number like the others if
/// not.
fn shrinking(
    gpu: (&wgpu::Device, &wgpu::Queue),
    size: u32,
    pixels: &[[u8; 4]],
    clear: bool,
) -> wgpu::TextureView {
    let mut data: Vec<u8> = pixels.as_flattened().to_vec();
    // Cards are cut where they are less full than this.
    const LIMIT: f32 = 0.4 * 255.;
    let seen = pixels.iter().filter(|p| f32::from(p[3]) >= LIMIT).count();
    let share = seen as f32 / pixels.len() as f32;
    let mut levels = 1;
    let mut last = pixels.to_vec();
    let mut side = size as usize;
    let tall = pixels.len() / side;
    let mut rows = tall;
    while side > 1 && side.is_multiple_of(2) && rows.is_multiple_of(2) {
        let half = side / 2;
        let mut next = Vec::with_capacity(half * rows / 2);
        for y in 0..rows / 2 {
            for x in 0..half {
                let at = |i: usize, j: usize| last[(2 * y + j) * side + 2 * x + i].map(u32::from);
                let four = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
                let full: u32 = four.iter().map(|p| p[3]).sum();
                let mean = |c: usize| {
                    if !clear {
                        return four.iter().map(|p| p[c]).sum::<u32>() / 4;
                    }
                    let weighed: u32 = four.iter().map(|p| p[c] * p[3]).sum();
                    let plain: u32 = four.iter().map(|p| p[c]).sum();
                    weighed.checked_div(full).unwrap_or(plain / 4)
                };
                next.push([mean(0), mean(1), mean(2), full / 4].map(|v| v as u8));
            }
        }
        if clear {
            // As much of it is seen as of the large one, or needles would close to leaves, and
            // thin twigs vanish.
            let limit = seen_at(&next, share);
            let fuller = (LIMIT / limit.max(1.)).clamp(1., 2.5);
            data.extend(next.iter().flat_map(|p| {
                let alpha = (f32::from(p[3]) * fuller).min(255.) as u8;
                [p[0], p[1], p[2], alpha]
            }));
        } else {
            data.extend(next.as_flattened());
        }
        last = next;
        (side, rows) = (half, rows / 2);
        levels += 1;
    }
    gpu.0
        .create_texture_with_data(
            gpu.1,
            &wgpu::TextureDescriptor {
                label: Some("Pictures of cards"),
                size: wgpu::Extent3d {
                    width: size,
                    height: tall as u32,
                    depth_or_array_layers: 1,
                },
                mip_level_count: levels,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
                texture_binding_view_dimension: None,
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            &data,
        )
        .create_view(&Default::default())
}
/// What triangles show.
enum Shown<'a> {
    Cards(&'a Atlas),
    Texture(&'a Texture),
    Nothing,
}
fn pictures(
    gpu: (&wgpu::Device, &wgpu::Queue),
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    shown: Shown<'_>,
) -> wgpu::BindGroup {
    // How much brighter it is than its picture, and whether there is one.
    // Finer bark than the picture of a trunk has.
    let grain = match &shown {
        Shown::Texture(t) => t.grain,
        _ => None,
    };
    let (grains, grain_bumps, repeats) = match grain {
        Some(Grain { scan: t, repeats }) => (
            picture(gpu, t.side() as u32, &t.color_pixels()),
            picture(gpu, t.side() as u32, &t.normal_pixels()),
            repeats,
        ),
        None => (
            picture(gpu, 1, &[[255; 4]]),
            picture(gpu, 1, &[[128, 128, 255, 255]]),
            [0.; 2],
        ),
    };
    let repeats = (gpu.0).create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Size of fine bark"),
        contents: bytemuck::cast_slice(&[repeats[0], repeats[1], 0., 0_f32]),
        usage: wgpu::BufferUsages::UNIFORM,
    });
    let (color, normal, surface, look) = match shown {
        Shown::Cards(a) => (
            picture(gpu, a.size, &a.color),
            picture(gpu, a.size, &a.normal),
            None,
            [1., 1., 0.],
        ),
        Shown::Texture(t) => (
            picture(gpu, t.side() as u32, &t.color_pixels()),
            picture(gpu, t.side() as u32, &t.normal_pixels()),
            (t.surface_pixels()).map(|s| shrinking(gpu, t.side() as u32, &s, false)),
            [1. / t.level, 1., t.deep],
        ),
        Shown::Nothing => (
            picture(gpu, 1, &[[255; 4]]),
            picture(gpu, 1, &[[128, 128, 255, 255]]),
            None,
            [1., 0., 0.],
        ),
    };
    // In the light, and rough.
    let surface = surface.unwrap_or_else(|| picture(gpu, 1, &[[255, 230, 0, 128]]));
    let look = (gpu.0).create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Look of a texture"),
        contents: bytemuck::cast_slice(&[look[0], look[1], look[2], 0_f32]),
        usage: wgpu::BufferUsages::UNIFORM,
    });
    gpu.0.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Pictures of cards"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&color),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&normal),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: look.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::TextureView(&surface),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: wgpu::BindingResource::TextureView(&grains),
            },
            wgpu::BindGroupEntry {
                binding: 6,
                resource: wgpu::BindingResource::TextureView(&grain_bumps),
            },
            wgpu::BindGroupEntry {
                binding: 7,
                resource: repeats.as_entire_binding(),
            },
        ],
    })
}

impl Resources {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue, size: (u32, u32)) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Plant viewer"),
            source: wgpu::ShaderSource::Wgsl(include_str!("viewer.wgsl").into()),
        });
        let layout = |entries: &[wgpu::BindingType]| {
            let entries: Vec<_> = (0..)
                .zip(entries)
                .map(|(binding, ty)| wgpu::BindGroupLayoutEntry {
                    binding,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: *ty,
                    count: None,
                })
                .collect();
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Plant viewer"),
                entries: &entries,
            })
        };
        let texture = |sample_type| wgpu::BindingType::Texture {
            sample_type,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let float = texture(wgpu::TextureSampleType::Float { filterable: true });
        let uniform = wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        let scene_layout = layout(&[uniform]);
        let picture_layout = layout(&[
            float,
            float,
            wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            uniform,
            float,
            float,
            float,
            uniform,
        ]);
        let shadow_layout = layout(&[
            texture(wgpu::TextureSampleType::Depth),
            wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
        ]);
        let pipeline_layout = |groups: &[Option<&wgpu::BindGroupLayout>]| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Plant viewer"),
                bind_group_layouts: groups,
                immediate_size: 0,
            })
        };
        let full = pipeline_layout(&[
            Some(&scene_layout),
            Some(&picture_layout),
            Some(&shadow_layout),
        ]);
        let without_shadow = pipeline_layout(&[Some(&scene_layout), Some(&picture_layout)]);
        let corner = wgpu::VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![
                0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Unorm8x4, 4 => Float32x4,
                5 => Float32x2
            ],
        };
        let corner_slot = Some(corner);
        // What is drawn, and whether into the picture or into the shadow map.
        let pipeline = |vertex, fragment: Option<&str>, cull, lit: bool, cards: bool| {
            let targets = [Some(wgpu::ColorTargetState {
                format: GpuFrame::FORMAT,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })];
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Plant viewer"),
                layout: Some(if lit { &full } else { &without_shadow }),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(vertex),
                    compilation_options: Default::default(),
                    buffers: if vertex == "backdrop" {
                        &[]
                    } else {
                        std::slice::from_ref(&corner_slot)
                    },
                },
                primitive: wgpu::PrimitiveState {
                    cull_mode: cull,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState {
                    count: if lit { SAMPLES } else { 1 },
                    alpha_to_coverage_enabled: lit && cards,
                    ..Default::default()
                },
                fragment: fragment.map(|name| wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(name),
                    compilation_options: Default::default(),
                    targets: if lit { &targets } else { &[] },
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Plant viewer"),
            size: size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let scene = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Plant viewer"),
            layout: &scene_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let sampled = wgpu::TextureUsages::TEXTURE_BINDING;
        let shadow_map = target(device, (SHADOWS, SHADOWS), DEPTH, 1, sampled);
        let linear = wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        };
        let sampler = device.create_sampler(&linear);
        // Bark is mostly seen from the side.
        let repeating = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            anisotropy_clamp: 8,
            ..linear.clone()
        });
        let comparison = device.create_sampler(&wgpu::SamplerDescriptor {
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..linear
        });
        let shadow = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Shadows"),
            layout: &shadow_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&shadow_map),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&comparison),
                },
            ],
        });
        let back = Some(wgpu::Face::Back);
        Self {
            device: device.clone(),
            attachments: Attachments::new(device, size),
            surfaces: [
                pipeline("plant", Some("bark"), back, true, false),
                pipeline("plant", Some("solid"), back, true, false),
                pipeline("plant", Some("leaf"), None, true, false),
                pipeline("plant", Some("card"), None, true, true),
            ],
            shades: [
                pipeline("shade", None, back, false, false),
                pipeline("shade", None, back, false, false),
                pipeline("shade", None, None, false, false),
                pipeline("shade", Some("shade_card"), None, false, true),
            ],
            backdrop: pipeline("backdrop", Some("behind"), None, true, false),
            empty: pictures((device, queue), &picture_layout, &sampler, Shown::Nothing),
            textures: Vec::new(),
            repeating,
            uniforms,
            scene,
            picture_layout,
            shadow,
            shadow_map,
            sampler,
            uploaded: None,
        }
    }

    fn upload(&mut self, queue: &wgpu::Queue, grown: Option<&Arc<Grown>>) {
        let same = match (&self.uploaded, grown) {
            (Some(a), Some(b)) => Arc::ptr_eq(&a.of, b),
            (None, None) => true,
            _ => false,
        };
        if same {
            return;
        }
        let device = &self.device;
        let sections = grown.iter().flat_map(|g| &g.mesh.sections);
        let used: Vec<&Photo> = sections.filter_map(|s| s.texture.as_ref()).collect();
        (self.textures).retain(|(t, _)| matches!(t, Photo::Bundled(_)) || used.contains(&t));
        for texture in used {
            if !self.textures.iter().any(|(t, _)| t == texture) {
                let sampler = if texture.leaf {
                    &self.sampler
                } else {
                    &self.repeating
                };
                let shown = Shown::Texture(texture);
                let shown = pictures((device, queue), &self.picture_layout, sampler, shown);
                self.textures.push((texture.clone(), shown));
            }
        }
        self.uploaded = grown.map(|grown| {
            let mesh = &grown.mesh;
            let buffer = |label, contents: &[u8], usage| {
                device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(label),
                    contents,
                    usage,
                })
            };
            // A plant that the GPU cannot hold in one piece is not shown.
            let most = device.limits().max_buffer_size;
            let fits = size_of_val(&mesh.vertices[..]) as u64 <= most;
            Uploaded {
                of: grown.clone(),
                buffers: (!mesh.indices.is_empty() && fits).then(|| {
                    // Floats and bytes without gaps, but the crate of the mesh does not say so.
                    let corners: Vec<Corner> = mesh.vertices.iter().map(Corner::from).collect();
                    (
                        buffer(
                            "Corners",
                            bytemuck::cast_slice(&corners),
                            wgpu::BufferUsages::VERTEX,
                        ),
                        buffer(
                            "Triangles",
                            bytemuck::cast_slice(&mesh.indices),
                            wgpu::BufferUsages::INDEX,
                        ),
                    )
                }),
                pictures: match &mesh.atlas {
                    Some(atlas) => pictures(
                        (device, queue),
                        &self.picture_layout,
                        &self.sampler,
                        Shown::Cards(atlas),
                    ),
                    None => self.empty.clone(),
                },
            }
        });
    }

    /// Draws the plant with one pipeline for each surface.
    fn plant(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        pipelines: &[wgpu::RenderPipeline; 4],
        leaves: bool,
    ) {
        let Some(uploaded) = &self.uploaded else {
            return;
        };
        let Some((vertices, indices)) = &uploaded.buffers else {
            return;
        };
        pass.set_vertex_buffer(0, vertices.slice(..));
        pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
        for (surface, pipeline) in Surface::ALL.into_iter().zip(pipelines) {
            if !leaves && surface.is_thin() {
                continue;
            }
            pass.set_pipeline(pipeline);
            let sections = &uploaded.of.mesh.sections;
            for section in sections.iter().filter(|s| s.surface == surface) {
                let generator = section.generator;
                let shown = match &section.texture {
                    Some(texture) => (self.textures.iter())
                        .find(|(t, _)| t == texture)
                        .map_or(&self.empty, |(_, shown)| shown),
                    None if surface == Surface::Card => &uploaded.pictures,
                    None => &self.empty,
                };
                pass.set_bind_group(1, shown, &[]);
                pass.draw_indexed(section.indices.clone(), 0, generator..generator + 1);
            }
        }
    }
}

/// [`Vertex`] for the GPU.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Corner {
    position: [f32; 3],
    normal: [f32; 3],
    uv: [f32; 2],
    color: [u8; 4],
    wind: [f32; 4],
    turn: [f32; 2],
}
impl From<&Vertex> for Corner {
    fn from(v: &Vertex) -> Self {
        Self {
            position: v.position,
            normal: v.normal,
            uv: v.uv,
            color: v.color,
            wind: v.wind,
            turn: v.turn,
        }
    }
}

fn draw(resources: &mut Option<Resources>, scene: &Scene, frame: GpuFrame<'_>) {
    let (device, queue) = (&frame.gpu.device, &frame.gpu.queue);
    let size = (frame.target.width, frame.target.height);
    if resources.as_ref().is_some_and(|r| r.device != *device) {
        *resources = None;
    }
    let res = resources.get_or_insert_with(|| Resources::new(device, queue, size));
    if res.attachments.size != size {
        res.attachments = Attachments::new(device, size);
    }
    res.upload(queue, scene.grown.as_ref());

    let bounds = scene.grown.as_ref().map_or([[0.; 3]; 2], |g| g.mesh.bounds);
    let [low, high] = bounds.map(Vec3::from);
    let (middle, radius) = (low.midpoint(high), (low.distance(high) * 0.5).max(0.05));
    let eye = scene.eye.position();
    let [_, up, forward] = scene.eye.axes();
    let away = eye.distance(middle);
    let near = ((away - radius) * 0.5).max(scene.eye.distance * 0.02);
    let far = (away + radius) * 40. + 100.;
    let aspect = size.0 as f32 / size.1.max(1) as f32;
    let view = perspective(FOV, aspect, near, far) * look_to_mat4(eye, forward, up);
    // The sun sees the whole plant, and a bit more for the wind.
    let reach = radius * 1.12;
    let light = orthographic(-reach, reach, -reach, reach, 0., reach * 2.)
        * look_at_mat4(middle + scene.sun * reach, middle, Vec3::Z);
    let flag = |on: bool| f32::from(u8::from(on));
    let uniforms = Uniforms {
        view: view.to_cols_array_2d(),
        back: view.inverse().to_cols_array_2d(),
        light: light.to_cols_array_2d(),
        eye: eye.extend(1.).to_array(),
        sun: scene.sun.extend(flag(scene.shadows)).to_array(),
        wind: Vec3::new(0.8, 0., 0.6).extend(scene.wind).to_array(),
        now: [
            scene.time,
            scene.marked.map_or(-1., |i| i as f32),
            radius,
            if scene.portrait {
                2.
            } else {
                flag(scene.ground)
            },
        ],
    };
    queue.write_buffer(&res.uniforms, 0, bytemuck::bytes_of(&uniforms));

    let depth = |view, store| {
        Some(wgpu::RenderPassDepthStencilAttachment {
            view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(1.),
                store,
            }),
            stencil_ops: None,
        })
    };
    {
        let mut pass = frame
            .encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Shadows"),
                depth_stencil_attachment: depth(&res.shadow_map, wgpu::StoreOp::Store),
                ..Default::default()
            });
        if scene.shadows {
            pass.set_bind_group(0, &res.scene, &[]);
            res.plant(&mut pass, &res.shades, scene.leaves);
        }
    }
    let mut pass = frame
        .encoder
        .begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Plant viewer"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &res.attachments.color,
                resolve_target: Some(frame.target.view),
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: depth(&res.attachments.depth, wgpu::StoreOp::Discard),
            ..Default::default()
        });
    pass.set_bind_group(0, &res.scene, &[]);
    pass.set_bind_group(1, &res.empty, &[]);
    pass.set_bind_group(2, &res.shadow, &[]);
    res.plant(&mut pass, &res.surfaces, scene.leaves);
    pass.set_pipeline(&res.backdrop);
    pass.draw(0..3, 0..1);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The GPU reads corners as the mesh lays them out.
    #[test]
    fn corners_have_no_gaps() {
        assert_eq!(size_of::<Corner>(), 60);
        assert_eq!(size_of::<Corner>(), size_of::<Vertex>());
    }

    #[test]
    fn the_camera_sees_the_whole_plant() {
        for bounds in [
            [[-4., 0., -4.], [4., 12., 4.]],
            [[-9., 0., -8.], [9., 5., 8.]],
        ] {
            let eye = Eye::framing(bounds);
            let [right, up, forward] = eye.axes();
            assert!(right.cross(up).dot(-forward) > 0.99);
            let view = perspective(FOV, 1.6, 0.1, 100.) * look_to_mat4(eye.position(), forward, up);
            for y in [bounds[0][1], bounds[1][1]] {
                let p = view.project_point3(Vec3::new(0., y, 0.));
                assert!(p.x.abs() < 1. && p.y.abs() < 1., "{p}");
            }
        }
    }

    #[test]
    fn the_lens_sees_what_is_drawn() {
        let eye = Eye {
            yaw: 1.1,
            pitch: 0.3,
            distance: 9.,
            target: Vec3::new(0.5, 3., -1.),
        };
        let view = Rect::from_xywh(30., 50., 800., 500.);
        let lens = Lens::new(eye, view);
        let [_, up, forward] = eye.axes();
        let matrix = perspective(FOV, 1.6, 0.1, 100.) * look_to_mat4(eye.position(), forward, up);
        for p in [Vec3::ZERO, Vec3::new(1., 4., 2.), Vec3::new(-2., 1., 0.)] {
            let drawn = matrix.project_point3(p);
            let at = Point::new(
                view.center().x + drawn.x * 400.,
                view.center().y - drawn.y * 250.,
            );
            assert!(apart(lens.see(p).unwrap(), at) < 0.05);
            assert!(lens.beside(at, p).unwrap().distance(p) < 1e-3);
        }
        let ground = lens.ground(lens.see(Vec3::X).unwrap(), 0.).unwrap();
        assert!(ground.distance(Vec3::X) < 1e-3);
        assert!(lens.see(eye.position() - forward).is_none());
    }

    #[test]
    fn panning_moves_the_plant_with_the_pointer() {
        let mut eye = Eye::framing([[-1., 0., -1.], [1., 2., 1.]]);
        let before = eye;
        eye.pan(0.25, 0.);
        let moved = eye.target - before.target;
        assert!(moved.dot(before.axes()[0]) < 0. && moved.y.abs() < 1e-5);
    }
}
