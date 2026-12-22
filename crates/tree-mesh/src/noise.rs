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
