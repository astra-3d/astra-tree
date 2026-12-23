use serde::{Deserialize, Serialize};

/// A dab of a brush: around a place on the plant, more or fewer parts of a generator grow.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Touch {
    /// The branch that it moves with, by its key in the grown plant. Without one, it stays
    /// where it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<u64>,
    /// Where along that branch, from 0 at its base to 1.
    #[serde(default)]
    pub place: f32,
    /// How far from there the middle is, in metres, turned as the branch is.
    pub at: [f32; 3],
    /// How far it reaches, in metres.
    pub radius: f32,
    /// In the middle, -1 leaves nothing, and 1 adds as much as there was.
    pub amount: f32,
}

/// More dabs than anyone needs on one generator.
pub const MAX_TOUCHES: usize = 1024;

impl Touch {
    /// The most that one dab adds.
    pub const MOST: f32 = 3.;

    /// Whether all of them can be used.
    ///
    /// # Errors
    ///
    /// What is wrong with them.
    pub fn check(all: &[Self]) -> Result<(), &'static str> {
        if all.len() > MAX_TOUCHES {
            return Err("the brush was used too often. Reset it, or use a larger one");
        }
        let fine = |t: &Self| {
            (0. ..=1.).contains(&t.place)
                && t.at.iter().all(|v| v.abs() <= 200.)
                && (1e-3..=100.).contains(&t.radius)
                && (-1. ..=Self::MOST).contains(&t.amount)
        };
        if !all.iter().all(fine) {
            return Err("a dab of the brush is out of reach");
        }
        Ok(())
    }

    /// Adds a dab after the others, or strengthens a recent one at nearly the same place.
    pub fn add(all: &mut Vec<Self>, new: Self) {
        let same = |t: &&mut Self| (t.amount < 0.) == (new.amount < 0.);
        // An older one with the other sign in between must keep its turn.
        let recent = all.iter_mut().rev().take_while(same);
        let near = |t: &Self| {
            let gap: f32 = (0..3).map(|i| (t.at[i] - new.at[i]).powi(2)).sum();
            let wide = t.radius.max(new.radius);
            // Along the branch it is not known how far apart they are, so only the same place.
            t.on == new.on
                && (t.place - new.place).abs() < 1e-3
                && gap.sqrt() < wide * 0.25
                && (t.radius - new.radius).abs() < wide * 0.25
        };
        if let Some(old) = { recent }.find(|t| near(t)) {
            old.amount = if new.amount < 0. {
                (1. + old.amount) * (1. + new.amount) - 1.
            } else {
                (old.amount + new.amount).min(Self::MOST)
            };
        } else {
            all.push(new);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dabs_at_one_place_add_up() {
        let dab = |x, amount| Touch {
            on: Some(7),
            place: 0.5,
            at: [x, 0., 0.],
            radius: 1.,
            amount,
        };
        let mut all = Vec::new();
        for (x, amount) in [(0., -0.5), (0.1, -0.5), (0.9, -0.5)] {
            Touch::add(&mut all, dab(x, amount));
        }
        assert_eq!(all, [dab(0., -0.75), dab(0.9, -0.5)]);
        for _ in 0..9 {
            Touch::add(&mut all, dab(0., 0.5));
        }
        assert_eq!(all[2..], [dab(0., Touch::MOST)]);
        // What is taken away now comes after what was added.
        Touch::add(&mut all, dab(0., -0.5));
        assert_eq!(all.len(), 4);
        Touch::check(&all).unwrap();
        assert!(Touch::check(&[dab(f32::NAN, 1.)]).is_err());
        assert!(Touch::check(&[dab(0., -2.)]).is_err());
        assert!(Touch::check(&vec![dab(0., 1.); MAX_TOUCHES + 1]).is_err());
    }
}
