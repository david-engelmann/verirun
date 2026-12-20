//! Filesystem export, streaming verification, and atomic-before-commit import for
//! portable `"VRB1"` run bundles (`INV-BND-1..4`, `INV-CAS-8`).

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use verirun_core::bundle::{
    BUNDLE_HEADER_BYTES, BUNDLE_MAGIC, BUNDLE_VERSION, BundleError, MAX_MANIFEST_BYTES,
    VerifiedBundle, manifest_blob_references, verify_bundle_bytes,
};
use verirun_core::canonical;
use verirun_core::cas::STREAM_BUFFER_BYTES;
use verirun_core::digest::{Digest, DomainTag, TaskStatus, begin, hash_bytes};
use verirun_core::error::VerifyError;
use verirun_core::manifest::{Manifest, TaskRecord};
use verirun_core::parse::parse;
use verirun_platform::{rename_replace, sync_directory};
use verirun_store_error::StoreError;

use crate::cas_fs::{Cas, process_nonce};
use crate::sha256::Sha256Factory;

mod verirun_store_error {
    pub use crate::error::StoreError;
}

static EXPORT_TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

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

/// Streaming verification summary for a `"VRB1"` bundle without retaining blob payloads in RAM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedBundleSummary {
    /// Verified manifest blob digest.
    pub manifest_digest: Digest,
    /// Verified canonical manifest bytes.
    pub manifest_bytes: Vec<u8>,
    /// Parsed and Merkle-verified manifest structure.
    pub manifest: Manifest,
    /// Number of distinct blobs carried and verified inside the bundle.
    pub blob_count: usize,
    /// Every blob record's digest in wire order, as verified.
    /// The commit pass of an import checks its re-read against
    /// this list before writing anything under a digest the
    /// summary did not verify.
    pub blob_digests: Vec<Digest>,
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

type StreamingVerifiedManifest = (Vec<u8>, Manifest, BTreeMap<Digest, u64>);

fn verify_and_measure_manifest_closure(
    cas: &Cas,
    expected: &Digest,
) -> Result<StreamingVerifiedManifest, VerifyError> {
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

    let manifest = verify_parsed_manifest(&manifest_bytes, cas.factory())?;

    let references = manifest_blob_references(&manifest);
    let mut blob_sizes = BTreeMap::new();
    for (digest, task_id, path) in &references {
        let len = match cas.copy_to(digest, &mut io::sink()) {
            Ok(len) => len,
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
        blob_sizes.insert(*digest, len);
    }

    verify_artifact_lengths(&manifest, &blob_sizes)?;

    Ok((manifest_bytes, manifest, blob_sizes))
}

fn verify_parsed_manifest(
    manifest_bytes: &[u8],
    factory: &dyn verirun_core::digest::HasherFactory,
) -> Result<Manifest, VerifyError> {
    let value = parse(manifest_bytes).map_err(|source| VerifyError::NonCanonicalManifest {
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

    let recomputed = manifest.recompute_root(factory);
    if recomputed != manifest.merkle_root {
        return Err(VerifyError::RootMismatch {
            stored: manifest.merkle_root,
            recomputed,
        });
    }
    Ok(manifest)
}

fn verify_artifact_lengths(
    manifest: &Manifest,
    blob_sizes: &BTreeMap<Digest, u64>,
) -> Result<(), VerifyError> {
    for record in &manifest.tasks {
        for artifact in &record.artifacts {
            if let Some(&actual) = blob_sizes.get(&artifact.digest)
                && actual != artifact.bytes
            {
                return Err(VerifyError::ArtifactSizeMismatch {
                    digest: artifact.digest,
                    expected: artifact.bytes,
                    actual,
                    task_id: record.task_id.clone(),
                    path: artifact.path.clone(),
                });
            }
        }
    }
    Ok(())
}

fn temp_export_path(output_path: &Path) -> PathBuf {
    let file_name = output_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("bundle.vrb");
    let seq = EXPORT_TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nonce = process_nonce();
    let tmp_name = format!(
        "{file_name}.verirun.{}.{seq}.{nonce:016x}.tmp",
        std::process::id()
    );
    match output_path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(tmp_name),
        _ => PathBuf::from(tmp_name),
    }
}

fn write_slice_counted(
    writer: &mut BufWriter<File>,
    path: &Path,
    data: &[u8],
    acc: &mut u64,
) -> Result<(), StoreBundleError> {
    writer
        .write_all(data)
        .map_err(|source| StoreBundleError::Io {
            path: path.to_path_buf(),
            source,
        })?;
    *acc = acc.saturating_add(data.len() as u64);
    Ok(())
}

fn stream_export_to_file(
    cas: &Cas,
    manifest_digest: &Digest,
    manifest_bytes: &[u8],
    blob_sizes: &BTreeMap<Digest, u64>,
    tmp_path: &Path,
    output_path: &Path,
) -> Result<u64, StoreBundleError> {
    let file = File::create_new(tmp_path).map_err(|source| StoreBundleError::Io {
        path: tmp_path.to_path_buf(),
        source,
    })?;
    let mut writer = BufWriter::with_capacity(STREAM_BUFFER_BYTES, file);
    let mut total_written: u64 = 0;

    write_slice_counted(&mut writer, tmp_path, &BUNDLE_MAGIC, &mut total_written)?;
    write_slice_counted(
        &mut writer,
        tmp_path,
        &BUNDLE_VERSION.to_le_bytes(),
        &mut total_written,
    )?;
    write_slice_counted(
        &mut writer,
        tmp_path,
        &0_u16.to_le_bytes(),
        &mut total_written,
    )?;
    write_slice_counted(
        &mut writer,
        tmp_path,
        manifest_digest.as_bytes(),
        &mut total_written,
    )?;
    write_slice_counted(
        &mut writer,
        tmp_path,
        &(manifest_bytes.len() as u64).to_le_bytes(),
        &mut total_written,
    )?;
    write_slice_counted(
        &mut writer,
        tmp_path,
        &(blob_sizes.len() as u64).to_le_bytes(),
        &mut total_written,
    )?;
    write_slice_counted(&mut writer, tmp_path, manifest_bytes, &mut total_written)?;

    for (digest, &expected_len) in blob_sizes {
        write_slice_counted(&mut writer, tmp_path, digest.as_bytes(), &mut total_written)?;
        write_slice_counted(
            &mut writer,
            tmp_path,
            &expected_len.to_le_bytes(),
            &mut total_written,
        )?;
        let copied = cas.copy_to(digest, &mut writer)?;
        if copied != expected_len {
            return Err(StoreBundleError::Bundle {
                source: BundleError::Verify {
                    source: VerifyError::BlobUnreadable {
                        digest: *digest,
                        task_id: String::new(),
                        path: String::new(),
                        detail: format!(
                            "blob length changed from {expected_len} to {copied} during export"
                        ),
                    },
                },
            });
        }
        total_written = total_written.saturating_add(copied);
    }

    writer.flush().map_err(|source| StoreBundleError::Io {
        path: tmp_path.to_path_buf(),
        source,
    })?;
    let file = writer.into_inner().map_err(|err| StoreBundleError::Io {
        path: tmp_path.to_path_buf(),
        source: err.into_error(),
    })?;
    file.sync_all().map_err(|source| StoreBundleError::Io {
        path: tmp_path.to_path_buf(),
        source,
    })?;
    drop(file);
    rename_replace(tmp_path, output_path).map_err(|source| StoreBundleError::Io {
        path: output_path.to_path_buf(),
        source,
    })?;
    let parent_dir = match output_path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    sync_directory(parent_dir).map_err(|source| StoreBundleError::Io {
        path: parent_dir.to_path_buf(),
        source,
    })?;
    Ok(total_written)
}

/// Verify `manifest_digest` inside `cas` and stream a portable `"VRB1"` bundle
/// atomically to `output_path` in `64 KiB` chunks (`INV-CAS-8`).
///
/// # Errors
///
/// Returns [`StoreBundleError`] if verification fails in `cas` or writing `output_path` fails.
pub fn export_bundle(
    cas: &Cas,
    manifest_digest: &Digest,
    output_path: &Path,
) -> Result<ExportOutcome, StoreBundleError> {
    let (manifest_bytes, manifest, blob_sizes) =
        verify_and_measure_manifest_closure(cas, manifest_digest)?;
    if let Some(parent) = output_path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|source| StoreBundleError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }

    let tmp_path = temp_export_path(output_path);
    let total_written = match stream_export_to_file(
        cas,
        manifest_digest,
        &manifest_bytes,
        &blob_sizes,
        &tmp_path,
        output_path,
    ) {
        Ok(bytes) => bytes,
        Err(err) => {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(err);
        }
    };

    Ok(ExportOutcome {
        manifest_digest: *manifest_digest,
        merkle_root: manifest.merkle_root,
        blob_count: blob_sizes.len(),
        bundle_bytes: usize::try_from(total_written).unwrap_or(usize::MAX),
    })
}

struct BundleHeader {
    manifest_digest: Digest,
    manifest_len: u64,
    blob_count: u64,
}

fn read_exact_or_truncated(
    reader: &mut BufReader<File>,
    bundle_path: &Path,
    buf: &mut [u8],
    stage: &'static str,
) -> Result<(), StoreBundleError> {
    let mut offset = 0;
    while offset < buf.len() {
        match reader.read(&mut buf[offset..]) {
            Ok(0) => {
                return Err(StoreBundleError::Bundle {
                    source: BundleError::Truncated {
                        stage,
                        expected: buf.len(),
                        actual: offset,
                    },
                });
            }
            Ok(n) => offset += n,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => {}
            Err(source) => {
                return Err(StoreBundleError::Io {
                    path: bundle_path.to_path_buf(),
                    source,
                });
            }
        }
    }
    Ok(())
}

fn read_bundle_header(
    reader: &mut BufReader<File>,
    bundle_path: &Path,
) -> Result<BundleHeader, StoreBundleError> {
    let mut hdr = [0_u8; BUNDLE_HEADER_BYTES];
    read_exact_or_truncated(reader, bundle_path, &mut hdr, "header")?;

    let found = [hdr[0], hdr[1], hdr[2], hdr[3]];
    if found != BUNDLE_MAGIC {
        return Err(BundleError::BadMagic { found }.into());
    }
    let version = u16::from_le_bytes([hdr[4], hdr[5]]);
    if version != BUNDLE_VERSION {
        return Err(BundleError::UnsupportedVersion { version }.into());
    }
    let flags = u16::from_le_bytes([hdr[6], hdr[7]]);
    if flags != 0 {
        return Err(BundleError::NonZeroFlags { flags }.into());
    }

    let mut manifest_bytes_raw = [0_u8; 32];
    manifest_bytes_raw.copy_from_slice(&hdr[8..40]);
    let manifest_digest = Digest::from_bytes(manifest_bytes_raw);

    let mut manifest_len_raw = [0_u8; 8];
    manifest_len_raw.copy_from_slice(&hdr[40..48]);
    let manifest_len = u64::from_le_bytes(manifest_len_raw);

    let mut blob_count_raw = [0_u8; 8];
    blob_count_raw.copy_from_slice(&hdr[48..56]);
    let blob_count = u64::from_le_bytes(blob_count_raw);

    Ok(BundleHeader {
        manifest_digest,
        manifest_len,
        blob_count,
    })
}

fn count_trailing_bytes(
    reader: &mut BufReader<File>,
    bundle_path: &Path,
    buf: &mut [u8],
) -> Result<usize, StoreBundleError> {
    let mut total: usize = 0;
    loop {
        match reader.read(buf) {
            Ok(0) => return Ok(total),
            Ok(n) => total = total.saturating_add(n),
            Err(err) if err.kind() == io::ErrorKind::Interrupted => {}
            Err(source) => {
                return Err(StoreBundleError::Io {
                    path: bundle_path.to_path_buf(),
                    source,
                });
            }
        }
    }
}

fn stream_hash_blob_entry(
    reader: &mut BufReader<File>,
    bundle_path: &Path,
    blob_len: u64,
    buffer: &mut [u8],
) -> Result<Digest, StoreBundleError> {
    let mut hasher = begin(&Sha256Factory, DomainTag::Blob);
    let mut rem = blob_len;
    while rem > 0 {
        let to_read = usize::try_from(rem.min(buffer.len() as u64)).unwrap_or(buffer.len());
        match reader.read(&mut buffer[..to_read]) {
            Ok(0) => {
                return Err(BundleError::Truncated {
                    stage: "blob bytes",
                    expected: usize::try_from(blob_len).unwrap_or(usize::MAX),
                    actual: usize::try_from(blob_len - rem).unwrap_or(usize::MAX),
                }
                .into());
            }
            Ok(n) => {
                hasher.update(&buffer[..n]);
                rem -= n as u64;
            }
            Err(err) if err.kind() == io::ErrorKind::Interrupted => {}
            Err(source) => {
                return Err(StoreBundleError::Io {
                    path: bundle_path.to_path_buf(),
                    source,
                });
            }
        }
    }
    Ok(hasher.finalize())
}

struct StreamVerifiedRecords {
    digests: Vec<Digest>,
    sizes: BTreeMap<Digest, u64>,
    first_extraneous: Option<Digest>,
}

fn stream_verify_blob_records(
    reader: &mut BufReader<File>,
    bundle_path: &Path,
    blob_count: u64,
    ref_map: &BTreeMap<Digest, (&str, &str)>,
    buffer: &mut [u8],
) -> Result<StreamVerifiedRecords, StoreBundleError> {
    let mut prev_digest: Option<Digest> = None;
    let mut record_digests: Vec<Digest> = Vec::new();
    let mut verified_sizes: BTreeMap<Digest, u64> = BTreeMap::new();
    let mut first_extraneous: Option<Digest> = None;

    for _ in 0..blob_count {
        let mut raw_digest = [0_u8; 32];
        read_exact_or_truncated(reader, bundle_path, &mut raw_digest, "blob digest")?;
        let digest = Digest::from_bytes(raw_digest);
        record_digests.push(digest);
        if let Some(prev) = prev_digest {
            if digest == prev {
                return Err(BundleError::DuplicateBlob { digest }.into());
            }
            if digest < prev {
                return Err(BundleError::UnsortedBlobs {
                    previous: prev,
                    current: digest,
                }
                .into());
            }
        }
        let mut raw_len = [0_u8; 8];
        read_exact_or_truncated(reader, bundle_path, &mut raw_len, "blob length")?;
        let blob_len = u64::from_le_bytes(raw_len);
        let actual = stream_hash_blob_entry(reader, bundle_path, blob_len, buffer)?;
        if let Some(&(task_id, path)) = ref_map.get(&digest) {
            if actual != digest {
                return Err(VerifyError::BlobMismatch {
                    expected: digest,
                    actual,
                    task_id: task_id.to_string(),
                    path: path.to_string(),
                }
                .into());
            }
            verified_sizes.insert(digest, blob_len);
        } else if first_extraneous.is_none() {
            first_extraneous = Some(digest);
        }
        prev_digest = Some(digest);
    }

    Ok(StreamVerifiedRecords {
        digests: record_digests,
        sizes: verified_sizes,
        first_extraneous,
    })
}

/// Stream and cryptographically verify a `"VRB1"` bundle file in `64 KiB`
/// chunks without retaining blob payloads in memory (`INV-CAS-8`).
///
/// # Errors
///
/// Returns [`StoreBundleError`] when reading `bundle_path` fails or any framing,
/// canonicalization, Merkle root, digest, or size check rejects the bundle.
pub fn verify_bundle_summary(
    bundle_path: &Path,
) -> Result<VerifiedBundleSummary, StoreBundleError> {
    let file = File::open(bundle_path).map_err(|source| StoreBundleError::Io {
        path: bundle_path.to_path_buf(),
        source,
    })?;
    let file_len = file
        .metadata()
        .map_err(|source| StoreBundleError::Io {
            path: bundle_path.to_path_buf(),
            source,
        })?
        .len();
    let mut reader = BufReader::with_capacity(STREAM_BUFFER_BYTES, file);
    let header = read_bundle_header(&mut reader, bundle_path)?;

    let remaining_after_header = file_len.saturating_sub(BUNDLE_HEADER_BYTES as u64);
    if header.manifest_len > remaining_after_header || header.manifest_len > MAX_MANIFEST_BYTES {
        return Err(BundleError::Truncated {
            stage: "manifest bytes",
            expected: usize::try_from(header.manifest_len).unwrap_or(usize::MAX),
            actual: usize::try_from(remaining_after_header).unwrap_or(usize::MAX),
        }
        .into());
    }
    let manifest_len = usize::try_from(header.manifest_len).unwrap_or(usize::MAX);
    let mut manifest_bytes = vec![0_u8; manifest_len];
    read_exact_or_truncated(
        &mut reader,
        bundle_path,
        &mut manifest_bytes,
        "manifest bytes",
    )?;

    let actual_manifest_digest = hash_bytes(&Sha256Factory, DomainTag::Blob, &manifest_bytes);
    if actual_manifest_digest != header.manifest_digest {
        return Err(VerifyError::ManifestDigestMismatch {
            expected: header.manifest_digest,
            actual: actual_manifest_digest,
        }
        .into());
    }

    let manifest = verify_parsed_manifest(&manifest_bytes, &Sha256Factory)?;
    let references = manifest_blob_references(&manifest);
    let ref_map: BTreeMap<Digest, (&str, &str)> = references
        .iter()
        .map(|(digest, task_id, path)| (*digest, (task_id.as_str(), path.as_str())))
        .collect();
    let mut buffer = vec![0_u8; STREAM_BUFFER_BYTES];
    let records = stream_verify_blob_records(
        &mut reader,
        bundle_path,
        header.blob_count,
        &ref_map,
        &mut buffer,
    )?;

    let trailing = count_trailing_bytes(&mut reader, bundle_path, &mut buffer)?;
    if trailing > 0 {
        return Err(BundleError::TrailingBytes { count: trailing }.into());
    }

    for (digest, task_id, path) in &references {
        if !records.sizes.contains_key(digest) {
            return Err(VerifyError::BlobMissing {
                digest: *digest,
                task_id: task_id.clone(),
                path: path.clone(),
            }
            .into());
        }
    }

    verify_artifact_lengths(&manifest, &records.sizes)?;

    if let Some(digest) = records.first_extraneous {
        return Err(BundleError::ExtraneousBlob { digest }.into());
    }

    Ok(VerifiedBundleSummary {
        manifest_digest: header.manifest_digest,
        manifest_bytes,
        manifest,
        blob_count: records.sizes.len(),
        blob_digests: records.digests,
    })
}

/// Read and cryptographically verify a `"VRB1"` bundle file without touching any CAS store.
///
/// For large bundles where only verification metadata is required, prefer [`verify_bundle_summary`].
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

/// Verify a `"VRB1"` bundle in streaming fashion before writing its manifest, blobs,
/// and `by-exec/` cache entries into `cas`.
///
/// Verification completes in full before any object is
/// committed. The commit pass then re-reads the bundle against
/// the verified summary (the header, the manifest bytes, and
/// every blob record's digest in wire order) and commits each
/// blob only after its content verifies under its digest, so a
/// bundle file changed between the two passes is rejected
/// rather than imported. A failure during the commit pass
/// itself, such as an I/O error, can leave already-committed
/// blobs in place; every committed blob is verified, and the
/// manifest is written only after the last blob record
/// matches the summary.
///
/// # Errors
///
/// Returns [`StoreBundleError`] if verification fails or writing to `cas` fails.
pub fn import_bundle(
    bundle_path: &Path,
    cas: &Cas,
    pin: bool,
) -> Result<ImportOutcome, StoreBundleError> {
    let summary = verify_bundle_summary(bundle_path)?;
    commit_verified_bundle(bundle_path, cas, &summary, pin)
}

fn commit_verified_bundle(
    bundle_path: &Path,
    cas: &Cas,
    summary: &VerifiedBundleSummary,
    pin: bool,
) -> Result<ImportOutcome, StoreBundleError> {
    let file = File::open(bundle_path).map_err(|source| StoreBundleError::Io {
        path: bundle_path.to_path_buf(),
        source,
    })?;
    let mut reader = BufReader::with_capacity(STREAM_BUFFER_BYTES, file);
    let header = read_bundle_header(&mut reader, bundle_path)?;
    if header.manifest_digest != summary.manifest_digest
        || header.manifest_len != summary.manifest_bytes.len() as u64
        || header.blob_count != summary.blob_digests.len() as u64
    {
        return Err(BundleError::Truncated {
            stage: "manifest bytes",
            expected: summary.manifest_bytes.len(),
            actual: 0,
        }
        .into());
    }
    let mut reread_manifest = vec![0_u8; summary.manifest_bytes.len()];
    read_exact_or_truncated(
        &mut reader,
        bundle_path,
        &mut reread_manifest,
        "manifest bytes",
    )?;
    let reread_digest = hash_bytes(&Sha256Factory, DomainTag::Blob, &reread_manifest);
    if reread_digest != summary.manifest_digest {
        return Err(VerifyError::ManifestDigestMismatch {
            expected: summary.manifest_digest,
            actual: reread_digest,
        }
        .into());
    }

    let references = manifest_blob_references(&summary.manifest);
    let ref_map: BTreeMap<Digest, (&str, &str)> = references
        .iter()
        .map(|(digest, task_id, path)| (*digest, (task_id.as_str(), path.as_str())))
        .collect();

    for expected_digest in &summary.blob_digests {
        let mut raw_digest = [0_u8; 32];
        read_exact_or_truncated(&mut reader, bundle_path, &mut raw_digest, "blob digest")?;
        let digest = Digest::from_bytes(raw_digest);
        if digest != *expected_digest {
            let (task_id, path) = ref_map.get(expected_digest).copied().unwrap_or(("", ""));
            return Err(VerifyError::BlobMismatch {
                expected: *expected_digest,
                actual: digest,
                task_id: task_id.to_string(),
                path: path.to_string(),
            }
            .into());
        }

        let mut raw_len = [0_u8; 8];
        read_exact_or_truncated(&mut reader, bundle_path, &mut raw_len, "blob length")?;
        let blob_len = u64::from_le_bytes(raw_len);

        let mut limited = reader.by_ref().take(blob_len);
        let written = match cas.put_verified_stream(&digest, &mut limited) {
            Ok(len) => len,
            Err(StoreError::Integrity { actual, .. }) => {
                let (task_id, path) = ref_map.get(&digest).copied().unwrap_or(("", ""));
                return Err(VerifyError::BlobMismatch {
                    expected: digest,
                    actual,
                    task_id: task_id.to_string(),
                    path: path.to_string(),
                }
                .into());
            }
            Err(err) => return Err(err.into()),
        };
        if written != blob_len {
            return Err(BundleError::Truncated {
                stage: "blob bytes",
                expected: usize::try_from(blob_len).unwrap_or(usize::MAX),
                actual: usize::try_from(written).unwrap_or(usize::MAX),
            }
            .into());
        }
    }

    let mut buffer = vec![0_u8; STREAM_BUFFER_BYTES];
    let trailing = count_trailing_bytes(&mut reader, bundle_path, &mut buffer)?;
    if trailing > 0 {
        return Err(BundleError::TrailingBytes { count: trailing }.into());
    }

    cas.put_bytes(&summary.manifest_bytes)?;
    hydrate_by_exec_entries(cas, &summary.manifest)?;
    if pin {
        cas.pin_manifest(&summary.manifest_digest)?;
    }

    Ok(ImportOutcome {
        manifest_digest: summary.manifest_digest,
        merkle_root: summary.manifest.merkle_root,
        blob_count: summary.blob_count,
        pinned: pin,
    })
}

fn hydrate_by_exec_entries(cas: &Cas, manifest: &Manifest) -> Result<(), StoreBundleError> {
    for record in &manifest.tasks {
        if !matches!(record.status, TaskStatus::Succeeded | TaskStatus::Cached)
            || record.exit_code != Some(0)
        {
            continue;
        }
        let cache_record = TaskRecord::new(
            record.task_id.clone(),
            record.exec_digest,
            TaskStatus::Succeeded,
            record.exit_code,
            record.stdout_digest,
            record.stderr_digest,
            record.artifacts.clone(),
        );
        let mut bytes = Vec::new();
        canonical::encode(&cache_record.to_value(), &mut bytes).map_err(|source| {
            BundleError::Verify {
                source: VerifyError::NonCanonicalManifest {
                    detail: format!("re-encoding task record for by-exec cache failed: {source}"),
                },
            }
        })?;
        cas.write_by_exec_entry(&cache_record.exec_digest, &bytes)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{commit_verified_bundle, export_bundle, verify_bundle_summary};
    use crate::cas_fs::Cas;
    use crate::sha256::Sha256Factory;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use verirun_core::bundle::BUNDLE_HEADER_BYTES;
    use verirun_core::digest::{DomainTag, TaskStatus, hash_bytes};
    use verirun_core::manifest::{ArtifactRecord, Manifest, TaskRecord};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn fresh_dir(tag: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "verirun-bundle-commit-{tag}-{}-{n}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    /// Builds a real bundle in a fresh directory and returns the
    /// directory, the bundle path, its verified summary, and the
    /// bundle's bytes.
    fn verified_fixture(tag: &str) -> (PathBuf, PathBuf, super::VerifiedBundleSummary, Vec<u8>) {
        let root = fresh_dir(tag);
        let src = Cas::open(root.join("src")).expect("open source cas");
        let factory = Sha256Factory;
        let artifact_bytes = b"bundle commit fixture\n".to_vec();
        let artifact_digest = hash_bytes(&factory, DomainTag::Blob, &artifact_bytes);
        let empty_digest = hash_bytes(&factory, DomainTag::Blob, &[]);
        let exec_digest = hash_bytes(&factory, DomainTag::Exec, b"fixture exec");
        let record = TaskRecord::new(
            "a".to_string(),
            exec_digest,
            TaskStatus::Succeeded,
            Some(0),
            empty_digest,
            empty_digest,
            vec![ArtifactRecord {
                path: "out.txt".to_string(),
                digest: artifact_digest,
                bytes: artifact_bytes.len() as u64,
                executable: false,
            }],
        );
        let manifest = Manifest::build(&factory, vec![record]);
        let manifest_bytes = manifest.canonical_bytes().expect("encode manifest");
        let manifest_digest = hash_bytes(&factory, DomainTag::Blob, &manifest_bytes);
        src.put_bytes(&artifact_bytes).expect("put artifact");
        src.put_bytes(&[]).expect("put empty blob");
        src.put_bytes(&manifest_bytes).expect("put manifest");
        let bundle_path = root.join("fixture.vrb");
        export_bundle(&src, &manifest_digest, &bundle_path).expect("export bundle");
        let summary = verify_bundle_summary(&bundle_path).expect("verify bundle");
        let good_bytes = fs::read(&bundle_path).expect("read bundle");
        (root, bundle_path, summary, good_bytes)
    }

    #[test]
    fn commit_pass_rejects_a_bundle_changed_after_verification() {
        let (root, bundle_path, summary, good_bytes) = verified_fixture("diverge");

        let dst = Cas::open(root.join("dst")).expect("open destination cas");
        commit_verified_bundle(&bundle_path, &dst, &summary, false)
            .expect("commit of the verified file succeeds");
        assert!(
            dst.contains(&summary.manifest_digest),
            "the committed store holds the verified manifest"
        );
        for digest in &summary.blob_digests {
            assert!(dst.contains(digest), "the committed store holds every blob");
        }

        let mut manifest_flip = good_bytes.clone();
        manifest_flip[BUNDLE_HEADER_BYTES] ^= 0x01;
        let flip_path = root.join("manifest-flip.vrb");
        fs::write(&flip_path, &manifest_flip).expect("write flipped bundle");
        let dst2 = Cas::open(root.join("dst2")).expect("open second destination");
        assert!(matches!(
            commit_verified_bundle(&flip_path, &dst2, &summary, false),
            Err(super::StoreBundleError::Bundle {
                source: verirun_core::bundle::BundleError::Verify {
                    source: verirun_core::error::VerifyError::ManifestDigestMismatch { .. },
                },
            })
        ));

        let mut record_flip = good_bytes;
        let records_start = BUNDLE_HEADER_BYTES + summary.manifest_bytes.len();
        record_flip[records_start] ^= 0x01;
        let record_path = root.join("record-flip.vrb");
        fs::write(&record_path, &record_flip).expect("write record-flipped bundle");
        let dst3 = Cas::open(root.join("dst3")).expect("open third destination");
        match commit_verified_bundle(&record_path, &dst3, &summary, false) {
            Err(super::StoreBundleError::Bundle {
                source:
                    verirun_core::bundle::BundleError::Verify {
                        source: verirun_core::error::VerifyError::BlobMismatch { expected, .. },
                    },
            }) => assert_eq!(expected, summary.blob_digests[0]),
            other => panic!("record flip must fail at the positional check, got {other:?}"),
        }

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn commit_pass_rejects_a_whole_record_swap() {
        let (root, _, summary, good_bytes) = verified_fixture("swap");
        let records_start = BUNDLE_HEADER_BYTES + summary.manifest_bytes.len();

        // A whole-record swap is self-consistent under each record's
        // own digest, so only the positional check can convict it.
        let first_len = usize::try_from(u64::from_le_bytes(
            good_bytes[records_start + 32..records_start + 40]
                .try_into()
                .expect("length field"),
        ))
        .expect("first record length fits usize");
        let first_end = records_start + 40 + first_len;
        let second_len = usize::try_from(u64::from_le_bytes(
            good_bytes[first_end + 32..first_end + 40]
                .try_into()
                .expect("length field"),
        ))
        .expect("second record length fits usize");
        let second_end = first_end + 40 + second_len;
        let mut swapped = Vec::with_capacity(good_bytes.len());
        swapped.extend_from_slice(&good_bytes[..records_start]);
        swapped.extend_from_slice(&good_bytes[first_end..second_end]);
        swapped.extend_from_slice(&good_bytes[records_start..first_end]);
        swapped.extend_from_slice(&good_bytes[second_end..]);
        let swap_path = root.join("record-swap.vrb");
        fs::write(&swap_path, &swapped).expect("write record-swapped bundle");
        let dst = Cas::open(root.join("dst")).expect("open swap destination");
        match commit_verified_bundle(&swap_path, &dst, &summary, false) {
            Err(super::StoreBundleError::Bundle {
                source:
                    verirun_core::bundle::BundleError::Verify {
                        source: verirun_core::error::VerifyError::BlobMismatch { expected, .. },
                    },
            }) => assert_eq!(expected, summary.blob_digests[0]),
            other => panic!("record swap must fail at the positional check, got {other:?}"),
        }

        let _ = fs::remove_dir_all(&root);
    }
}
