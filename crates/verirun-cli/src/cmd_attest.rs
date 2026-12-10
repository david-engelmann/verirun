//! The `attest` command: emits deterministic in-toto Statement v1 and
//! optional DSSE envelopes carrying SLSA Provenance v1.0 for a verified manifest.

use std::path::Path;

use verirun_core::digest::Digest;
use verirun_core::manifest::MANIFEST_FORMAT;

use crate::CliError;

/// Default SLSA `builder.id` URI emitted when `--builder-id` is omitted.
pub const DEFAULT_BUILDER_ID: &str = "https://github.com/david-engelmann/verirun/attest/v1";

/// Deterministic attestation output built by [`attest`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttestOutcome {
    /// Verified manifest digest at the root of the attestation.
    pub manifest_digest: Digest,
    /// Output format token: `"in-toto"` or `"dsse"`.
    pub format: &'static str,
    /// Builder URI recorded inside `predicate.runDetails.builder.id`.
    pub builder_id: String,
    /// Total number of subject entries (manifest plus sorted artifacts).
    pub subject_count: usize,
    /// The JSON document (in-toto Statement v1 or DSSE Envelope).
    pub document: serde_json::Value,
    /// Exact compact UTF-8 JSON bytes of `document`.
    pub document_bytes: Vec<u8>,
}

/// Verifies the manifest named by `digest` against `cas_root` and renders a
/// deterministic in-toto Statement v1 (SLSA Provenance v1.0) or DSSE Envelope.
///
/// # Errors
///
/// Returns [`CliError::Argument`] when `builder_id` is empty, [`CliError::Store`]
/// or [`CliError::Verify`] when store verification fails (exit `2`), and
/// [`CliError::Argument`] if serialization fails.
///
/// # Panics
///
/// Never panics in the implementation.
pub fn attest(
    cas_root: &Path,
    digest: &Digest,
    builder_id: Option<&str>,
    dsse: bool,
) -> Result<AttestOutcome, CliError> {
    let builder = builder_id.unwrap_or(DEFAULT_BUILDER_ID);
    if builder.trim().is_empty() {
        return Err(CliError::Argument {
            detail: "--builder-id must not be blank".to_string(),
        });
    }
    let manifest = crate::cmd_verify::verify(cas_root, digest)?;
    let manifest_hex = digest.to_hex();

    let mut subjects = Vec::new();
    subjects.push(serde_json::json!({
        "name": "verirun-manifest.json",
        "digest": { "sha256": manifest_hex },
    }));
    let mut task_entries = Vec::with_capacity(manifest.tasks.len());
    for record in &manifest.tasks {
        let mut artifact_entries = Vec::with_capacity(record.artifacts.len());
        for art in &record.artifacts {
            let art_hex = art.digest.to_hex();
            subjects.push(serde_json::json!({
                "name": format!("{}/{}", record.task_id, art.path),
                "digest": { "sha256": art_hex },
            }));
            artifact_entries.push(serde_json::json!({
                "path": art.path,
                "sha256": art_hex,
                "bytes": art.bytes,
                "executable": art.executable,
            }));
        }
        task_entries.push(serde_json::json!({
            "task_id": record.task_id,
            "exec_digest": record.exec_digest.to_hex(),
            "status": record.status.as_str(),
            "exit_code": record.exit_code,
            "stdout_sha256": record.stdout_digest.to_hex(),
            "stderr_sha256": record.stderr_digest.to_hex(),
            "artifacts": artifact_entries,
        }));
    }

    let subject_count = subjects.len();
    let statement = serde_json::json!({
        "_type": "https://in-toto.io/Statement/v1",
        "subject": subjects,
        "predicateType": "https://slsa.dev/provenance/v1",
        "predicate": {
            "buildDefinition": {
                "buildType": "https://verirun.dev/dag/v1",
                "externalParameters": {
                    "format": MANIFEST_FORMAT,
                    "manifest_digest": manifest_hex,
                    "merkle_root": manifest.merkle_root.to_hex(),
                    "tasks": task_entries,
                },
                "internalParameters": {},
                "resolvedDependencies": [],
            },
            "runDetails": {
                "builder": { "id": builder },
                "metadata": { "invocationId": manifest_hex },
            },
        },
    });

    let document = if dsse {
        let stmt_bytes = serde_json::to_vec(&statement).map_err(|err| CliError::Argument {
            detail: format!("failed to serialize statement: {err}"),
        })?;
        serde_json::json!({
            "payloadType": "application/vnd.in-toto+json",
            "payload": encode_base64(&stmt_bytes),
            "signatures": [],
        })
    } else {
        statement
    };

    let document_bytes = serde_json::to_vec(&document).map_err(|err| CliError::Argument {
        detail: format!("failed to serialize attestation document: {err}"),
    })?;

    Ok(AttestOutcome {
        manifest_digest: *digest,
        format: if dsse { "dsse" } else { "in-toto" },
        builder_id: builder.to_string(),
        subject_count,
        document,
        document_bytes,
    })
}

/// Standard RFC 4648 base64 encoder with `=` padding using zero external crates.
fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = u32::from(chunk.get(1).copied().unwrap_or(0));
        let b2 = u32::from(chunk.get(2).copied().unwrap_or(0));
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(char::from(TABLE[((triple >> 18) & 0x3F) as usize]));
        out.push(char::from(TABLE[((triple >> 12) & 0x3F) as usize]));
        out.push(if chunk.len() > 1 {
            char::from(TABLE[((triple >> 6) & 0x3F) as usize])
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            char::from(TABLE[(triple & 0x3F) as usize])
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::encode_base64;

    #[test]
    fn base64_matches_rfc_4648_vectors() {
        assert_eq!(encode_base64(b""), "");
        assert_eq!(encode_base64(b"f"), "Zg==");
        assert_eq!(encode_base64(b"fo"), "Zm8=");
        assert_eq!(encode_base64(b"foo"), "Zm9v");
        assert_eq!(encode_base64(b"foob"), "Zm9vYg==");
        assert_eq!(encode_base64(b"fooba"), "Zm9vYmE=");
        assert_eq!(encode_base64(b"foobar"), "Zm9vYmFy");
    }
}
