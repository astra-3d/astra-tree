//! Meshes that people bring along.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::ops::Deref;
use std::sync::Arc;

/// The most corners and triangles that a form may have, as every part repeats all of them.
pub const MAX_FORM: usize = 50_000;

/// A mesh from a file, which is a part of the model from then on. It stands on the origin of
/// that file with Y up, and its longest side is 1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Text", into = "Text")]
pub struct Form {
    /// Where it came from, for people.
    pub name: String,
    /// The places of its corners.
    pub points: Vec<[f32; 3]>,
    /// The normals of its corners.
    pub normals: Vec<[f32; 3]>,
    /// The places of its corners in a texture.
    pub uvs: Vec<[f32; 2]>,
    /// Triangles, counter-clockwise from outside.
    pub faces: Vec<[u32; 3]>,
}

/// How files hold a form: numbers with spaces between, as a list would take a line for each.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Text {
    name: String,
    points: String,
    normals: String,
    uvs: String,
    faces: String,
}
fn join<T: ToString, const N: usize>(all: &[[T; N]]) -> String {
    let mut out = String::new();
    for v in all.iter().flatten() {
        let gap = if out.is_empty() { "" } else { " " };
        let _ = write!(out, "{gap}{}", v.to_string());
    }
    out
}
fn split<T: std::str::FromStr + Copy, const N: usize>(text: &str) -> Result<Vec<[T; N]>, String> {
    let wrong = || "a mesh in it is damaged".to_string();
    let all: Result<Vec<T>, _> = text.split_whitespace().map(str::parse).collect();
    let all = all.map_err(|_| wrong())?;
    let (whole, rest) = all.as_chunks::<N>();
    if !rest.is_empty() {
        return Err(wrong());
    }
    Ok(whole.to_vec())
}
impl From<Form> for Text {
    fn from(form: Form) -> Self {
        Self {
            points: join(&form.points),
            normals: join(&form.normals),
            uvs: join(&form.uvs),
            faces: join(&form.faces),
            name: form.name,
        }
    }
}
impl TryFrom<Text> for Form {
    type Error = String;
    fn try_from(text: Text) -> Result<Self, String> {
        let form = Self {
            points: split(&text.points)?,
            normals: split(&text.normals)?,
            uvs: split(&text.uvs)?,
            faces: split(&text.faces)?,
            name: text.name,
        };
        form.check()?;
        Ok(form)
    }
}

impl Form {
    fn check(&self) -> Result<(), String> {
        let count = self.points.len();
        let numbers = (self.points.iter().flatten())
            .chain(self.normals.iter().flatten())
            .chain(self.uvs.iter().flatten());
        if self.normals.len() != count || self.uvs.len() != count {
            return Err("a mesh in it is damaged".into());
        }
        if self.faces.is_empty() {
            return Err("there are no surfaces in it".into());
        }
        if count > MAX_FORM || self.faces.len() > MAX_FORM {
            return Err(format!(
                "the mesh is too fine: {MAX_FORM} corners and triangles are the most"
            ));
        }
        if !numbers.clone().all(|v| v.abs() < 1e6)
            || !self.faces.iter().flatten().all(|&i| (i as usize) < count)
        {
            return Err("a mesh in it is damaged".into());
        }
        Ok(())
    }

    /// Reads a Wavefront OBJ, as every modelling program writes it. Materials are left out.
    pub fn from_obj(name: &str, text: &str) -> Result<Self, String> {
        let mut places: Vec<[f32; 3]> = Vec::new();
        let mut directions: Vec<[f32; 3]> = Vec::new();
        let mut pictures: Vec<[f32; 2]> = Vec::new();
        let mut form = Self {
            name: name.chars().take(80).collect(),
            points: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            faces: Vec::new(),
        };
        // Which place each corner has, and the corner for each mix of numbers.
        let mut of: Vec<usize> = Vec::new();
        let mut corners: BTreeMap<[Option<usize>; 3], u32> = BTreeMap::new();
        for (number, line) in text.lines().enumerate() {
            let wrong = || format!("line {} is not understood", number + 1);
            match line.split_whitespace().next() {
                Some("v") => places.push(vector(line).ok_or_else(wrong)?),
                Some("vn") => directions.push(vector(line).ok_or_else(wrong)?),
                Some("vt") => {
                    let mut all = line.split_whitespace().skip(1).map(str::parse::<f32>);
                    let (Some(Ok(u)), v) = (all.next(), all.next()) else {
                        return Err(wrong());
                    };
                    let v = v.transpose().map_err(|_| wrong())?.unwrap_or(0.);
                    pictures.push([u, v]);
                }
                Some("f") => {
                    let counts = [places.len(), pictures.len(), directions.len()];
                    let mut face = Vec::new();
                    for word in line.split_whitespace().skip(1) {
                        let key = corner(word, counts).ok_or_else(wrong)?;
                        let place = key[0].ok_or_else(wrong)?;
                        let next = form.points.len() as u32;
                        let i = *corners.entry(key).or_insert(next);
                        if i == next {
                            form.points.push(places[place]);
                            form.uvs.push(key[1].map_or([0.; 2], |i| pictures[i]));
                            form.normals.push(key[2].map_or([0.; 3], |i| directions[i]));
                            of.push(place);
                        }
                        face.push(i);
                    }
                    if face.len() < 3 {
                        return Err(wrong());
                    }
                    for i in 1..face.len() - 1 {
                        form.faces.push([face[0], face[i], face[i + 1]]);
                    }
                    if form.points.len() > MAX_FORM || form.faces.len() > MAX_FORM {
                        // Before it takes all memory.
                        form.check()?;
                    }
                }
                _ => {}
            }
        }
        form.smooth(&of, places.len());
        form.scale()?;
        form.check()?;
        Ok(form)
    }

    /// Gives corners without a normal the mean of the surfaces around their place.
    fn smooth(&mut self, of: &[usize], places: usize) {
        let mut sums = vec![[0_f32; 3]; places];
        for f in &self.faces {
            let [a, b, c] = f.map(|i| self.points[i as usize]);
            let (u, v) = (minus(b, a), minus(c, a));
            let face = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            for i in f {
                let sum = &mut sums[of[*i as usize]];
                (0..3).for_each(|k| sum[k] += face[k]);
            }
        }
        for (normal, place) in self.normals.iter_mut().zip(of) {
            if *normal == [0.; 3] {
                *normal = sums[*place];
            }
            let length = normal.iter().map(|v| v * v).sum::<f32>().sqrt();
            *normal = if length > 0. && length.is_finite() {
                normal.map(|v| v / length)
            } else {
                [0., 1., 0.]
            };
        }
    }
    /// Makes its longest side 1.
    fn scale(&mut self) -> Result<(), String> {
        let side = (0..3).map(|k| {
            let all = self.points.iter().map(|p| p[k]);
            all.clone().fold(f32::MIN, f32::max) - all.fold(f32::MAX, f32::min)
        });
        let longest = side.fold(0_f32, f32::max);
        if self.points.is_empty() || !(1e-20..1e20).contains(&longest) {
            return Err("there are no surfaces in it".into());
        }
        for p in &mut self.points {
            *p = p.map(|v| v / longest);
        }
        Ok(())
    }
}
fn minus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
/// The three numbers after the first word of a line. Some programs write more.
fn vector(line: &str) -> Option<[f32; 3]> {
    let mut all = line.split_whitespace().skip(1).map(|w| w.parse().ok());
    let v = [all.next()??, all.next()??, all.next()??];
    v.iter().all(|v: &f32| v.is_finite()).then_some(v)
}
/// Reads `place/picture/normal`, of which the last two can be missing. They count from 1, or
/// back from the last one if they are negative.
fn corner(word: &str, counts: [usize; 3]) -> Option<[Option<usize>; 3]> {
    let mut out = [None; 3];
    for (i, part) in word.split('/').enumerate() {
        if part.is_empty() && i > 0 {
            continue;
        }
        let (n, count) = (part.parse::<i64>().ok()?, *counts.get(i)? as i64);
        let at = if n < 0 { count + n } else { n - 1 };
        out[i] = Some(usize::try_from(at).ok().filter(|_| at < count)?);
    }
    Some(out)
}

/// A form that copies of a model share, so that steps to undo take no room.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(from = "Form", into = "Form")]
pub struct Shared(Arc<Form>);
impl PartialEq for Shared {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0 == other.0
    }
}
impl From<Form> for Shared {
    fn from(form: Form) -> Self {
        Self(Arc::new(form))
    }
}
impl From<Shared> for Form {
    fn from(shared: Shared) -> Self {
        (*shared.0).clone()
    }
}
impl Deref for Shared {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOF: &str = "# two squares\nv 0 0 0 1 0 0\nv 4 0 0\nv 4 0 -2\nv 0 0 -2\nv 0 1 0\nv 4 1 0\n\
        vt 0 0\nvt 1 0 0\nusemtl x\nf 1/1 2/2 3/2 4/1\nf -6//  -2 -1 -5\n";

    #[test]
    fn obj_files_become_forms() {
        let form = Form::from_obj("roof", ROOF).unwrap();
        assert_eq!(form.faces.len(), 4);
        // Corners 1 and 2 are there with and without a place in a picture.
        assert_eq!((form.points.len(), form.uvs[1]), (8, [1., 0.]));
        assert_eq!(form.points[1], [1., 0., 0.]);
        let length = |n: &[f32; 3]| n.iter().map(|v| v * v).sum::<f32>();
        assert!(form.normals.iter().all(|n| (length(n) - 1.).abs() < 1e-5));
        let text = serde_json::to_string(&form).unwrap();
        assert_eq!(serde_json::from_str::<Form>(&text).unwrap(), form);
    }

    #[test]
    fn damaged_files_are_refused() {
        for text in [
            "",
            "v 1 2\n",
            "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 4\n",
            "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 0 1 2\n",
            "v 0 0 0\nv 1 0 0\nf 1 2\n",
            "v 0 0 0\nv 0 0 0\nv 0 0 0\nf 1 2 3\n",
            "v nan 0 0\n",
            "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1/1 2/1 3/1\n",
        ] {
            assert!(Form::from_obj("", text).is_err(), "{text:?}");
        }
        let form = Form::from_obj("", ROOF).unwrap();
        let good = serde_json::to_string(&form).unwrap();
        let broken = good.replace("\"faces\":\"0", "\"faces\":\"99");
        assert!(serde_json::from_str::<Form>(&broken).is_err());
        // A fan of too many triangles.
        let mut fan = String::from("v 0 0 0\nv 1 0 0\nv 0 1 0\nf");
        (0..=MAX_FORM + 2).for_each(|i| fan += [" 1", " 2", " 3"][i % 3]);
        assert!(Form::from_obj("", &fan).is_err());
    }
}
