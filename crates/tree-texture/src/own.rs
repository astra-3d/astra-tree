//! Pictures that people bring along. They are untrusted, so sizes are checked before memory
//! is taken, and whatever is wrong with them becomes a sentence.
use crate::{LEAVES, SIZE, Source, Texture};
use std::sync::OnceLock;
use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions};

/// The most pixels of a picture that is read, enough for the camera of a phone.
const MOST: usize = 50_000_000;
/// The longest side of a picture that is read.
const LONGEST: usize = 16_384;
/// Pixels that stay free around a leaf.
const MARGIN: usize = 10;
/// What counts as empty and as full, of 255.
const EMPTY: u8 = 24;
const FULL: u8 = 200;

/// Pixels in rows from the top.
struct Raw {
    wide: usize,
    tall: usize,
    pixels: Vec<[u8; 4]>,
}

fn allowed(wide: usize, tall: usize, longest: usize) -> Result<(), String> {
    if wide == 0 || tall == 0 {
        return Err("the picture is empty".into());
    }
    if wide > longest || tall > longest || wide * tall > MOST {
        return Err("the picture is too large: 50 megapixels are the most".into());
    }
    Ok(())
}

fn decode_png(file: &[u8], longest: usize) -> Result<Raw, String> {
    let wrong = |_| "the picture is damaged".to_string();
    let limits = png::Limits { bytes: 64 << 20 };
    let mut decoder = png::Decoder::new_with_limits(std::io::Cursor::new(file), limits);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(wrong)?;
    let (wide, tall) = reader.info().size();
    let (wide, tall) = (wide as usize, tall as usize);
    allowed(wide, tall, longest)?;
    let size = reader.output_buffer_size();
    let mut data = vec![0; size.ok_or("the picture is too large")?];
    let info = reader.next_frame(&mut data).map_err(wrong)?;
    let data = &data[..info.buffer_size()];
    let pixels: Vec<[u8; 4]> = match info.color_type {
        png::ColorType::Grayscale => data.iter().map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::GrayscaleAlpha => {
            let all = data.as_chunks::<2>().0.iter();
            all.map(|&[g, a]| [g, g, g, a]).collect()
        }
        png::ColorType::Rgb => {
            let all = data.as_chunks::<3>().0.iter();
            all.map(|&[r, g, b]| [r, g, b, 255]).collect()
        }
        png::ColorType::Rgba => data.as_chunks::<4>().0.to_vec(),
        png::ColorType::Indexed => return Err("the picture is damaged".into()),
    };
    if pixels.len() != wide * tall {
        return Err("the picture is damaged".into());
    }
    Ok(Raw { wide, tall, pixels })
}

fn decode_jpeg(file: &[u8]) -> Result<Raw, String> {
    let wrong = |_| "the picture is damaged".to_string();
    let options = DecoderOptions::default()
        .jpeg_set_out_colorspace(ColorSpace::RGBA)
        .set_max_width(LONGEST)
        .set_max_height(LONGEST);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(file), options);
    decoder.decode_headers().map_err(wrong)?;
    let info = decoder.info().ok_or("the picture is damaged")?;
    let (wide, tall) = (usize::from(info.width), usize::from(info.height));
    allowed(wide, tall, LONGEST)?;
    let turned = decoder.exif().and_then(|e| orientation(e)).unwrap_or(1);
    let data = decoder.decode().map_err(wrong)?;
    let pixels = data.as_chunks::<4>().0.to_vec();
    if pixels.len() != wide * tall {
        return Err("the picture is damaged".into());
    }
    Ok(upright(Raw { wide, tall, pixels }, turned))
}

/// How the camera was held, from 1 to 8, as phones write it into their photos.
fn orientation(exif: &[u8]) -> Option<u16> {
    let start = (0..exif.len().min(16))
        .find(|&i| exif[i..].starts_with(b"II*\0") || exif[i..].starts_with(b"MM\0*"))?;
    let tiff = &exif[start..];
    let little = tiff[0] == b'I';
    let short = |at: usize| {
        let b: [u8; 2] = tiff.get(at..at.checked_add(2)?)?.try_into().ok()?;
        Some(if little {
            u16::from_le_bytes(b)
        } else {
            u16::from_be_bytes(b)
        })
    };
    let long = |at: usize| {
        let (a, b) = (u32::from(short(at)?), u32::from(short(at + 2)?));
        Some(if little { b << 16 | a } else { a << 16 | b })
    };
    let first = long(4)? as usize;
    let count = usize::from(short(first)?);
    (0..count)
        .map(|i| first + 2 + i * 12)
        .find(|&at| short(at) == Some(0x0112))
        .and_then(|at| short(at + 8))
}
fn upright(raw: Raw, turned: u16) -> Raw {
    let (w, h) = (raw.wide, raw.tall);
    let (wide, tall) = if (5..=8).contains(&turned) {
        (h, w)
    } else {
        (w, h)
    };
    if !(2..=8).contains(&turned) {
        return raw;
    }
    let from = |x: usize, y: usize| match turned {
        2 => (w - 1 - x, y),
        3 => (w - 1 - x, h - 1 - y),
        4 => (x, h - 1 - y),
        5 => (y, x),
        6 => (y, h - 1 - x),
        7 => (w - 1 - y, h - 1 - x),
        _ => (w - 1 - y, x),
    };
    let pixels = (0..wide * tall)
        .map(|i| from(i % wide, i / wide))
        .map(|(x, y)| raw.pixels[y * w + x])
        .collect();
    Raw { wide, tall, pixels }
}

/// Light from sRGB. Not the function of the system, which differs between systems.
fn table() -> [f32; 256] {
    std::array::from_fn(|i| {
        let v = i as f32 / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            libm::powf((v + 0.055) / 1.055, 2.4)
        }
    })
}
fn byte(light: f32) -> u8 {
    let v = if light <= 0.003_130_8 {
        light * 12.92
    } else {
        1.055 * libm::powf(light, 1. / 2.4) - 0.055
    };
    (v.clamp(0., 1.) * 255. + 0.5) as u8
}

impl Raw {
    /// The part of a picture that a leaf takes.
    fn cropped(self) -> Self {
        let (mut low, mut high) = ([usize::MAX; 2], [0; 2]);
        for (i, _) in self.pixels.iter().enumerate().filter(|p| p.1[3] >= EMPTY) {
            let at = [i % self.wide, i / self.wide];
            (0..2).for_each(|k| low[k] = low[k].min(at[k]));
            (0..2).for_each(|k| high[k] = high[k].max(at[k] + 1));
        }
        if low[0] >= high[0] {
            return self;
        }
        let rows = self.pixels.chunks(self.wide).take(high[1]).skip(low[1]);
        Self {
            wide: high[0] - low[0],
            tall: high[1] - low[1],
            pixels: rows.flat_map(|r| &r[low[0]..high[0]]).copied().collect(),
        }
    }

    /// The same in another size. Every pixel becomes the mean of what it covers.
    fn sized(&self, wide: usize, tall: usize) -> Self {
        // The pixels under each new one, with how much of each.
        let under = |from: usize, to: usize| -> Vec<Vec<(usize, f32)>> {
            let step = from as f32 / to as f32;
            (0..to)
                .map(|i| {
                    let (a, b) = (i as f32 * step, (i + 1) as f32 * step);
                    (a as usize..(b.ceil() as usize).min(from))
                        .map(|k| (k, (k as f32 + 1.).min(b) - (k as f32).max(a)))
                        .filter(|k| k.1 > 0.)
                        .collect()
                })
                .collect()
        };
        let light = table();
        let (columns, rows) = (under(self.wide, wide), under(self.tall, tall));
        let narrow = |y: usize| -> Vec<[f32; 4]> {
            let row = &self.pixels[y * self.wide..][..self.wide];
            let mean = |all: &Vec<(usize, f32)>| {
                let mut sum = [0.; 4];
                for &(x, share) in all {
                    let p = row[x];
                    let weight = share * f32::from(p[3]) / 255.;
                    (0..3).for_each(|c| sum[c] += light[usize::from(p[c])] * weight);
                    sum[3] += weight;
                }
                sum
            };
            columns.iter().map(mean).collect()
        };
        let area = self.wide as f32 / wide as f32 * self.tall as f32 / tall as f32;
        let mut pixels = Vec::with_capacity(wide * tall);
        let mut last: Option<(usize, Vec<[f32; 4]>)> = None;
        for all in &rows {
            let mut sums = vec![[0_f32; 4]; wide];
            for &(y, share) in all {
                let row = match last.take() {
                    Some((at, row)) if at == y => row,
                    _ => narrow(y),
                };
                for (sum, p) in sums.iter_mut().zip(&row) {
                    (0..4).for_each(|c| sum[c] += p[c] * share);
                }
                last = Some((y, row));
            }
            pixels.extend(sums.iter().map(|s| {
                let full = s[3].max(1e-9);
                let [r, g, b] = [0, 1, 2].map(|c| byte(s[c] / full));
                [r, g, b, (s[3] / area * 255. + 0.5).min(255.) as u8]
            }));
        }
        Self { wide, tall, pixels }
    }
}

fn check(raw: &Raw, leaf: bool) -> Result<(), String> {
    let full = raw.pixels.iter().filter(|p| p[3] >= FULL).count();
    if leaf && (full == 0 || raw.pixels.iter().all(|p| p[3] >= EMPTY)) {
        return Err(
            "a leaf needs a picture with a transparent background, such as a PNG in which \
             everything around the leaf was erased"
                .into(),
        );
    }
    if full == 0 {
        return Err("the picture is empty".into());
    }
    Ok(())
}

/// Makes a picture ready for a model: upright, not larger than a texture, as a PNG that holds
/// only the pixels. Photos tell where and when they were taken, which nobody wants to share
/// with a tree.
pub fn shrink(file: &[u8], leaf: bool) -> Result<Vec<u8>, String> {
    let mut raw = if file.starts_with(&[0xFF, 0xD8]) {
        decode_jpeg(file)?
    } else if file.starts_with(b"\x89PNG") {
        decode_png(file, LONGEST)?
    } else {
        return Err("this is neither a PNG nor a JPEG".into());
    };
    check(&raw, leaf)?;
    if leaf {
        raw = raw.cropped();
        // An empty edge, by which it is known as a leaf when it is read again.
        let (wide, tall) = (raw.wide + 2, raw.tall + 2);
        let mut pixels = vec![[0; 4]; wide * tall];
        for (row, from) in raw.pixels.chunks(raw.wide).enumerate() {
            pixels[(row + 1) * wide + 1..][..raw.wide].copy_from_slice(from);
        }
        raw = Raw { wide, tall, pixels };
    }
    let longest = raw.wide.max(raw.tall);
    if longest > SIZE {
        let to = |side: usize| (side * SIZE / longest).max(1);
        raw = raw.sized(to(raw.wide), to(raw.tall));
    }
    if !leaf {
        raw.pixels.iter_mut().for_each(|p| p[3] = 255);
    }
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, raw.wide as u32, raw.tall as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Balanced);
    let failed = |e: png::EncodingError| e.to_string();
    let mut writer = encoder.write_header().map_err(failed)?;
    writer
        .write_image_data(raw.pixels.as_flattened())
        .and_then(|()| writer.finish())
        .map_err(failed)?;
    Ok(out)
}

/// Divides colours by their mean. Returns the mean and the level.
fn even(pixels: &mut [[u8; 4]]) -> ([u8; 3], f32) {
    let light = table();
    let (mut sum, mut full) = ([0_f64; 3], 0_f64);
    for p in pixels.iter() {
        let weight = f64::from(p[3]) / 255.;
        full += weight;
        (0..3).for_each(|c| sum[c] += f64::from(light[usize::from(p[c])]) * weight);
    }
    // Black has no colour to divide by.
    let mean = sum.map(|s| ((s / full.max(1e-9)) as f32).max(1e-3));
    // A few bright specks may be cut, so that the rest is not dark in the picture.
    const STEPS: usize = 64;
    let mut bright = vec![0_usize; 64 * STEPS];
    let mut count = 0;
    for p in pixels.iter().filter(|p| p[3] > 127) {
        for c in 0..3 {
            let share = light[usize::from(p[c])] / mean[c];
            bright[((share * STEPS as f32) as usize).min(64 * STEPS - 1)] += 1;
            count += 1;
        }
    }
    let mut left = count / 500;
    let mut top = bright.len() - 1;
    while top > STEPS && bright[top] <= left {
        left -= bright[top];
        top -= 1;
    }
    let level = (STEPS as f32 / (top + 1) as f32).min(1.);
    let tables = mean.map(|m| light.map(|l| byte(l / m * level)));
    for p in pixels {
        (0..3).for_each(|c| p[c] = tables[c][usize::from(p[c])]);
    }
    (mean.map(byte), level)
}

/// Normals from how bright a picture is: what is dark lies deeper. It is a guess, but a good
/// one for bark and the ribs of leaves.
fn relief(pixels: &[[u8; 4]], wraps: bool) -> Vec<[u8; 4]> {
    let last = SIZE - 1;
    let side = |at: usize, by: isize| match (at as isize + by, wraps) {
        (-1, true) => last,
        (-1, false) => 0,
        (v, true) if v as usize > last => 0,
        (v, _) => (v as usize).min(last),
    };
    let gray: Vec<f32> = (pixels.iter())
        .map(|p| (f32::from(p[0]) * 0.3 + f32::from(p[1]) * 0.6 + f32::from(p[2]) * 0.1) / 255.)
        .collect();
    let around = |i: usize| {
        let (x, y) = (i % SIZE, i / SIZE);
        let near = [-1, 0, 1];
        near.map(|v| near.map(|u| side(y, v) * SIZE + side(x, u)))
    };
    // Grain of the camera is no relief.
    let height: Vec<f32> = (0..gray.len())
        .map(|i| {
            around(i)
                .as_flattened()
                .iter()
                .map(|&k| gray[k])
                .sum::<f32>()
                / 9.
        })
        .collect();
    let slopes: Vec<[f32; 2]> = (0..gray.len())
        .map(|i| {
            let near = around(i);
            if near.as_flattened().iter().any(|&k| pixels[k][3] < FULL) {
                return [0.; 2];
            }
            [
                height[near[1][2]] - height[near[1][0]],
                height[near[0][1]] - height[near[2][1]],
            ]
        })
        .collect();
    let (mut sum, mut count) = (0_f64, 1_f64);
    for s in slopes.iter().filter(|s| **s != [0.; 2]) {
        sum += f64::from(s[0] * s[0] + s[1] * s[1]);
        count += 1.;
    }
    // Pictures differ in contrast, but not in how rough they should look.
    let strong = (0.4 / libm::sqrt(sum / count).max(1e-6) as f32).min(12.);
    slopes
        .iter()
        .map(|s| {
            let [x, y] = s.map(|v| -v * strong);
            let long = libm::sqrtf(x * x + y * y + 1.);
            let [x, y, z] = [x, y, 1.].map(|v| (v / long * 127.5 + 128.) as u8);
            [x, y, z, 255]
        })
        .collect()
}

/// Puts a leaf into every cell, with its stalk in the middle of the lower edge. Every second
/// one is mirrored. Returns the pixels and how wide a leaf is.
fn cells(leaf: &Raw) -> (Vec<[u8; 4]>, f32) {
    let cell = SIZE / LEAVES;
    let room = cell - 2 * MARGIN;
    let longest = leaf.wide.max(leaf.tall);
    let to = |side: usize| (side * room / longest).max(1);
    let leaf = leaf.sized(to(leaf.wide), to(leaf.tall));
    let foot = leaf.pixels.chunks(leaf.wide).rev().take(leaf.tall / 40 + 2);
    let (mut sum, mut full) = (0, 0);
    for (x, p) in foot.flat_map(|row| row.iter().enumerate()) {
        sum += x * usize::from(p[3]);
        full += usize::from(p[3]);
    }
    let stalk = sum.checked_div(full).unwrap_or(leaf.wide / 2);
    let mut out = vec![[0; 4]; SIZE * SIZE];
    for i in 0..LEAVES * LEAVES {
        let mirrored = i % 2 == 1;
        let stalk = if mirrored {
            leaf.wide - 1 - stalk
        } else {
            stalk
        };
        let left = (cell / 2).saturating_sub(stalk);
        let left = left.clamp(MARGIN, cell - MARGIN - leaf.wide);
        let (x, y) = (
            i % LEAVES * cell + left,
            (i / LEAVES + 1) * cell - MARGIN - leaf.tall,
        );
        for (row, from) in leaf.pixels.chunks(leaf.wide).enumerate() {
            let to = &mut out[(y + row) * SIZE + x..][..leaf.wide];
            to.copy_from_slice(from);
            if mirrored {
                to.reverse();
            }
        }
    }
    (out, leaf.wide as f32 / room as f32)
}

impl Texture {
    /// Bark that a program painted, in rows from the top: colours divided by their `mean`, which
    /// is as bright as `level` in them, normals, and what [`Texture::surface_pixels`] gives. It
    /// covers what it is for only once. They are `side` pixels wide, and as high as there are rows.
    pub fn made(
        name: &'static str,
        side: usize,
        [color, normal, surface]: [Vec<[u8; 4]>; 3],
        (mean, level): ([u8; 3], f32),
        deep: f32,
    ) -> Self {
        Self {
            name: name.into(),
            leaf: false,
            mean,
            level,
            wide: 1.,
            side,
            deep,
            grain: None,
            source: Source::Own {
                color,
                normal,
                surface: Some(surface),
            },
            pixels: OnceLock::new(),
            bumps: OnceLock::new(),
        }
    }
    /// The same as pictures of leaves, which are cut out where they are transparent. `wide` is
    /// their width compared to their height.
    pub fn cut(mut self, wide: f32) -> Self {
        (self.leaf, self.wide) = (true, wide);
        self
    }
    /// Makes a texture from what [`shrink`] gave. Bark covers all of the picture and repeats;
    /// a leaf stands upright on its stalk.
    pub fn own(name: &str, leaf: bool, file: &[u8]) -> Result<Self, String> {
        let raw = decode_png(file, SIZE)?;
        check(&raw, leaf)?;
        let (mut color, wide) = if leaf {
            cells(&raw.cropped())
        } else {
            let shape = raw.wide as f32 / raw.tall as f32;
            let mut color = raw.sized(SIZE, SIZE).pixels;
            color.iter_mut().for_each(|p| p[3] = 255);
            (color, shape.clamp(0.1, 10.))
        };
        let (mean, level) = even(&mut color);
        // What is empty has the mean colour, or edges would get dark at a distance.
        let empty = byte(level);
        for p in color.iter_mut().filter(|p| p[3] < EMPTY) {
            *p = [empty, empty, empty, 0];
        }
        let name: String = (name.chars())
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .take(40)
            .collect();
        let normal = relief(&color, !leaf);
        Ok(Self {
            name: if name.is_empty() { "own" } else { &name }
                .to_string()
                .into(),
            leaf,
            mean,
            level,
            wide,
            side: SIZE,
            deep: 0.,
            grain: None,
            source: Source::Own {
                color,
                normal,
                surface: None,
            },
            pixels: OnceLock::new(),
            bumps: OnceLock::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(wide: u32, tall: u32, pixel: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, wide, tall);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        let data: Vec<u8> = (0..wide * tall)
            .flat_map(|i| pixel(i % wide, i / wide))
            .collect();
        writer.write_image_data(&data).unwrap();
        writer.finish().unwrap();
        out
    }
    fn leaf() -> Vec<u8> {
        // Two to one, green, in the corner of a larger picture.
        png(900, 700, |x, y| {
            let (u, v) = ((x as f32 - 200.) / 100., (y as f32 - 300.) / 200.);
            let inside = u * u + v * v < 1.;
            [60, 140, 40, if inside { 255 } else { 0 }]
        })
    }

    #[test]
    fn bark_keeps_its_shape_and_colour() {
        let file = png(600, 1200, |x, _| {
            if x / 50 % 2 == 0 {
                [120, 90, 60, 255]
            } else {
                [80, 60, 40, 255]
            }
        });
        let small = shrink(&file, false).unwrap();
        let t = Texture::own("my bark!.png", false, &small).unwrap();
        assert_eq!((t.name.as_ref(), t.leaf), ("my_bark__png", false));
        assert!((t.wide - 0.5).abs() < 1e-3);
        assert!(t.mean[0] > 95 && t.mean[0] < 110, "{:?}", t.mean);
        assert_eq!(t.color_pixels().len(), SIZE * SIZE);
        // Stripes lean to the left and to the right, never up.
        let normals = t.normal_pixels();
        assert!(normals.iter().any(|n| n[0] < 100) && normals.iter().any(|n| n[0] > 155));
        assert!(normals.iter().all(|n| (126..=130).contains(&n[1])));
    }

    #[test]
    fn a_leaf_stands_in_every_cell() {
        let t = Texture::own("leaf", true, &shrink(&leaf(), true).unwrap()).unwrap();
        assert!((t.wide - 0.5).abs() < 0.02, "{}", t.wide);
        let pixels = &t.pixels()[0];
        let half = SIZE / LEAVES;
        for cell in 0..LEAVES * LEAVES {
            let (x, y) = (cell % LEAVES * half, cell / LEAVES * half);
            assert_eq!(pixels[(y + half / 2) * SIZE + x + half / 2][3], 255);
            assert_eq!(pixels[(y + half / 2) * SIZE + x][3], 0);
        }
        assert!(
            t.mean
                .iter()
                .zip([60, 140, 40])
                .all(|(a, b)| a.abs_diff(b) < 3)
        );
    }

    #[test]
    fn photos_become_small_and_upright() {
        let bark = crate::find("furrowed").unwrap();
        let Source::Files { color, .. } = bark.source else {
            panic!("bundled");
        };
        let small = shrink(color, false).unwrap();
        let t = Texture::own("", false, &small).unwrap();
        assert_eq!((t.name.as_ref(), t.wide), ("own", 1.));
        // The picture was even before, so its mean is the level.
        assert!(t.mean.iter().all(|c| c.abs_diff(t.mean[0]) < 4));
        let raw = || Raw {
            wide: 3,
            tall: 2,
            pixels: (0..6).map(|i| [i, 0, 0, 255]).collect(),
        };
        let first = |turned| {
            let raw = upright(raw(), turned);
            (
                raw.wide,
                raw.pixels.iter().map(|p| p[0]).collect::<Vec<_>>(),
            )
        };
        assert_eq!(first(1), (3, vec![0, 1, 2, 3, 4, 5]));
        assert_eq!(first(3), (3, vec![5, 4, 3, 2, 1, 0]));
        assert_eq!(first(6), (2, vec![3, 0, 4, 1, 5, 2]), "to the right");
        assert_eq!(first(8), (2, vec![2, 5, 1, 4, 0, 3]), "to the left");
        let exif = b"Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0";
        assert_eq!(orientation(exif), Some(6));
        assert_eq!(orientation(&exif[..20]), None);
    }

    #[test]
    fn wrong_files_are_refused() {
        let good = leaf();
        for (file, leaf) in [
            (&b""[..], false),
            (b"GIF89a", false),
            (b"\x89PNG\r\n\x1a\n", false),
            (&[0xFF, 0xD8, 0xFF, 0xE0], false),
            (&good[..good.len() / 2], true),
            (&png(8, 8, |_, _| [1, 2, 3, 255]), true),
            (&png(8, 8, |_, _| [1, 2, 3, 0]), false),
        ] {
            assert!(shrink(file, leaf).is_err(), "{} bytes", file.len());
        }
        // Says that it is larger than anything, and has nothing in it.
        let mut huge = png(1, 1, |_, _| [0, 0, 0, 255]);
        huge[16..24].copy_from_slice(&[0, 1, 0, 0, 0, 1, 0, 0]);
        assert!(shrink(&huge, false).is_err());
        // Models hold only small ones.
        assert!(Texture::own("", false, &png(1100, 4, |_, _| [9, 9, 9, 255])).is_err());
        // One colour, black, and one pixel are no reason to fail.
        for file in [png(1, 1, |_, _| [0, 0, 0, 255]), png(7, 3, |_, _| [255; 4])] {
            let t = Texture::own("", false, &shrink(&file, false).unwrap()).unwrap();
            assert!(t.level > 0. && t.level <= 1.);
        }
    }
}
