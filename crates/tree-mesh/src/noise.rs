//! Smooth random numbers in space.
use tree_grow::Vec3;
use tree_grow::chance::signed;

/// Smooth random numbers from -1 to 1 in space, with a new value at every whole number.
pub fn noise(key: u64, at: Vec3) -> f32 {
    let cell = at.floor();
    let t = at - cell;
    let t = t * t * (Vec3::splat(3.) - 2. * t);
    let corner = |x: f32, y: f32, z: f32| {
        let part = |v: f32| (v as i64 as u64) & 0xFFFF;
        let c = cell + Vec3::new(x, y, z);
        signed(key, part(c.x) | part(c.y) << 16 | part(c.z) << 32)
    };
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let plane = |z: f32| {
        mix(
            mix(corner(0., 0., z), corner(1., 0., z), t.x),
            mix(corner(0., 1., z), corner(1., 1., z), t.x),
            t.y,
        )
    };
    mix(plane(0.), plane(1.), t.z)
}

/// The same as [`noise`] with other numbers, several times as fast. For what is worked out many
/// times for every pixel.
#[inline]
pub fn quick(key: u64, at: Vec3) -> f32 {
    let whole = |v: f32| {
        let i = v as i32;
        i - i32::from(i as f32 > v)
    };
    let cell = [whole(at.x), whole(at.y), whole(at.z)];
    let t = at - Vec3::new(cell[0] as f32, cell[1] as f32, cell[2] as f32);
    let t = t * t * (Vec3::splat(3.) - 2. * t);
    let seed = ((key ^ (key >> 32)) as u32).wrapping_mul(0x9E37_79B1);
    let [x, y, z] = cell.map(|v| v as u32);
    // All eight corners side by side, for the processor to work on together.
    let v: [f32; 8] = std::array::from_fn(|i| {
        let i = i as u32;
        let mut h = seed
            ^ x.wrapping_add(i & 1).wrapping_mul(0x8DA6_B343)
            ^ y.wrapping_add(i >> 1 & 1).wrapping_mul(0xD816_3841)
            ^ z.wrapping_add(i >> 2).wrapping_mul(0xCB1A_B31F);
        h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
        h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
        h ^= h >> 15;
        (h >> 8) as f32 / (1 << 23) as f32 - 1.
    });
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let plane = |i: usize| mix(mix(v[i], v[i + 1], t.x), mix(v[i + 2], v[i + 3], t.x), t.y);
    mix(plane(0), plane(4), t.z)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_noise_is_smooth_and_even() {
        let at = |i: i32| Vec3::new(i as f32 * 0.37 - 900., i as f32 * 0.71, i as f32 * -0.53);
        let all: Vec<f32> = (0..20_000).map(|i| quick(5, at(i))).collect();
        assert!(all.iter().all(|v| v.abs() <= 1.));
        let mean = all.iter().sum::<f32>() / all.len() as f32;
        assert!(mean.abs() < 0.02, "{mean}");
        assert!(all.iter().any(|v| *v > 0.7) && all.iter().any(|v| *v < -0.7));
        for i in 0..2000 {
            let step = quick(5, at(i) + Vec3::splat(1e-3)) - quick(5, at(i));
            assert!(step.abs() < 0.02, "{step}");
            // Another key has nothing to do with it.
            assert!(quick(5, at(i)) != quick(4, at(i)));
        }
    }
}
