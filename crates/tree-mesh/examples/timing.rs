//! How long the examples take to grow and to mesh, and the pictures of their materials: the median of five runs.
//!
//! `cargo run --release -p tree-mesh --example timing [NAME]`
use std::time::Instant;
use tree_grow::{Limits, grow};
use tree_mesh::{Quality, mesh, previews};
use tree_model::examples::EXAMPLES;

fn median<T>(mut run: impl FnMut() -> T) -> (f64, T) {
    let mut times = Vec::new();
    let mut last = None;
    for _ in 0..5 {
        let start = Instant::now();
        last = Some(run());
        times.push(start.elapsed().as_secs_f64() * 1000.);
    }
    times.sort_by(f64::total_cmp);
    (times[2], last.expect("ran five times"))
}

fn main() {
    println!("plant           parts   grow ms  quality     triangles  mesh ms");
    let only = std::env::args().nth(1);
    let wanted = |name: &str| only.as_ref().is_none_or(|o| o == name);
    for example in EXAMPLES.iter().filter(|e| wanted(e.name)) {
        let model = (example.model)();
        let (time, plant) = median(|| grow(&model, Limits::default()));
        let head = format!("{:14}{:7} {time:9.1}", example.name, plant.parts.len());
        for (i, quality) in Quality::ALL.into_iter().enumerate().rev() {
            let (time, mesh) = median(|| mesh(&model, &plant, quality));
            let start = if i == 4 { &*head } else { "" };
            let triangles = mesh.triangles();
            println!("{start:31}  {:10}{triangles:11} {time:8.1}", quality.name());
        }
        for m in model.materials() {
            let mut all = model.generators().iter();
            if let Some(g) = all.find(|g| g.material == Some(m.id())) {
                let (time, _) = median(|| previews(g, m));
                println!("{:33}pictures of {:14} {time:13.1}", "", m.name);
            }
        }
    }
}
