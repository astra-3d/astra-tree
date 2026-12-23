use serde::{Deserialize, Serialize};

/// A branch that someone drew, in place of one that grows by chance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limb {
    /// Which of those before it in the same generator it grows on. Without one, it grows on the
    /// parent of the generator.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<u16>,
    /// Its number among what grows on the same parent, by which chance knows it. It keeps the
    /// twigs of a limb the same when others appear or disappear. Without one, its place in the
    /// list is taken.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<u32>,
    /// How far it is turned around itself with everything on it, in radians.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub roll: f32,
    /// Where it goes, from base to tip: x, y up, z and the radius there, in metres.
    pub points: Vec<[f32; 4]>,
}

fn is_zero(v: &f32) -> bool {
    *v == 0.
}
/// More limbs than anyone draws.
pub const MAX_LIMBS: usize = 256;
/// More points than anyone places on one.
const MAX_POINTS: usize = 64;

impl Limb {
    /// Whether all of them can be grown.
    ///
    /// # Errors
    ///
    /// What is wrong with them.
    pub fn check(all: &[Self]) -> Result<(), &'static str> {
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
            if !(-7. ..=7.).contains(&limb.roll) {
                return Err("a drawn limb is turned too far");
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

    /// Takes one away, with everything drawn on it.
    pub fn remove(all: &mut Vec<Self>, at: usize) {
        let mut left: Vec<Option<u16>> = Vec::with_capacity(all.len());
        let mut kept = 0;
        for (i, limb) in all.iter().enumerate() {
            let gone = i == at || limb.on.is_some_and(|on| left[usize::from(on)].is_none());
            left.push((!gone).then_some(kept));
            kept += u16::from(!gone);
        }
        let mut i = 0;
        all.retain_mut(|limb| {
            i += 1;
            // The others keep their twigs, although they move up in the list.
            if limb.on.is_none() {
                limb.number.get_or_insert(i as u32 - 1);
            }
            limb.on = limb.on.and_then(|on| left[usize::from(on)]);
            left[i - 1].is_some()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_grows_on_a_limb_goes_with_it() {
        let limb = |number, on| Limb {
            on,
            number: Some(number),
            roll: 0.,
            points: vec![[0., 0., 0., 0.1], [0., 1., 0., 0.1]],
        };
        let mut all = vec![
            limb(0, None),
            limb(1, None),
            limb(2, Some(0)),
            limb(3, Some(1)),
            limb(4, Some(2)),
            limb(5, Some(3)),
        ];
        Limb::remove(&mut all, 0);
        assert_eq!(all, [limb(1, None), limb(3, Some(0)), limb(5, Some(1))]);
        Limb::check(&all).unwrap();
        Limb::remove(&mut all, 2);
        assert_eq!(all.len(), 2);
    }
}
