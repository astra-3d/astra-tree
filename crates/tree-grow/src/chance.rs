//! Random numbers that are looked up instead of drawn one after the other.

/// Mixes the bits of a number (the finaliser of SplitMix64).
#[inline]
const fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The key of something that belongs to `key`.
#[inline]
pub const fn child(key: u64, part: u64) -> u64 {
    mix(key ^ mix(part.wrapping_add(0x9E37_79B9_7F4A_7C15)))
}

/// A number for a name, such as that of a property (FNV-1a).
pub const fn salt(name: &str) -> u64 {
    let bytes = name.as_bytes();
    let mut hash = 0xCBF2_9CE4_8422_2325_u64;
    let mut i = 0;
    while i < bytes.len() {
        hash = (hash ^ bytes[i] as u64).wrapping_mul(0x0100_0000_01B3);
        i += 1;
    }
    hash
}

/// The random number from 0 to below 1 that `key` has for `salt`.
#[inline]
pub fn share(key: u64, salt: u64) -> f32 {
    // 24 bits are what an `f32` holds exactly.
    (child(key, salt) >> 40) as f32 / (1u32 << 24) as f32
}

/// The same from -1 to below 1.
#[inline]
pub fn signed(key: u64, salt: u64) -> f32 {
    share(key, salt) * 2. - 1.
}

/// A smooth random function from -1 to 1 that has a new value at every whole number.
pub fn wander(key: u64, salt: u64, x: f32) -> f32 {
    let cell = libm::floorf(x);
    let t = x - cell;
    let at = |i: f32| signed(key, salt.wrapping_add(i as i64 as u64));
    let (a, b) = (at(cell), at(cell + 1.));
    a + (b - a) * t * t * (3. - 2. * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_spread_evenly() {
        let salt = salt("length");
        let mut tenths = [0; 10];
        for key in 0..100_000 {
            tenths[(share(key, salt) * 10.) as usize] += 1;
        }
        assert!(
            tenths.iter().all(|n| (9_500..10_500).contains(n)),
            "{tenths:?}"
        );
    }

    #[test]
    fn properties_do_not_follow_each_other() {
        let (a, b) = (salt("length"), salt("radius"));
        let n = 50_000;
        let sum: f32 = (0..n).map(|k| signed(k, a) * signed(k, b)).sum();
        assert!((sum / n as f32).abs() < 0.01);
    }
}
