//! Streaming bundle verifier oracles (`INV-BND-2`, `INV-BND-4`):
//! `verify_bundle_summary` is the verifier `verify-bundle` and
//! `import` actually run, and it rejects the same wire violations
//! the in-memory verifier does, order and duplicates included.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use verirun_core::bundle::{BUNDLE_MAGIC, BUNDLE_VERSION, BundleError, encode_bundle};
use verirun_core::digest::{Digest, DomainTag, TaskStatus, hash_bytes};
use verirun_core::manifest::{ArtifactRecord, Manifest, TaskRecord};
use verirun_store::bundle::{StoreBundleError, verify_bundle_summary};
use verirun_store::sha256::Sha256Factory;

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn fresh_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "verirun-bundle-stream-{tag}-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

/// Builds a real two-blob bundle under the production hasher,
/// mirroring the core test module's sample construction.
fn sample_bundle() -> (Digest, Vec<u8>, BTreeMap<Digest, Vec<u8>>, Vec<u8>) {
    let f = Sha256Factory;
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

/// Encodes a bundle from an explicit record order, so tests can
/// build the framings `encode_bundle`'s `BTreeMap` order cannot
/// produce. The layout is the documented `VRB1` wire format.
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
fn streaming_verifier_accepts_valid_and_rejects_order_and_duplicates() {
    let root = fresh_dir("order");
    let (digest, manifest_bytes, blobs, encoded) = sample_bundle();

    let valid_path = root.join("valid.vrb");
    fs::write(&valid_path, &encoded).expect("write valid bundle");
    let summary = verify_bundle_summary(&valid_path).expect("valid bundle verifies");
    assert_eq!(summary.manifest_digest, digest);
    assert_eq!(summary.blob_count, 2);

    let ordered: Vec<(Digest, Vec<u8>)> = blobs.iter().map(|(d, b)| (*d, b.clone())).collect();

    let mut reversed = ordered.clone();
    reversed.reverse();
    let out_of_order_path = root.join("out-of-order.vrb");
    fs::write(
        &out_of_order_path,
        encode_records(&digest, &manifest_bytes, &reversed),
    )
    .expect("write out-of-order bundle");
    assert!(matches!(
        verify_bundle_summary(&out_of_order_path),
        Err(StoreBundleError::Bundle {
            source: BundleError::UnsortedBlobs { .. }
        })
    ));

    let duplicated = vec![ordered[0].clone(), ordered[0].clone(), ordered[1].clone()];
    let duplicate_path = root.join("duplicate.vrb");
    fs::write(
        &duplicate_path,
        encode_records(&digest, &manifest_bytes, &duplicated),
    )
    .expect("write duplicate bundle");
    assert!(matches!(
        verify_bundle_summary(&duplicate_path),
        Err(StoreBundleError::Bundle {
            source: BundleError::DuplicateBlob { .. }
        })
    ));

    let _ = fs::remove_dir_all(&root);
}
