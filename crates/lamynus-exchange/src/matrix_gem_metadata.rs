// SPDX-License-Identifier: LGPL-2.1-or-later
//! Decode MatrixICGem fields supplied by a trusted object-data reader.
//!
//! This module does not locate user data in a 3DM archive. Callers must associate
//! these fields with the correct source object before using them.
use std::collections::BTreeMap;

use lamynus_core::{
    Error, Result, budget::Limits, curve_ops::point_at,
    geometry::{Curve, NurbsCurve, Point3},
};

#[derive(Debug, Clone, PartialEq)]
pub struct MatrixGemProng {
    pub group: i32,
    pub parameter: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatrixGemGuides {
    pub girdle: NurbsCurve,
    pub prongs: Vec<MatrixGemProng>,
}

fn field<'a>(fields: &'a BTreeMap<String, String>, key: &str) -> Result<&'a str> {
    fields.get(key).map(String::as_str).ok_or(Error::Missing("Matrix gem field"))
}

fn real(text: &str) -> Result<f64> {
    let value = text.parse::<f64>().map_err(|_| Error::Invalid("Matrix gem number"))?;
    if !value.is_finite() { return Err(Error::Invalid("Matrix gem number")); }
    Ok(value)
}

fn parts<'a>(text: &'a str, limits: &Limits) -> Result<Vec<&'a str>> {
    if text.len() as u64 > limits.max_bytes { return Err(Error::Budget("Matrix gem field")); }
    let mut items = text.split(';');
    let header = items.next().ok_or(Error::Invalid("Matrix gem array"))?;
    let last = header.strip_prefix('[').and_then(|s| s.strip_suffix(']'))
        .ok_or(Error::Invalid("Matrix gem array"))?
        .parse::<usize>().map_err(|_| Error::Invalid("Matrix gem array"))?;
    let count = last.checked_add(1).ok_or(Error::Overflow("Matrix gem array"))?;
    if count as u64 > limits.max_points { return Err(Error::Budget("Matrix gem array")); }
    let mut result = Vec::new();
    result.try_reserve_exact(count).map_err(|_| Error::Budget("Matrix gem array"))?;
    result.extend(items.take(count.saturating_add(1)));
    if result.len() != count { return Err(Error::Invalid("Matrix gem array length")); }
    Ok(result)
}

fn numbers(text: &str, limits: &Limits) -> Result<Vec<f64>> {
    parts(text, limits)?.into_iter().map(real).collect()
}

fn read_u32(bytes: &[u8], pos: &mut usize) -> Result<u32> {
    let end = pos.checked_add(4).ok_or(Error::Overflow("Matrix gem user data"))?;
    let word = bytes.get(*pos..end).ok_or(Error::Invalid("truncated Matrix gem user data"))?;
    *pos = end;
    Ok(u32::from_le_bytes(word.try_into().expect("four bytes")))
}

fn read_string(bytes: &[u8], pos: &mut usize, limits: &Limits) -> Result<String> {
    let len = read_u32(bytes, pos)? as usize;
    if len == 0 || len as u64 > limits.max_points { return Err(Error::Budget("Matrix gem string")); }
    let end = pos.checked_add(len.checked_mul(2).ok_or(Error::Overflow("Matrix gem string"))?)
        .ok_or(Error::Overflow("Matrix gem string"))?;
    let raw = bytes.get(*pos..end).ok_or(Error::Invalid("truncated Matrix gem string"))?;
    *pos = end;
    let mut units = Vec::new();
    units.try_reserve_exact(len).map_err(|_| Error::Budget("Matrix gem string"))?;
    units.extend(raw.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])));
    if units.pop() != Some(0) || units.contains(&0) { return Err(Error::Invalid("Matrix gem string terminator")); }
    String::from_utf16(&units).map_err(|_| Error::Invalid("Matrix gem UTF-16"))
}

impl MatrixGemGuides {
    /// Decode the observed RhinoScript v4 object-user-data payload, including
    /// its CRC. The caller must verify both user-data UUIDs and its owner.
    pub fn from_rhinoscript_payload(payload: &[u8], limits: &Limits) -> Result<Self> {
        if payload.len() < 9 || payload.len() as u64 > limits.max_bytes {
            return Err(Error::Invalid("Matrix gem user-data size"));
        }
        let data_len = payload.len() - 4;
        let stored = u32::from_le_bytes(payload[data_len..].try_into().expect("four bytes"));
        if crc32fast::hash(&payload[..data_len]) != stored { return Err(Error::Invalid("Matrix gem user-data CRC")); }
        if payload[0] != 0x40 { return Err(Error::Unsupported("Matrix gem user-data version")); }
        let mut pos = 1;
        let count = read_u32(&payload[..data_len], &mut pos)? as usize;
        if count as u64 > limits.max_points { return Err(Error::Budget("Matrix gem entries")); }
        let mut fields = BTreeMap::new();
        for _ in 0..count {
            if read_u32(&payload[..data_len], &mut pos)? != 3 { return Err(Error::Invalid("Matrix gem data entry")); }
            let section = read_string(&payload[..data_len], &mut pos, limits)?;
            let key = read_string(&payload[..data_len], &mut pos, limits)?;
            let value = read_string(&payload[..data_len], &mut pos, limits)?;
            if section == "MatrixICGem" && fields.insert(key, value).is_some() {
                return Err(Error::Invalid("duplicate Matrix gem field"));
            }
        }
        if pos != data_len || fields.get("ID").map(String::as_str) != Some("Gem") {
            return Err(Error::Invalid("Matrix gem user-data identity"));
        }
        Self::from_fields(&fields, limits)
    }

    /// Parse fields returned by the object-data reader. All coordinates stay in
    /// the original gem definition frame; no reference geometry is embedded.
    pub fn from_fields(fields: &BTreeMap<String, String>, limits: &Limits) -> Result<Self> {
        let points = parts(field(fields, "CPT0")?, limits)?;
        let mut poles = Vec::new();
        poles.try_reserve_exact(points.len()).map_err(|_| Error::Budget("Matrix gem points"))?;
        for value in points {
            let mut coords = value.split(',');
            let mut point = [0.0; 3];
            for coordinate in &mut point {
                *coordinate = real(coords.next().ok_or(Error::Invalid("Matrix gem point"))?)?;
            }
            if coords.next().is_some() { return Err(Error::Invalid("Matrix gem point")); }
            poles.push(point);
        }
        let weights = numbers(field(fields, "CPT2")?, limits)?;
        let degree = field(fields, "CPT3")?.parse::<usize>().map_err(|_| Error::Invalid("Matrix gem degree"))?;
        let mut knots = numbers(field(fields, "CPT1")?, limits)?;
        let domain = numbers(field(fields, "CPT4")?, limits)?;
        if domain.len() != 2 || degree == 0 || degree > limits.max_degree || poles.len() <= degree
            || knots.len() != poles.len().checked_add(degree).and_then(|v| v.checked_sub(1))
                .ok_or(Error::Overflow("Matrix gem knots"))? {
            return Err(Error::Invalid("Matrix gem NURBS"));
        }
        // openNURBS omits the superfluous first and last knots. Reconstruct
        // non-clamped extensions using ON_SuperfluousKnot's convention.
        let count = poles.len();
        let order = degree + 1;
        let mut first = knots[0];
        let mut last = *knots.last().ok_or(Error::Invalid("Matrix gem knots"))?;
        if order > 2 && count >= 2 * order - 2 && count >= 6 {
            if knots[0] < knots[order - 2] { first -= knots[count - order + 1] - knots[count - order]; }
            if knots[count - 1] < knots[knots.len() - 1] { last += knots[order + 1] - knots[order]; }
        }
        knots.insert(0, first);
        knots.push(last);
        let girdle = NurbsCurve { degree, poles, weights, knots, domain: [domain[0], domain[1]],
            periodic: false, reversed: false, seam: None };
        girdle.validate(limits)?;
        let count = field(fields, "ProngPointCount")?.parse::<usize>().map_err(|_| Error::Invalid("Matrix gem prong count"))?;
        if count as u64 > limits.max_points { return Err(Error::Budget("Matrix gem prongs")); }
        let mut prongs = Vec::new();
        prongs.try_reserve_exact(count).map_err(|_| Error::Budget("Matrix gem prongs"))?;
        for index in 0..count {
            let parameter = real(field(fields, &format!("ProngPoint{index}"))?)?;
            let group = field(fields, &format!("ProngPointLayer{index}"))?.parse::<i32>()
                .map_err(|_| Error::Invalid("Matrix gem prong group"))?;
            if parameter < girdle.domain[0] || parameter > girdle.domain[1] {
                return Err(Error::Invalid("Matrix gem prong parameter"));
            }
            prongs.push(MatrixGemProng { group, parameter });
        }
        Ok(Self { girdle, prongs })
    }

    /// Evaluate a stored parameter on the original rational girdle curve.
    pub fn prong_point(&self, index: usize, limits: &Limits) -> Result<Point3> {
        let parameter = self.prongs.get(index).ok_or(Error::Missing("Matrix gem prong"))?.parameter;
        let [start, end] = self.girdle.domain;
        point_at(&Curve::Nurbs(self.girdle.clone()), (parameter - start) / (end - start), limits)
    }
}
