// SPDX-License-Identifier: LGPL-2.1-or-later
//! Versioned Lamynus style interchange for locally converted Matrix style data.
//! Conversion preserves provenance; it does not grant rights to redistribute
//! the original data or imply that every builder can apply the resulting style.

use lamynus_core::{budget::Limits, gem_edits::StyleFileMetadata, Error, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use crate::matrix_style::MatrixStyle;

const SCHEMA: &str = "lamynus.converted_matrix_style.v1";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConvertedStyle {
    #[serde(default = "StyleFileMetadata::converted_mss")]
    metadata: StyleFileMetadata,
    schema: String,
    source_sha256: [u8; 32],
    fields: MatrixStyle,
}

/// Convert one locally supplied `.mss` to a versioned `.lamstyle` byte stream.
/// Unknown entries and floating-point bit patterns are preserved exactly.
pub fn convert_matrix_style(input: &[u8], limits: &Limits) -> Result<Vec<u8>> {
    let style = MatrixStyle::read(input, limits)?;
    if style.write(limits)? != input { return Err(Error::Invalid("Matrix style is not losslessly convertible")); }
    let converted = ConvertedStyle {
        metadata: StyleFileMetadata::converted_mss(),
        schema: SCHEMA.to_owned(),
        source_sha256: Sha256::digest(input).into(),
        fields: style,
    };
    let mut out = BoundedOutput { bytes: Vec::new(), max: limits.max_bytes };
    serde_json::to_writer(&mut out, &converted).map_err(|_| Error::Budget("Lamynus style output"))?;
    Ok(out.bytes)
}

/// Decode converted style data for inspection. The reconstructed Matrix
/// archive is checked against the stored digest before exposing its fields.
pub fn read_converted_style(input: &[u8], limits: &Limits) -> Result<MatrixStyle> {
    lamynus_archive::admit_json(input, limits)?;
    let converted: ConvertedStyle = serde_json::from_slice(input).map_err(|_| Error::Invalid("Lamynus converted style"))?;
    if converted.schema != SCHEMA { return Err(Error::Invalid("Lamynus converted style schema")); }
    if converted.metadata != StyleFileMetadata::converted_mss() {
        return Err(Error::Invalid("Lamynus converted style metadata"));
    }
    let reconstructed = converted.fields.write(limits)?;
    let digest: [u8; 32] = Sha256::digest(&reconstructed).into();
    if digest != converted.source_sha256 { return Err(Error::Invalid("Lamynus converted style checksum")); }
    Ok(converted.fields)
}

/// Distinguish imported archives from Lamynus's native gem-style store, which can
/// share the `.lamstyle` extension but has a different schema.
pub fn is_converted_style(input: &[u8], limits: &Limits) -> Result<bool> {
    lamynus_archive::admit_json(input, limits)?;
    // Inspect the schema without allocating a second complete copy of the
    // potentially large converted archive. Serde skips all unrelated fields.
    #[derive(Deserialize)]
    struct SchemaProbe { schema: Option<String> }
    let probe: SchemaProbe = serde_json::from_slice(input).map_err(|_| Error::Invalid("Lamynus style json"))?;
    Ok(probe.schema.as_deref() == Some(SCHEMA))
}

struct BoundedOutput { bytes: Vec<u8>, max: u64 }
impl std::io::Write for BoundedOutput {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        if self.bytes.len().checked_add(data.len()).is_none_or(|n| n as u64 > self.max) {
            return Err(std::io::Error::other("Lamynus style size"));
        }
        self.bytes.try_reserve(data.len()).map_err(|_| std::io::Error::other("Lamynus style allocation"))?;
        self.bytes.extend_from_slice(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}
