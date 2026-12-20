//! Verified object inspection and extraction (`cat`, `logs`, `extract`).
//!
//! All three commands open the store read-only with [`Cas::open_existing`]
//! and verify manifests before consulting records (`logs`, `extract`, and
//! `cat --task --artifact`). Payloads bound for a caller's writer are read
//! and verified in full before any byte is written, because the writer
//! cannot discard what it has taken (INV-CLI-10); payloads bound for a
//! file go through [`Cas::copy_to_file`], which renames into place only
//! after verification. Corrupt or missing blobs always exit `2`
//! (`INV-CAS-8`, `INV-CLI-1`).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use verirun_core::digest::Digest;
use verirun_core::paths::validate_path;
use verirun_store::cas_fs::Cas;
use verirun_store::error::{StoreError, StoreStep};

use crate::{CliError, verify_manifest};

/// Selected log stream for `verirun logs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogStream {
    /// Captured standard output (`stdout_digest`).
    Stdout,
    /// Captured standard error (`stderr_digest`).
    Stderr,
    /// Both `stdout` followed by `stderr`.
    Both,
}

impl LogStream {
    /// Lowercase canonical name of the stream selection.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Stdout => "stdout",
            Self::Stderr => "stderr",
            Self::Both => "both",
        }
    }
}

impl FromStr for LogStream {
    type Err = CliError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        if raw.eq_ignore_ascii_case("stdout") {
            Ok(Self::Stdout)
        } else if raw.eq_ignore_ascii_case("stderr") {
            Ok(Self::Stderr)
        } else if raw.eq_ignore_ascii_case("both") {
            Ok(Self::Both)
        } else {
            Err(CliError::Argument {
                detail: format!("unsupported stream {raw:?} (expected stdout, stderr, or both)"),
            })
        }
    }
}

/// Verified logs retrieved by [`read_logs`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogsOutcome {
    /// Verified manifest digest.
    pub manifest_digest: Digest,
    /// Task identifier.
    pub task_id: String,
    /// Selected stream mode.
    pub stream: LogStream,
    /// Recorded digest of task `stdout`.
    pub stdout_digest: Digest,
    /// Recorded digest of task `stderr`.
    pub stderr_digest: Digest,
    /// Captured `stdout` bytes, when selected.
    pub stdout: Option<Vec<u8>>,
    /// Captured `stderr` bytes, when selected.
    pub stderr: Option<Vec<u8>>,
}

/// Metadata for a single file extracted by [`extract`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedFile {
    /// Task that produced the artifact.
    pub task_id: String,
    /// Normalized sandbox-relative artifact path.
    pub path: String,
    /// Verified SHA-256 blob digest.
    pub digest: Digest,
    /// Verified byte count written to disk.
    pub bytes: u64,
    /// Whether executable mode bit is recorded.
    pub executable: bool,
}

/// Summary returned by [`extract`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractOutcome {
    /// Verified manifest digest.
    pub manifest_digest: Digest,
    /// Verified Merkle root.
    pub merkle_root: Digest,
    /// Destination directory where files were written.
    pub out_dir: PathBuf,
    /// Extracted artifact records in deterministic task/path order.
    pub files: Vec<ExtractedFile>,
    /// Sum of extracted bytes across [`ExtractOutcome::files`].
    pub total_bytes: u64,
}

/// Writes one verified blob to a caller's writer. The blob is
/// read and verified in full first ([`Cas::read_to_vec`]): the
/// writer cannot discard what it has taken, so no byte may be
/// written before the digest verdict exists (INV-CLI-10).
fn write_verified(cas: &Cas, digest: &Digest, writer: &mut impl Write) -> Result<u64, CliError> {
    let bytes = cas
        .read_to_vec(digest)
        .map_err(|source| CliError::Store { source })?;
    writer.write_all(&bytes).map_err(|source| CliError::Store {
        source: StoreError::Io {
            path: cas.object_path(digest),
            step: StoreStep::WriteDestination,
            source,
        },
    })?;
    Ok(bytes.len() as u64)
}

fn write_cat_target(
    cas: &Cas,
    digest: &Digest,
    executable: bool,
    output_path: Option<&Path>,
    mut writer: impl Write,
) -> Result<u64, CliError> {
    output_path.map_or_else(
        || write_verified(cas, digest, &mut writer),
        |dest| {
            cas.copy_to_file(digest, dest, executable)
                .map_err(|source| CliError::Store { source })
        },
    )
}

/// Resolves a raw blob digest or `(manifest, task_id, artifact_path)` tuple and
/// writes verified bytes either to `writer` or atomically to `output_path`.
///
/// # Errors
///
/// Returns [`CliError`] with exit `2` on store/integrity failure or exit `3` on
/// mismatched `--task`/`--artifact` flags, unknown task/artifact, or I/O error on
/// `--output`.
pub fn cat_to(
    cas_root: &Path,
    digest: &Digest,
    task: Option<&str>,
    artifact: Option<&str>,
    output_path: Option<&Path>,
    writer: impl Write,
) -> Result<u64, CliError> {
    match (task, artifact) {
        (None, None) => {
            let cas = Cas::open_existing(cas_root).map_err(|source| CliError::Store { source })?;
            write_cat_target(&cas, digest, false, output_path, writer)
        }
        (Some(task_id), Some(rel_path)) => {
            let norm = validate_path(rel_path).map_err(|err| CliError::Argument {
                detail: format!("invalid artifact path {rel_path:?}: {err}"),
            })?;
            let cas = Cas::open_existing(cas_root).map_err(|source| CliError::Store { source })?;
            let manifest =
                verify_manifest(&cas, digest).map_err(|source| CliError::Verify { source })?;
            let record = manifest
                .tasks
                .iter()
                .find(|t| t.task_id == task_id)
                .ok_or_else(|| CliError::Argument {
                    detail: format!("unknown task {task_id:?} in manifest {digest}"),
                })?;
            let art = record
                .artifacts
                .iter()
                .find(|a| a.path == norm.as_str())
                .ok_or_else(|| CliError::Argument {
                    detail: format!(
                        "artifact {rel_path:?} not produced by task {task_id:?} in manifest {digest}"
                    ),
                })?;
            write_cat_target(&cas, &art.digest, art.executable, output_path, writer)
        }
        _ => Err(CliError::Argument {
            detail: "--task and --artifact must be provided together".to_string(),
        }),
    }
}

/// Writes verified `stdout` and/or `stderr` bytes for `task_id` inside `manifest_digest`.
///
/// # Errors
///
/// Returns [`CliError::Store`]/[`CliError::Verify`] (`exit 2`) on integrity errors
/// or [`CliError::Argument`] (`exit 3`) if `task_id` is absent from the manifest.
pub fn logs_to(
    cas_root: &Path,
    manifest_digest: &Digest,
    task_id: &str,
    stream: LogStream,
    mut writer: impl Write,
) -> Result<u64, CliError> {
    let cas = Cas::open_existing(cas_root).map_err(|source| CliError::Store { source })?;
    let manifest =
        verify_manifest(&cas, manifest_digest).map_err(|source| CliError::Verify { source })?;
    let record = manifest
        .tasks
        .iter()
        .find(|t| t.task_id == task_id)
        .ok_or_else(|| CliError::Argument {
            detail: format!("unknown task {task_id:?} in manifest {manifest_digest}"),
        })?;
    let mut written = 0_u64;
    if matches!(stream, LogStream::Stdout | LogStream::Both) {
        written = written.saturating_add(write_verified(&cas, &record.stdout_digest, &mut writer)?);
    }
    if matches!(stream, LogStream::Stderr | LogStream::Both) {
        written = written.saturating_add(write_verified(&cas, &record.stderr_digest, &mut writer)?);
    }
    Ok(written)
}

/// Verifies `manifest_digest` and returns structured `stdout`/`stderr` bytes for `task_id`.
///
/// # Errors
///
/// Returns [`CliError`] on verification failure (`exit 2`) or unknown `task_id` (`exit 3`).
pub fn read_logs(
    cas_root: &Path,
    manifest_digest: &Digest,
    task_id: &str,
    stream: LogStream,
) -> Result<LogsOutcome, CliError> {
    let cas = Cas::open_existing(cas_root).map_err(|source| CliError::Store { source })?;
    let manifest =
        verify_manifest(&cas, manifest_digest).map_err(|source| CliError::Verify { source })?;
    let record = manifest
        .tasks
        .iter()
        .find(|t| t.task_id == task_id)
        .ok_or_else(|| CliError::Argument {
            detail: format!("unknown task {task_id:?} in manifest {manifest_digest}"),
        })?;
    let stdout = if matches!(stream, LogStream::Stdout | LogStream::Both) {
        Some(
            cas.read_to_vec(&record.stdout_digest)
                .map_err(|source| CliError::Store { source })?,
        )
    } else {
        None
    };
    let stderr = if matches!(stream, LogStream::Stderr | LogStream::Both) {
        Some(
            cas.read_to_vec(&record.stderr_digest)
                .map_err(|source| CliError::Store { source })?,
        )
    } else {
        None
    };
    Ok(LogsOutcome {
        manifest_digest: *manifest_digest,
        task_id: task_id.to_string(),
        stream,
        stdout_digest: record.stdout_digest,
        stderr_digest: record.stderr_digest,
        stdout,
        stderr,
    })
}

fn ensure_no_symlink_components(base: &Path, rel: &str) -> Result<(), CliError> {
    let mut cursor = base.to_path_buf();
    for component in rel.split('/') {
        cursor.push(component);
        if let Ok(meta) = fs::symlink_metadata(&cursor)
            && meta.file_type().is_symlink()
        {
            return Err(CliError::Argument {
                detail: format!(
                    "refusing to write through symbolic link {}",
                    cursor.display()
                ),
            });
        }
    }
    Ok(())
}

/// Verifies `manifest_digest` and extracts declared artifacts into `out_dir`.
///
/// When `task_filter` is `Some(id)`, only artifacts from that task are written.
/// Refuses to overwrite existing destination files unless `force` is `true`.
///
/// # Errors
///
/// Returns [`CliError`] with exit `2` on store/manifest/blob verification failures
/// or exit `3` on unknown `task_filter`, unsafe paths, overwrite refusal without
/// `--force`, or destination write failures.
pub fn extract(
    cas_root: &Path,
    manifest_digest: &Digest,
    out_dir: &Path,
    task_filter: Option<&str>,
    force: bool,
) -> Result<ExtractOutcome, CliError> {
    let cas = Cas::open_existing(cas_root).map_err(|source| CliError::Store { source })?;
    let manifest =
        verify_manifest(&cas, manifest_digest).map_err(|source| CliError::Verify { source })?;

    if let Some(tid) = task_filter
        && !manifest.tasks.iter().any(|t| t.task_id == tid)
    {
        return Err(CliError::Argument {
            detail: format!("unknown task {tid:?} in manifest {manifest_digest}"),
        });
    }

    let mut planned: Vec<(String, String, Digest, u64, bool, PathBuf)> = Vec::new();
    for record in &manifest.tasks {
        if let Some(tid) = task_filter
            && record.task_id != tid
        {
            continue;
        }
        for artifact in &record.artifacts {
            let norm = validate_path(&artifact.path).map_err(|err| CliError::Argument {
                detail: format!("unsafe artifact path {:?}: {err}", artifact.path),
            })?;
            let dest = out_dir.join(norm.as_str());
            ensure_no_symlink_components(out_dir, norm.as_str())?;
            if !force && fs::symlink_metadata(&dest).is_ok() {
                return Err(CliError::Argument {
                    detail: format!(
                        "destination file {} already exists (pass --force to overwrite)",
                        dest.display()
                    ),
                });
            }
            planned.push((
                record.task_id.clone(),
                norm.into_string(),
                artifact.digest,
                artifact.bytes,
                artifact.executable,
                dest,
            ));
        }
    }

    fs::create_dir_all(out_dir).map_err(|source| CliError::BundleIo {
        path: out_dir.to_path_buf(),
        source,
    })?;

    let mut files = Vec::with_capacity(planned.len());
    let mut total_bytes = 0_u64;
    for (task_id, path, digest, expected_bytes, executable, dest) in planned {
        let written = cas
            .copy_to_file(&digest, &dest, executable)
            .map_err(|source| CliError::Store { source })?;
        if written != expected_bytes {
            return Err(CliError::Argument {
                detail: format!(
                    "extracted byte count mismatch for {path}: expected {expected_bytes}, wrote {written}"
                ),
            });
        }
        total_bytes = total_bytes.saturating_add(written);
        files.push(ExtractedFile {
            task_id,
            path,
            digest,
            bytes: written,
            executable,
        });
    }

    Ok(ExtractOutcome {
        manifest_digest: *manifest_digest,
        merkle_root: manifest.merkle_root,
        out_dir: out_dir.to_path_buf(),
        files,
        total_bytes,
    })
}
