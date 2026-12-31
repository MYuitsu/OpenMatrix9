// SPDX-License-Identifier: LGPL-2.1-or-later
//! Host adapter for the native openNURBS 3DM reader/writer.
//!
//! The native executable is admitted by path **and** SHA-256 before it is run; the path and digest
//! come from trusted application configuration, never from a document or a user data file. The Rust
//! side owns the transaction, identity, import/export capture and publication; the native side owns
//! only openNURBS parsing/writing.

use lamynus_core::{
    Error, Result,
    identity::{DocumentId, ObjectId},
    transaction::{Cancellation, TransactionCoordinator},
};
use lamynus_exchange::{
    BrepMode, ExportCapture, ExportReceipt, ImportCapture, ImportMode, ImportOptions,
    ImportReceipt, NativeExchange,
};
use lamynus_native_owner::{NativeProgram, ProcessLimits};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

pub const NATIVE_PATH_ENV: &str = "LAMYNUS_EXCHANGE_NATIVE";
pub const NATIVE_SHA256_ENV: &str = "LAMYNUS_EXCHANGE_NATIVE_SHA256";

/// A configured native 3DM reader/writer and its process limits.
pub struct ThreeDmHost {
    exchange: NativeExchange,
    #[cfg(feature = "occt-brep")]
    import_cache: Option<std::sync::Mutex<Option<std::sync::Arc<crate::session::BrepArchiveCache>>>>,
    program: PathBuf,
    fingerprint: [u8; 32],
}

fn parse_fingerprint(text: &str) -> Result<[u8; 32]> {
    let text = text.trim();
    if text.len() != 64 || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(Error::Invalid("native exchange fingerprint"));
    }
    let mut fingerprint = [0u8; 32];
    for (index, slot) in fingerprint.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&text[index * 2..index * 2 + 2], 16)
            .map_err(|_| Error::Invalid("native exchange fingerprint"))?;
    }
    Ok(fingerprint)
}

impl ThreeDmHost {
    /// Admit `path` after checking the trusted fingerprint, then build the exchange owner.
    pub fn admit(path: &Path, fingerprint: [u8; 32]) -> Result<Self> {
        if !path.is_absolute() {
            return Err(Error::Invalid("native exchange absolute path"));
        }
        let program = NativeProgram::admit(path, fingerprint)
            .map_err(|error| Error::Io(format!("native exchange admission: {error:?}")))?;
        let exchange = NativeExchange::new(program, ProcessLimits::default())?;
        Ok(Self {
            exchange,
            #[cfg(feature = "occt-brep")]
            import_cache: None,
            program: path.to_path_buf(),
            fingerprint,
        })
    }

    /// Development/CLI configuration: `LAMYNUS_EXCHANGE_NATIVE` (absolute path) and
    /// `LAMYNUS_EXCHANGE_NATIVE_SHA256` (64 hex digits). A packaged application should provide the same
    /// values from its signed layout/manifest instead of the environment.
    pub fn from_environment() -> Result<Self> {
        let path =
            std::env::var_os(NATIVE_PATH_ENV).ok_or(Error::Missing("LAMYNUS_EXCHANGE_NATIVE"))?;
        let text = std::env::var(NATIVE_SHA256_ENV)
            .map_err(|_| Error::Missing("LAMYNUS_EXCHANGE_NATIVE_SHA256"))?;
        Self::admit(Path::new(&path), parse_fingerprint(&text)?)
    }

    /// Packaged layout: the native exchange executable beside the application.
    /// Its .sha256 file is adjacent on Windows and stored in Resources in a
    /// macOS app. This function never trusts a digest selected by a document.
    pub fn from_application_layout() -> Result<Self> {
        let executable = std::env::current_exe().map_err(|error| Error::Io(error.to_string()))?;
        let directory = executable
            .parent()
            .ok_or(Error::Missing("application directory"))?;
        Self::from_directory(directory)
    }

    /// Load the layout from an explicit application directory. Exposed for packaging tests and
    /// launchers whose executable directory is not the layout root.
    pub fn from_directory(directory: &Path) -> Result<Self> {
        for candidate in [directory.to_path_buf(), directory.join("bin")] {
            let program = candidate.join(if cfg!(windows) {
                "lamynus-exchange-native.exe"
            } else {
                "lamynus-exchange-native"
            });
            if !program.is_file() {
                continue;
            }
            let mut digest = program.with_extension("sha256");
            if cfg!(target_os = "macos") && candidate.ends_with("Contents/MacOS") {
                digest = candidate.parent()
                    .ok_or(Error::Missing("application contents directory"))?
                    .join("Resources/lamynus-exchange-native.sha256");
            }
            let text =
                std::fs::read_to_string(&digest).map_err(|error| Error::Io(error.to_string()))?;
            return Self::admit(&program, parse_fingerprint(&text)?);
        }
        Err(Error::Missing("lamynus-exchange-native application layout"))
    }

    /// Packaged layout first, environment seam second. A deployment that forbids an environment
    /// override calls [`Self::from_application_layout`] directly.
    pub fn configured() -> Result<Self> {
        Self::from_application_layout().or_else(|_| Self::from_environment())
    }

    /// Reserve the larger native process and both capture buffers through the
    /// coordinator before execution. Small documents keep the library limits.
    pub(crate) fn for_import(limits: &lamynus_core::budget::Limits) -> Result<Self> {
        let mut host = Self::configured()?;
        #[cfg(feature = "occt-brep")]
        { host.import_cache = Some(Default::default()); }
        if limits.max_bytes >= 2 * 1024 * 1024 * 1024 {
            let program = NativeProgram::admit(&host.program, host.fingerprint)
                .map_err(|error| Error::Io(format!("native exchange admission: {error:?}")))?;
            host.exchange = NativeExchange::new(program, ProcessLimits {
                stdout_bytes: if limits.max_bytes >= 6 << 30 { 256 << 20 } else { 64 << 20 },
                native_committed_bytes: if limits.max_bytes >= 6 << 30 { 1024 << 20 } else { 512 << 20 },
                deadline: std::time::Duration::from_secs(90),
                ..Default::default()
            })?;
        }
        Ok(host)
    }

    #[cfg(feature = "occt-brep")]
    pub(crate) fn seed_import_cache(&self, previous: Option<std::sync::Arc<crate::session::BrepArchiveCache>>) {
        if let Some(cache) = &self.import_cache {
            *cache.lock().unwrap_or_else(|e| e.into_inner()) = previous;
        }
    }
    #[cfg(feature = "occt-brep")]
    pub(crate) fn take_import_cache(&self) -> Option<std::sync::Arc<crate::session::BrepArchiveCache>> {
        self.import_cache.as_ref()?.lock().unwrap_or_else(|e| e.into_inner()).take()
    }

    pub fn program(&self) -> &Path {
        &self.program
    }

    pub fn fingerprint(&self) -> [u8; 32] {
        self.fingerprint
    }

    /// Import `source` into an existing document and commit it as one transaction.
    pub fn import(
        &self,
        coordinator: &mut TransactionCoordinator,
        document: DocumentId,
        source: &Path,
        cancel: &Cancellation,
    ) -> Result<ImportReceipt> {
        self.import_with_options(
            coordinator,
            document,
            source,
            &ImportOptions {
                // Best effort keeps editable BReps while retaining an unconvertible one as opaque;
                // a single difficult BRep no longer aborts the whole import.
                mode: ImportMode::Geometry,
                brep: if cfg!(feature = "occt-brep") {
                    BrepMode::EditableBestEffort
                } else {
                    BrepMode::RetainOpaque
                },
                ..ImportOptions::default()
            },
            cancel,
        )
    }

    pub fn import_with_options(
        &self,
        coordinator: &mut TransactionCoordinator,
        document: DocumentId,
        source: &Path,
        options: &ImportOptions,
        cancel: &Cancellation,
    ) -> Result<ImportReceipt> {
        self.import_with_metadata(coordinator, document, source, options, None, cancel)
    }

    pub fn import_with_metadata(
        &self,
        coordinator: &mut TransactionCoordinator,
        document: DocumentId,
        source: &Path,
        options: &ImportOptions,
        metadata: Option<&lamynus_exchange::three_dm::ThreeDmLayerSnapshot>,
        cancel: &Cancellation,
    ) -> Result<ImportReceipt> {
        let (transaction, receipt) = self.prepare_import_with_metadata(coordinator, document, source, options, metadata, cancel)?;
        coordinator.commit(transaction)?;
        Ok(receipt)
    }

    /// Prepare the native import without publishing it, so an interactive
    /// controller can build its dependent scene before committing.
    pub fn prepare_import_with_metadata(
        &self,
        coordinator: &TransactionCoordinator,
        document: DocumentId,
        source: &Path,
        options: &ImportOptions,
        metadata: Option<&lamynus_exchange::three_dm::ThreeDmLayerSnapshot>,
        cancel: &Cancellation,
    ) -> Result<(lamynus_core::transaction::PreparedTransaction, ImportReceipt)> {
        let prepared = self.prepare_native_import(coordinator, document, source, options, cancel)?;
        if let Some(metadata) = metadata {
            prepared.verify_equivalent_clipboard_metadata(metadata, coordinator)?;
        }
        prepared.prepare(coordinator, cancel)
    }

    /// Keep the native import private while a caller plans dependent output.
    pub fn prepare_native_import(
        &self, coordinator: &TransactionCoordinator, document: DocumentId, source: &Path,
        options: &ImportOptions, cancel: &Cancellation,
    ) -> Result<lamynus_exchange::PreparedNativeImport> {
        let capture = ImportCapture::target(coordinator, document)?;
        let staging = std::env::temp_dir();
        #[cfg(feature = "occt-brep")]
        let prepared = {
            let bridge = crate::brep_bridge::OcctBrepBridge;
            let tracked = self.import_cache.as_ref().map(|cache|
                crate::brep_bridge::DocumentImportBridge { coordinator, cache, cancel });
            let bridge: &dyn lamynus_exchange::BrepBridge = match &tracked {
                Some(tracked) => tracked,
                None => &bridge,
            };
            self.exchange.prepare_import_with_brep(
                coordinator,
                capture,
                source,
                &staging,
                options,
                Some(bridge),
                cancel,
            )?
        };
        #[cfg(not(feature = "occt-brep"))]
        let prepared = self.exchange.prepare_import(
            coordinator,
            capture,
            source,
            &staging,
            options,
            cancel,
        )?;
        Ok(prepared)
    }

    /// Export the document's current state to `target`. The native writer publishes to a private
    /// staged file first; `publish` performs the final atomic rename only after inspection.
    pub fn export(
        &self,
        coordinator: &TransactionCoordinator,
        document: DocumentId,
        target: &Path,
        cancel: &Cancellation,
    ) -> Result<ExportReceipt> {
        let capture = ExportCapture::all(coordinator, document)?;
        self.export_capture(coordinator, capture, target, cancel)
    }

    /// Export only selected objects, preserving their current geometry and block dependencies.
    pub fn export_selected(
        &self,
        coordinator: &TransactionCoordinator,
        document: DocumentId,
        selected: &[ObjectId],
        target: &Path,
        cancel: &Cancellation,
    ) -> Result<ExportReceipt> {
        let capture = ExportCapture::selected(coordinator, document, selected)?;
        self.export_capture(coordinator, capture, target, cancel)
    }

    fn export_capture(
        &self,
        coordinator: &TransactionCoordinator,
        capture: ExportCapture,
        target: &Path,
        cancel: &Cancellation,
    ) -> Result<ExportReceipt> {
        #[cfg(feature = "occt-brep")]
        let validated = {
            let bridge = crate::brep_bridge::OcctBrepBridge;
            self.exchange
                .prepare_with_brep(coordinator, capture, target, cancel, Some(&bridge))?
        };
        #[cfg(not(feature = "occt-brep"))]
        let validated = self
            .exchange
            .prepare(coordinator, capture, target, cancel)?;
        validated.publish(coordinator, cancel)
    }
}

/// Format a fingerprint as lowercase hex for receipts/configuration.
pub fn fingerprint_hex(fingerprint: [u8; 32]) -> String {
    fingerprint
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Native program environment key and digest used by the CLI tests and development launcher.
pub fn native_arguments(path: &Path, fingerprint: [u8; 32]) -> Vec<OsString> {
    vec![
        OsString::from(NATIVE_PATH_ENV),
        path.as_os_str().to_owned(),
        OsString::from(NATIVE_SHA256_ENV),
        OsString::from(fingerprint_hex(fingerprint)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_requires_exactly_64_hex_digits() {
        let valid = "9bea4c8066ef4a1c206b2be5a36302f8926f7fdc6087af5d20b417d0cf103ea6";
        let parsed = parse_fingerprint(valid).unwrap();
        assert_eq!(fingerprint_hex(parsed), valid);
        for invalid in [
            "",
            "00",
            &valid[..63],
            &format!("{valid}0"),
            "gggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggg",
        ] {
            assert!(parse_fingerprint(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn absolute_path_and_trusted_digest_are_required() {
        let digest = [0u8; 32];
        assert!(ThreeDmHost::admit(Path::new("relative-native.exe"), digest).is_err());
        let missing = std::env::temp_dir().join("lamynus-no-such-native.exe");
        assert!(ThreeDmHost::admit(&missing, digest).is_err());
    }

    #[test]
    fn packaged_layout_reads_the_sibling_digest_before_admission() {
        use sha2::{Digest, Sha256};
        let folder = std::env::temp_dir().join(format!("lamynus-layout-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&folder).unwrap();
        let executable = folder.join("lamynus-exchange-native.exe");
        std::fs::write(&executable, b"owned native executable bytes").unwrap();
        let digest: [u8; 32] = Sha256::digest(std::fs::read(&executable).unwrap()).into();
        std::fs::write(
            folder.join("lamynus-exchange-native.sha256"),
            fingerprint_hex(digest),
        )
        .unwrap();
        let host = ThreeDmHost::from_directory(&folder).unwrap();
        assert_eq!(host.fingerprint(), digest);
        assert_eq!(host.program(), executable.as_path());
        std::fs::write(folder.join("lamynus-exchange-native.sha256"), "00").unwrap();
        assert!(ThreeDmHost::from_directory(&folder).is_err());
        drop(host);
        std::fs::remove_file(executable).unwrap();
        std::fs::remove_file(folder.join("lamynus-exchange-native.sha256")).unwrap();
        std::fs::remove_dir(folder).unwrap();
    }
}
