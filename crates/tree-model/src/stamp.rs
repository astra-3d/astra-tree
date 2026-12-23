use serde::{Deserialize, Serialize};

/// A part that someone put on a certain place of a branch.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stamp {
    /// The branch it is on, by its key in the grown plant.
    pub on: u64,
    /// Its number among those of its generator, by which chance knows it.
    pub number: u32,
    /// Where along that branch, from 0 at its base to 1.
    pub place: f32,
    /// Where around it, in radians.
    pub around: f32,
    /// Its width in metres. That of a branch at its base.
    pub size: f32,
}

/// More than anyone puts on one kind of branch.
pub const MAX_STAMPS: usize = 1024;

impl Stamp {
    /// Whether all of them can be grown.
    ///
    /// # Errors
    ///
    /// What is wrong with them.
    pub fn check(all: &[Self]) -> Result<(), &'static str> {
        if all.len() > MAX_STAMPS {
            return Err("there are too many stamps");
        }
        let fine = |s: &Self| {
            (0. ..=1.).contains(&s.place) && s.around.abs() <= 10. && (1e-4..=20.).contains(&s.size)
        };
        if !all.iter().all(fine) {
            return Err("a stamp is out of reach");
        }
        Ok(())
    }
}
