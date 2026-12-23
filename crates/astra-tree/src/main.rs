//! Astra Tree, an editor for trees and plants, built with the Astra GUI framework.
//!
//! ```text
//! astra-tree [MODEL.astree | --example NAME] [--quality NAME] [--seed N]
//!            [--age 0.1..1.5] [--health 0..1] [--season NAME] [--snow 0..1]
//!                                            open a window
//! astra-tree … --export OUT.glb|OUT.obj [--levels]
//!                                            write the plant without a window; --levels puts
//!                                            one mesh for every distance into a .glb
//! astra-tree --frames N                      open a window, exit after N frames
//! astra-tree --idle SECONDS                  open a window, leave it alone, then exit and
//!                                            report how many frames were drawn
//! astra-tree --screenshot out.png [--size 1918x1031] [--scale 1] [--click X,Y]... [--hover X,Y]
//!                                            render offscreen to a PNG, no window; each
//!                                            --click first clicks at a logical point,
//!                                            then --hover moves the pointer once
//!            [--drag X,Y,X,Y]...            like --click, but moves the pointer before letting go
//!            [--look YAW,PITCH,DISTANCE,X,Y,Z]  from here, towards this place, in radians and m
//! ```
//!
//! `ASTRA_UI_SCALE` sets the interface scale of the window, for example `1.25`.

mod editor;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use astra::app::{AppOptions, WindowOptions};
use astra::render::{GpuContext, Renderer, wgpu};
use astra::style::{Theme, UiScale};
use astra::text::FontSystem;
use astra::ui::{InputEvent, Ui};
use astra::{Color, FontFamily, Point, PointerButton, Size};
use editor::files::{Export, export_to};
use editor::viewer::Eye;
use tree_export::Engine;
use tree_mesh::Quality;
use tree_model::Model;
use tree_model::examples::EXAMPLES;
use tree_model::{Life, Season};

/// The font of Astra Tree, bundled so that it looks the same on every machine.
const INTER: &[u8] = include_bytes!("../../../assets/fonts/InterVariable.ttf");

/// The editor look, in the bundled font. The design has no light version.
fn theme() -> Theme {
    Theme::editor_dark().with_font_family(FontFamily::named("Inter Variable"))
}

/// Only the bundled font, so nothing depends on what is installed.
fn fonts() -> FontSystem {
    let mut fonts = FontSystem::without_system_fonts();
    fonts.register_font(INTER.to_vec());
    fonts
}

/// The clear colour behind the interface.
fn background() -> Color {
    theme().anchors.background
}

struct Args {
    file: Option<PathBuf>,
    example: Option<String>,
    /// A folder for pictures of all examples, or of the one that is chosen.
    portraits: Option<PathBuf>,
    /// The age, the health and the season to show it in.
    life: Life,
    quality: Quality,
    seed: Option<u32>,
    export: Option<PathBuf>,
    /// The engine that the export is for.
    engine: Option<Engine>,
    levels: bool,
    screenshot: Option<PathBuf>,
    size: (u32, u32),
    scale: f32,
    frames: Option<u64>,
    idle: Option<f64>,
    /// Where the button goes down, and where it is let go.
    clicks: Vec<[Point; 2]>,
    hover: Option<Point>,
    look: Option<Eye>,
    window_buttons: bool,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        file: None,
        example: None,
        life: Life::default(),
        portraits: None,
        quality: Quality::default(),
        seed: None,
        export: None,
        engine: None,
        levels: false,
        screenshot: None,
        size: (1918, 1031),
        scale: 1.0,
        frames: None,
        idle: None,
        clicks: Vec::new(),
        hover: None,
        look: None,
        window_buttons: false,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut value = || it.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--portraits" => args.portraits = Some(PathBuf::from(value()?)),
            "--age" => args.life.age = share(value()?, Life::AGES)?,
            "--health" => args.life.health = share(value()?, (0., 1.))?,
            "--snow" => args.life.snow = share(value()?, (0., 1.))?,
            "--season" => {
                let name = value()?;
                let season = Season::ALL
                    .into_iter()
                    .find(|s| s.name().eq_ignore_ascii_case(&name));
                args.life.season = season.ok_or("--season is spring, summer, autumn or winter")?;
            }
            "--example" => args.example = Some(value()?),
            "--quality" => {
                let v = value()?;
                let known = |q: &Quality| q.name().eq_ignore_ascii_case(&v);
                args.quality = (Quality::ALL.into_iter().find(known)).ok_or_else(|| {
                    let names = Quality::ALL.map(Quality::name).join(", ");
                    format!("--quality expects one of {names}, got {v}")
                })?;
            }
            "--seed" => {
                let v = value()?;
                let seed = v.parse();
                args.seed = Some(seed.map_err(|_| format!("--seed expects a number, got {v}"))?);
            }
            "--export" => args.export = Some(PathBuf::from(value()?)),
            "--look" => {
                let v = value()?;
                let all: Vec<f32> = v.split(',').filter_map(|n| n.parse().ok()).collect();
                let [yaw, pitch, distance, x, y, z] = all[..] else {
                    return Err(format!("--look expects six numbers, got {v}"));
                };
                args.look = Some(Eye {
                    yaw,
                    pitch,
                    distance,
                    target: [x, y, z].into(),
                });
            }
            "--levels" => args.levels = true,
            "--for" => {
                let v = value()?.to_lowercase();
                args.engine = Some(match v.as_str() {
                    "godot" => Engine::Godot,
                    "unity" => Engine::Unity,
                    "unreal" => Engine::Unreal,
                    _ => return Err(format!("--for expects godot, unity or unreal, got {v}")),
                });
            }
            "--screenshot" => args.screenshot = Some(PathBuf::from(value()?)),
            "--size" => {
                let v = value()?;
                let (w, h) = v
                    .split_once('x')
                    .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))
                    .ok_or_else(|| format!("--size expects WIDTHxHEIGHT, got {v}"))?;
                args.size = (w, h);
            }
            "--scale" => {
                let v = value()?;
                args.scale = v
                    .parse()
                    .map_err(|_| format!("--scale expects a number, got {v}"))?;
            }
            "--frames" => {
                let v = value()?;
                args.frames = Some(
                    v.parse()
                        .map_err(|_| format!("--frames expects a count, got {v}"))?,
                );
            }
            "--idle" => {
                let v = value()?;
                let secs: f64 = v
                    .parse()
                    .map_err(|_| format!("--idle expects seconds, got {v}"))?;
                if !(secs.is_finite() && secs > 0.0) {
                    return Err(format!(
                        "--idle expects a positive number of seconds, got {v}"
                    ));
                }
                args.idle = Some(secs);
            }
            "--click" | "--hover" => {
                let v = value()?;
                let point = v
                    .split_once(',')
                    .and_then(|(x, y)| Some(Point::new(x.parse().ok()?, y.parse().ok()?)))
                    .ok_or_else(|| format!("{arg} expects X,Y, got {v}"))?;
                if arg == "--hover" {
                    args.hover = Some(point)
                } else {
                    args.clicks.push([point; 2])
                }
            }
            "--drag" => {
                let v = value()?;
                let all: Vec<f32> = v.split(',').filter_map(|n| n.parse().ok()).collect();
                let [a, b, c, d] = all[..] else {
                    return Err(format!("--drag expects X,Y,X,Y, got {v}"));
                };
                args.clicks.push([Point::new(a, b), Point::new(c, d)]);
            }
            "--window-buttons" => args.window_buttons = true,
            "--help" | "-h" => {
                return Err(
                    "usage: astra-tree [MODEL.astree | --example NAME] [--quality NAME] [--seed N]
       [--age 0.1..1.5] [--health 0..1] [--season NAME] [--snow 0..1]
       [--portraits FOLDER [--example NAME,NAME]]
       [--export OUT.glb|OUT.obj [--levels]]
       [--for godot|unity|unreal --export FILE_IN_ITS_PROJECT] [--frames N | --idle SECONDS]
       [--screenshot PATH [--size WxH] [--scale S] [--click X,Y]... [--drag X,Y,X,Y]...
       [--hover X,Y] [--window-buttons]]"
                        .into(),
                );
            }
            path if !path.starts_with('-') && args.file.is_none() => {
                args.file = Some(PathBuf::from(path));
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(args)
}

/// A number in a range.
fn share(text: String, (from, to): (f32, f32)) -> Result<f32, String> {
    let v = text.parse::<f32>().ok().filter(|v| (from..=to).contains(v));
    v.ok_or(format!("{text} is not between {from} and {to}"))
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(args) => args,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    if let Some(folder) = &args.portraits {
        return ended(portraits(&args, folder));
    }
    let result = model(&args).and_then(|model| match (&args.export, &args.screenshot) {
        (Some(path), _) => export(&args, &model, path),
        (_, Some(path)) => screenshot(&args, model, path),
        _ => windowed(&args, model),
    });
    ended(result)
}

fn ended(result: Result<(), String>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("astra-tree: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The model that the arguments ask for.
fn model(args: &Args) -> Result<Model, String> {
    let mut model = match (&args.file, &args.example) {
        (Some(path), _) => editor::read(path)?,
        (_, Some(name)) => {
            let example = EXAMPLES.iter().find(|e| e.name.eq_ignore_ascii_case(name));
            let names = || EXAMPLES.each_ref().map(|e| e.name).join(", ");
            let example = example
                .ok_or_else(|| format!("there is no example {name}, but there are {}", names()))?;
            (example.model)()
        }
        _ => (EXAMPLES[0].model)(),
    };
    if args.life != Life::default() {
        model.life = args.life;
    }
    if let Some(seed) = args.seed {
        model.seed = seed;
    }
    Ok(model)
}

/// The place of the quality in [`Quality::ALL`].
fn quality(args: &Args) -> usize {
    Quality::ALL
        .iter()
        .position(|q| *q == args.quality)
        .unwrap_or(0)
}

fn export(args: &Args, model: &Model, path: &std::path::Path) -> Result<(), String> {
    let ending = path.extension().map(|e| e.to_ascii_lowercase());
    if let Some(engine) = args.engine {
        if ending.as_ref().and_then(|e| e.to_str()) != Some(engine.ending()) {
            let (name, end) = (engine.name(), engine.ending());
            return Err(format!("plants for {name} end in .{end}"));
        }
        println!(
            "{}",
            export_to(model, args.quality, Export::For(engine), path)?
        );
        return Ok(());
    }
    let what = match ending.as_ref().and_then(|e| e.to_str()) {
        Some("glb") if args.levels => Export::Levels,
        Some("glb") => Export::Gltf,
        Some("obj") => Export::Obj,
        _ => return Err("--export expects a file that ends in .glb or .obj".into()),
    };
    println!("{}", export_to(model, args.quality, what, path)?);
    Ok(())
}

fn windowed(args: &Args, model: Model) -> Result<(), String> {
    let (frames, idle) = (args.frames, args.idle);
    let ui_scale = match std::env::var("ASTRA_UI_SCALE") {
        Ok(v) => {
            let parsed = v.parse::<f32>().unwrap_or(f32::NAN);
            let sanitized = UiScale::sanitize(parsed);
            if sanitized.corrected {
                eprintln!(
                    "ASTRA_UI_SCALE={v} is not in {}..={}; using {}",
                    UiScale::MIN,
                    UiScale::MAX,
                    sanitized.scale.get()
                );
            }
            sanitized.scale
        }
        Err(_) => UiScale::DEFAULT,
    };
    let options = AppOptions {
        window: WindowOptions {
            title: "Astra Tree".into(),
            size: Size::new(1440.0, 860.0),
            min_size: Some(Size::new(800.0, 500.0)),
            resizable: true,
            custom_title_bar: true,
        },
        ui_scale,
        background: background(),
        text_hinting: false,
        exit_after_frames: frames,
        exit_after: idle.map(std::time::Duration::from_secs_f64),
        theme: theme(),
    };
    let (file, quality) = (args.file.clone(), quality(args));
    let root = move || editor::root(model, file, (quality, None), false);
    let report = astra::run_ui(options, fonts, root).map_err(|e| e.to_string())?;
    println!("adapter: {}", report.adapter);
    println!(
        "frames presented: {}, input events: {}",
        report.frames, report.inputs
    );
    if idle.is_some()
        && let (Some(first), Some(last)) = (report.first_present, report.last_present)
    {
        println!("first presentation {first:.2?}, last presentation {last:.2?} after startup");
        for (step, at) in &report.startup {
            println!("  {:>7.1} ms  {step}", at.as_secs_f64() * 1000.);
        }
    }
    Ok(())
}

fn write_png(path: &Path, (width, height): (u32, u32), pixels: &[u8]) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut w| w.write_image_data(pixels))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Writes the pictures that the library shows. `tools/prepare_portraits.py` makes them small.
fn portraits(args: &Args, folder: &Path) -> Result<(), String> {
    const SIDE: (u32, u32) = (512, 512);
    let gpu = GpuContext::new_headless().map_err(|e| e.to_string())?;
    let mut renderer = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm);
    let wanted = |name: &str| {
        let chosen = args.example.as_ref();
        chosen.is_none_or(|all| all.split(',').any(|n| n.eq_ignore_ascii_case(name)))
    };
    for example in EXAMPLES.iter().filter(|e| wanted(e.name)) {
        let mut model = (example.model)();
        model.life = args.life;
        model.seed = args.seed.unwrap_or(model.seed);
        let mut ui = Ui::with_theme(fonts(), theme(), editor::portrait(model, quality(args), 1.));
        ui.set_size(Size::new(SIDE.0 as f32, SIDE.1 as f32));
        let (list, _) = ui.frame(std::time::Duration::ZERO);
        let (image, _) = renderer
            .render_to_image(&gpu, list, SIDE.0, SIDE.1, 1., background())
            .map_err(|e| e.to_string())?;
        let file = example.name.to_lowercase().replace([' ', '-'], "_");
        let path = folder.join(format!("{file}.png"));
        write_png(&path, SIDE, &image.pixels)?;
    }
    Ok(())
}

fn screenshot(args: &Args, model: Model, path: &Path) -> Result<(), String> {
    let ((width, height), scale, clicks) = (args.size, args.scale, &args.clicks);
    let gpu = GpuContext::new_headless().map_err(|e| e.to_string())?;
    let mut renderer = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8Unorm);
    let mut ui = Ui::with_theme(
        fonts(),
        theme(),
        // Waits for the plant instead of filling it in later.
        editor::root(model, args.file.clone(), (quality(args), args.look), true),
    );
    ui.set_size(Size::new(width as f32 / scale, height as f32 / scale));
    // The title bar as it is on Windows and Linux, which leave the buttons to it.
    ui.set_window_chrome(astra::WindowChrome {
        draws_buttons: args.window_buttons,
        ..Default::default()
    });
    ui.frame(std::time::Duration::ZERO);
    let mut click_frame = None;
    for &[from, to] in clicks {
        ui.handle_input(InputEvent::PointerMove(from));
        for pressed in [true, false] {
            ui.handle_input(InputEvent::PointerButton {
                button: PointerButton::Primary,
                pressed,
            });
            if pressed && from != to {
                // In an arc, as a hand moves.
                for i in 1..=32 {
                    let t = i as f32 / 32.;
                    let (by, rise) = (to - from, (t * std::f32::consts::PI).sin() * 0.12);
                    let x = from.x + by.x * t + by.y * rise;
                    let y = from.y + by.y * t - by.x.abs() * rise;
                    ui.handle_input(InputEvent::PointerMove(Point::new(x, y)));
                }
            }
        }
        let start = std::time::Instant::now();
        ui.frame(std::time::Duration::ZERO);
        click_frame = Some(start.elapsed().as_secs_f64());
    }
    if let Some(point) = args.hover {
        ui.handle_input(InputEvent::PointerMove(point));
        ui.frame(std::time::Duration::ZERO);
    }
    // Late enough for transitions to end, too early for tooltips or a blinking caret.
    let (list, _) = ui.frame(std::time::Duration::from_millis(450));
    if let Some(took) = click_frame {
        println!("frame after the last click: {:.2} ms", took * 1e3);
    }
    let (image, stats) = renderer
        .render_to_image(&gpu, list, width, height, scale, background())
        .map_err(|e| e.to_string())?;

    write_png(path, (image.width, image.height), &image.pixels)?;
    println!(
        "wrote {} ({}x{}, {} shapes and glyphs, {} draw call) on {}",
        path.display(),
        image.width,
        image.height,
        stats.instances,
        stats.draw_calls,
        gpu.adapter_summary()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use astra::ui::Role;
    use astra::{AccessAction, AccessRequest};

    fn check(ui: &Ui, page: &str, unnamed: &mut Vec<String>) {
        let tree = ui.access_tree();
        assert!(tree.nodes.len() > 20, "{page}: {}", tree.nodes.len());
        let mut ids: Vec<u64> = tree.nodes.iter().map(|n| n.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), tree.nodes.len(), "{page}");
        for n in &tree.nodes {
            // A tab strip is known by its open tab.
            let control = n.focusable && n.role != Role::TabList
                || matches!(n.role, Role::Button | Role::MenuItem);
            if control && n.label.is_none() {
                unnamed.push(format!("{page}: {:?} {:?}", n.role, n.value));
            }
        }
    }

    /// Every control has a name for assistive technology and is listed once.
    #[test]
    fn every_control_has_a_name() {
        let mut unnamed = Vec::new();
        let mut ui = Ui::with_theme(
            fonts(),
            theme(),
            editor::root((EXAMPLES[3].model)(), None, (1, None), true),
        );
        ui.set_size(Size::new(1440.0, 860.0));
        ui.frame(std::time::Duration::ZERO);
        check(&ui, "", &mut unnamed);
        // Every page behind a tab too.
        let tabs = ui.access_tree().nodes;
        for tab in tabs.iter().filter(|n| n.role == Role::Tab) {
            assert!(ui.access(AccessRequest {
                target: tab.id,
                action: AccessAction::Press,
            }));
            ui.frame(std::time::Duration::from_secs(1));
            let page = tab.label.as_deref().unwrap_or_default();
            check(&ui, page, &mut unnamed);
        }
        assert!(unnamed.is_empty(), "{unnamed:#?}");
    }
}
