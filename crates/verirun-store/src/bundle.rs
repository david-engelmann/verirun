//! Filesystem export, verification, and atomic-before-commit import for
//! portable `"VRB1"` run bundles (`INV-BND-1..4`).

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use verirun_core::bundle::{
    BundleError, VerifiedBundle, encode_bundle, manifest_blob_references, verify_bundle_bytes,
};
use verirun_core::digest::Digest;
use verirun_core::error::VerifyError;
use verirun_core::manifest::Manifest;
use verirun_core::parse::parse;
use verirun_store_error::StoreError;

use crate::cas_fs::Cas;
use crate::sha256::Sha256Factory;

mod verirun_store_error {
    pub use crate::error::StoreError;
}

/// Summary returned after exporting a manifest and its blob closure to a `"VRB1"` bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportOutcome {
    /// Digest of the exported manifest.
    pub manifest_digest: Digest,
    /// Merkle root of the verified manifest.
    pub merkle_root: Digest,
    /// Number of distinct blobs packaged inside the bundle.
    pub blob_count: usize,
    /// Total byte length written to the output bundle file.
    pub bundle_bytes: usize,
}

/// Summary returned after verifying and importing a `"VRB1"` bundle into a CAS store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportOutcome {
    /// Digest of the imported manifest.
    pub manifest_digest: Digest,
    /// Merkle root of the imported manifest.
    pub merkle_root: Digest,
    /// Number of distinct blobs ensured in the store.
    pub blob_count: usize,
    /// Whether the manifest was pinned after import.
    pub pinned: bool,
}

/// Error returned by store-level `"VRB1"` bundle operations.
#[derive(Debug)]
pub enum StoreBundleError {
    /// Underlying CAS read/write failure.
    Store {
        /// Store error detail.
        source: StoreError,
    },
    /// Bundle framing or cryptographic verification failure.
    Bundle {
        /// Core bundle verification error.
        source: BundleError,
    },
    /// File I/O failure reading or writing the caller-supplied bundle path.
    Io {
        /// Path targeted by the read or write.
        path: PathBuf,
        /// Underlying OS I/O error.
        source: std::io::Error,
    },
}

impl std::fmt::Display for StoreBundleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Store { source } => write!(f, "{source}"),
            Self::Bundle { source } => write!(f, "{source}"),
            Self::Io { path, source } => {
                write!(f, "bundle I/O failed at {}: {source}", path.display())
            }
        }
    }
}

impl std::error::Error for StoreBundleError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Store { source } => Some(source),
            Self::Bundle { source } => Some(source),
            Self::Io { source, .. } => Some(source),
        }
    }
}

impl From<StoreError> for StoreBundleError {
    fn from(source: StoreError) -> Self {
        Self::Store { source }
    }
}

impl From<BundleError> for StoreBundleError {
    fn from(source: BundleError) -> Self {
        Self::Bundle { source }
    }
}

impl From<VerifyError> for StoreBundleError {
    fn from(source: VerifyError) -> Self {
        Self::Bundle {
            source: BundleError::Verify { source },
        }
    }
}

type VerifiedManifestData = (Vec<u8>, Manifest, BTreeMap<Digest, Vec<u8>>);

fn read_verified_manifest_and_blobs(
    cas: &Cas,
    expected: &Digest,
) -> Result<VerifiedManifestData, VerifyError> {
    let manifest_bytes = match cas.read_to_vec(expected) {
        Ok(bytes) => bytes,
        Err(StoreError::Integrity { actual, .. }) => {
            return Err(VerifyError::ManifestDigestMismatch {
                expected: *expected,
                actual,
            });
        }
        Err(StoreError::Missing { .. }) => {
            return Err(VerifyError::ManifestMissing { digest: *expected });
        }
        Err(source) => {
            return Err(VerifyError::ManifestUnreadable {
                digest: *expected,
                detail: source.to_string(),
            });
        }
    };

    let value = parse(&manifest_bytes).map_err(|source| VerifyError::NonCanonicalManifest {
        detail: format!("the manifest bytes do not parse: {source}"),
    })?;
    let manifest =
        Manifest::from_value(&value).map_err(|source| VerifyError::MalformedManifest { source })?;
    let reencoded =
        manifest
            .canonical_bytes()
            .map_err(|source| VerifyError::NonCanonicalManifest {
                detail: format!("re-encoding the manifest failed: {source}"),
            })?;
    if reencoded != manifest_bytes {
        return Err(VerifyError::NonCanonicalManifest {
            detail: "the stored bytes differ from the canonical encoding of their content"
                .to_string(),
        });
    }

    let recomputed = manifest.recompute_root(cas.factory());
    if recomputed != manifest.merkle_root {
        return Err(VerifyError::RootMismatch {
            stored: manifest.merkle_root,
            recomputed,
        });
    }

    let references = manifest_blob_references(&manifest);
    let mut blobs = BTreeMap::new();
    for (digest, task_id, path) in &references {
        let bytes = match cas.read_to_vec(digest) {
            Ok(bytes) => bytes,
            Err(StoreError::Integrity { actual, .. }) => {
                return Err(VerifyError::BlobMismatch {
                    expected: *digest,
                    actual,
                    task_id: task_id.clone(),
                    path: path.clone(),
                });
            }
            Err(StoreError::Missing { .. }) => {
                return Err(VerifyError::BlobMissing {
                    digest: *digest,
                    task_id: task_id.clone(),
                    path: path.clone(),
                });
            }
            Err(source) => {
                return Err(VerifyError::BlobUnreadable {
                    digest: *digest,
                    task_id: task_id.clone(),
                    path: path.clone(),
                    detail: source.to_string(),
                });
            }
        };
        blobs.insert(*digest, bytes);
    }

    for record in &manifest.tasks {
        for artifact in &record.artifacts {
            if let Some(blob) = blobs.get(&artifact.digest)
                && blob.len() as u64 != artifact.bytes
            {
                return Err(VerifyError::ArtifactSizeMismatch {
                    digest: artifact.digest,
                    expected: artifact.bytes,
                    actual: blob.len() as u64,
                    task_id: record.task_id.clone(),
                    path: artifact.path.clone(),
                });
            }
        }
    }

    Ok((manifest_bytes, manifest, blobs))
}

/// Verify `manifest_digest` inside `cas` and write a portable `"VRB1"` bundle
/// to `output_path`.
///
/// # Errors
///
/// Returns [`StoreBundleError`] if verification fails in `cas` or writing `output_path` fails.
pub fn export_bundle(
    cas: &Cas,
    manifest_digest: &Digest,
    output_path: &Path,
) -> Result<ExportOutcome, StoreBundleError> {
    let (manifest_bytes, manifest, blobs) = read_verified_manifest_and_blobs(cas, manifest_digest)?;
    let encoded = encode_bundle(manifest_digest, &manifest_bytes, &blobs);
    if let Some(parent) = output_path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|source| StoreBundleError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let mut file = File::create(output_path).map_err(|source| StoreBundleError::Io {
        path: output_path.to_path_buf(),
        source,
    })?;
    file.write_all(&encoded)
        .and_then(|()| file.sync_all())
        .map_err(|source| StoreBundleError::Io {
            path: output_path.to_path_buf(),
            source,
        })?;
    Ok(ExportOutcome {
        manifest_digest: *manifest_digest,
        merkle_root: manifest.merkle_root,
        blob_count: blobs.len(),
        bundle_bytes: encoded.len(),
    })
}

/// Read and cryptographically verify a `"VRB1"` bundle file without touching any CAS store.
///
/// # Errors
///
/// Returns [`StoreBundleError`] when reading `bundle_path` fails or any framing
/// or cryptographic verification check rejects the bundle.
pub fn verify_bundle(bundle_path: &Path) -> Result<VerifiedBundle, StoreBundleError> {
    let bytes = std::fs::read(bundle_path).map_err(|source| StoreBundleError::Io {
        path: bundle_path.to_path_buf(),
        source,
    })?;
    verify_bundle_bytes(&bytes, &Sha256Factory).map_err(Into::into)
}

/// Verify a `"VRB1"` bundle in full before writing its manifest and blobs into `cas`.
///
/// If verification fails, zero files are written to `cas`.
///
/// # Errors
///
/// Returns [`StoreBundleError`] if verification fails or writing to `cas` fails.
pub fn import_bundle(
    bundle_path: &Path,
    cas: &Cas,
    pin: bool,
) -> Result<ImportOutcome, StoreBundleError> {
    let verified = verify_bundle(bundle_path)?;
    for bytes in verified.blobs.values() {
        cas.put_bytes(bytes)?;
    }
    cas.put_bytes(&verified.manifest_bytes)?;
    if pin {
        cas.pin_manifest(&verified.manifest_digest)?;
    }
    Ok(ImportOutcome {
        manifest_digest: verified.manifest_digest,
        merkle_root: verified.manifest.merkle_root,
        blob_count: verified.blobs.len(),
        pinned: pin,
    })
}
