// SPDX-License-Identifier: LGPL-2.1-or-later
//! Stones made with Lamynus's own gem owner (`lamynus_core::gem`), exactly as the Gem Loader makes
//! them: the same library sizes, facets, girdle and proportions, the same procedural mesh and
//! the same `lamynus.gem` record. The host reads the record (`lamynus_gem`) and the frame (`center`,
//! `axis`, `x`) to insert a real Lamynus gem placed in that frame, so the gem cutters, F6 Gem
//! Properties and Gem Reporter treat Builder stones like any other gem. The add-on keys of the
//! record (`cut`, `diameter_mm` …) stay for add-ons that read stones the older way.
use lamynus_addon_abi::session::{Geo, Vec3, cross, unit};
use lamynus_addon_geom::gems::Cut;
use lamynus_addon_geom::mesh::Frame;
use lamynus_core::gem::{GemCut, GemLibrary, GemRecord, GemShape, GemSpec, build_mesh};
use serde_json::json;
use std::sync::OnceLock;

fn library() -> &'static GemLibrary {
    static L: OnceLock<GemLibrary> = OnceLock::new();
    L.get_or_init(GemLibrary::canonical)
}

/// Lamynus's shape and cut for a Builder cut.
pub fn shape_cut(cut: Cut) -> (GemShape, GemCut) {
    match cut {
        Cut::Round | Cut::Custom => (GemShape::Round, GemCut::Diamond),
        Cut::Oval => (GemShape::Oval, GemCut::Diamond),
        Cut::Princess => (GemShape::Princess, GemCut::Diamond),
        Cut::Cushion => (GemShape::Cushion, GemCut::Diamond),
        Cut::Emerald => (GemShape::Emerald, GemCut::Diamond),
        Cut::Asscher => (GemShape::EmeraldSquare, GemCut::Diamond),
        Cut::Baguette => (GemShape::Baguette, GemCut::Diamond),
        Cut::Marquise => (GemShape::Marquise, GemCut::Diamond),
        Cut::Pear => (GemShape::Pear, GemCut::Diamond),
        Cut::Heart => (GemShape::Heart, GemCut::Diamond),
        Cut::Trillion => (GemShape::Trillion, GemCut::Diamond),
        Cut::Radiant => (GemShape::Radiant, GemCut::Diamond),
        Cut::CabochonRound => (GemShape::Round, GemCut::Cabochon),
        Cut::CabochonOval => (GemShape::Oval, GemCut::Cabochon),
    }
}

/// Lamynus's shape for a stone of this girdle: a square cushion or radiant is the library's
/// square shape (its own size ladder), not the elongated one.
fn shape_for(cut: Cut, length: f64, width: f64) -> (GemShape, GemCut) {
    let (shape, gcut) = shape_cut(cut);
    let square = (length - width).abs() <= 0.02 * length.max(width);
    let shape = match (shape, square) {
        (GemShape::Cushion, true) => GemShape::CushionSquare,
        (GemShape::Radiant, true) => GemShape::RadiantSquare,
        (GemShape::Emerald, true) => GemShape::EmeraldSquare,
        (s, _) => s,
    };
    (shape, gcut)
}

/// The Gem Loader's spec for a stone of girdle `length` × `width`: the library size when one
/// matches; otherwise the Gem Loader's own recipe (`spec_for`) at the depth ratio of the
/// library size nearest in span and shape (depth ÷ short side), like loading that stone at
/// the asked size.
pub fn spec(cut: Cut, length: f64, width: f64) -> Result<GemSpec, String> {
    let (shape, gcut) = shape_for(cut, length, width);
    let asset = library()
        .asset(shape, gcut)
        .or_else(|| library().asset(shape, GemCut::Gem))
        .ok_or_else(|| format!("Lamynus has no {} gem", shape.label()))?;
    let span = length.min(width);
    let aspect = length.max(width) / span.max(1e-9);
    let near = asset
        .sizes
        .iter()
        .min_by(|a, b| {
            let score = |g: &lamynus_core::gem::GemSize| {
                let s = g.span_mm();
                let asp = g.length_mm.max(g.width_mm) / s.max(1e-9);
                (s - span).abs() / span.max(1e-9) + (asp - aspect).abs()
            };
            score(a).total_cmp(&score(b))
        })
        .copied()
        .ok_or("empty gem library")?;
    let exact = (near.length_mm - length).abs() < 1e-6 && (near.width_mm - width).abs() < 1e-6;
    let size = if exact {
        near
    } else {
        let ratio = near.depth_mm / near.span_mm().max(1e-9);
        lamynus_core::gem::GemSize::new(length, width, ratio * span).map_err(|e| e.to_string())?
    };
    let s = asset.spec_for(&size).map_err(|_| {
        format!("Lamynus's Gem Loader cannot make a {} of {} × {} mm", shape.label(), fmt_mm(length), fmt_mm(width))
    })?;
    s.validate().map_err(|e| e.to_string())?;
    Ok(s)
}

fn fmt_mm(v: f64) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Table height above the girdle centre and culet depth below it (negative), in mm.
pub fn top_bottom(s: &GemSpec) -> (f64, f64) {
    let half = s.girdle_mm * 0.5;
    (half + s.crown_height_mm, -(half + s.pavilion_depth_mm))
}

/// The stone's local mesh (girdle centre at the origin, table toward +Z), as triangles.
pub fn local_mesh(s: &GemSpec) -> Result<(Vec<Vec3>, Vec<[u32; 3]>), String> {
    let m = build_mesh(s).map_err(|e| e.to_string())?;
    let mut tris = Vec::new();
    for f in &m.mesh.faces {
        for i in 1..f.len().saturating_sub(1) {
            tris.push([f[0], f[i], f[i + 1]]);
        }
    }
    Ok((m.mesh.vertices.clone(), tris))
}

/// Colour Lamynus gives a material (the Gem Loader's table).
fn material_color(material: &str) -> [u8; 4] {
    match material.trim().to_ascii_lowercase().as_str() {
        "ruby" => [190, 30, 45, 255],
        "sapphire" => [30, 60, 160, 255],
        "emerald" => [20, 130, 70, 255],
        "amethyst" => [130, 70, 170, 255],
        "topaz" => [230, 180, 60, 255],
        _ => [180, 180, 180, 255],
    }
}

/// An Lamynus gem placed in `f` (origin = girdle centre, z = table axis), with its record.
pub fn gem_geo(cut: Cut, s: &GemSpec, f: &Frame, material: &str, source: &str) -> Result<Geo, String> {
    let (local, triangles) = local_mesh(s)?;
    let vertices = local.iter().map(|p| f.point(*p)).collect();
    let record = GemRecord::new(s.clone()).with_material(&s.asset_key(), material, material_color(material));
    let (top, bottom) = top_bottom(s);
    let meta = json!({
        "lamynus_gem": serde_json::to_value(&record).map_err(|e| e.to_string())?,
        // The Gem Loader's display fields at the top level: Lamynus main draws a gem with its
        // material colour from these (without them a stone shows as a grey placeholder).
        "asset": record.asset,
        "color": record.color,
        "cut": cut.key(),
        "diameter_mm": s.length_mm.min(s.width_mm),
        "length_mm": s.length_mm,
        "width_mm": s.width_mm,
        "depth_mm": top - bottom,
        "material": material,
        "source": source,
        "center": f.origin,
        "axis": f.z,
        "x": f.x,
    });
    Ok(Geo::Mesh {
        name: format!("{} {}", s.shape.label(), s.cut.label()),
        vertices,
        triangles,
        meta: Some(meta),
        layer: None,
    })
}

/// Frame of a stone at `c` with table axis `z` and girdle x direction near `x`.
pub fn frame(c: Vec3, z: Vec3, x: Vec3) -> Frame {
    let z = unit(z);
    let y = unit(cross(z, x));
    let x = cross(y, z);
    Frame { origin: c, x, y, z }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_builder_cut_gets_an_lamynus_spec() {
        let mut bad = Vec::new();
        for cut in Cut::ALL {
            if cut == Cut::Custom { continue; }
            for d in [0.8, 1.0, 1.5, 2.0, 3.0, 5.0, 8.0] {
                let r = spec(cut, d, d * cut.default_ratio()).and_then(|s| local_mesh(&s).map(|_| s));
                // Lamynus's Gem Loader has no baguette as narrow as 0.32 mm (Eternity refuses it too).
                if let Err(e) = r && !(cut == Cut::Baguette && d < 1.0) { bad.push(format!("{} {d}: {e}", cut.key())); }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
