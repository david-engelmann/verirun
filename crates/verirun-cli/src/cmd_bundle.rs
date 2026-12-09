//! The `export`, `verify-bundle`, and `import` commands for portable `"VRB1"` bundles.

use std::path::Path;

use verirun_core::bundle::VerifiedBundle;
use verirun_core::digest::Digest;
use verirun_store::bundle::{
    ExportOutcome, ImportOutcome, StoreBundleError, export_bundle as store_export,
    verify_bundle as store_verify,
};
use verirun_store::cas_fs::Cas;

use crate::CliError;

fn map_bundle_err(err: StoreBundleError) -> CliError {
    match err {
        StoreBundleError::Store { source } => CliError::Store { source },
        StoreBundleError::Bundle { source } => CliError::Bundle { source },
        StoreBundleError::Io { path, source } => CliError::BundleIo { path, source },
    }
}

/// Exports `manifest_digest` and its verified blob closure from `cas_root` to `output_path`.
///
/// # Errors
///
/// Returns [`CliError`] if the store cannot be opened, verification fails, or
/// writing `output_path` fails.
pub fn export(
    cas_root: &Path,
    manifest_digest: &Digest,
    output_path: &Path,
) -> Result<ExportOutcome, CliError> {
    let cas = Cas::open_existing(cas_root).map_err(|source| CliError::Store { source })?;
    store_export(&cas, manifest_digest, output_path).map_err(map_bundle_err)
}

/// Verifies a standalone `"VRB1"` bundle file at `bundle_path` offline.
///
/// # Errors
///
/// Returns [`CliError::BundleIo`] if reading `bundle_path` fails and
/// [`CliError::Bundle`] if any framing or integrity check fails.
pub fn verify_bundle(bundle_path: &Path) -> Result<VerifiedBundle, CliError> {
    store_verify(bundle_path).map_err(map_bundle_err)
}

/// Verifies a `"VRB1"` bundle completely and imports its manifest and blobs into `cas_root`.
///
/// # Errors
///
/// Returns [`CliError`] if bundle verification or store persistence fails.
pub fn import(bundle_path: &Path, cas_root: &Path, pin: bool) -> Result<ImportOutcome, CliError> {
    let verified = store_verify(bundle_path).map_err(map_bundle_err)?;
    let cas = Cas::open(cas_root).map_err(|source| CliError::Store { source })?;
    for bytes in verified.blobs.values() {
        cas.put_bytes(bytes)
            .map_err(|source| CliError::Store { source })?;
    }
    cas.put_bytes(&verified.manifest_bytes)
        .map_err(|source| CliError::Store { source })?;
    if pin {
        cas.pin_manifest(&verified.manifest_digest)
            .map_err(|source| CliError::Store { source })?;
    }
    Ok(ImportOutcome {
        manifest_digest: verified.manifest_digest,
        merkle_root: verified.manifest.merkle_root,
        blob_count: verified.blobs.len(),
        pinned: pin,
    })
}
