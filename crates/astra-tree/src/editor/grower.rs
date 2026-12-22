//! Grows plants on a thread of its own, so that the window never waits for one.
use std::sync::mpsc;
use std::time::{Duration, Instant};
use tree_grow::{Limits, grow};
use tree_mesh::{Mesh, Quality, mesh};
use tree_model::Model;

/// What to grow.
#[derive(Clone, PartialEq)]
pub struct Job {
    pub model: Model,
    pub quality: Quality,
}

/// A plant that is ready to be shown.
pub struct Grown {
    pub mesh: Mesh,
    /// How many parts each generator made, by its place in the model.
    pub counts: Vec<usize>,
    /// Parts are missing, as there would have been too many.
    pub cut: bool,
    pub took: Duration,
}

/// Grows a plant on this thread.
pub fn once(job: &Job) -> Grown {
    let start = Instant::now();
    let plant = grow(&job.model, Limits::default());
    let mesh = mesh(&job.model, &plant, job.quality);
    let mut counts = vec![0; job.model.generators().len()];
    for part in &plant.parts {
        counts[part.generator as usize] += 1;
    }
    Grown {
        mesh,
        counts,
        cut: plant.cut,
        took: start.elapsed(),
    }
}

/// The thread, for as long as this is held.
pub struct Grower {
    jobs: mpsc::Sender<(u64, Job)>,
    pub results: mpsc::Receiver<(u64, Grown)>,
    serial: u64,
}
impl Grower {
    pub fn start() -> Self {
        let (jobs, inbox) = mpsc::channel::<(u64, Job)>();
        let (outbox, results) = mpsc::channel();
        std::thread::spawn(move || {
            while let Ok(mut next) = inbox.recv() {
                // Only the newest request matters.
                while let Ok(newer) = inbox.try_recv() {
                    next = newer;
                }
                if outbox.send((next.0, once(&next.1))).is_err() {
                    return;
                }
            }
        });
        Self {
            jobs,
            results,
            serial: 0,
        }
    }
    /// Asks for a plant and returns the number that its result will have.
    pub fn send(&mut self, job: Job) -> u64 {
        self.serial += 1;
        // The thread ends only with this.
        let _ = self.jobs.send((self.serial, job));
        self.serial
    }
}
