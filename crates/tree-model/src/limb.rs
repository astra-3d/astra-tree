use serde::{Deserialize, Serialize};

/// A branch that someone drew, in place of one that grows by chance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limb {
    /// Which of those before it in the same generator it grows on. Without one, it grows on the
    /// parent of the generator.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<u16>,
    /// Where it goes, from base to tip: x, y up, z and the radius there, in metres.
    pub points: Vec<[f32; 4]>,
}

/// More limbs than anyone draws.
pub const MAX_LIMBS: usize = 256;
/// More points than anyone places on one.
const MAX_POINTS: usize = 64;

impl Limb {
    /// Whether all of them can be grown.
    pub(crate) fn check(all: &[Self]) -> Result<(), &'static str> {
        if all.len() > MAX_LIMBS {
            return Err("there are too many drawn limbs");
        }
        for (i, limb) in all.iter().enumerate() {
            if limb.on.is_some_and(|on| usize::from(on) >= i) {
                return Err("a drawn limb grows on one that is not before it");
            }
            if !(2..=MAX_POINTS).contains(&limb.points.len()) {
                return Err("a drawn limb has too few or too many points");
            }
            let inside = |p: &[f32; 4]| {
                p[..3].iter().all(|v| v.abs() <= 200.) && (1e-4..=10.).contains(&p[3])
            };
            if !limb.points.iter().all(inside) {
                return Err("a drawn limb is out of reach");
            }
            let apart = |w: &[[f32; 4]]| (0..3).any(|i| (w[0][i] - w[1][i]).abs() > 1e-3);
            if !limb.points.windows(2).all(apart) {
                return Err("two points of a drawn limb are at the same place");
            }
        }
        Ok(())
    }
}
