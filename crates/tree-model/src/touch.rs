use serde::{Deserialize, Serialize};

/// What a brush changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    /// How many parts there are. An amount of -1 leaves nothing, and 1 adds as many as there
    /// were.
    #[default]
    Density,
    /// Their colour: red, green and blue in sRGB. An amount of 1 covers it, and -1 brings back
    /// what was there.
    Color([u8; 3]),
    /// Their size. An amount of 1 doubles it, and -1 halves it.
    Size,
    /// The way they grow, turned as the branch is. An amount of 1 turns them all that way, and
    /// -1 lets them go back.
    Comb([f32; 3]),
}
impl Effect {
    fn is_like(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
    fn is_density(&self) -> bool {
        *self == Self::Density
    }
}

/// A dab of a brush: around a place on the plant, it changes the parts of a generator.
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
    /// What it changes.
    #[serde(default, skip_serializing_if = "Effect::is_density")]
    pub effect: Effect,
    /// How much of that it does in the middle, from -1 to 1. See [`Effect`].
    pub amount: f32,
}

/// More dabs than anyone needs on one generator.
pub const MAX_TOUCHES: usize = 4096;

impl Touch {
    /// The most that a dab for density adds.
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
                && (-1. ..=t.most()).contains(&t.amount)
                && match t.effect {
                    Effect::Comb(way) => way.iter().all(|v| v.abs() <= 1.01),
                    _ => true,
                }
        };
        if !all.iter().all(fine) {
            return Err("a dab of the brush is out of reach");
        }
        Ok(())
    }

    fn most(&self) -> f32 {
        if self.effect.is_density() {
            Self::MOST
        } else {
            1.
        }
    }
    /// Whether it is close enough to another one to be one with it.
    fn is_at(&self, new: &Self) -> bool {
        let gap: f32 = (0..3).map(|i| (self.at[i] - new.at[i]).powi(2)).sum();
        let wide = self.radius.max(new.radius);
        // Along the branch it is not known how far apart they are, so only the same place.
        self.on == new.on
            && (self.place - new.place).abs() < 1e-3
            && gap.sqrt() < wide * 0.25
            && (self.radius - new.radius).abs() < wide * 0.25
    }

    /// Adds a dab after the others, or strengthens a recent one at nearly the same place.
    pub fn add(all: &mut Vec<Self>, new: Self) {
        for old in all.iter_mut().rev() {
            // The order matters only among those that change the same.
            if !old.effect.is_like(&new.effect) {
                continue;
            }
            if (old.amount < 0.) != (new.amount < 0.) || old.effect != new.effect {
                break;
            }
            if old.is_at(&new) {
                old.amount = match new.effect {
                    _ if new.amount < 0. => (1. + old.amount) * (1. + new.amount) - 1.,
                    Effect::Color(_) | Effect::Comb(_) => {
                        1. - (1. - old.amount) * (1. - new.amount)
                    }
                    _ => (old.amount + new.amount).min(new.most()),
                };
                return;
            }
        }
        all.push(new);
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
            effect: Effect::Density,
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

    #[test]
    fn colours_cover_each_other_in_order() {
        let dab = |effect, amount| Touch {
            on: None,
            place: 0.,
            at: [0.; 3],
            radius: 1.,
            effect,
            amount,
        };
        let (red, blue) = (Effect::Color([255, 0, 0]), Effect::Color([0, 0, 255]));
        let mut all = Vec::new();
        for effect in [red, Effect::Density, red, blue, red, Effect::Size] {
            Touch::add(&mut all, dab(effect, 0.5));
        }
        let kinds: Vec<_> = all.iter().map(|t| (t.effect, t.amount)).collect();
        let half = |effect| (effect, 0.5);
        assert_eq!(
            kinds,
            [
                (red, 0.75),
                half(Effect::Density),
                half(blue),
                half(red),
                half(Effect::Size)
            ]
        );
        assert!(Touch::check(&[dab(Effect::Size, 2.)]).is_err());
        assert!(Touch::check(&[dab(Effect::Comb([5., 0., 0.]), 1.)]).is_err());
        let text = serde_json::to_string(&all).unwrap();
        assert_eq!(serde_json::from_str::<Vec<Touch>>(&text).unwrap(), all);
    }
}
