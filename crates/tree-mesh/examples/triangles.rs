//! What the examples cost at each quality, and which generators take it.
//!
//!     cargo run --release -p tree-mesh --example triangles -- [NAME,NAME] [HEALTH]
//!
//! Without names it lists all. Health is from 0 to 1, 1 if it is left out.
use tree_grow::{Limits, grow};
use tree_mesh::{Quality, mesh};
use tree_model::examples::EXAMPLES;

fn main() {
    let names = std::env::args().nth(1).unwrap_or_default();
    let health = std::env::args().nth(2).and_then(|h| h.parse().ok());
    let health: f32 = health.unwrap_or(1.);
    let wanted = |n: &str| names.is_empty() || names.split(',').any(|w| w == n);
    let all: Vec<_> = EXAMPLES.iter().filter(|e| wanted(e.name)).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                let one = || next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                while let Some(e) = all.get(one()) {
                    print!("{}", costs(e, health, !names.is_empty()));
                }
            });
        }
    });
}

fn costs(e: &tree_model::examples::Example, health: f32, each: bool) -> String {
    let mut out = String::new();
    let mut model = (e.model)();
    model.life.health = health;
    let plant = grow(&model, Limits::default());
    let levels = Quality::LEVELS.map(|q| mesh(&model, &plant, q));
    let counts = levels.each_ref().map(|m| m.triangles().to_string());
    out += &format!("{:<16} {}\n", e.name, counts.join(" / "));
    if !each {
        return out;
    }
    for (i, g) in model.generators().iter().enumerate() {
        let of = |m: &tree_mesh::Mesh| -> usize {
            let own = m.sections.iter().filter(|s| s.generator == i as u32);
            own.map(|s| s.indices.len() / 3).sum()
        };
        let parts = plant
            .parts
            .iter()
            .filter(|p| p.generator == i as u32)
            .count();
        let own = levels.each_ref().map(|m| of(m).to_string());
        out += &format!(
            "    {:<16} {:>6} parts  {}\n",
            g.name,
            parts,
            own.join(" / ")
        );
    }
    out
}
