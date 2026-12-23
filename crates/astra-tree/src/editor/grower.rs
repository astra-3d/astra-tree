//! Grows plants and paints pictures of nodes on threads of their own, so that the window never
//! waits for them.
use std::sync::mpsc;
use std::time::{Duration, Instant};
use tree_grow::{Limits, grow};
use tree_mesh::{Mesh, Preview, Quality, mesh, previews};
use tree_model::material::{Material, MaterialId};
use tree_model::{Generator, Model};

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
    let mut counts = vec![0; job.model.lived().generators().len()];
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

/// Everything that the pictures of a material depend on.
#[derive(Clone, PartialEq)]
pub struct Sketch {
    /// Who wears it.
    pub on: Generator,
    pub id: MaterialId,
    pub material: Material,
}
/// What each node makes, with the material they belong to.
pub type Sketches = (MaterialId, Vec<Preview>);

/// Paints the pictures of a material on this thread.
pub fn sketch(job: &Sketch) -> Sketches {
    (job.id, previews(&job.on, &job.material))
}

/// A thread that works on one thing at a time, for as long as this is held.
pub struct Worker<J, R> {
    jobs: mpsc::Sender<(u64, J)>,
    results: mpsc::Receiver<(u64, R)>,
    serial: u64,
    sent: Option<J>,
    /// The number of the last job, until its result is here.
    waiting: Option<u64>,
}
impl<J: Clone + PartialEq + Send + 'static, R: Send + 'static> Worker<J, R> {
    pub fn start(work: fn(&J) -> R) -> Self {
        let (jobs, inbox) = mpsc::channel::<(u64, J)>();
        let (outbox, results) = mpsc::channel();
        std::thread::spawn(move || {
            while let Ok(mut next) = inbox.recv() {
                // Only the newest request matters.
                while let Ok(newer) = inbox.try_recv() {
                    next = newer;
                }
                if outbox.send((next.0, work(&next.1))).is_err() {
                    return;
                }
            }
        });
        Self {
            jobs,
            results,
            serial: 0,
            sent: None,
            waiting: None,
        }
    }
    /// Asks for something, unless it is what was asked for last.
    pub fn send(&mut self, job: J) {
        if self.sent.as_ref() == Some(&job) {
            return;
        }
        self.serial += 1;
        // The thread ends only with this.
        let _ = self.jobs.send((self.serial, job.clone()));
        self.waiting = Some(self.serial);
        self.sent = Some(job);
    }
    pub fn is_busy(&self) -> bool {
        self.waiting.is_some()
    }
    /// The next result, if there is one. With `patient` it waits for it.
    pub fn next(&mut self, patient: bool) -> Option<R> {
        let serial = self.waiting?;
        let (number, result) = if patient {
            self.results.recv().ok()?
        } else {
            self.results.try_recv().ok()?
        };
        if number == serial {
            self.waiting = None;
        }
        Some(result)
    }
}
