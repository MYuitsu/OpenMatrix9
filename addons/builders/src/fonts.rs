// SPDX-License-Identifier: LGPL-2.1-or-later
//! TrueType / OpenType system font outlines & 3D mapped extrusion for Builder text commands.
use lamynus_addon_abi::session::Vec3;
use lamynus_addon_geom::mesh::Mesh;
use lamynus_addon_geom::shapes;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use ttf_parser::{Face, OutlineBuilder};

#[derive(Clone, Debug)]
pub struct FontFace {
    pub path: PathBuf,
    pub index: u32,
    pub family: String,
    pub bold: bool,
    pub italic: bool,
}

fn font_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(w) = std::env::var("WINDIR") {
        dirs.push(PathBuf::from(w).join("Fonts"));
    }
    if let Ok(l) = std::env::var("LOCALAPPDATA") {
        dirs.push(PathBuf::from(l).join("Microsoft").join("Windows").join("Fonts"));
    }
    for d in [
        "/usr/share/fonts",
        "/usr/local/share/fonts",
        "/Library/Fonts",
        "/System/Library/Fonts",
    ] {
        dirs.push(PathBuf::from(d));
    }
    if let Ok(h) = std::env::var("HOME") {
        dirs.push(PathBuf::from(h).join(".fonts"));
    }
    dirs
}

fn walk(dir: &std::path::Path, depth: usize, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if depth > 0 {
                walk(&p, depth - 1, out);
            }
        } else if p
            .extension()
            .and_then(|x| x.to_str())
            .is_some_and(|x| matches!(x.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc"))
        {
            out.push(p);
        }
    }
}

fn name(face: &Face, id: u16) -> Option<String> {
    face.names()
        .into_iter()
        .filter(|n| n.name_id == id && n.is_unicode())
        .find_map(|n| n.to_string())
}

pub fn installed() -> &'static [FontFace] {
    static FACES: OnceLock<Vec<FontFace>> = OnceLock::new();
    FACES.get_or_init(|| {
        let mut files = Vec::new();
        for d in font_dirs() {
            walk(&d, 4, &mut files);
        }
        let mut faces = Vec::new();
        for path in files {
            let Ok(data) = std::fs::read(&path) else {
                continue;
            };
            let n = ttf_parser::fonts_in_collection(&data).unwrap_or(1);
            for index in 0..n {
                let Ok(face) = Face::parse(&data, index) else {
                    continue;
                };
                let family = name(&face, ttf_parser::name_id::TYPOGRAPHIC_FAMILY)
                    .or_else(|| name(&face, ttf_parser::name_id::FAMILY));
                let Some(family) = family else { continue };
                faces.push(FontFace {
                    path: path.clone(),
                    index,
                    family,
                    bold: face.is_bold(),
                    italic: face.is_italic() || face.is_oblique(),
                });
            }
        }
        faces
    })
}

fn match_family(want: &str, bold: bool, italic: bool) -> Option<FontFace> {
    let want = want.trim().to_lowercase();
    if want.is_empty() {
        return None;
    }
    let same: Vec<&FontFace> = installed()
        .iter()
        .filter(|f| f.family.to_lowercase() == want)
        .collect();
    let pool = if same.is_empty() {
        installed()
            .iter()
            .filter(|f| f.family.to_lowercase().starts_with(&want))
            .collect()
    } else {
        same
    };
    pool.iter()
        .min_by_key(|f| (u8::from(f.bold != bold) * 2 + u8::from(f.italic != italic), f.family.len()))
        .map(|f| (*f).clone())
}

pub fn find(family: &str, bold: bool, italic: bool) -> Option<FontFace> {
    if family.trim().eq_ignore_ascii_case("single_stroke") {
        return None;
    }
    if let Some(ff) = match_family(family, bold, italic) {
        return Some(ff);
    }
    for fb in ["Arial", "Segoe UI", "DejaVu Sans", "Liberation Sans"] {
        if let Some(ff) = match_family(fb, bold, italic) {
            return Some(ff);
        }
    }
    installed().first().cloned()
}

fn font_data(path: &std::path::Path) -> std::io::Result<Arc<Vec<u8>>> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, Arc<Vec<u8>>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(d) = cache.lock().ok().and_then(|c| c.get(path).cloned()) {
        return Ok(d);
    }
    let d = Arc::new(std::fs::read(path)?);
    if let Ok(mut c) = cache.lock() {
        c.insert(path.to_owned(), d.clone());
    }
    Ok(d)
}

#[derive(Default)]
struct PolyPen {
    contours: Vec<Vec<[f64; 2]>>,
    cur: Vec<[f64; 2]>,
}

impl PolyPen {
    fn last(&self) -> [f64; 2] {
        *self.cur.last().unwrap_or(&[0.0, 0.0])
    }

    fn push_clean(&mut self, p: [f64; 2]) {
        if let Some(last) = self.cur.last() {
            if (last[0] - p[0]).hypot(last[1] - p[1]) <= 1e-4 {
                return;
            }
        }
        self.cur.push(p);
    }

    fn finish(&mut self) {
        if self.cur.len() >= 3 {
            if let (Some(&first), Some(&last)) = (self.cur.first(), self.cur.last()) {
                if (first[0] - last[0]).hypot(first[1] - last[1]) <= 1e-4 {
                    self.cur.pop();
                }
            }
            if self.cur.len() >= 3 && shapes::area2(&self.cur).abs() > 1e-8 {
                self.contours.push(std::mem::take(&mut self.cur));
            } else {
                self.cur.clear();
            }
        } else {
            self.cur.clear();
        }
    }
}

impl OutlineBuilder for PolyPen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.finish();
        self.cur.push([x as f64, y as f64]);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.push_clean([x as f64, y as f64]);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let a = self.last();
        let q = [x1 as f64, y1 as f64];
        let b = [x as f64, y as f64];
        for k in 1..=2 {
            let t = k as f64 / 2.0;
            let u = 1.0 - t;
            self.push_clean([
                u * u * a[0] + 2.0 * u * t * q[0] + t * t * b[0],
                u * u * a[1] + 2.0 * u * t * q[1] + t * t * b[1],
            ]);
        }
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let a = self.last();
        let c1 = [x1 as f64, y1 as f64];
        let c2 = [x2 as f64, y2 as f64];
        let b = [x as f64, y as f64];
        for k in 1..=2 {
            let t = k as f64 / 2.0;
            let u = 1.0 - t;
            self.push_clean([
                u * u * u * a[0] + 3.0 * u * u * t * c1[0] + 3.0 * u * t * t * c2[0] + t * t * t * b[0],
                u * u * u * a[1] + 3.0 * u * u * t * c1[1] + 3.0 * u * t * t * c2[1] + t * t * t * b[1],
            ]);
        }
    }

    fn close(&mut self) {
        self.finish();
    }
}

fn point_in_poly(p: [f64; 2], poly: &[[f64; 2]]) -> bool {
    let n = poly.len();
    let mut inside = false;
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
        {
            inside = !inside;
        }
    }
    inside
}

/// Partition arbitrary contours into `(outer_ccw, holes_cw)` pairs using even-odd containment.
fn partition_contours(contours: &[Vec<[f64; 2]>]) -> Vec<(Vec<[f64; 2]>, Vec<Vec<[f64; 2]>>)> {
    if contours.is_empty() {
        return Vec::new();
    }
    let areas: Vec<f64> = contours.iter().map(|c| shapes::area2(c).abs()).collect();
    let mut depth = vec![0usize; contours.len()];
    let mut parent: Vec<Option<usize>> = vec![None; contours.len()];
    for i in 0..contours.len() {
        let sample = contours[i][0];
        let mut best_p: Option<(usize, f64)> = None;
        for j in 0..contours.len() {
            if i == j || areas[j] <= areas[i] {
                continue;
            }
            if point_in_poly(sample, &contours[j]) {
                depth[i] += 1;
                if best_p.is_none_or(|(_, a)| areas[j] < a) {
                    best_p = Some((j, areas[j]));
                }
            }
        }
        parent[i] = best_p.map(|(j, _)| j);
    }

    let mut outer_map: HashMap<usize, usize> = HashMap::new();
    let mut out = Vec::new();
    for i in 0..contours.len() {
        if depth[i] % 2 == 0 {
            let mut o = contours[i].clone();
            if shapes::area2(&o) < 0.0 {
                o.reverse();
            }
            outer_map.insert(i, out.len());
            out.push((o, Vec::new()));
        }
    }
    for i in 0..contours.len() {
        if depth[i] % 2 == 1 {
            if let Some(p_idx) = parent[i] {
                if let Some(&slot) = outer_map.get(&p_idx) {
                    let mut h = contours[i].clone();
                    if shapes::area2(&h) > 0.0 {
                        h.reverse();
                    }
                    out[slot].1.push(h);
                }
            }
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct GlyphOutlines {
    pub parts: Vec<(Vec<[f64; 2]>, Vec<Vec<[f64; 2]>>)>,
    pub contours: Vec<Vec<[f64; 2]>>,
    pub advance: f64,
    pub width: f64,
}

/// Lay out `text` using an installed TrueType/OpenType font scaled to `height` (capital height = `height`).
/// Returns `(Vec<(x_left, glyph)>, total_width)` or `None` when `font == "single_stroke"` or unavailable.
pub fn layout_text(
    text: &str,
    font: &str,
    bold: bool,
    italic: bool,
    height: f64,
    spacing_frac: f64,
) -> Option<(Vec<(f64, GlyphOutlines)>, f64)> {
    let ff = find(font, bold, italic)?;
    let data = font_data(&ff.path).ok()?;
    let face = Face::parse(&data, ff.index).ok()?;
    let upem = face.units_per_em() as f64;
    let cap = face
        .glyph_index('H')
        .and_then(|g| face.glyph_bounding_box(g))
        .map(|b| b.y_max as f64)
        .or_else(|| face.capital_height().map(|c| c as f64))
        .filter(|c| *c > 0.0)
        .unwrap_or(0.7 * upem);
    let scale = height / cap;
    let italic_slant = if italic && !ff.italic { 0.22 } else { 0.0 };

    let mut glyphs = Vec::new();
    let mut x = 0.0f64;
    let mut last_x_end = 0.0f64;
    let chars: Vec<char> = text.chars().collect();
    for (idx, ch) in chars.iter().enumerate() {
        let Some(gid) = face.glyph_index(*ch) else {
            x += 0.45 * height + height * spacing_frac;
            last_x_end = x;
            continue;
        };
        let adv = (face.glyph_hor_advance(gid).unwrap_or((0.55 * upem) as u16) as f64) * scale;
        let mut pen = PolyPen::default();
        face.outline_glyph(gid, &mut pen);
        pen.finish();
        if !pen.contours.is_empty() {
            let scaled_contours: Vec<Vec<[f64; 2]>> = pen
                .contours
                .iter()
                .map(|c| {
                    c.iter()
                        .map(|p| {
                            let y = p[1] * scale;
                            [p[0] * scale + italic_slant * y, y]
                        })
                        .collect()
                })
                .collect();
            let parts = partition_contours(&scaled_contours);
            glyphs.push((
                x,
                GlyphOutlines {
                    parts,
                    contours: scaled_contours,
                    advance: adv,
                    width: adv,
                },
            ));
        }
        x += adv;
        last_x_end = x;
        if idx + 1 < chars.len() {
            x += height * spacing_frac;
        }
    }
    if glyphs.is_empty() {
        return None;
    }
    Some((glyphs, last_x_end.max(0.1)))
}

fn extrude_part_mapped(
    outer: &[[f64; 2]],
    holes: &[Vec<[f64; 2]>],
    h0: f64,
    h1: f64,
    map_pt: &dyn Fn([f64; 2], f64) -> Vec3,
) -> Option<Mesh> {
    if outer.len() < 3 {
        return None;
    }
    let outer_ccw: Vec<[f64; 2]> = if shapes::area2(outer) < 0.0 {
        outer.iter().rev().copied().collect()
    } else {
        outer.to_vec()
    };
    let holes_cw: Vec<Vec<[f64; 2]>> = holes
        .iter()
        .filter(|h| h.len() >= 3)
        .map(|h| {
            if shapes::area2(h) > 0.0 {
                h.iter().rev().copied().collect()
            } else {
                h.clone()
            }
        })
        .collect();

    let cap = shapes::bridge_holes(&outer_ccw, &holes_cw);
    let tris = shapes::triangulate(&cap);
    if tris.is_empty() {
        return None;
    }

    let mut m = Mesh::default();
    let k = cap.len() as u32;
    m.vertices.extend(cap.iter().map(|&q| map_pt(q, h0)));
    m.vertices.extend(cap.iter().map(|&q| map_pt(q, h1)));
    for t in &tris {
        m.triangles.push([t[0] as u32, t[2] as u32, t[1] as u32]);
        m.triangles.push([t[0] as u32 + k, t[1] as u32 + k, t[2] as u32 + k]);
    }

    let add_walls = |pts: &[[f64; 2]], m: &mut Mesh| {
        let s = m.vertices.len() as u32;
        let nn = pts.len() as u32;
        m.vertices.extend(pts.iter().map(|&q| map_pt(q, h0)));
        m.vertices.extend(pts.iter().map(|&q| map_pt(q, h1)));
        for i in 0..nn {
            let j = (i + 1) % nn;
            let (a, b, c2, d) = (s + i, s + j, s + j + nn, s + i + nn);
            m.triangles.push([a, b, c2]);
            m.triangles.push([a, c2, d]);
        }
    };
    add_walls(&outer_ccw, &mut m);
    for h in &holes_cw {
        add_walls(h, &mut m);
    }

    let mut welded = shapes::weld(&m, 1e-7);
    if welded.volume() < 0.0 {
        for t in &mut welded.triangles {
            t.swap(1, 2);
        }
    }
    (welded.triangles.len() >= 4).then_some(welded)
}

/// Extrude partitioned glyph outlines using an arbitrary 2D->3D surface mapping `map_pt(xy, h)`.
pub fn extrude_glyph_mapped(
    parts: &[(Vec<[f64; 2]>, Vec<Vec<[f64; 2]>>)],
    h0: f64,
    h1: f64,
    _profile: &str,
    map_pt: &dyn Fn([f64; 2], f64) -> Vec3,
) -> Vec<Mesh> {
    let (lo, hi) = if h0 <= h1 { (h0, h1) } else { (h1, h0) };
    parts
        .iter()
        .filter_map(|(outer, holes)| extrude_part_mapped(outer, holes, lo, hi, map_pt))
        .collect()
}
