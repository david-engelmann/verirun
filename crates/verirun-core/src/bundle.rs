//! Self-contained, deterministic `"VRB1"` portable run bundle codec
//! and offline verifier (`INV-BND-1..4`).
//!
//! Layout (`56`-byte little-endian header followed by manifest and sorted blobs):
//!
//! - Offset `0` (`4` bytes): ASCII magic `"VRB1"`
//! - Offset `4` (`2` bytes): format version `u16 = 1`
//! - Offset `6` (`2` bytes): reserved flags `u16 = 0`
//! - Offset `8` (`32` bytes): expected `manifest_digest`
//! - Offset `40` (`8` bytes): `manifest_len: u64`
//! - Offset `48` (`8` bytes): `blob_count: u64`
//! - Next `manifest_len` bytes: canonical RFC 8785 manifest bytes
//! - Next `blob_count` records in strict ascending `Digest` byte order:
//!   - `digest: [u8; 32]`
//!   - `len: u64` (little-endian)
//!   - `bytes`: `len` raw blob bytes
//!
//! Zero trailing bytes are permitted after the final blob record.

use core::fmt;
use std::collections::{BTreeMap, BTreeSet};

use crate::digest::{Digest, DomainTag, HasherFactory, hash_bytes};
use crate::error::VerifyError;
use crate::manifest::Manifest;
use crate::parse::parse;

/// ASCII magic bytes identifying a `VRB1` portable bundle.
pub const BUNDLE_MAGIC: [u8; 4] = *b"VRB1";
/// Supported `VRB1` bundle format version.
pub const BUNDLE_VERSION: u16 = 1;
/// Fixed header size in bytes (`4 + 2 + 2 + 32 + 8 + 8`).
pub const BUNDLE_HEADER_BYTES: usize = 56;

/// Largest manifest a verifier accepts, in bytes. Every
/// verifier enforces the same cap, so a bundle too large for
/// one is too large for all (`INV-BND-4`).
pub const MAX_MANIFEST_BYTES: u64 = 64 * 1024 * 1024;

/// Error returned while decoding or verifying a `VRB1` bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BundleError {
    /// Leading magic bytes did not equal `"VRB1"`.
    BadMagic {
        /// The 4 bytes read at offset 0.
        found: [u8; 4],
    },
    /// Bundle version is not [`BUNDLE_VERSION`].
    UnsupportedVersion {
        /// Version encoded in the header.
        version: u16,
    },
    /// Reserved flags field was nonzero.
    NonZeroFlags {
        /// Flags encoded in the header.
        flags: u16,
    },
    /// Bundle ended before the declared section could be read.
    Truncated {
        /// Human-readable section or field being decoded.
        stage: &'static str,
        /// Minimum bytes required at the current offset.
        expected: usize,
        /// Remaining bytes available.
        actual: usize,
    },
    /// Extra bytes appeared past the final declared blob record.
    TrailingBytes {
        /// Count of unexpected trailing bytes.
        count: usize,
    },
    /// Two consecutive blob records violated strict ascending `Digest` order.
    UnsortedBlobs {
        /// Previous blob digest.
        previous: Digest,
        /// Out-of-order subsequent blob digest.
        current: Digest,
    },
    /// Two blob records carried the same `Digest`.
    DuplicateBlob {
        /// Duplicated blob digest.
        digest: Digest,
    },
    /// Bundle carried a blob not referenced by its manifest.
    ExtraneousBlob {
        /// Digest of the unreferenced blob.
        digest: Digest,
    },
    /// Cryptographic, canonicalization, Merkle, or size verification failed.
    Verify {
        /// Underlying manifest or blob verification error.
        source: VerifyError,
    },
}

impl BundleError {
    /// Machine-readable error `kind` for `--json` CLI parity (`INV-CLI-2`).
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::BadMagic { .. } => "bundle_bad_magic",
            Self::UnsupportedVersion { .. } => "bundle_unsupported_version",
            Self::NonZeroFlags { .. } => "bundle_nonzero_flags",
            Self::Truncated { .. } => "bundle_truncated",
            Self::TrailingBytes { .. } => "bundle_trailing_bytes",
            Self::UnsortedBlobs { .. } => "bundle_unsorted_blobs",
            Self::DuplicateBlob { .. } => "bundle_duplicate_blob",
            Self::ExtraneousBlob { .. } => "bundle_extraneous_blob",
            Self::Verify { source } => match source {
                VerifyError::ManifestMissing { .. } => "manifest_missing",
                VerifyError::ManifestUnreadable { .. } => "manifest_unreadable",
                VerifyError::ManifestDigestMismatch { .. } => "manifest_digest_mismatch",
                VerifyError::NonCanonicalManifest { .. } => "non_canonical_manifest",
                VerifyError::MalformedManifest { .. } => "malformed_manifest",
                VerifyError::RootMismatch { .. } => "root_mismatch",
                VerifyError::BlobMissing { .. } => "blob_missing",
                VerifyError::BlobUnreadable { .. } => "blob_unreadable",
                VerifyError::BlobMismatch { .. } => "blob_mismatch",
                VerifyError::ArtifactSizeMismatch { .. } => "artifact_size_mismatch",
            },
        }
    }
}

impl fmt::Display for BundleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadMagic { found } => {
                write!(f, "bad bundle magic {found:?}, expected {BUNDLE_MAGIC:?}")
            }
            Self::UnsupportedVersion { version } => {
                write!(
                    f,
                    "unsupported bundle version {version}, expected {BUNDLE_VERSION}"
                )
            }
            Self::NonZeroFlags { flags } => {
                write!(f, "bundle reserved flags must be zero, found {flags:#06x}")
            }
            Self::Truncated {
                stage,
                expected,
                actual,
            } => write!(
                f,
                "bundle truncated while reading {stage}: expected {expected} bytes, got {actual}"
            ),
            Self::TrailingBytes { count } => {
                write!(f, "bundle contains {count} unexpected trailing bytes")
            }
            Self::UnsortedBlobs { previous, current } => write!(
                f,
                "bundle blob records are out of canonical order: {current} follows {previous}"
            ),
            Self::DuplicateBlob { digest } => {
                write!(f, "bundle contains duplicate blob record {digest}")
            }
            Self::ExtraneousBlob { digest } => {
                write!(
                    f,
                    "bundle contains unreferenced blob {digest} absent from manifest"
                )
            }
            Self::Verify { source } => write!(f, "{source}"),
        }
    }
}

impl std::error::Error for BundleError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Verify { source } => Some(source),
            _ => None,
        }
    }
}

impl From<VerifyError> for BundleError {
    fn from(source: VerifyError) -> Self {
        Self::Verify { source }
    }
}

/// Decoded wire contents of a `VRB1` bundle prior to cryptographic verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedBundle {
    /// Expected manifest blob digest recorded in the header.
    pub manifest_digest: Digest,
    /// Raw manifest bytes carried in the bundle.
    pub manifest_bytes: Vec<u8>,
    /// Blob payloads keyed in strict ascending digest order.
    pub blobs: BTreeMap<Digest, Vec<u8>>,
}

/// Cryptographically verified `VRB1` bundle contents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedBundle {
    /// Verified manifest blob digest.
    pub manifest_digest: Digest,
    /// Verified canonical manifest bytes.
    pub manifest_bytes: Vec<u8>,
    /// Parsed and Merkle-verified manifest structure.
    pub manifest: Manifest,
    /// Exact set of referenced blob payloads, verified by digest and artifact length.
    pub blobs: BTreeMap<Digest, Vec<u8>>,
}

/// Encode a canonical `VRB1` bundle from its manifest digest, canonical
/// manifest bytes, and referenced blob map (`BTreeMap` supplies canonical order).
#[must_use]
pub fn encode_bundle(
    manifest_digest: &Digest,
    manifest_bytes: &[u8],
    blobs: &BTreeMap<Digest, Vec<u8>>,
) -> Vec<u8> {
    let payload_estimate: usize = manifest_bytes.len().saturating_add(
        blobs
            .values()
            .map(|b| 40usize.saturating_add(b.len()))
            .sum(),
    );
    let mut out = Vec::with_capacity(BUNDLE_HEADER_BYTES.saturating_add(payload_estimate));
    out.extend_from_slice(&BUNDLE_MAGIC);
    out.extend_from_slice(&BUNDLE_VERSION.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out.extend_from_slice(manifest_digest.as_bytes());
    out.extend_from_slice(&(manifest_bytes.len() as u64).to_le_bytes());
    out.extend_from_slice(&(blobs.len() as u64).to_le_bytes());
    out.extend_from_slice(manifest_bytes);
    for (digest, bytes) in blobs {
        out.extend_from_slice(digest.as_bytes());
        out.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
        out.extend_from_slice(bytes);
    }
    out
}

fn read_exact_slice<'a>(
    input: &'a [u8],
    pos: &mut usize,
    len: usize,
    stage: &'static str,
) -> Result<&'a [u8], BundleError> {
    let rem = input.len().saturating_sub(*pos);
    if rem < len {
        return Err(BundleError::Truncated {
            stage,
            expected: len,
            actual: rem,
        });
    }
    let slice = &input[*pos..*pos + len];
    *pos += len;
    Ok(slice)
}

fn read_u64_le(input: &[u8], pos: &mut usize, stage: &'static str) -> Result<u64, BundleError> {
    let raw = read_exact_slice(input, pos, 8, stage)?;
    let mut arr = [0_u8; 8];
    arr.copy_from_slice(raw);
    Ok(u64::from_le_bytes(arr))
}

fn read_digest(input: &[u8], pos: &mut usize, stage: &'static str) -> Result<Digest, BundleError> {
    let raw = read_exact_slice(input, pos, 32, stage)?;
    let mut arr = [0_u8; 32];
    arr.copy_from_slice(raw);
    Ok(Digest::from_bytes(arr))
}

/// Decode a `VRB1` bundle frame strictly, rejecting bad headers, out-of-order
/// or duplicate blobs, truncation, and trailing bytes.
///
/// # Errors
///
/// Returns [`BundleError`] naming the wire violation when framing is invalid.
pub fn decode_bundle(input: &[u8]) -> Result<DecodedBundle, BundleError> {
    if input.len() < BUNDLE_HEADER_BYTES {
        return Err(BundleError::Truncated {
            stage: "header",
            expected: BUNDLE_HEADER_BYTES,
            actual: input.len(),
        });
    }
    let mut pos = 0_usize;
    let magic_raw = read_exact_slice(input, &mut pos, 4, "magic")?;
    let mut found_magic = [0_u8; 4];
    found_magic.copy_from_slice(magic_raw);
    if found_magic != BUNDLE_MAGIC {
        return Err(BundleError::BadMagic { found: found_magic });
    }
    let ver_raw = read_exact_slice(input, &mut pos, 2, "version")?;
    let version = u16::from_le_bytes([ver_raw[0], ver_raw[1]]);
    if version != BUNDLE_VERSION {
        return Err(BundleError::UnsupportedVersion { version });
    }
    let flags_raw = read_exact_slice(input, &mut pos, 2, "flags")?;
    let flags = u16::from_le_bytes([flags_raw[0], flags_raw[1]]);
    if flags != 0 {
        return Err(BundleError::NonZeroFlags { flags });
    }
    let manifest_digest = read_digest(input, &mut pos, "manifest digest")?;
    let manifest_len_u64 = read_u64_le(input, &mut pos, "manifest length")?;
    let blob_count_u64 = read_u64_le(input, &mut pos, "blob count")?;

    let manifest_len = usize::try_from(manifest_len_u64).map_err(|_| BundleError::Truncated {
        stage: "manifest bytes",
        expected: usize::MAX,
        actual: input.len().saturating_sub(pos),
    })?;
    let manifest_bytes =
        read_exact_slice(input, &mut pos, manifest_len, "manifest bytes")?.to_vec();

    let mut blobs = BTreeMap::new();
    let mut prev_digest: Option<Digest> = None;
    for _ in 0..blob_count_u64 {
        let digest = read_digest(input, &mut pos, "blob digest")?;
        if let Some(prev) = prev_digest {
            if digest == prev {
                return Err(BundleError::DuplicateBlob { digest });
            }
            if digest < prev {
                return Err(BundleError::UnsortedBlobs {
                    previous: prev,
                    current: digest,
                });
            }
        }
        let blob_len_u64 = read_u64_le(input, &mut pos, "blob length")?;
        let blob_len = usize::try_from(blob_len_u64).map_err(|_| BundleError::Truncated {
            stage: "blob bytes",
            expected: usize::MAX,
            actual: input.len().saturating_sub(pos),
        })?;
        let data = read_exact_slice(input, &mut pos, blob_len, "blob bytes")?.to_vec();
        blobs.insert(digest, data);
        prev_digest = Some(digest);
    }

    if pos != input.len() {
        return Err(BundleError::TrailingBytes {
            count: input.len() - pos,
        });
    }

    Ok(DecodedBundle {
        manifest_digest,
        manifest_bytes,
        blobs,
    })
}

/// Collect distinct blob references in first-reference order (artifacts by path,
/// then stdout, then stderr).
#[must_use]
pub fn manifest_blob_references(manifest: &Manifest) -> Vec<(Digest, String, String)> {
    let mut references = Vec::new();
    let mut seen = BTreeSet::new();
    for record in &manifest.tasks {
        for artifact in &record.artifacts {
            if seen.insert(artifact.digest) {
                references.push((
                    artifact.digest,
                    record.task_id.clone(),
                    artifact.path.clone(),
                ));
            }
        }
        if seen.insert(record.stdout_digest) {
            references.push((
                record.stdout_digest,
                record.task_id.clone(),
                "stdout".to_string(),
            ));
        }
        if seen.insert(record.stderr_digest) {
            references.push((
                record.stderr_digest,
                record.task_id.clone(),
                "stderr".to_string(),
            ));
        }
    }
    references
}

/// Decode and cryptographically verify a complete `VRB1` bundle offline.
///
/// # Errors
///
/// Returns [`BundleError`] on wire framing violation, manifest digest or
/// canonicalization mismatch, Merkle root mismatch, missing/mismatched/extraneous
/// blob, or declared artifact size mismatch.
pub fn verify_bundle_bytes(
    input: &[u8],
    factory: &dyn HasherFactory,
) -> Result<VerifiedBundle, BundleError> {
    if input.len() >= BUNDLE_HEADER_BYTES {
        let mut raw_len = [0_u8; 8];
        raw_len.copy_from_slice(&input[BUNDLE_HEADER_BYTES - 16..BUNDLE_HEADER_BYTES - 8]);
        let manifest_len = u64::from_le_bytes(raw_len);
        if manifest_len > MAX_MANIFEST_BYTES {
            return Err(BundleError::Truncated {
                stage: "manifest bytes",
                expected: usize::try_from(manifest_len).unwrap_or(usize::MAX),
                actual: input.len() - BUNDLE_HEADER_BYTES,
            });
        }
    }
    let decoded = decode_bundle(input)?;

    let actual_manifest_digest = hash_bytes(factory, DomainTag::Blob, &decoded.manifest_bytes);
    if actual_manifest_digest != decoded.manifest_digest {
        return Err(VerifyError::ManifestDigestMismatch {
            expected: decoded.manifest_digest,
            actual: actual_manifest_digest,
        }
        .into());
    }

    let value =
        parse(&decoded.manifest_bytes).map_err(|source| VerifyError::NonCanonicalManifest {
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
    if reencoded != decoded.manifest_bytes {
        return Err(VerifyError::NonCanonicalManifest {
            detail: "the stored bytes differ from the canonical encoding of their content"
                .to_string(),
        }
        .into());
    }

    let recomputed = manifest.recompute_root(factory);
    if recomputed != manifest.merkle_root {
        return Err(VerifyError::RootMismatch {
            stored: manifest.merkle_root,
            recomputed,
        }
        .into());
    }

    let references = manifest_blob_references(&manifest);
    let mut verified_sizes = BTreeMap::new();
    for (digest, task_id, path) in &references {
        let Some(blob_bytes) = decoded.blobs.get(digest) else {
            return Err(VerifyError::BlobMissing {
                digest: *digest,
                task_id: task_id.clone(),
                path: path.clone(),
            }
            .into());
        };
        let actual = hash_bytes(factory, DomainTag::Blob, blob_bytes);
        if actual != *digest {
            return Err(VerifyError::BlobMismatch {
                expected: *digest,
                actual,
                task_id: task_id.clone(),
                path: path.clone(),
            }
            .into());
        }
        verified_sizes.insert(*digest, blob_bytes.len() as u64);
    }

    for record in &manifest.tasks {
        for artifact in &record.artifacts {
            if let Some(&actual) = verified_sizes.get(&artifact.digest)
                && actual != artifact.bytes
            {
                return Err(VerifyError::ArtifactSizeMismatch {
                    digest: artifact.digest,
                    expected: artifact.bytes,
                    actual,
                    task_id: record.task_id.clone(),
                    path: artifact.path.clone(),
                }
                .into());
            }
        }
    }

    for digest in decoded.blobs.keys() {
        if !verified_sizes.contains_key(digest) {
            return Err(BundleError::ExtraneousBlob { digest: *digest });
        }
    }

    Ok(VerifiedBundle {
        manifest_digest: decoded.manifest_digest,
        manifest_bytes: decoded.manifest_bytes,
        manifest,
        blobs: decoded.blobs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::digest::{StreamingHasher, TaskStatus};
    use crate::manifest::{ArtifactRecord, TaskRecord};

    struct TeachingHasher(Vec<u8>);

    impl StreamingHasher for TeachingHasher {
        fn update(&mut self, bytes: &[u8]) {
            self.0.extend_from_slice(bytes);
        }

        fn finalize(self: Box<Self>) -> Digest {
            let mut acc = [0x5A_u8; 32];
            for (i, b) in self.0.iter().enumerate() {
                acc[i % 32] = acc[i % 32].wrapping_add(*b).rotate_left(1);
                acc[(i + 7) % 32] ^= b.wrapping_mul(17);
            }
            Digest::from_bytes(acc)
        }
    }

    struct TeachingFactory;

    impl HasherFactory for TeachingFactory {
        fn new_hasher(&self, _tag: DomainTag) -> Box<dyn StreamingHasher> {
            Box::new(TeachingHasher(Vec::new()))
        }
    }

    fn sample_bundle() -> (Digest, Vec<u8>, BTreeMap<Digest, Vec<u8>>, Vec<u8>) {
        let f = TeachingFactory;
        let out_bytes = b"sorted result\n".to_vec();
        let out_digest = hash_bytes(&f, DomainTag::Blob, &out_bytes);
        let empty_digest = hash_bytes(&f, DomainTag::Blob, b"");
        let exec_digest = hash_bytes(&f, DomainTag::Exec, b"task-a");
        let rec = TaskRecord::new(
            "a".to_string(),
            exec_digest,
            TaskStatus::Succeeded,
            Some(0),
            empty_digest,
            empty_digest,
            vec![ArtifactRecord {
                path: "out.txt".to_string(),
                digest: out_digest,
                bytes: out_bytes.len() as u64,
                executable: false,
            }],
        );
        let manifest = Manifest::build(&f, vec![rec]);
        let manifest_bytes = manifest.canonical_bytes().expect("canonical manifest");
        let manifest_digest = hash_bytes(&f, DomainTag::Blob, &manifest_bytes);
        let mut blobs = BTreeMap::new();
        blobs.insert(out_digest, out_bytes);
        blobs.insert(empty_digest, Vec::new());
        let encoded = encode_bundle(&manifest_digest, &manifest_bytes, &blobs);
        (manifest_digest, manifest_bytes, blobs, encoded)
    }

    #[test]
    fn encode_verify_roundtrip_is_deterministic() {
        let f = TeachingFactory;
        let (digest, _, _, encoded1) = sample_bundle();
        let (_, _, _, encoded2) = sample_bundle();
        assert_eq!(encoded1, encoded2);
        let verified = verify_bundle_bytes(&encoded1, &f).expect("valid bundle verifies");
        assert_eq!(verified.manifest_digest, digest);
        assert_eq!(verified.manifest.tasks.len(), 1);
    }

    #[test]
    fn rejects_bad_header_trailing_order_and_extraneous_blobs() {
        let f = TeachingFactory;
        let (digest, manifest_bytes, mut blobs, encoded) = sample_bundle();

        let mut bad_magic = encoded.clone();
        bad_magic[0] = b'X';
        assert!(matches!(
            verify_bundle_bytes(&bad_magic, &f),
            Err(BundleError::BadMagic { .. })
        ));

        let mut bad_flags = encoded.clone();
        bad_flags[6] = 1;
        assert!(matches!(
            verify_bundle_bytes(&bad_flags, &f),
            Err(BundleError::NonZeroFlags { flags: 1 })
        ));

        let mut trailing = encoded.clone();
        trailing.push(0);
        assert!(matches!(
            verify_bundle_bytes(&trailing, &f),
            Err(BundleError::TrailingBytes { count: 1 })
        ));

        let truncated = &encoded[..encoded.len() - 1];
        assert!(matches!(
            verify_bundle_bytes(truncated, &f),
            Err(BundleError::Truncated { .. })
        ));

        let extra_bytes = b"unreferenced".to_vec();
        let extra_digest = hash_bytes(&f, DomainTag::Blob, &extra_bytes);
        blobs.insert(extra_digest, extra_bytes);
        let with_extra = encode_bundle(&digest, &manifest_bytes, &blobs);
        assert!(matches!(
            verify_bundle_bytes(&with_extra, &f),
            Err(BundleError::ExtraneousBlob { .. })
        ));
    }

    /// Encodes a bundle from an explicit record order, so tests
    /// can build the framings `encode_bundle`'s `BTreeMap` order
    /// cannot produce.
    fn encode_records(
        manifest_digest: &Digest,
        manifest_bytes: &[u8],
        records: &[(Digest, Vec<u8>)],
    ) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&BUNDLE_MAGIC);
        out.extend_from_slice(&BUNDLE_VERSION.to_le_bytes());
        out.extend_from_slice(&0_u16.to_le_bytes());
        out.extend_from_slice(manifest_digest.as_bytes());
        out.extend_from_slice(&(manifest_bytes.len() as u64).to_le_bytes());
        out.extend_from_slice(&(records.len() as u64).to_le_bytes());
        out.extend_from_slice(manifest_bytes);
        for (digest, bytes) in records {
            out.extend_from_slice(digest.as_bytes());
            out.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
            out.extend_from_slice(bytes);
        }
        out
    }

    #[test]
    fn rejects_out_of_order_and_duplicate_blob_records() {
        let f = TeachingFactory;
        let (digest, manifest_bytes, blobs, _) = sample_bundle();
        let ordered: Vec<(Digest, Vec<u8>)> = blobs.iter().map(|(d, b)| (*d, b.clone())).collect();
        assert_eq!(ordered.len(), 2, "sample bundle carries two blobs");

        let mut reversed = ordered.clone();
        reversed.reverse();
        let out_of_order = encode_records(&digest, &manifest_bytes, &reversed);
        assert!(matches!(
            decode_bundle(&out_of_order),
            Err(BundleError::UnsortedBlobs { .. })
        ));
        assert!(matches!(
            verify_bundle_bytes(&out_of_order, &f),
            Err(BundleError::UnsortedBlobs { .. })
        ));

        let duplicated = vec![ordered[0].clone(), ordered[0].clone(), ordered[1].clone()];
        let with_duplicate = encode_records(&digest, &manifest_bytes, &duplicated);
        assert!(matches!(
            decode_bundle(&with_duplicate),
            Err(BundleError::DuplicateBlob { .. })
        ));
        assert!(matches!(
            verify_bundle_bytes(&with_duplicate, &f),
            Err(BundleError::DuplicateBlob { .. })
        ));
    }

    #[test]
    fn verify_rejects_a_manifest_over_the_cap() {
        let f = TeachingFactory;
        let (_, _, _, mut oversized) = sample_bundle();
        let len_field = BUNDLE_HEADER_BYTES - 16..BUNDLE_HEADER_BYTES - 8;
        oversized[len_field].copy_from_slice(&(MAX_MANIFEST_BYTES + 1).to_le_bytes());
        assert!(matches!(
            verify_bundle_bytes(&oversized, &f),
            Err(BundleError::Truncated {
                stage: "manifest bytes",
                ..
            })
        ));

        // A manifest section genuinely present over the cap: without
        // the cap this input decodes and fails on the manifest
        // digest instead, so this case pins the cap itself.
        let over_cap = usize::try_from(MAX_MANIFEST_BYTES + 1).expect("cap fits usize");
        let mut full = Vec::with_capacity(BUNDLE_HEADER_BYTES + over_cap);
        full.extend_from_slice(&BUNDLE_MAGIC);
        full.extend_from_slice(&BUNDLE_VERSION.to_le_bytes());
        full.extend_from_slice(&0_u16.to_le_bytes());
        full.extend_from_slice(&[0_u8; 32]);
        full.extend_from_slice(&(MAX_MANIFEST_BYTES + 1).to_le_bytes());
        full.extend_from_slice(&0_u64.to_le_bytes());
        full.resize(BUNDLE_HEADER_BYTES + over_cap, 0);
        assert!(matches!(
            verify_bundle_bytes(&full, &f),
            Err(BundleError::Truncated {
                stage: "manifest bytes",
                ..
            })
        ));
    }

    #[test]
    fn rejects_single_byte_tamper_in_manifest_or_blob() {
        let f = TeachingFactory;
        let (_, manifest_bytes, _, encoded) = sample_bundle();

        let mut manifest_flip = encoded.clone();
        manifest_flip[BUNDLE_HEADER_BYTES] ^= 0x01;
        assert!(matches!(
            verify_bundle_bytes(&manifest_flip, &f),
            Err(BundleError::Verify {
                source: VerifyError::ManifestDigestMismatch { .. }
            })
        ));

        let blob_payload_idx = BUNDLE_HEADER_BYTES + manifest_bytes.len() + 32 + 8;
        let mut blob_flip = encoded;
        blob_flip[blob_payload_idx] ^= 0x01;
        assert!(matches!(
            verify_bundle_bytes(&blob_flip, &f),
            Err(BundleError::Verify {
                source: VerifyError::BlobMismatch { .. }
            })
        ));
    }
}
